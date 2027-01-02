//! Board supports between the occupied spots on either line.
use crate::{places::*, plan::Rect};
/// Whether the underside is bare on this disc, with the board over all of it.
fn bare(edge: &[P], keep: &[Rect], holes: &[[f64; 3]], [x, y]: P) -> bool {
    let radius = POST;
    let far = |[a, b, c, d]: Rect| {
        let (u, v) = ((a - x).max(x - b).max(0.), (c - y).max(y - d).max(0.));
        u.hypot(v)
    };
    let clear = |q: Rect| far(q) > radius + 0.45;
    let round = |&[a, b, d]: &[f64; 3]| (a - x).hypot(b - y) > radius + d / 2. + 0.45;
    let inside = (0..16).all(|i| {
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 16.).sin_cos();
        within(edge, [x + (radius + 0.5) * c, y + (radius + 0.5) * s])
    });
    inside && keep.iter().copied().all(clear) && holes.iter().all(round)
}
fn within(edge: &[P], [x, y]: P) -> bool {
    let sides = (0..edge.len()).map(|i| (edge[i], edge[(i + 1) % edge.len()]));
    let crossed = sides.filter(|(a, b)| {
        (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    });
    crossed.count() % 2 == 1
}

pub fn supports(r: usize, width: f64, edge: &[P], keep: &[Rect], holes: &[[f64; 3]]) -> Vec<P> {
    const SPAN: f64 = 11.5;
    let mut spots = vec![];
    let n =
        |from: f64, to: f64| (0..=((to - from) / 0.5) as usize).map(move |i| from + 0.5 * i as f64);
    for x in n(4., width - 4.) {
        for y in n(4., 91.5) {
            if r == SOLID
                && y > 84.
                && ((x - USB[r]).abs() < 7. || HOOKS[r].iter().any(|t| (x - t).abs() < 4.))
            {
                continue;
            }
            if bare(edge, keep, holes, [x, y]) {
                spots.push([x, y]);
            }
        }
    }
    let far = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    let mut near: Vec<f64> = spots
        .iter()
        .map(|&s| {
            let all = SCREWS[r].iter().map(|p| far(s, [p[0], p[1]]));
            all.fold(99., f64::min)
        })
        .collect();
    let mut out = vec![];
    while let Some(i) = (0..spots.len()).max_by(|&a, &b| near[a].total_cmp(&near[b])) {
        if near[i] < SPAN {
            break;
        }
        let s = spots[i];
        out.push(s);
        for (d, &q) in near.iter_mut().zip(&spots) {
            *d = d.min(far(s, q));
        }
    }
    out
}
/// Radius of a post.
pub const POST: f64 = 1.25;
