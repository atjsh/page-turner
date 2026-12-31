//! The power switch of every product as it is seen from outside: a small knob with round edges in a rounded opening.
use crate::{M, linspace, port, union};
use std::f64::consts::FRAC_PI_2;

const KNOB: [f64; 2] = [4.28, 2.20];
const OPENING: [f64; 2] = [7.24, 3.00];

/// The knob, middle at x and z, from the face of its slider at y to its end.
pub fn knob(x: f64, z: f64, y: f64, end: f64) -> M {
    let slab = |a: f64, at: f64| {
        let [w, h] = KNOB.map(|side| side + 2. * a);
        port(x, z, w, h, at, at + 0.012, 0.65 + a)
    };
    let turn = linspace(0., FRAC_PI_2, 11);
    let front = turn
        .clone()
        .map(|t| slab(0.25 * (1. - t.sin()), y - 0.006 + 0.25 * (1. - t.cos())));
    let back = turn.map(|t| slab(-0.32 * (1. - t.cos()), end - 0.332 + 0.32 * t.sin()));
    let slabs: Vec<_> = front.chain(back).collect();
    let rings: Vec<_> = slabs.windows(2).map(|p| (&p[0] + &p[1]).hull()).collect();
    union(&rings)
}

/// What to cut from the wall for it, middle at x and z, from y to the end.
pub fn opening(x: f64, z: f64, y: f64, end: f64) -> M {
    port(x, z, OPENING[0], OPENING[1], y, end, 1.00)
}
