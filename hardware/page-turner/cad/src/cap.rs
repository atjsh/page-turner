//! Key cap. Four posts hold the 1.30 mm cross of a Choc V2 switch.
use crate::case::{CAPS, CORNER, corner};
use cad::*;
use std::f64::consts::{FRAC_PI_2, PI};

/// The height of the dish along x, linear between points.
fn interpolate(x: f64, along: &[[f64; 2]]) -> f64 {
    let i = along.partition_point(|p| p[0] <= x);
    if i == 0 || i == along.len() {
        return along[i.saturating_sub(1)][1];
    }
    let ([a, u], [b, v]) = (along[i - 1], along[i]);
    (v - u) / (b - a) * (x - a) + u
}

/// The dish as 420 points over its width, 0.25 above the drawing.
fn dish() -> Vec<[f64; 2]> {
    let turn = || (0..16).map(|i| i as f64 * PI / 30.);
    let x = turn()
        .map(|t| 4.66 - 1.79 * t.cos())
        .chain(linspace(4.66, 14.2, 21).skip(1).take(19))
        .chain(turn().map(|t| 14.2 + 5.21 * t.sin()));
    let single = |v: f64| v as f32 as f64;
    let points: Vec<_> = x
        .map(|x| [single(x), single(10.455 + (x - 11.14).powi(2) / 232.)])
        .collect();
    linspace(2.87, 19.41, 420)
        .map(|x| [x, interpolate(x, &points) + 0.25])
        .collect()
}

/// The outside of the cap at +x. `lift` moves the heights of its drawing, for other switches.
/// Also its plan at the lower edge.
pub fn outside(lift: impl Fn(f64) -> f64) -> (M, Vec<[f64; 2]>) {
    let dish = dish();
    let mut rings: Vec<Vec<[f64; 3]>> = vec![];
    // From x = a to b and y either way, with the radii of the corners at a and b.
    let mut level = |[a, b, y]: [f64; 3], [inner, outer]: [f64; 2], z: f64, dished: f64| {
        let y = y + CAPS;
        let turn = || linspace(0., 1., 23).map(corner);
        let half: Vec<_> = turn()
            .map(|[u, v]| [a + inner * (1. - u), y - inner * (1. - v)])
            .chain(
                linspace(a + inner, b - outer, 39)
                    .skip(1)
                    .take(37)
                    .map(|x| [x, y]),
            )
            .chain(turn().map(|[v, u]| [b - outer * (1. - u), y - outer * (1. - v)]))
            .collect();
        let front = half.iter().map(|&[x, y]| [x, -y]);
        let ring = front.chain(half.iter().rev().copied());
        let z = lift(z);
        let high = |x| z + dished * (interpolate(x, &dish) - 11.);
        rings.push(ring.map(|[x, y]| [x, y, high(x)]).collect());
    };
    for t in linspace(0., 1., 7).rev() {
        let [x, h] = corner(t);
        let d = 0.21 * (1. - x);
        level(
            [0.45 + d, 22.0 - d, 18.75 - d],
            [1.15 - d, CORNER - d],
            3.29 - 0.21 * h,
            0.,
        );
    }
    for t in linspace(0., 1., 9) {
        let [x, h] = corner(t);
        let d = 0.32 * (1. - x);
        level(
            [0.45 + d, 22.0 - d, 18.75 - d],
            [1.15 - d, CORNER - d],
            7.785 + 0.32 * h,
            0.,
        );
    }
    for t in linspace(0., 1., 11) {
        let [u, v] = corner(t);
        let (d, r) = (0.30 * v, 0.28 * u);
        level(
            [1.125 + d, 20.22 - d, 16.46 - d],
            [2.2 + r, 5.0 + r],
            8.105 + 0.30 * (1. - u),
            0.,
        );
    }
    for t in linspace(0.05, 1., 20) {
        let size = [1.425 + 0.59 * t, 19.92 - 0.135 * t, 16.16 - 0.14 * t];
        level(
            size,
            [2.2 - 0.1 * t, 5.0 - 0.25 * t],
            8.405 + 2.16 * t,
            t.powi(2),
        );
    }
    for t in linspace(0.05, 1., 20) {
        let [u, v] = corner(t);
        let u = 1. - u;
        let size = [2.015 + 0.855 * u, 19.785 - 0.375 * u, 16.02 - 0.45 * u];
        level(
            size,
            [2.1 - 0.6 * u, 4.75 - 0.35 * u],
            10.565 + 0.435 * v,
            1.,
        );
    }
    let n = rings[0].len() as u32;
    let top = n * (rings.len() as u32 - 1);
    let mut faces: Vec<_> = sides(n as usize, rings.len()).collect();
    for i in 0..n / 2 - 1 {
        for [a, b, c] in [[i, i + 1, n - 2 - i], [i, n - 2 - i, n - 1 - i]] {
            faces.extend([[c, b, a], [a + top, b + top, c + top]]);
        }
    }
    let foot = rings[6].iter().map(|&[x, y, _]| [x, y]).collect();
    (solid(&rings.concat(), &faces), foot)
}

