//! Typing after pauses. Run radio pause <results>/split-pause.* or split-order.*, all of one kind, and with --solid for
//! solid-pause.* and solid-order.*. Expected keys come from the key events in the logs, in the order of their time.
use crate::parse::{
    ADVERTISING, Device, HOST_HID, RadioEvent, group_events, heard, hid_bytes, scan, three,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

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

/// A key press or release in the log of a half. `usage` is None for Shift.
#[derive(Clone, Copy)]
struct Switch {
    ms: f64,
    down: bool,
    usage: Option<u8>,
    left: bool,
}

fn events(log: &str, left: bool, solid: bool) -> Result<Vec<Switch>> {
    scan(log, r"@(\S+).*?ev \d+ (row \d+ column \d+ state \d)")?
        .into_iter()
        .filter(|(ms, _)| *ms > AWAKE)
        .map(|(ms, text)| {
            let n: Vec<usize> = text.split(' ').filter_map(|x| x.parse().ok()).collect();
            let usage = match (left, n[0], n[1]) {
                // The keys of the Solid overlays, see solid-keyboard-air/tests/radio.
                (_, 6, 0) if solid => None,
                (_, 1, c @ 1..=5) if solid => Some([0x26, 0x27, 0x2d, 0x2e, 0x31][c - 1]),
                (_, 2, c @ 1..=5) if solid => Some([0x14, 0x1a, 0x08, 0x15, 0x17][c - 1]),
                (_, 5, 0) if solid => Some(0x0d),
                _ if solid => bail!("no key at {text}"),
                (true, 3, 0) => None,
                (true, 1, c @ 1..=5) => Some([0x14, 0x1a, 0x08, 0x15, 0x17][c - 1]),
                (true, 2, c @ 1..=5) => Some([0x04, 0x16, 0x07, 0x09, 0x0a][c - 1]),
                (false, 1, c @ 1..=5) => Some([0x18, 0x0c, 0x12, 0x13, 0x2f][c - 1]),
                (false, 2, c @ 0..=4) => Some([0x0b, 0x0d, 0x0e, 0x0f, 0x33][c]),
                _ => bail!("no letter at {text}"),
            };
            Ok(Switch {
                ms,
                down: n[2] == 1,
                usage,
                left,
            })
        })
        .collect()
}

/// New keys in the reports, and the time of each report without any key.
fn typed(host: &str) -> Result<(Vec<Key>, Vec<f64>)> {
    let (mut keys, mut empty, mut before) = (Vec::new(), Vec::new(), [0; 6]);
    for (ms, text) in scan(host, HOST_HID)? {
        let b = hid_bytes(&text)?;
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
        before.copy_from_slice(&b[2..]);
    }
    Ok((keys, empty))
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

#[derive(Clone, Copy)]
enum Wrong {
    Swapped,
    Shift,
    Lost,
    Doubled,
    Stuck,
}

#[derive(Default)]
struct Sum {
    rounds: usize,
    wrong: [usize; WRONG.len()],
    by_gap: BTreeMap<&'static str, BTreeMap<u32, (usize, usize)>>,
    delays: Vec<(String, Vec<f64>)>,
    air: [Air; 4],
    dropped: usize,
}
const WRONG: [(Wrong, &str); 5] = [
    (Wrong::Swapped, "swapped"),
    (Wrong::Shift, "wrong Shift"),
    (Wrong::Lost, "lost"),
    (Wrong::Doubled, "doubled"),
    (Wrong::Stuck, "stuck"),
];
const TIMES: [&str; 4] = [
    "typing",
    "1.5 s after a key",
    "pause 1.7 to 30 s",
    "pause over 30.5 s",
];

fn classify_burst(want: &[Key], have: &[Key], empty: &[f64], next: f64) -> Option<Wrong> {
    if have.len() < want.len() {
        return Some(Wrong::Lost);
    }
    if have.len() > want.len() {
        return Some(Wrong::Doubled);
    }
    let last_ms = have.last().map_or(0., |k| k.ms);
    if want.iter().zip(have).any(|(w, h)| w.usage != h.usage) {
        let sorted = |keys: &[Key]| {
            let mut usages: Vec<_> = keys.iter().map(|k| k.usage).collect();
            usages.sort_unstable();
            usages
        };
        Some(if sorted(want) == sorted(have) {
            Wrong::Swapped
        } else {
            Wrong::Lost
        })
    } else if want.iter().zip(have).any(|(w, h)| w.shift != h.shift) {
        Some(Wrong::Shift)
    } else if !empty.iter().any(|&ms| ms >= last_ms && ms < next) {
        Some(Wrong::Stuck)
    } else {
        None
    }
}

fn quantiles(ms: &mut [f64]) -> [f64; 3] {
    ms.sort_by(f64::total_cmp);
    [0.5, 0.95, 1.].map(|q| {
        ms.get((ms.len().saturating_sub(1) as f64 * q).round() as usize)
            .copied()
            .unwrap_or(f64::NAN)
    })
}

fn read(dir: &Path, sum: &mut Sum, solid: bool) -> Result<()> {
    let (logs, uses) = three(dir, solid)?;
    let addresses = uses.each_ref().map(|lane| heard(lane));
    let link = |a: usize, b: usize| {
        let on: Vec<_> = uses[a]
            .iter()
            .filter(|u| {
                let address = u.address.as_str();
                addresses[a].contains(address) && addresses[b].contains(address)
            })
            .cloned()
            .collect();
        group_events(&on)
    };
    let links = [link(0, 1), link(1, 0), link(0, 2)];
    // The computer of a refuse stage must have ended with the second choice, see computer.c.
    if dir.to_string_lossy().contains("-refuse.") {
        let settings = scan(&logs[2], r"@(\S+).*?HOST params (.+)")?;
        let last = &settings.last().context("no radio setting")?.1;
        ensure!(last.starts_with("36 latency 4 "), "nothing refused: {last}");
    }
    // With packet loss the first attempts to connect may fail. That is before the first key.
    let (log, lost) = if solid {
        (&logs[2], r"@(\S+).*\(reason ")
    } else {
        (
            &logs[0],
            r"@(\S+).*split_central_disconnected: Disconnected",
        )
    };
    sum.dropped += scan(log, lost)?.iter().filter(|x| x.0 > 9000.).count();

    let mut all = events(&logs[0], false, solid)?;
    all.extend(events(&logs[1], true, solid)?);
    all.sort_by(|a, b| a.ms.total_cmp(&b.ms));
    ensure!(!all.is_empty(), "no keys");
    let (got, empty) = typed(&logs[2])?;

    // Parts between pauses.
    let mut parts = all.chunk_by(|a, b| b.ms - a.ms < PAUSE).peekable();
    let mut last: Option<f64> = None;
    while let Some(part) = parts.next() {
        let (from, end) = (part[0].ms, part[part.len() - 1].ms);
        let following = parts.peek().map(|p| p[0].ms);
        let next = following.unwrap_or(end + PAUSE);
        let mut shift = false;
        let mut want = Vec::new();
        for &s in part {
            match s.usage {
                None => shift = s.down,
                Some(usage) if s.down => want.push(Key {
                    ms: s.ms,
                    usage,
                    shift,
                    left: s.left,
                }),
                _ => {}
            }
        }
        // Allow 1 ms between the clocks of the programs.
        let have: Vec<_> = got
            .iter()
            .filter(|k| (from - 1.0..next - 1.0).contains(&k.ms))
            .copied()
            .collect();
        let wrong = classify_burst(&want, &have, &empty, next);
        sum.rounds += 1;
        if let Some(w) = wrong {
            sum.wrong[w as usize] += 1;
        }
        if part.len() == 4 {
            // One key of each half
            let first = part[0];
            let second = part[1..]
                .iter()
                .find(|e| (solid || e.left != first.left) && e.down)
                .context("second key")?;
            let kind = match first {
                Switch { usage: None, .. } if solid => "Shift, then a letter",
                _ if solid => "a letter, then a letter",
                Switch { usage: None, .. } => "left Shift, then right",
                Switch { left: true, .. } => "left, then right",
                _ => "right, then left",
            };
            let gap = (second.ms - from).round() as u32;
            let (rounds, bad) = sum.by_gap.entry(kind).or_default().entry(gap).or_default();
            *rounds += 1;
            *bad += usize::from(wrong.is_some());
        }
        if wrong.is_none() {
            let pause = last.map_or(0., |l| from - l);
            for (n, (w, h)) in want.iter().zip(&have).enumerate() {
                let half = match (solid, w.left) {
                    (true, _) => "",
                    (false, true) => ", left",
                    (false, false) => ", right",
                };
                let name = match n {
                    0 if pause > 0. && part[0].usage.is_some() => {
                        let secs = if pause > 3e4 { 31 } else { 3 };
                        format!("first key after {secs} s{half}")
                    }
                    0 => continue,
                    _ => format!("later keys{half}"),
                };
                match sum.delays.iter_mut().find(|x| x.0 == name) {
                    Some(x) => x.1.push(h.ms - w.ms),
                    None => sum.delays.push((name, vec![h.ms - w.ms])),
                }
            }
        }
        if part.len() > 50 {
            sum.air[0].add(&links, from, end);
        }
        let until = following.unwrap_or(end);
        sum.air[1].add(&links, end, until.min(end + 1500.));
        sum.air[2].add(&links, end + 1700., until.min(end + 30000.));
        sum.air[3].add(&links, end + 30500., until);
        last = Some(end);
    }
    Ok(())
}

pub fn run(dirs: &[PathBuf], solid: bool) -> Result<bool> {
    let mut sum = Sum::default();
    for dir in dirs {
        read(dir, &mut sum, solid).with_context(|| dir.display().to_string())?;
    }
    println!(
        "{} runs, {} times typing after a pause, link {} lost {} times",
        dirs.len(),
        sum.rounds,
        if solid {
            "to the computer"
        } else {
            "between the halves"
        },
        sum.dropped
    );
    for (kind, name) in WRONG {
        println!("  {name:12} {}", sum.wrong[kind as usize]);
    }
    for (kind, gaps) in &sum.by_gap {
        let rounds = gaps.values().next().unwrap().0;
        print!("  wrong of {rounds}, {kind} ms later:");
        for (gap, (_, bad)) in gaps {
            print!(" {gap}:{bad}");
        }
        println!();
    }
    println!("delay from the switch to the computer, ms | number | median | 95 % | worst");
    for (name, ms) in &mut sum.delays {
        let [p50, p95, max] = quantiles(ms);
        println!(
            "  {name:32} | {:5} | {p50:6.1} | {p95:6.1} | {max:6.1}",
            ms.len(),
        );
    }
    println!(
        "radio events per second and ms on air per second | time | {}",
        if solid {
            "keyboard to computer"
        } else {
            "right to left | left to right | right to computer"
        }
    );
    for (name, air) in TIMES.iter().zip(&sum.air).filter(|x| x.1.seconds > 0.) {
        let part = |i: usize| {
            format!(
                "{:6.2} {:6.3}",
                air.count[i] as f64 / air.seconds,
                air.on_ms[i] / air.seconds
            )
        };
        let links: &[usize] = if solid { &[2] } else { &[0, 1, 2] };
        let links: Vec<_> = links.iter().map(|&i| part(i)).collect();
        println!(
            "  {name:18} | {:7.1} s | {}",
            air.seconds,
            links.join(" | ")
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
    for (name, ms) in &sum.delays {
        let first = if solid {
            "first key after 3 s"
        } else {
            "first key after 3 s, right"
        };
        if name == first {
            limit(name, ms[ms.len() / 2], MOST_DELAY);
        }
    }
    // One keyboard has no second link on which a key could overtake another one.
    let close: usize = sum
        .by_gap
        .values()
        .flat_map(|gaps| gaps.range(..if solid { 0 } else { CLOSE }))
        .map(|(_, (_, bad))| *bad)
        .sum();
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
        let [p50, p95, max] = quantiles(ms);
        println!("  {name:16} median {p50:6.0} ms | 95 % {p95:6.0} | worst {max:6.0}");
    }
    Ok(missing > 0 || on / seconds / 10. > MOST_SEARCH)
}

/// The battery levels that the computer sees, see test_cells.h. Run radio level <results>/split-level.* or solid-level.*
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
