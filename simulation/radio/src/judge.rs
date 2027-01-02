//! Page Turner Air report and timing checks. Run radio judge <results> stock-.
use std::{collections::HashMap, fs, path::Path, process::ExitCode};

use anyhow::{Context, Result};
use clap::ValueEnum;

use crate::parse::{ADVERTISING, Device, RadioEvent, RadioUse, event_chunks, load_run};
use sim_core::event::{self, Event};

const SPACING: f64 = 60.0; // ms
const JITTER: f64 = 1.0; // ms: receive window opens earlier after a skip, clock drift
const TAPS: usize = 40;

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AirPart {
    First,
    Again,
}

struct Phase {
    events: usize,
    least: f64,
    short: usize,
    heard: usize,
    longest: usize,
    max_event: f64,
    max_window: f64,
}

impl Phase {
    fn of(events: &[&RadioEvent]) -> Self {
        let (mut least, mut short, mut heard, mut row, mut longest) = (f64::MAX, 0, 0, 0, 0);
        for w in events.windows(2) {
            let gap = (w[1].start - w[0].start) / 1e3;
            least = least.min(gap);
            if gap < SPACING - JITTER {
                short += 1;
                row += 1;
                longest = longest.max(row);
                heard += usize::from(w[0].heard);
            } else {
                row = 0;
            }
        }
        let max_window = (0..events.len())
            .map(|i| {
                events[i..]
                    .iter()
                    .take_while(|e| e.start < events[i].start + (SPACING - 1.0) * 1e3)
                    .map(|e| e.on)
                    .sum()
            })
            .fold(0.0, f64::max);
        Self {
            events: events.len(),
            least: if least == f64::MAX { 0.0 } else { least },
            short,
            heard,
            longest,
            max_event: events.iter().map(|e| e.on).fold(0.0, f64::max),
            max_window,
        }
    }

    fn gaps(&self) -> String {
        format!(
            "{:.1}\t{}/{}\t{}\t{}",
            self.least, self.short, self.events, self.heard, self.longest
        )
    }

    fn busy(&self) -> String {
        format!("{:.0}/{:.0}", self.max_event, self.max_window)
    }
}

fn judge_one(dir: &Path, name: &str) -> Result<bool> {
    let run = load_run(dir)?;
    let (mut links, mut idx) = (Vec::<Vec<&RadioEvent>>::new(), HashMap::new());
    for e in run.events.iter().filter(|e| e.address != ADVERTISING) {
        let i = *idx.entry(&e.address).or_insert_with(|| {
            links.push(Vec::new());
            links.len() - 1
        });
        links[i].push(e);
    }

    let lost: Vec<&str> = run
        .host_disconnects
        .iter()
        .map(|(_, r)| r.as_str())
        .collect();
    let seq = run.presses.iter().flat_map(|&(_, k)| [k, 0]);
    let keys = run.presses.len() == TAPS && run.reports.iter().map(|&(_, k)| k).eq(seq);
    let mut delay: Vec<f64> = run
        .presses
        .iter()
        .zip(run.reports.iter().step_by(2))
        .map(|(w, g)| g.0 - w.0)
        .collect();
    delay.sort_by(f64::total_cmp);

    // Host disconnects first link intentionally (keyboard 0x13, host 0x16/0x08); 0x3e is a retried request.
    let ends: Vec<&str> = run
        .keyboard_disconnects
        .iter()
        .map(|(_, r)| r.as_str())
        .collect();
    let stable = ends == ["0x13"] && lost.iter().filter(|r| **r != "0x3e").count() == 1;

    let ready = run.subscribed_ms.unwrap_or(f64::MAX) * 1e3;
    let (setup, active): (Vec<_>, Vec<_>) =
        links.into_iter().flatten().partition(|e| e.start < ready);
    let missed = active.iter().filter(|e| !e.heard).count();
    let (setup, active) = (Phase::of(&setup), Phase::of(&active));

    let pass = stable && keys;
    let res = if pass { "ok" } else { "FAIL" };
    let lost_s = lost.iter().take(12).copied().collect::<Vec<_>>().join(" ");
    let med = delay.get(delay.len() / 2).unwrap_or(&f64::NAN);
    let worst = delay.last().unwrap_or(&f64::NAN);
    let req = run.requests.first().map_or("-", |r| r.1.as_str());
    let par = run.param_updates.last().map_or("-", |p| p.1.as_str());

    println!(
        "{name}\t{res}\t{}/{TAPS}\t{lost_s}\t{med:.0}\t{worst:.0}\t{}\t{}\t{missed}\t{}\t{}\t{}\t{req}\t{par}",
        run.reports.len() / 2,
        setup.gaps(),
        active.gaps(),
        setup.busy(),
        active.busy(),
        run.host_changes,
    );
    Ok(pass)
}