/// `slot` is the channel at the free ends of the posts. Nearer the root it is wider, so a slot
/// printed too narrow bends the posts gently. The disc over them rests on the ring
/// round the cross, 5.7 to 6.5 across, and keeps the cap level.
pub fn cap(key: &Part, slot: f64) -> M {
    let (mut q, foot) = outside(|z| z);
    let inside = offset(&C::from_simple_polygon(&foot).hull(), -1.25, 36);
    let inside = &inside + &rect(13.7, 32.8 + 2. * CAPS, 8.68, 0., 0.48);
    q.cut(&prism(&inside, 1.0, 6.67));
    for (y, end) in [(-17.60 - CAPS, -14.12 - CAPS), (14.12 + CAPS, 17.60 + CAPS)] {
        q.cut(&block(-1., 4.30, y, end, 1., 6.67));
    }
    q.cut(&block(0., 2.34, -14.15 - CAPS, 14.15 + CAPS, 1., 3.72));

    let seat = |x: f64, end: f64, d: f64, z: f64| {
        prism(&rect(end - x, d, (end + x) / 2., 0., 0.85), z, z + 0.015)
    };
    let room = &seat(1.85, 18.65, 22.0, 6.49) + &seat(2.33, 18.10, 19.80, 6.86);
    q.cut(&(&room + &seat(3.065, 17.50, 17.20, 8.80)).hull());
    let (cx, cy) = if key.x < 0. {
        (-key.x, key.y)
    } else {
        (key.x, -key.y)
    };
    q.cut(&prism(&rect(11.15, 12.0, cx, cy, 1.9), 8.15, 9.32));
    q.add(&rod(cx, cy, 6.20, 8.55, 9.56));

    let h = slot / 2.;
    let outer = (h + 1.17).max(1.815); // Keep 1 mm beyond the relief on the widest cap.
    let section = |inner: f64| {
        let mid = (outer + inner) / 2.;
        rect(outer - inner, outer - inner, mid, mid, 0.105)
    };
    let neck = section(h + 0.17);
    // Widen only the two slot faces, keeping the outside of the post straight.
    let mid = (outer + h + 0.17) / 2.;
    let fillet = |x: f64, y: f64, t: f64| {
        let d = 0.12 * (1. - t.cos());
        let widen = |v| if v < mid { v - d } else { v };
        [widen(x), widen(y), 8.25 + 0.30 * t.sin()]
    };
    let mut post = &prism(&section(h), 6.30, 7.10) + &prism(&neck, 7.05, 8.25);
    post.add(&M::extrude_with_options(&neck, FRAC_PI_2, 11, 0., 1., 1.).warp(fillet));
    for angle in [0., 90., 180., 270.] {
        q.add(&post.rotate(0., 0., angle).translate(cx, cy, 0.));
    }
    q
}
