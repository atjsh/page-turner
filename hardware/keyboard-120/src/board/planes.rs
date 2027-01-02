//! On a board of four layers: a short track with a via from every pad of the supply and the ground to its plane, set
//! before the router runs, which then has nothing left to do for these two nets.
use super::{
    Board, Part,
    check::{beside, far, near},
    pcb::{PLANES, rules},
    router, wired,
};
use crate::P;
use anyhow::{Context, Result};
use keyboard_pro::board::router::{Tracks, Wire};
use std::collections::BTreeMap;

/// Least distance of two holes from each other, and of copper from a hole without copper and from the edge.
const WEB: f64 = 0.27;
const HOLE: f64 = 0.22;
const SIDE: f64 = 0.30;

/// Tracks on the board before the router runs, and the names under which it sees the pads of the planes, by part and
/// number of the pad: each pad with its via is a net of its own.
pub struct Joined {
    pub tracks: Tracks,
    pub names: BTreeMap<(String, usize), String>,
}

fn plane(net: &str) -> bool {
    PLANES.iter().any(|p| p[1] == net)
}
/// The net behind a name for the router.
pub fn net(name: &str) -> &str {
    name.split('~').next().unwrap_or(name)
}
fn rect(p: &Part, at: P, size: P) -> [f64; 4] {
    let ([x, y], [w, h]) = (p.place(at), size.map(|v| v / 2.));
    [x - w, x + w, y - h, y + h]
}

/// Copper on the underside or on both sides, with its net.
fn copper<'b>(b: &'b Board) -> Vec<([f64; 4], &'b str)> {
    let mut out = vec![];
    for p in &b.parts {
        let net = |n: &str| p.nets.get(n).map_or("", |n| n);
        let (pads, slots) = (p.foot.pads.iter(), p.foot.slots.iter());
        out.extend(pads.map(|q| (rect(p, q.at, q.size), net(q.n))));
        out.extend(slots.map(|q| (rect(p, q.at, q.size), net(q.n))));
    }
    out
}

