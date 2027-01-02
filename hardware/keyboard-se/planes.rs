//! Short tracks with a via from every pad of the supply and the ground to its plane.
use crate::{
    board::{Board, PLANES, alone},
    places::*,
    plan,
    se::front,
};
use anyhow::{Context, Result};
use keyboard_pro::board::router::{Tracks, Wire};

/// Radius of a via and of its hole, clearance of copper, and of copper to a hole without copper.
const VIA: f64 = 0.225;
const DRILL: f64 = 0.10;
const GAP: f64 = 0.15;
const HOLE: f64 = 0.22;
/// Air SE thermal vias measured from the centre of the exposed pad.
const UNDER: [P; 5] = [[0., 0.], [-0.9, -0.9], [0.9, -0.9], [-0.9, 0.9], [0.9, 0.9]];

/// Copper on the underside or on both sides: middle, half its size, net.
struct Copper {
    at: P,
    half: P,
    net: String,
}

fn far([x, y]: P, c: &Copper) -> f64 {
    let (u, v) = (
        (x - c.at[0]).abs() - c.half[0],
        (y - c.at[1]).abs() - c.half[1],
    );
    u.max(0.).hypot(v.max(0.))
}
fn between(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
/// Distance of a point from a line between two others.
pub fn to_line(p: P, a: P, b: P) -> f64 {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let l = u[0] * u[0] + u[1] * u[1];
    let t = if l > 0. {
        ((u[0] * v[0] + u[1] * v[1]) / l).clamp(0., 1.)
    } else {
        0.
    };
    let q = between(a, b, t);
    (p[0] - q[0]).hypot(p[1] - q[1])
}

/// Adds them to the tracks that are there already. Returns the pads without room for a via and the nearest pad that
/// has one, as part and number of the pad. The router joins the two.
pub fn join(b: &Board, out: &mut Tracks, router: bool) -> Result<Vec<[(String, usize); 2]>> {
    let mut copper = vec![];
    let mut pads = vec![];
    for p in &b.parts {
        for (i, q) in p.pads.iter().enumerate().filter(|(_, q)| !q.n.is_empty()) {
            let at = [p.at[0] + q.at[0], p.at[1] + q.at[1]];
            copper.push(Copper {
                at,
                half: q.size.map(|v| v / 2.),
                net: q.net.to_owned(),
            });
            if PLANES.contains(&q.net) && q.drill.is_none() {
                let layer = if front(p) { "F.Cu" } else { "B.Cu" };
                pads.push((p.id.clone(), i, q.net, at, q.size, layer));
            }
        }
    }
    let holes: Vec<_> = b
        .parts
        .iter()
        .flat_map(|p| {
            p.pads
                .iter()
                .filter(|q| q.n.is_empty())
                .map(|q| [p.at[0] + q.at[0], p.at[1] + q.at[1], q.size[0]])
        })
        .collect();
    let cuts: Vec<plan::Rect> = real(b.r).flat_map(plan::stand).collect();
    let lines: Vec<(P, P)> = out.wires.iter().map(|w| (w.from, w.to)).collect();
    // The narrow pads of the processor first.
    pads.sort_by_key(|a| a.0 != "U1");
    let (mut done, mut left) = (vec![], vec![]);
    for (id, i, net, at, size, layer) in pads {
        let name = if router {
            alone(net, &id, i)
        } else {
            net.to_owned()
        };
        if size[0] > 3. && (crate::board::MX || b.r != 0) {
            // Fan out past the four corners of the RP2040 exposed pad, clear of the paste.
            for x in [-1., 1.] {
                for y in [-1., 1.] {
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
            }
            continue;
        }
        if size[0] > 3. {
            for [x, y] in UNDER {
                out.vias.push((name.clone(), [at[0] + x, at[1] + y]));
            }
            continue;
        }
        let width = if size[0].min(size[1]) < 0.3 {
            0.15
        } else {
            0.25
        };
        let near = |c: &&Copper| (c.at[0] - at[0]).hypot(c.at[1] - at[1]) < 6.;
        let near: Vec<_> = copper.iter().filter(near).collect();
        let clear = |p: P, radius: f64| {
            let pads = near
                .iter()
                .all(|c| c.net == net || far(p, c) > radius + GAP);
            let holes = holes
                .iter()
                .all(|&[x, y, d]| (x - p[0]).hypot(y - p[1]) > radius + d / 2. + HOLE);
            let lines = lines
                .iter()
                .all(|&(a, b)| to_line(p, a, b) > radius + 0.075 + GAP);
            let cuts = cuts.iter().all(|&[x, x2, y, y2]| {
                let (u, v) = ((x - p[0]).max(p[0] - x2), (y - p[1]).max(p[1] - y2));
                u.max(0.).hypot(v.max(0.)) > radius + 0.35
            });
            let edge = &b.edge;
            let sides = (0..edge.len()).map(|i| (edge[i], edge[(i + 1) % edge.len()]));
            let inside = sides
                .into_iter()
                .all(|(a, b)| to_line(p, a, b) > radius + 0.30);
            pads && holes && lines && cuts && inside
        };
        // Vias and tracks of both planes that are there.
        let others = |from: P, to: P| {
            out.vias.iter().all(|(n, v)| {
                let same = n.split('~').next() == Some(net);
                let d = to_line(*v, from, to);
                (to[0] - v[0]).hypot(to[1] - v[1])
                    > if same {
                        2. * DRILL + 0.27
                    } else {
                        2. * VIA + GAP
                    }
                    && (same || d > VIA + width / 2. + GAP)
            }) && out.wires.iter().all(|w| {
                let same = w.net.split('~').next() == Some(net);
                same || (0..=10).all(|k| {
                    let p = between(from, to, f64::from(k) / 10.);
                    to_line(p, w.from, w.to) > w.width / 2. + width / 2. + GAP
                }) && to_line(to, w.from, w.to) > w.width / 2. + VIA + GAP
            })
        };
        // Straight out of the pad is best, and not in it: solder would run away.
        let spot = (0..=30)
            .flat_map(|d| (0..24).map(move |a| (0.3 + 0.1 * f64::from(d), 15. * f64::from(a))))
            .find_map(|(d, a)| {
                let (s, c) = a.to_radians().sin_cos();
                let to = [at[0] + d * c, at[1] + d * s];
                let own = near.iter().all(|c| c.net != net || far(to, c) > VIA + 0.08);
                let steps = (d / 0.05).ceil() as i32;
                let way = || {
                    (0..=steps).all(|k| {
                        clear(between(at, to, f64::from(k) / f64::from(steps)), width / 2.)
                    })
                };
                (own && clear(to, VIA) && others(at, to) && way()).then_some(to)
            });
        let Some(to) = spot else {
            left.push((id, i, net, at));
            continue;
        };
        done.push((id, i, net, at));
        out.vias.push((name.clone(), to));
        out.wires.push(Wire {
            net: name,
            layer: layer.into(),
            width,
            from: at,
            to,
        });
    }
    let way = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    let partner = |(id, i, net, at): (String, usize, &str, P)| {
        let same = done.iter().filter(|d| d.2 == net);
        let near = same.min_by(|a, b| way(a.3, at).total_cmp(&way(b.3, at)));
        let near = near.with_context(|| format!("no via near {id}"))?;
        Ok([(id, i), (near.0.clone(), near.1)])
    };
    left.into_iter().map(partner).collect()
}