pub fn run_judge(root: &Path, prefixes: &[String]) -> Result<ExitCode> {
    let mut names: Vec<String> = fs::read_dir(root)
        .with_context(|| format!("read {}", root.display()))?
        .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_>>()?;
    names.retain(|n| prefixes.is_empty() || prefixes.iter().any(|p| n.starts_with(p.as_str())));
    names.sort();

    println!(
        "run\tresult\ttaps\tlost\tdelay\tworst\tsetup_gap\tshort\theard\trow\tuse_gap\tshort\theard\trow\tmissed\tsetup_us(event/60ms)\tuse_us\tchanges\trequest\tparams"
    );
    let mut failed = 0;
    for name in &names {
        match judge_one(&root.join(name), name) {
            Ok(pass) => failed += usize::from(!pass),
            Err(e) => {
                println!("{name}\tERROR {e}");
                failed += 1;
            }
        }
    }
    eprintln!("{} runs, {failed} failed", names.len());
    Ok(if names.is_empty() || failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Role {
    Right,
    Left,
    Host,
}

/// Start in ms and charge in uC of each event of a split run, at the 2.7 V of supply::load.
fn charges(uses: &[RadioUse]) -> Vec<(f64, f64)> {
    event_chunks(uses)
        .map(|c| {
            let (start, end) = (c[0].start, c.last().unwrap().end);
            let mut sum = Event {
                send: 0.,
                receive: 0.,
                starts: [0.; 2],
                span: end - start + 40.,
            };
            // Count starts in [start, end). An operation aborted at the endpoint never starts.
            let from = uses.partition_point(|u| u.start < start);
            for u in uses[from..].iter().take_while(|u| u.start < end) {
                let time = if u.receive {
                    &mut sum.receive
                } else {
                    &mut sum.send
                };
                *time += u.end - u.start;
                sum.starts[usize::from(u.receive)] += 1.;
            }
            (start / 1e3, sum.charge() * event::at(2.7))
        })
        .collect()
}

/// Radio events with charge for the supply model. Page Turner Air: 7.2 uC base + 5.5 mA * on-time.
pub fn run_air(
    dir: &Path,
    part: AirPart,
    length: f64,
    device: Option<Role>,
    offset: f64,
) -> Result<()> {
    anyhow::ensure!(
        offset >= 0. && length > 0. && (offset + length).is_finite(),
        "invalid radio window"
    );
    if dir.join("log1").exists() || device.is_some() {
        let [right, left, host] = Device::SPLIT;
        let device = match device.unwrap_or(Role::Right) {
            Role::Right => right,
            Role::Left => left,
            Role::Host => host,
        };
        let uses = device.uses(dir)?;
        // Pair and wake are separate simulations with their own zero of time.
        for (ms, uc) in charges(&uses) {
            if ms >= offset && ms < offset + length {
                println!("{:.3} {uc:.2}", ms - offset);
            }
        }
        return Ok(());
    }
    let run = load_run(dir)?;
    anyhow::ensure!(offset == 0., "offset requires a split recording");
    let split = run
        .keyboard_disconnects
        .iter()
        .find(|(_, r)| r == "0x13")
        .map_or(0.0, |(t, _)| *t);
    let from = if part == AirPart::Again { split } else { 0.0 };
    let until = if part == AirPart::Again {
        from + length
    } else {
        split.min(length)
    };
    for e in &run.events {
        if e.start >= from * 1e3 && e.start < until * 1e3 {
            println!("{:.3} {:.2}", e.start / 1e3 - from, 7.2 + 5.5e-3 * e.on);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::event::UNANSWERED;
    #[test]
    fn transmission_aborted_at_its_start_only_costs_overhead() {
        let aborted = RadioUse {
            start: 2000.,
            end: 2000.,
            address: "0x1".into(),
            receive: false,
            heard: false,
        };
        let overhead = Event {
            send: 0.,
            receive: 0.,
            starts: [0.; 2],
            span: 40.,
        };
        assert_eq!(
            charges(&[aborted]),
            [(2., overhead.charge() * event::at(2.7))]
        );
    }

    /// Two events of the right half as recorded in split-wake: it sends, listens and hears nothing.
    #[test]
    fn a_recorded_event_costs_what_the_battery_model_takes() {
        let part = |start: f64, end: f64, receive| RadioUse {
            start,
            end,
            address: "0x1".into(),
            receive,
            heard: false,
        };
        let uses = [0., 15_000.].map(|t| [part(t, t + 43., false), part(t + 148., t + 186., true)]);
        let got = charges(uses.as_flattened());
        let want = UNANSWERED.charge() * event::at(2.7);
        assert_eq!(got.len(), 2);
        assert!(
            (got[1].0 - 15.).abs() < 1e-9 && (got[1].1 - want).abs() < 0.01,
            "{got:?} {want}"
        );
    }
}
