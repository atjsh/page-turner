//! Typing after pauses on the Split Keyboard. Run radio pause <results>/split-pause.* or split-order.*, all of one kind.
//! Expected keys come from the key events in the logs of both halves, in the order of their time.
use crate::parse::{ADVERTISING, Device, RadioEvent, group_events, scan};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A longer time without a key event is a pause. ms.
const PAUSE: f64 = 1500.;
/// The halves wake in the first second. Those keys are not sent.
const AWAKE: f64 = 1000.;
/// Keys of the two halves that are closer than this may swap. One interval between the halves is 15 ms.
const CLOSE: u32 = 16;
/// The saving of the resting link and its price. The right half uses 8.5 events per second to the left half in pauses,
/// instead of 66, and at most 9.6 to a computer that refuses skipped events. The first right key takes 58 ms, and 80 ms
/// with such a computer.
const MOST_EVENTS: f64 = 15.;
const MOST_DELAY: f64 = 90.;
/// Share of the time that the right half may listen for a missing left half. It takes 1.8 %, without rest 47 %.
const MOST_SEARCH: f64 = 3.;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Key {
    ms: f64,
    usage: u8,
    shift: bool,
    left: bool,
}

/// Times of all key events of a half and its presses. None is Shift.
type Event = (f64, bool, Option<u8>);

fn events(log: &str, left: bool) -> Result<Vec<Event>> {
    scan(log, r"@(\S+).*?ev \d+ (row \d+ column \d+ state \d)")?
        .into_iter()
        .filter(|(ms, _)| *ms > AWAKE)
        .map(|(ms, text)| {
            let n: Vec<usize> = text.split(' ').filter_map(|x| x.parse().ok()).collect();
            let usage = match (left, n[0], n[1]) {
                (true, 3, 0) => None,
                (true, 1, c @ 1..=5) => Some([0x14, 0x1a, 0x08, 0x15, 0x17][c - 1]),
                (true, 2, c @ 1..=5) => Some([0x04, 0x16, 0x07, 0x09, 0x0a][c - 1]),
                (false, 1, c @ 1..=5) => Some([0x18, 0x0c, 0x12, 0x13, 0x2f][c - 1]),
                (false, 2, c @ 0..=4) => Some([0x0b, 0x0d, 0x0e, 0x0f, 0x33][c]),
                _ => bail!("no letter at {text}"),
            };
            Ok((ms, n[2] == 1, usage))
        })
        .collect()
}

/// New keys in the reports, and the time of each report without any key.
fn typed(host: &str) -> Result<(Vec<Key>, Vec<f64>)> {
    let (mut keys, mut empty, mut before) = (Vec::new(), Vec::new(), Vec::new());
    for (ms, text) in scan(host, r"@(\S+).*?HOST HID (.+)")? {
        let b: Vec<u8> = text
            .split_whitespace()
            .map(|x| u8::from_str_radix(x, 16))
            .collect::<Result<_, _>>()?;
        ensure!(b.len() == 8, "report {text}");
        let shift = b[0] & 0x22 != 0;
        for &usage in b[2..].iter().filter(|u| **u != 0 && !before.contains(*u)) {
            keys.push(Key {
                ms,
                usage,
                shift,
                left: false,
            });
        }
        if b.iter().all(|x| *x == 0) {
            empty.push(ms);
        }
        before = b[2..].to_vec();
    }
    Ok((keys, empty))
}

#[derive(Default)]
struct Delays(Vec<(String, Vec<f64>)>);
impl Delays {
    fn add(&mut self, name: String, ms: f64) {
        match self.0.iter_mut().find(|x| x.0 == name) {
            Some(x) => x.1.push(ms),
            None => self.0.push((name, vec![ms])),
        }
    }
}

