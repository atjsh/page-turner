//! Moves parts past others and lists what they hit.
use crate::{M, Parts, block, linspace, overlap, union};
use anyhow::{Context, Result};
use rayon::prelude::*;

/// One relative displacement of two parts by the errors of a print, not a sum of several.
pub const ERROR: f64 = 0.30;

pub fn low(q: &M) -> Result<[f64; 3]> {
    Ok(q.bounding_box().context("empty solid")?.min())
}

pub fn high(q: &M) -> Result<[f64; 3]> {
    Ok(q.bounding_box().context("empty solid")?.max())
}

pub fn starts(name: &str, with: &[&str]) -> bool {
    with.iter().any(|w| name.starts_with(w))
}

/// The point at `t` of the way from a to b.
pub fn between<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

/// `n` points on every leg of a way, its corners twice.
pub fn along<const N: usize>(way: &[[f64; N]], n: usize) -> Vec<[f64; N]> {
    let legs = way.windows(2);
    legs.flat_map(|p| linspace(0., 1., n).map(|t| between(p[0], p[1], t)))
        .collect()
}

/// `n` points from each corner of a way up to the next one, then its end.
pub fn steps<const N: usize>(way: &[[f64; N]], n: usize) -> Vec<[f64; N]> {
    let leg = |p: &[[f64; N]]| {
        let (a, b) = (p[0], p[1]);
        (0..n).map(move |i| between(a, b, i as f64 / n as f64))
    };
    let points = way.windows(2).flat_map(leg);
    points.chain(way.last().copied()).collect()
}

pub fn pick(from: &Parts, keep: impl Fn(&str) -> bool) -> Parts {
    let some = from.iter().filter(|(name, _)| keep(name));
    some.map(|(name, q)| (name.clone(), q.clone())).collect()
}

/// Stops at a name that is not there, or a check would pass without its part.
pub fn only(from: &Parts, names: &[&str]) -> Parts {
    let missing = names.iter().find(|&&name| !from.contains_key(name));
    assert!(missing.is_none(), "no part {missing:?}");
    pick(from, |name| names.contains(&name))
}

pub fn except(from: &Parts, names: &[&str]) -> Parts {
    pick(from, |name| !names.contains(&name))
}

pub fn joined(parts: &Parts) -> M {
    union(&parts.values().cloned().collect::<Vec<_>>())
}

/// Parts that stand still together.
pub struct Group {
    items: Parts,
    all: M,
}

impl Group {
    pub fn new(items: Parts) -> Self {
        let all = joined(&items);
        Self { items, all }
    }

    /// Tries all poses, shared among the threads. A fault names the pose and what it hits.
    /// First comes the box of all poses, then the still parts as one, and only after a hit
    /// each of them.
    pub fn sweep<T: Sync>(
        &self,
        limit: f64,
        poses: &[T],
        pose: impl Fn(&T) -> (String, M) + Sync,
    ) -> Vec<String> {
        let boxes = poses.par_iter().filter_map(|p| pose(p).1.bounding_box());
        let Some(reach) = boxes.reduce_with(|a, b| a.union(&b)) else {
            return vec![];
        };
        let ([x, y, z], [x2, y2, z2]) = (reach.min(), reach.max());
        let reach = block(x - 1., x2 + 1., y - 1., y2 + 1., z - 1., z2 + 1.);
        let near = &self.all ^ &reach;
        let test = |p| {
            let (what, q) = pose(p);
            if overlap(&q, &near) <= limit {
                return None;
            }
            let hit = self.items.iter().filter(|(_, part)| overlap(&q, part) > 0.);
            let mut names: Vec<_> = hit.map(|(name, _)| name.as_str()).collect();
            if names.is_empty() {
                names.push("several parts");
            }
            Some(format!("{what}: {}", names.join(", ")))
        };
        poses.par_iter().filter_map(test).collect()
    }
}

pub fn word(ok: bool) -> &'static str {
    if ok { "ok   " } else { "WRONG" }
}

/// What a check found out about one case.
pub struct Report {
    pub what: String,
    pub faults: Vec<String>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn new(what: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            faults: vec![],
            notes: vec![],
        }
    }

    /// Notes the fault unless `ok`.
    pub fn expect(&mut self, ok: bool, fault: impl Into<String>) {
        if !ok {
            self.faults.push(fault.into());
        }
    }

    pub fn print(&self) {
        println!("{} {}", word(self.faults.is_empty()), self.what);
        for line in self.notes.iter().chain(&self.faults) {
            println!("      {line}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_have_each_corner_once() {
        let way = steps(&[[0., 0.], [1., 0.], [1., 4.]], 2);
        assert_eq!(way, [[0., 0.], [0.5, 0.], [1., 0.], [1., 2.], [1., 4.]]);
    }

    #[test]
    fn a_sweep_names_pose_and_part() {
        let post = |x| block(x, x + 1., 0., 1., 0., 5.);
        let still = [("near", post(3.)), ("far", post(9.))].map(|(name, q)| (name.into(), q));
        let still = Group::new(still.into());
        let ball = block(0., 1., 0., 1., 2., 3.);
        let hits = still.sweep(crate::TOUCH, &[0., 1., 2.5, 5.], |x| {
            (format!("at {x}"), ball.translate(*x, 0., 0.))
        });
        assert_eq!(hits, ["at 2.5: near"]);
    }
}
