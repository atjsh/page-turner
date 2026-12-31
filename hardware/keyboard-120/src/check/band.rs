//! The band under the caps is closed: rays from all sides through it, between the rim of the base and the lower edge of
//! the lips, end on its wall, also while keys are pressed.
use crate::{caps, case::Unit, stack::*};
use cad::M;
use keyboard::{D, slope};
use rayon::prelude::*;

/// A ray that ends this far inside the outline of the keys or less has met the wall.
const DEEP: f64 = 2.65;
/// Triangles further inside do not matter.
const FAR: f64 = 24.;
/// Between two rays along a side and upwards.
const STEP: [f64; 2] = [0.2, 0.07];
type V = [f64; 3];
type T = [V; 3];

/// Length of a ray from `o` to a triangle.
fn hit(t: &T, o: V, d: V) -> Option<f64> {
    let s = |a: V, b: V| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let x = |a: V, b: V| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let p = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (e, f) = (s(t[1], t[0]), s(t[2], t[0]));
    let h = x(d, f);
    let a = p(e, h);
    if a.abs() < 1e-12 {
        return None;
    }
    let q = s(o, t[0]);
    let u = p(q, h) / a;
    let r = x(q, e);
    let (v, l) = (p(d, r) / a, p(f, r) / a);
    // A ray on an edge meets one of its two triangles in spite of rounding.
    let e = 1e-6;
    (u >= -e && v >= -e && u + v <= 1. + e && l > 0.).then_some(l)
}

fn triangles(parts: &[&M]) -> Vec<T> {
    let one = |q: &&M| {
        let (v, stride, t) = q.to_mesh_f32();
        let at = |i: u32| {
            let k = i as usize * stride;
            [v[k], v[k + 1], v[k + 2]].map(f64::from)
        };
        let all = t.chunks_exact(3).map(|f| [at(f[0]), at(f[1]), at(f[2])]);
        all.collect::<Vec<_>>()
    };
    parts.iter().flat_map(one).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Side {
    Front,
    Rear,
    Left,
    Right,
}
use Side::*;
impl Side {
    /// Axis along the side.
    fn axis(self) -> usize {
        usize::from(matches!(self, Left | Right))
    }
    /// How far a point lies behind it.
    fn deep(self, p: &V, w: f64) -> f64 {
        match self {
            Front => p[1],
            Rear => D - p[1],
            Left => p[0],
            Right => w - p[0],
        }
    }
    fn from(self, l: f64, z: f64, w: f64) -> V {
        match self {
            Front => [l, 0.5, z],
            Rear => [l, D - 0.5, z],
            Left => [0.5, l, z],
            Right => [w - 0.5, l, z],
        }
    }
    /// A ray that falls by `up` and goes `turn` aside, in the frame of the keys.
    fn way(self, up: f64, turn: f64) -> V {
        let (e, a) = (up.to_radians(), turn.to_radians());
        let (go, slip, fall) = (e.cos() * a.cos(), e.cos() * a.sin(), -e.sin());
        let [x, y, z] = match self {
            Front => [slip, go, fall],
            Rear => [slip, -go, fall],
            Left => [go, slip, fall],
            Right => [-go, slip, fall],
        };
        let (c, s) = slope();
        [x, c * y + s * z, c * z - s * y]
    }
}

/// The triangles near a side, by millimetres along it.
fn bins(side: Side, all: &[T], w: f64, far: f64) -> Vec<Vec<&T>> {
    let axis = side.axis();
    let long = if axis == 0 { w } else { D };
    let mut bins = vec![vec![]; long as usize + 2];
    for t in all {
        let near = t.iter().any(|p| side.deep(p, w) < far);
        if !near || t.iter().all(|p| p[2] >= 12.) || t.iter().all(|p| p[2] <= -8.) {
            continue;
        }
        let ends = t.map(|p| p[axis].clamp(0., long) as usize);
        let (a, b) = (ends.iter().min(), ends.iter().max());
        let (a, b) = (*a.unwrap_or(&0), *b.unwrap_or(&0));
        bins[a..=b].iter_mut().for_each(|bin| bin.push(t));
    }
    bins
}

/// Places of the open rays of a side.
fn open(side: Side, all: &[T], w: f64) -> Vec<[f64; 2]> {
    let (rim, lip) = (RIM, EDGE_FIT.skirt() - LIP);
    let axis = side.axis();
    let long = if axis == 0 { w } else { D };
    let [near, far] = [DEEP, FAR].map(|deep| (bins(side, all, w, deep), deep));
    // Way of a ray to the first triangle and its end there: depth, place along the side.
    let first = |(bins, far): &(Vec<Vec<&T>>, f64), from: V, d: V| {
        // Along the ray the bins change with its sideways way.
        let (l, slip) = (from[axis], d[axis] / d[1 - axis].abs());
        let [a, b] = [l.min(l + slip * far), l.max(l + slip * far)].map(|v| v.max(0.) as usize);
        let near = bins[a..=b.min(bins.len() - 1)].iter().flatten();
        let best = near
            .filter_map(|t| hit(t, from, d))
            .fold(f64::MAX, f64::min);
        [0.5 + best * d[1 - axis].abs(), l + best * d[axis]]
    };
    let through = |l: f64, z: f64, d: V| {
        let from = side.from(l, z, w);
        // Most rays end on the wall, so the parts behind it come second.
        if first(&near, from, d)[0] <= DEEP {
            return false;
        }
        let [deep, end] = first(&far, from, d);
        // At a corner the ray may end on the outside of the next side or pass by it: it never gets behind a wall.
        let corner = end.min(long - end) < caps::APRON + caps::WALL - 0.03;
        deep > DEEP && !corner
    };
    let count = [(long - 6.) / STEP[0], (lip - rim) / STEP[1]].map(|n| n as usize);
    let ways = [0., 15., 30., 45.].map(|up| [-30., 0., 30.].map(|turn| side.way(up, turn)));
    let ways: Vec<V> = ways.into_iter().flatten().collect();
    let rays = (0..count[0]).into_par_iter().flat_map_iter(|i| {
        let l = 3. + i as f64 * STEP[0] + 0.013;
        let row = (0..count[1]).map(move |j| [l, rim + 0.03 + j as f64 * STEP[1]]);
        row.filter(|&[l, z]| ways.iter().any(|&d| through(l, z, d)))
    });
    rays.collect()
}

pub fn check(u: &Unit) -> Vec<String> {
    let mut out = vec![];
    // At rest, then every second key pressed, then the others.
    for pressed in [None, Some(0), Some(1)] {
        let caps = u.caps.iter().enumerate().map(|(i, (_, q, _))| {
            let down = pressed == Some(i % 2);
            q.translate(0., 0., if down { -STROKE } else { 0. })
        });
        let caps: Vec<M> = caps.collect();
        let parts: Vec<&M> = [&u.deck, &u.base].into_iter().chain(&caps).collect();
        let all = triangles(&parts);
        for side in [Front, Rear, Left, Right] {
            let open = open(side, &all, u.site.case.width);
            if let Some([l, z]) = open.first() {
                let n = open.len();
                out.push(format!(
                    "{side:?} side open at {n} places, first {l:.1}, height {z:.2}"
                ));
            }
        }
    }
    out
}
