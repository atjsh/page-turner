//! Measures of the cuts. Each starts at the middle of a dome that both K120s have and that is still there when the cut
//! is made, and ends at the cut: no measure builds on another.
use super::*;

pub struct Measure {
    pub cut: &'static str,
    /// Index of its dome.
    pub dome: usize,
    /// From here, which is the middle of the dome or beside it, to the cut.
    pub from: P,
    pub to: P,
}
impl Measure {
    pub fn mm(&self) -> f64 {
        far(self.from, self.to)
    }
}

/// One measure from a dome to a straight line along x or y.
fn to_line(dome: P, [p, q]: [P; 2]) -> (P, P, f64) {
    // The coordinate that the line has in common.
    let c = usize::from((p[1] - q[1]).abs() < 1e-6);
    let along = 1 - c;
    let (low, high) = (p[along].min(q[along]), p[along].max(q[along]));
    let inset = ((high - low) / 2.).min(1.2);
    let (mut a, mut b) = (dome, p);
    a[along] = dome[along].clamp(low + inset, high - inset);
    b[along] = a[along];
    (a, b, far(a, b) + 2. * far(dome, a))
}

impl Plan<'_> {
    /// Notches for the hooks of the deck, all alike: left, right, front and rear.
    pub fn notches(&self) -> Vec<Rect> {
        let mut out = vec![];
        for half in 0..self.halves.len() {
            let rear = &self.sides(half)[0];
            for w in rear.windows(4) {
                let [a, b, c, d] = [w[0], w[1], w[2], w[3]];
                let down = b[1] < a[1] - 1. && d[1] > c[1] + 1.;
                if a[0] == b[0] && c[0] == d[0] && down && c[0] - b[0] < 8. {
                    out.push([a[0], c[0], b[1], a[1]]);
                }
            }
        }
        out
    }
    pub fn measures(&self) -> Vec<Measure> {
        let mut out: Vec<Measure> = vec![];
        let kept = |d: &Dome| self.kept.iter().any(|k| k.0 == d.at);
        let notches = self.notches();
        let in_notch = |[p, q]: &[P; 2]| {
            notches.iter().any(|&[a, b, c, _]| {
                let side = p[0] == q[0] && (p[0] == a || p[0] == b);
                side || (p[1] == q[1] && p[1] == c && p[0].min(q[0]) == a)
            })
        };
        for cut in self.order() {
            if matches!(cut.number, "1" | "2" | "3" | "4") {
                continue;
            }
            let mut done: Vec<(usize, f64, f64)> = vec![];
            for line in &cut.lines {
                for w in line.windows(2) {
                    let w = [w[0], w[1]];
                    let c = usize::from((w[0][1] - w[1][1]).abs() < 1e-6);
                    let here = (w[0][1 - c] + w[1][1 - c]) / 2.;
                    let again = |d: &(usize, f64, f64)| {
                        d.0 == c && (d.1 - w[0][c]).abs() < 0.01 && (d.2 - here).abs() < 143.
                    };
                    // The ends at the edge of the sheet need no measure.
                    if in_notch(&w) || far(w[0], w[1]) < 1e-6 || done.iter().any(again) {
                        continue;
                    }
                    let all = self
                        .all
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| d.us.is_some() && kept(d));
                    // One that has no measure yet, and not so near that the measure is too small to see.
                    let all = all.map(|(i, d)| {
                        let (a, b, mut cost) = to_line(d.at, w);
                        cost += if out.iter().any(|m| m.dome == i) {
                            9.
                        } else {
                            0.
                        };
                        cost += if far(a, b) < 3. { 30. } else { 0. };
                        // Beside the lines on the left and the right there is no room for the number.
                        cost += if matches!(cut.number, "6" | "7") && far(a, b) < 13. {
                            30.
                        } else {
                            0.
                        };
                        (i, (a, b, cost))
                    });
                    let best = all.min_by(|a, b| a.1.2.total_cmp(&b.1.2));
                    let (dome, (from, to, _)) = best.expect("domes");
                    done.push((c, w[0][c], here));
                    out.push(Measure {
                        cut: cut.number,
                        dome,
                        from,
                        to,
                    });
                }
            }
        }
        out
    }
}