/// Seconds and radio use of one kind of time: right to left, left to right, right to the computer.
#[derive(Default)]
struct Air {
    seconds: f64,
    count: [usize; 3],
    on_ms: [f64; 3],
}
impl Air {
    fn add(&mut self, links: &[Vec<RadioEvent>; 3], from: f64, to: f64) {
        if to <= from {
            return;
        }
        self.seconds += (to - from) / 1e3;
        for (i, link) in links.iter().enumerate() {
            for e in link
                .iter()
                .filter(|e| (from * 1e3..to * 1e3).contains(&e.start))
            {
                self.count[i] += 1;
                self.on_ms[i] += e.on / 1e3;
            }
        }
    }
}

#[derive(Default)]
struct Sum {
    rounds: usize,
    wrong: [usize; 5],
    by_gap: Vec<(&'static str, u32, usize, usize)>,
    delays: Delays,
    air: [Air; 4],
    dropped: usize,
}
const WRONG: [&str; 5] = ["swapped", "wrong Shift", "lost", "doubled", "stuck"];
const TIMES: [&str; 4] = [
    "typing 10 keys/s",
    "1.5 s after a key",
    "pause 1.7 to 30 s",
    "pause over 30.5 s",
];

fn read(dir: &Path, sum: &mut Sum) -> Result<()> {
    let [right, left, host] = Device::SPLIT;
    let logs = [right.log(dir)?, left.log(dir)?, host.log(dir)?];
    let uses = [right.uses(dir)?, left.uses(dir)?, host.uses(dir)?];
    let heard = uses.each_ref().map(|v| {
        v.iter()
            .filter(|u| u.heard && u.address != ADVERTISING)
            .map(|u| u.address.as_str())
            .collect::<BTreeSet<_>>()
    });
    let link = |a: usize, b: usize| {
        let on: Vec<_> = uses[a]
            .iter()
            .filter(|u| {
                heard[a].contains(u.address.as_str()) && heard[b].contains(u.address.as_str())
            })
            .cloned()
            .collect();
        group_events(&on)
    };
    let links = [link(0, 1), link(1, 0), link(0, 2)];
    // With packet loss the first attempts to connect may fail. That is before the first key.
    sum.dropped += scan(
        &logs[0],
        r"@(\S+).*split_central_disconnected: Disconnected",
    )?
    .iter()
    .filter(|x| x.0 > 9000.)
    .count();

    let mut all: Vec<_> = events(&logs[0], false)?
        .into_iter()
        .map(|e| (e, false))
        .collect();
    all.extend(events(&logs[1], true)?.into_iter().map(|e| (e, true)));
    all.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    ensure!(!all.is_empty(), "no keys");
    let (got, empty) = typed(&logs[2])?;

    // Parts between pauses.
    let mut parts: Vec<Vec<(Event, bool)>> = Vec::new();
    for e in all {
        match parts.last_mut() {
            Some(p) if e.0.0 - p.last().context("part")?.0.0 < PAUSE => p.push(e),
            _ => parts.push(vec![e]),
        }
    }
    let mut last: Option<f64> = None;
    for (i, part) in parts.iter().enumerate() {
        let (from, end) = (part[0].0.0, part[part.len() - 1].0.0);
        let next = parts.get(i + 1).map_or(end + PAUSE, |p| p[0].0.0);
        let mut shift = false;
        let mut want = Vec::new();
        for &((ms, down, usage), left) in part {
            match usage {
                None => shift = down,
                Some(usage) if down => want.push(Key {
                    ms,
                    usage,
                    shift,
                    left,
                }),
                _ => {}
            }
        }
        // Allow 1 ms between the clocks of the programs.
        let have: Vec<_> = got
            .iter()
            .filter(|k| (from - 1.0..next - 1.0).contains(&k.ms))
            .collect();
        let order = |k: &[Key]| k.iter().map(|k| k.usage).collect::<Vec<_>>();
        let have: Vec<Key> = have.into_iter().copied().collect();
        let (mut a, mut b) = (order(&want), order(&have));
        let same = a == b;
        a.sort_unstable();
        b.sort_unstable();
        let wrong = if have.len() < want.len() {
            Some(2)
        } else if have.len() > want.len() {
            Some(3)
        } else if !same {
            Some(if a == b { 0 } else { 2 })
        } else if want.iter().zip(&have).any(|(w, h)| w.shift != h.shift) {
            Some(1)
        } else if !empty
            .iter()
            .any(|ms| *ms >= have.last().map_or(0., |k| k.ms) && *ms < next)
        {
            Some(4)
        } else {
            None
        };
        sum.rounds += 1;
        if let Some(w) = wrong {
            sum.wrong[w] += 1;
        }
        if part.len() == 4 {
            // One key of each half
            let first = part[0];
            let second = part
                .iter()
                .find(|e| e.1 != first.1 && e.0.1)
                .context("second key")?;
            let kind = match first {
                ((_, _, None), _) => "left Shift, then right",
                (_, true) => "left, then right",
                _ => "right, then left",
            };
            let gap = (second.0.0 - from).round() as u32;
            let n = usize::from(wrong.is_some());
            match sum.by_gap.iter_mut().find(|x| (x.0, x.1) == (kind, gap)) {
                Some(x) => (x.2, x.3) = (x.2 + 1, x.3 + n),
                None => sum.by_gap.push((kind, gap, 1, n)),
            }
        }
        if wrong.is_none() {
            for (n, (w, h)) in want.iter().zip(&have).enumerate() {
                let half = if w.left { "left" } else { "right" };
                let pause = last.map_or(0., |l| from - l);
                let name = match (n, pause) {
                    (0, p) if p > 3e4 && part[0].0.2.is_some() => {
                        format!("first key after 31 s, {half}")
                    }
                    (0, p) if p > 0. && part[0].0.2.is_some() => {
                        format!("first key after 3 s, {half}")
                    }
                    (0, _) => continue,
                    _ => format!("later keys, {half}"),
                };
                sum.delays.add(name, h.ms - w.ms);
            }
        }
        if part.len() > 50 {
            sum.air[0].add(&links, from, end);
        }
        let until = if i + 1 < parts.len() { next } else { end };
        sum.air[1].add(&links, end, until.min(end + 1500.));
        sum.air[2].add(&links, end + 1700., until.min(end + 30000.));
        sum.air[3].add(&links, end + 30500., until);
        last = Some(end);
    }
    Ok(())
}

pub fn run(dirs: &[PathBuf]) -> Result<bool> {
    let mut sum = Sum::default();
    for dir in dirs {
        read(dir, &mut sum).with_context(|| dir.display().to_string())?;
    }
    println!(
        "{} runs, {} times typing after a pause, link between the halves lost {} times",
        dirs.len(),
        sum.rounds,
        sum.dropped
    );
    for (name, n) in WRONG.iter().zip(sum.wrong) {
        println!("  {name:12} {n}");
    }
    sum.by_gap.sort_by_key(|x| (x.0, x.1));
    for kind in sum.by_gap.chunk_by(|a, b| a.0 == b.0) {
        print!("  wrong of {}, {} ms later:", kind[0].2, kind[0].0);
        for (_, gap, _, wrong) in kind {
            print!(" {gap}:{wrong}");
        }
        println!();
    }
    println!("delay from the switch to the computer, ms | number | median | 95 % | worst");
    for (name, ms) in &mut sum.delays.0 {
        ms.sort_by(f64::total_cmp);
        let at = |q: f64| ms[((ms.len() - 1) as f64 * q).round() as usize];
        println!(
            "  {name:32} | {:5} | {:6.1} | {:6.1} | {:6.1}",
            ms.len(),
            at(0.5),
            at(0.95),
            at(1.)
        );
    }
    println!(
        "radio events per second and ms on air per second | time | right to left | left to right | right to computer"
    );
    for (name, air) in TIMES.iter().zip(&sum.air).filter(|x| x.1.seconds > 0.) {
        let part = |i: usize| {
            format!(
                "{:6.2} {:6.3}",
                air.count[i] as f64 / air.seconds,
                air.on_ms[i] / air.seconds
            )
        };
        println!(
            "  {name:18} | {:7.1} s | {} | {} | {}",
            air.seconds,
            part(0),
            part(1),
            part(2)
        );
    }
    let mut broken = false;
    let mut limit = |name: &str, value: f64, most: f64| {
        if value > most {
            println!("too much: {name} {value:.1}, at most {most}");
            broken = true;
        }
    };
    let pause = &sum.air[2];
    if pause.seconds > 0. {
        for (link, name) in [(0, "left half"), (2, "computer")] {
            let rate = pause.count[link] as f64 / pause.seconds;
            limit(
                &format!("events per second to the {name} in pauses"),
                rate,
                MOST_EVENTS,
            );
        }
    }
    for (name, ms) in &sum.delays.0 {
        if name == "first key after 3 s, right" {
            limit(name, ms[ms.len() / 2], MOST_DELAY);
        }
    }
    let close: usize = sum.by_gap.iter().filter(|x| x.1 < CLOSE).map(|x| x.3).sum();
    Ok(broken || sum.wrong.iter().sum::<usize>() - close + sum.dropped > 0)
}

/// Time until the left half is back when it wakes while the right one searches. Run radio search <results>/split-late.*
pub fn search(dirs: &[PathBuf]) -> Result<bool> {
    let (mut found, mut ready, mut missing, mut on, mut seconds) = (vec![], vec![], 0, 0., 0.);
    for dir in dirs {
        let seed = dir.extension().and_then(|x| x.to_str()).context("seed")?;
        let start = 30e3 + 37. * seed.parse::<f64>()?;
        let log = Device::SPLIT[0].log(dir)?;
        let after = |pattern: &str| -> Result<Option<f64>> {
            Ok(scan(&log, pattern)?
                .iter()
                .map(|x| x.0 - start)
                .find(|ms| *ms > 0.))
        };
        match (
            after(r"@(\S+).*split_central_connected: Connected")?,
            after(r"@(\S+).*SPLIT positions subscribed err 0")?,
        ) {
            (Some(a), Some(b)) => {
                found.push(a);
                ready.push(b);
            }
            _ => missing += 1,
        }
        // The last 15 s before the left half wakes
        let from = start - 15e3;
        for u in Device::SPLIT[0].uses(dir)? {
            if u.receive && u.address == ADVERTISING && (from * 1e3..start * 1e3).contains(&u.start)
            {
                on += (u.end - u.start) / 1e3;
            }
        }
        seconds += 15.;
    }
    println!(
        "{} times the left half woke, {missing} not back within 25 s",
        dirs.len()
    );
    println!(
        "receiver of the right half on for {:.2} % of the time while searching",
        on / seconds / 10.
    );
    for (name, ms) in [("connected", &mut found), ("keys can arrive", &mut ready)] {
        ms.sort_by(f64::total_cmp);
        let at = |q: f64| {
            ms.get(((ms.len().max(1) - 1) as f64 * q).round() as usize)
                .copied()
                .unwrap_or(f64::NAN)
        };
        println!(
            "  {name:16} median {:6.0} ms | 95 % {:6.0} | worst {:6.0}",
            at(0.5),
            at(0.95),
            at(1.)
        );
    }
    Ok(missing > 0 || on / seconds / 10. > MOST_SEARCH)
}

/// The battery levels that the computer sees in split-level, see test_cells.h. Run radio level <results>/split-level.*
pub fn level(dirs: &[PathBuf]) -> Result<bool> {
    let mut failed = false;
    for dir in dirs {
        let right = Device::SPLIT[0].log(dir)?;
        let want = scan(&right, r"@(\S+).*CELLS expect (.*)")?;
        let want = want.first().context("no expected levels")?.1.trim();
        let seen = scan(
            &Device::SPLIT[2].log(dir)?,
            r"@(\S+).*PAGE_TEST (?:read|notify) (\d+)",
        )?;
        let mut levels: Vec<_> = seen.iter().map(|x| x.1.as_str()).collect();
        levels.dedup();
        let ok = levels.join(" ") == want;
        println!(
            "{}: the computer saw {levels:?}, expected {want}",
            dir.display()
        );
        for (ms, level) in &seen {
            println!("  {:6.1} s  {level} %", ms / 1e3);
        }
        failed |= !ok;
    }
    Ok(failed)
}
