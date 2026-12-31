//! The extensions of the skirt below the lower sides, which hide the gap to the case.
use crate::shape::prism;
use crate::{Shape, Top};
use cad::{C, M, union};

/// The inside of a lip above an offset switch follows the housing taper.
fn lip(z: f64, radius: f64) -> Vec<[f64; 2]> {
    let mut out = vec![[-9.16, z]];
    out.extend((0..=90).step_by(15).map(|a| {
        let a = (a as f64).to_radians();
        [
            -8.15 - radius + radius * a.sin(),
            z + radius * (1. - a.cos()),
        ]
    }));
    if z + radius < 7.30 {
        out.push([-8.15, 7.30]);
    }
    out.extend([[-7.94, 8.45], [-7.94, 8.89], [-9., 8.89], [-9.16, 7.91]]);
    out
}

/// Straight wall on the left, in the frame of the printed blank.
fn wall(lo: f64, hi: f64, z: f64, half: f64, reach: f64) -> M {
    let edge = -half - reach;
    let inside = -half + 1.02;
    let outline = [
        [edge, z],
        [inside, z],
        [inside, 8.40],
        [-half, 8.89],
        [edge, 7.91],
    ];
    prism(&outline, lo, hi)
}
fn mirrored(q: &M) -> M {
    q.mirror([1., 0., 0.])
}

pub fn lips(k: &Shape) -> M {
    let (h, has) = (k.half(), |c: char| k.edges.contains(c));
    if k.units == 1. && k.dx == 0. {
        // One blank turns round after the number row. End the side extensions before the
        // cover catches beside G and H.
        let side = wall(-8.40, 2.50, 6.00, 9., 0.18);
        let z = if k.top == Top::Bar { 6.90 } else { 6.18 };
        let front = prism(&lip(z, 0.60), -8.40, 8.40).rotate(0., 0., 90.);
        let q = &(&front + &side) + &mirrored(&side);
        return if has('b') { q } else { q.rotate(0., 0., 180.) };
    }

    if k.edges == "bl" || k.edges == "br" {
        // Esc and Del wrap their two inner sides, clear of the neck.
        let profile = lip(6.85, 0.50);
        let side = prism(&profile, -7.50, 5.90);
        let flipped: Vec<_> = profile.iter().map(|&[x, z]| [-x - 7.50, z]).collect();
        let corner = M::revolve(&C::from_simple_polygon(&flipped), 64, 90.)
            .rotate(0., 0., 180.)
            .translate(-7.50, -7.50, 0.);
        let pair = &(&side + &side.mirror([1., -1., 0.])) + &corner;
        return if k.dx < 0. { pair } else { mirrored(&pair) };
    }

    // Cross the front of the blank, leaving 3.10 mm at the case neck.
    let lo = -h + if has('l') { 3.10 } else { 0.65 };
    let hi = h - if has('r') { 3.10 } else { 0.65 };
    let free = k.units == 1.5 || k.units == 1.75; // tilts further without a stabiliser
    let front = wall(-hi, -lo, if free { 6.32 } else { 6.05 }, 9., 0.16).rotate(0., 0., 90.);
    if k.units == 1. {
        // B and Fn
        let side = prism(&lip(6.60, 0.60), -8.40, 8.40);
        if k.dx > 0. {
            let rear = prism(&lip(6.90, 0.60), lo, hi).rotate(0., 0., -90.);
            return &(&front + &rear) + &mirrored(&side);
        }
        let rear = wall(lo, hi, 6.55, 9., 0.16).rotate(0., 0., -90.);
        return &(&front + &rear) + &side;
    }

    // Raise the sides over the screw heads.
    let start = if has('f') { -5.90 } else { -8.35 };
    let side = wall(start, 8.35, if free { 6.75 } else { 6.00 }, h, 0.16);
    let other = mirrored(&side);
    let sides: Vec<M> = [(side, 'l'), (other, 'r')]
        .into_iter()
        .filter(|&(_, e)| !has(e))
        .map(|(q, _)| q)
        .collect();
    let ends = union(&sides);
    if has('f') {
        return ends;
    }
    // Tab / Backspace and Shift / Enter face opposite ways.
    let z = if k.units == 1.5 { 6.32 } else { 6.85 };
    let rear = wall(lo, hi, z, 9., 0.16).rotate(0., 0., -90.);
    &(&front + &rear) + &ends
}
