//! Measures of the cuts. Each starts at the middle of a dome that both K120s have and that is still there when the cut
//! is made, and ends at the cut: no measure builds on another. A long line has one near each of its ends.
use super::*;

pub struct Measure {
    pub cut: &'static str,
    /// Index of its dome.
    pub dome: usize,
    /// From here, which is the middle of the dome or beside it, to the cut.
    pub from: P,
    pub to: P,
}

/// Lines from here on have two measures, each within this much of an end.
const LONG: f64 = 60.;
const END: f64 = 30.;

/// One measure from a dome to a straight line along x or y.
fn to_line(dome: P, [p, q]: [P; 2]) -> (P, P, f64) {
    // The coordinate that the line has in common.
    let c = usize::from((p[1] - q[1]).abs() < 1e-6);
    let along = 1 - c;
    let (low, high) = (p[along].min(q[along]), p[along].max(q[along]));
    // Straight to the corner, if the dome stands over that.
    let corner = [low, high].iter().any(|v| (v - dome[along]).abs() < 0.1);
    let inset = if corner {
        0.
    } else {
        ((high - low) / 2.).min(1.2)
    };
    let (mut a, mut b) = (dome, p);
    a[along] = dome[along].clamp(low + inset, high - inset);
    b[along] = a[along];
    let cost = far(a, b) + 2. * far(dome, a) - if corner { 20. } else { 0. };
    (a, b, cost)
}
/// The straight lines of a cut along x and y. Parts of one line, with a wedge between them, are one.
fn straight(line: &[P]) -> Vec<[P; 2]> {
    let mut out: Vec<[P; 2]> = vec![];
    for w in line.windows(2) {
        let level = |i: usize| (w[0][i] - w[1][i]).abs() < 1e-6;
        let Some(c) = (0..2).find(|i| level(*i)) else {
            continue;
        };
        match out.last_mut() {
            Some(l) if (l[0][c] - w[0][c]).abs() < 1e-6 && (l[1][c] - w[0][c]).abs() < 1e-6 => {
                l[1] = w[1];
            }
            _ => out.push([w[0], w[1]]),
        }
    }
    let ends = |l: [P; 2]| {
        let long = far(l[0], l[1]);
        if long < LONG {
            return vec![l];
        }
        let on = |t: f64| [0, 1].map(|i| l[0][i] + (l[1][i] - l[0][i]) * t / long);
        vec![[l[0], on(END)], [on(long - END), l[1]]]
    };
    out.into_iter().flat_map(ends).collect()
}

impl Plan<'_> {
    pub fn measures(&self) -> Vec<Measure> {
        let mut out: Vec<Measure> = vec![];
        for cut in self.order() {
            // Nothing is gone yet at the first two cuts.
            let all = matches!(cut.number, "1" | "2");
            let there = |d: &Dome| all || self.kept.iter().any(|k| k.0 == d.at);
            for w in cut.lines.iter().flat_map(|l| straight(l)) {
                let domes = self.all.iter().enumerate();
                let domes = domes.filter(|(_, d)| d.us.is_some() && there(d));
                // One that has no measure yet, and not so near that the measure is too small to see.
                let domes = domes.map(|(i, d)| {
                    let (a, b, mut cost) = to_line(d.at, w);
                    if out.iter().any(|m| m.dome == i) {
                        cost += 9.;
                    }
                    if far(a, b) < 3. {
                        cost += 30.;
                    }
                    (i, a, b, cost)
                });
                let best = domes.min_by(|a, b| a.3.total_cmp(&b.3));
                let (dome, from, to, _) = best.expect("domes");
                out.push(Measure {
                    cut: cut.number,
                    dome,
                    from,
                    to,
                });
            }
        }
        out
    }
}
