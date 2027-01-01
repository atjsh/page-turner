//! Compares what was typed with what the computer received.
use crate::{rig::Rig, usb::Seen};
use std::collections::{BTreeMap, BTreeSet};

/// A key at a position went down or up.
pub type Typed = (u64, usize, bool);

#[derive(Default, Debug, Clone)]
pub struct Verdict {
    pub typed: usize,
    pub lost: usize,
    /// Lost presses while the report already held its six keys.
    pub full: usize,
    pub extra: usize,
    /// Keys still down at the computer.
    pub stuck: Vec<u8>,
    /// Largest distance in time of two events that arrived in the wrong order.
    pub swapped: u64,
    /// Delay of each event: left half, pressed, time.
    pub delays: Vec<(bool, bool, u64)>,
}

impl Verdict {
    pub fn clean(&self) -> bool {
        self.lost == 0 && self.extra == 0 && self.stuck.is_empty()
    }

    pub fn add(&mut self, other: Self) {
        self.typed += other.typed;
        self.lost += other.lost;
        self.full += other.full;
        self.extra += other.extra;
        self.stuck.extend(other.stuck);
        self.swapped = self.swapped.max(other.swapped);
        self.delays.extend(other.delays);
    }
}

/// Usages that a keyboard report holds down.
pub fn held(report: &[u8]) -> BTreeSet<u8> {
    let modifiers = (0..8).filter(|i| report[1] >> i & 1 != 0).map(|i| 224 + i);
    modifiers
        .chain(report[3..].iter().copied().filter(|u| *u != 0))
        .collect()
}

/// The state of all keys at the computer after each report. A reset of the bus makes it forget them.
fn states(rig: &Rig) -> impl Iterator<Item = (u64, BTreeSet<u8>)> {
    rig.right
        .io
        .host
        .seen
        .iter()
        .filter_map(|(t, seen)| match seen {
            Seen::Hid(report) if report[0] == 1 => Some((*t, held(report))),
            Seen::Reset => Some((*t, BTreeSet::new())),
            _ => None,
        })
}

/// Every key change at the computer since a time.
pub fn received(rig: &Rig, since: u64) -> Vec<(u64, u8, bool)> {
    let (mut old, mut changes) = (BTreeSet::new(), vec![]);
    for (t, new) in states(rig) {
        if t >= since {
            changes.extend(new.difference(&old).map(|u| (t, *u, true)));
            changes.extend(old.difference(&new).map(|u| (t, *u, false)));
        }
        old = new;
    }
    changes
}

pub fn now_held(rig: &Rig) -> BTreeSet<u8> {
    states(rig).last().map(|s| s.1).unwrap_or_default()
}

/// Every press and release must arrive once. `layer` is 1 while Fn is held, Fn itself sends nothing.
pub fn compare(rig: &Rig, typed: &[Typed], layer: usize) -> Verdict {
    let keys = rig.keys();
    let typed: Vec<_> = typed
        .iter()
        .filter(|t| keys[t.1].usage[layer] != 0)
        .collect();
    let mut got: BTreeMap<u8, Vec<(u64, bool)>> = BTreeMap::new();
    for (t, usage, down) in received(rig, typed.first().map_or(0, |t| t.0)) {
        got.entry(usage).or_default().push((t, down));
    }
    let mut verdict = Verdict {
        typed: typed.len(),
        stuck: now_held(rig).into_iter().collect(),
        ..Default::default()
    };
    // The next change of the same usage, if it comes within 300 ms.
    let mut used: BTreeMap<u8, usize> = BTreeMap::new();
    let mut arrivals: Vec<(u64, u64)> = vec![];
    for (t, position, down) in typed.iter().copied() {
        let usage = keys[*position].usage[layer];
        let next = used.entry(usage).or_default();
        match got.get(&usage).and_then(|g| g.get(*next)) {
            Some((arrived, state))
                if state == down && arrived >= t && *arrived < t + 300 * crate::MS =>
            {
                *next += 1;
                verdict
                    .delays
                    .push((keys[*position].left, *down, arrived - t));
                arrivals.push((*t, *arrived));
            }
            _ => {
                if *down {
                    // The report in force when the press should have come, 4 to 12 ms after the finger.
                    let at = |ms: u64| t + ms * crate::MS;
                    let sizes: Vec<_> = states(rig)
                        .map(|s| (s.0, s.1.iter().filter(|u| **u < 224).count()))
                        .collect();
                    let first = sizes.partition_point(|s| s.0 < at(4)).saturating_sub(1);
                    verdict.full += usize::from(
                        sizes[first..]
                            .iter()
                            .take_while(|s| s.0 < at(12))
                            .any(|s| s.1 == 6),
                    );
                }
                verdict.lost += 1;
            }
        }
    }
    verdict.extra = got
        .iter()
        .map(|(u, g)| g.len() - used.get(u).copied().unwrap_or(0))
        .sum();
    for (i, a) in arrivals.iter().enumerate() {
        for b in arrivals[i..]
            .iter()
            .take_while(|b| b.0 < a.0 + 100 * crate::MS)
        {
            if b.1 < a.1 {
                verdict.swapped = verdict.swapped.max(b.0 - a.0);
            }
        }
    }
    verdict
}

/// Value below which the part lies.
pub fn quantile(values: &mut [u64], part: f64) -> f64 {
    values.sort_unstable();
    let i = ((values.len() - 1) as f64 * part).round() as usize;
    values[i] as f64 / crate::MS as f64
}
