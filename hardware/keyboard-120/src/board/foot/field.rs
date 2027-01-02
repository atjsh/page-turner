//! Contact field under a rubber dome: two combs on the upper side, which the foil joins.
use super::Foot;
use crate::P;

/// A line of copper with round ends.
#[derive(Clone)]
pub struct Stroke {
    pub width: f64,
    pub path: Vec<P>,
}
pub struct Field {
    /// Strokes of the pads 1 and 2, the first of each its lead.
    pub combs: [Vec<Stroke>; 2],
    /// Round the figure no other copper to this radius, so that the spacer of the foil sinks beside it.
    pub seat: f64,
    /// Vias at the ends of short leads.
    pub vias: Vec<(&'static str, P)>,
}

/// The figure lies within this radius.
const FIGURE: f64 = 2.10;
/// Copper-free seat, and the one of the key over the XIAO, whose pads need tracks beside it.
pub const SEAT: f64 = 5.0;
const SEAT_XIAO: f64 = 3.7;
/// Opening of the mask, inside the hole of the spacer.
pub const OPEN: f64 = 2.30;
/// End of a lead. Where the edge or the antenna comes too near, it ends earlier in a via, just outside the post.
pub const LEAD: f64 = 5.2;
pub const LEAD_SHORT: f64 = 3.85;

/// Its only home is field.txt.
fn figure() -> [Vec<Stroke>; 2] {
    let mut out = [vec![], vec![]];
    let lines = include_str!("../field.txt").lines();
    for l in lines.filter(|l| !l.starts_with('#')) {
        let v: Vec<f64> = l.split_whitespace().flat_map(str::parse).collect();
        let path = v[2..].chunks(2).map(|p| [p[0], p[1]]).collect();
        out[v[0] as usize - 1].push(Stroke { width: v[1], path });
    }
    out
}

/// Pad 2, to the diode, lies to the rear or to the front. `short` are the leads to the rear and to the front.
pub fn field(rear: bool, short: [bool; 2], xiao: bool, antenna: bool) -> Foot {
    let mut combs = figure();
    let mut vias = vec![];
    for (i, (side, s)) in combs.iter_mut().zip([1., -1.]).enumerate() {
        // Beside the antenna, turn outside the mask to stay clear of both keepout and post.
        let turn = antenna && i == 0;
        let end = if turn {
            [-1.6, 3.5]
        } else {
            [0., s * if short[i] { LEAD_SHORT } else { LEAD }]
        };
        if short[i] {
            vias.push((if (i == 1) != rear { "2" } else { "1" }, end));
        }
        let out = |l: &Stroke| l.path.iter().any(|p| p[0].hypot(p[1]) > FIGURE);
        let lead = side.iter().position(out).expect("a lead");
        let mut lead = side.remove(lead);
        lead.path.truncate(1);
        if turn {
            lead.path.extend([[0., 2.5], [-1., 3.5]]);
        }
        lead.path.push(end);
        side.insert(0, lead);
    }
    if rear {
        combs.swap(0, 1);
    }
    let ends = match short {
        [false, false] => "",
        [true, false] => "_short_rear",
        [false, true] => "_short_front",
        _ => "_short",
    };
    let side = if rear { "rear" } else { "front" };
    let ends = if antenna { "_antenna" } else { ends };
    Foot {
        name: format!("Dome_{side}{ends}{}", if xiao { "_XIAO" } else { "" }),
        text: "Contact field under a rubber dome",
        field: Some(Field {
            combs,
            seat: if xiao { SEAT_XIAO } else { SEAT },
            vias,
        }),
        ..Foot::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Least width and gap of bare copper at JLCPCB.
    const BARE: f64 = 0.25;

    #[test]
    fn antenna_lead_clears_post_and_mask() {
        let f = field(false, [true, false], false, true).field.unwrap();
        let (_, [x, y]) = f.vias[0];
        assert!(x.hypot(y) > crate::board::POST + crate::board::pcb::VIA[0] / 2.);
        let lead = &f.combs[0][0];
        assert!(lead.path[1][1] - lead.width / 2. > OPEN);
        assert_eq!(lead.path.last(), Some(&[x, y]));
    }

    fn combs() -> [Vec<Stroke>; 2] {
        field(false, [false; 2], false, false)
            .field
            .expect("a field")
            .combs
    }
    /// How far a point lies from a line of copper, along its middle.
    fn away(p: P, path: &[P]) -> f64 {
        let far = path.windows(2).map(|s| {
            let d = [s[1][0] - s[0][0], s[1][1] - s[0][1]];
            let u = (p[0] - s[0][0]) * d[0] + (p[1] - s[0][1]) * d[1];
            let u = (u / (d[0] * d[0] + d[1] * d[1])).clamp(0., 1.);
            (s[0][0] + u * d[0] - p[0]).hypot(s[0][1] + u * d[1] - p[1])
        });
        far.fold(f64::MAX, f64::min)
    }
    /// Copper of the weaker comb under a round patch, in mm².
    fn touch(combs: &[Vec<Stroke>; 2], patch: f64, at: P) -> f64 {
        const STEP: f64 = 0.05;
        let k = (patch / 2. / STEP).ceil() as i32;
        let grid =
            (-k..=k).flat_map(|i| (-k..=k).map(move |j| [i, j].map(|v| f64::from(v) * STEP)));
        let points: Vec<P> = grid
            .filter(|p| p[0].hypot(p[1]) <= patch / 2.)
            .map(|p| [at[0] + p[0], at[1] + p[1]])
            .filter(|p| p[0].hypot(p[1]) <= OPEN)
            .collect();
        let area = |c: &Vec<Stroke>| {
            let on = |p: &&P| c.iter().any(|l| away(**p, &l.path) < l.width / 2.);
            points.iter().filter(on).count() as f64 * STEP * STEP
        };
        area(&combs[0]).min(area(&combs[1]))
    }
    /// The dot of the foil touches both sides wherever the dome sits, also when only a part of it comes down.
    #[test]
    fn contact_everywhere() {
        let c = combs();
        for (patch, off, want) in [
            (2.4, 0.5, 0.5),
            (2.4, 1.2, 0.4),
            (1.2, 0.5, 0.1),
            (1.2, 0.8, 0.1),
            (1.2, 1.0, 0.05),
        ] {
            let places =
                (0..36).flat_map(|a| [0.7, 0.85, 1.0].map(|k| (f64::from(a * 10), k * off)));
            let least = places
                .map(|(a, r)| {
                    let (s, k) = a.to_radians().sin_cos();
                    touch(&c, patch, [r * k, r * s])
                })
                .fold(f64::MAX, f64::min);
            assert!(least >= want, "patch {patch} at {off}: {least}");
        }
    }
    /// No line and no gap below the limit, all strokes of a side joined to its lead, only the leads leave the figure.
    #[test]
    fn figure_can_be_made() {
        let c = combs();
        let dots = |l: &Stroke| -> Vec<P> {
            let pieces = l.path.windows(2).flat_map(|w| {
                let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                let n = (d[0].hypot(d[1]) / 0.02).ceil().max(1.) as i32;
                let on = move |i| f64::from(i) / f64::from(n);
                (0..=n).map(move |i| [w[0][0] + on(i) * d[0], w[0][1] + on(i) * d[1]])
            });
            pieces.collect()
        };
        let gap = |a: &Stroke, b: &Stroke| {
            let far = dots(a).into_iter().map(|p| away(p, &b.path));
            far.fold(f64::MAX, f64::min) - (a.width + b.width) / 2.
        };
        assert!(c.iter().flatten().all(|l| l.width >= BARE));
        for (a, b) in c[0].iter().flat_map(|a| c[1].iter().map(move |b| (a, b))) {
            assert!(gap(a, b) >= BARE - 0.005, "gap {}", gap(a, b));
        }
        for side in &c {
            let (mut joined, mut rest) = (vec![&side[0]], side[1..].iter().collect::<Vec<_>>());
            let next = |rest: &[&Stroke], joined: &[&Stroke]| {
                rest.iter()
                    .position(|l| joined.iter().any(|j| gap(l, j) < -0.05))
            };
            while let Some(i) = next(&rest, &joined) {
                joined.push(rest.remove(i));
            }
            assert!(rest.is_empty(), "{} strokes hang loose", rest.len());
            for l in &side[1..] {
                let edge = |p: &P| p[0].hypot(p[1]) + l.width / 2.;
                assert!(l.path.iter().all(|p| edge(p) < FIGURE + 0.02));
            }
        }
    }
}