pub fn join(b: &Board) -> Result<Joined> {
    let Some(design) = b.design.wired() else {
        return Ok(Joined {
            tracks: Tracks::default(),
            names: BTreeMap::new(),
        });
    };
    let (rule, mut out) = (rules(b), wired::fixed(design));
    let (via, drill, gap) = (rule.via[0] / 2., rule.via[1] / 2., rule.gap + 0.01);
    let (copper, leads) = (copper(b), router::leads(b));
    let mut names = BTreeMap::new();
    let mut pads = vec![];
    for p in &b.parts {
        for (i, q) in p.foot.pads.iter().enumerate() {
            let Some(net) = p.nets.get(q.n).filter(|n| plane(n)) else {
                continue;
            };
            let at = p.place(q.at);
            let name = format!("{net}~{}~{i}", p.id);
            // Those that leave on a track set by hand.
            if let Some(w) = out.wires.iter_mut().find(|w| w.net == *net && w.from == at) {
                let v = out.vias.iter_mut().find(|v| v.1 == w.to);
                v.context("a via at the end")?.0 = name.clone();
                w.net = name.clone();
                names.insert((p.id.clone(), i), name);
                continue;
            }
            pads.push((p.id.clone(), i, name, at, q.size));
        }
        // Legs through the board reach their plane by themselves.
        let first = p.foot.pads.len() + p.foot.legs.len();
        for (i, q) in p.foot.slots.iter().enumerate() {
            if let Some(net) = p.nets.get(q.n).filter(|n| plane(n)) {
                let i = first + i;
                names.insert((p.id.clone(), i), format!("{net}~{}~{i}", p.id));
            }
        }
    }
    let holes: Vec<_> = b
        .parts
        .iter()
        .flat_map(|p| {
            let holes = p.foot.holes.iter();
            holes.map(|h| {
                // No copper below the head and the post of a screw.
                let wide = if p.id.starts_with('H') {
                    router::SCREW
                } else {
                    h[2].max(h[3]) / 2. + HOLE
                };
                (p.place([h[0], h[1]]), wide)
            })
        })
        .collect();
    let seats = || {
        let parts = b.parts.iter();
        parts.filter_map(|p| Some((p.at, p.foot.field.as_ref()?.seat)))
    };
    // The narrow pads of the processor first.
    pads.sort_by_key(|p| p.0 != "U1");
    let (mut done, mut left) = (vec![], vec![]);
    for (id, i, name, at, size) in pads {
        let net = net(&name).to_owned();
        if size[0] > 3. {
            // Beside the four corners of the large pad of the processor, clear of its paste.
            for [x, y] in [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]] {
                let to = [at[0] + x * 1.95, at[1] + y * 1.95];
                out.vias.push((name.clone(), to));
                out.wires.push(Wire {
                    net: name.clone(),
                    layer: "B.Cu".into(),
                    width: 0.3,
                    from: [at[0] + x * 1.2, at[1] + y * 1.2],
                    to,
                });
            }
            names.insert((id, i), name);
            continue;
        }
        let width = if size[0].min(size[1]) < 0.3 {
            0.15
        } else {
            0.25
        };
        let way = |to: P, t: f64| [at[0] + (to[0] - at[0]) * t, at[1] + (to[1] - at[1]) * t];
        let line = |to: P, reach: f64, p: P| far(beside(p, [at, to]), p) > reach;
        // A via there, clear of everything on both sides.
        let clear = |to: P| {
            let ribs = b.keys.iter().all(|k| (k.at[1] - to[1]).abs() > router::RIB);
            let seats = seats().all(|(c, r)| far(c, to) > r + via);
            let holes = holes.iter().all(|&(c, r)| far(c, to) > r + via);
            // And not in a pad, not even of its own net: the solder would run away.
            let pads = copper.iter().all(|&(r, n)| {
                far(near(to, r), to) > if n == net { via + 0.08 } else { via + gap }
            });
            let above = leads
                .iter()
                .all(|w| far(beside(to, [w.from, w.to]), to) > via + w.width / 2. + gap);
            let vias = out.vias.iter().all(|(n, v)| {
                let same = self::net(n) == net;
                far(*v, to)
                    > if same {
                        2. * drill + WEB
                    } else {
                        2. * via + gap
                    }
                    && (same || line(to, via + width / 2. + gap, *v))
            });
            ribs && seats && holes && pads && above && vias && b.room(to) > via + SIDE
        };
        // The track to it on the underside.
        let free = |to: P| {
            (0..=40).all(|k| {
                let p = way(to, f64::from(k) / 40.);
                let pads = copper
                    .iter()
                    .all(|&(r, n)| n == net || far(near(p, r), p) > width / 2. + gap);
                let holes = holes.iter().all(|&(c, r)| far(c, p) > r + width / 2.);
                let lines = out.wires.iter().all(|w| {
                    let reach = if k == 40 { via } else { width / 2. };
                    self::net(&w.net) == net
                        || far(beside(p, [w.from, w.to]), p) > reach + w.width / 2. + gap
                });
                pads && holes && lines
            })
        };
        let spot = (0..=32)
            .flat_map(|d| (0..24).map(move |a| (0.3 + 0.1 * f64::from(d), 15. * f64::from(a))))
            .map(|(d, a)| {
                let (s, c) = a.to_radians().sin_cos();
                [at[0] + d * c, at[1] + d * s]
            })
            .find(|&to| clear(to) && free(to));
        let Some(to) = spot else {
            left.push((id, i, net, at));
            continue;
        };
        out.vias.push((name.clone(), to));
        out.wires.push(Wire {
            net: name.clone(),
            layer: "B.Cu".into(),
            width,
            from: at,
            to,
        });
        names.insert((id, i), name.clone());
        done.push((net, at, name));
    }
    // A pad without room for a via goes to the nearest one that has one, which is left to the router.
    for (id, i, net, at) in left {
        let same = done.iter().filter(|d| d.0 == net);
        let next = same.min_by(|a, b| far(a.1, at).total_cmp(&far(b.1, at)));
        let name = &next.with_context(|| format!("no via near {id}"))?.2;
        names.insert((id, i), name.clone());
    }
    Ok(Joined { tracks: out, names })
}
