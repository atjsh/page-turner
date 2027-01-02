//! The walls, the floor, the plate and the joint between them.
use crate::{keys::Key, *};
use std::f64::consts::PI;

/// The outside of both halves of the case. The upper station controls the silhouette, with 0.6 degree
/// inward draft below.
pub fn outer(case: &Case) -> M {
    outside(case, 0., 0.)
}

fn outside(case: &Case, pivot: f64, taper: f64) -> M {
    let (w, frame) = (case.width, &case.frame);
    let (c, s) = slope();
    let (h0, pocket) = (frame.height(), frame.pocket);
    let ring = |h: f64, inset: f64| {
        // In the original floor frame the new underside falls by taper per mm past pivot.
        let bottom = move |y| (h - pocket - h0 - y * s + (pivot - y * c) * taper) / (c - s * taper);
        let outline = rr(
            0.725 + inset,
            w - 0.725 - inset,
            0.725 + inset,
            Y - inset,
            [2.2 - inset; 4],
        );
        outline.into_iter().map(move |[x, y]| {
            let z = bottom(y);
            let d = (0.42 - z) * 0.6f64.to_radians().tan();
            let yy = y + d * (1. - 2. * (y - 0.725) / (D - 1.45));
            [x + d * (1. - 2. * (x - 0.725) / (w - 1.45)), yy, bottom(yy)]
        })
    };
    let mut points: Vec<_> = rr(0.725, w - 0.725, 0.725, Y, [2.20; 4])
        .iter()
        .map(|&[x, y]| [x, y, 0.42])
        .collect();
    for a in linspace(0., PI / 2., 21) {
        points.extend(ring(0.72 * (1. - a.cos()), 0.72 * (1. - a.sin())));
    }
    M::hull_pts(&points)
}

/// A USB opening at x.
pub fn port(frame: &Frame, x: f64) -> M {
    frame.axis(x, 10.36, 4.22, -4., 2., 1.72)
}

/// Flared clearance for a 15 × 8 plug grip, in the coordinates of its socket.
pub fn usb_seat(x: f64, y: f64, z: f64, lip: f64) -> M {
    let floor = cad::port(x, z, 17.4, 10., y - lip, y - (lip - 0.01), 1.3);
    let bevel = cad::port(x, z, 20.4, 13., y + 0.18, y + 1., 2.8);
    (&floor + &bevel).hull()
}

/// Swept square grip on a 6.51 exposed plug at maximum seating depth.
pub fn usb_grip(x: f64, y: f64, z: f64, xiao: bool) -> M {
    let from = y + 6.51 - if xiao { 5.50 } else { 6.40 };
    block(x - 7.5, x + 7.5, from, from + 35., z - 4., z + 4.)
}

/// The base without anything in it, with USB openings at `ports`.
pub fn pan(case: &Case, ports: &[f64]) -> M {
    let mut q = tapered_pan(case, 0., 0.);
    for &x in ports {
        q.cut(&port(&case.frame, x));
    }
    q
}

/// Change the underside only. All seats and the inside of the floor keep their places.
pub fn tapered_pan(case: &Case, pivot: f64, taper: f64) -> M {
    let (w, frame) = (case.width, &case.frame);
    let (c, s) = slope();
    let h = frame.height();
    let mut points = vec![];
    for i in 0..2 {
        let inset = 1.83 + 0.055 * i as f64;
        // Subtracted in this order: the last bit of a float decides how a face is cut into triangles.
        let (end, rear) = (w - 1.83 - 0.055 * i as f64, D - 1.83 - 0.055 * i as f64);
        for [x, y] in rr(inset, end, inset, rear, [1.05; 4]) {
            let z = if i > 0 { (1. - h - y * s) / c } else { 2.0 };
            points.push([x, y, z]);
        }
    }
    &outside(case, pivot, taper) - &M::hull_pts(&points)
}

/// A rounded rectangle `inset` from the pitch outline, from z to `top`.
pub fn ring(case: &Case, inset: f64, z: f64, top: f64, r: f64) -> M {
    let q = rr(inset, case.width - inset, inset, D - inset, [r; 4]);
    loft(&[(&q, z), (&q, top)])
}

/// The lip of the base that goes into the plate.
pub fn lip(case: &Case) -> M {
    &ring(case, 1.41, -0.66, 0.42, 1.51) - &ring(case, 2.52, -1.0, 1.0, 0.40)
}

/// Room in the neck of the plate below its seat for the lip, `end` wide at the two short ends.
pub fn relief(case: &Case, end: f64) -> M {
    let x = 2.52 + end;
    let inner = rr(x, case.width - x, 2.92, D - 2.92, [0.42; 4]);
    &ring(case, 1.1, -4., 0.42, 1.7) - &loft(&[(&inner, -5.0), (&inner, 0.75)])
}

/// Short lands of the base under the seat, which place the plate: two at each end and those at x of
/// `front` and `rear`. Add them one by one.
pub fn lands(case: &Case, front: &[f64], rear: &[f64]) -> Vec<M> {
    let mut lands = vec![];
    // Opposite stops allow 0.8 float.
    for y in [32.5, 51.25] {
        for x in [1.5, case.width - 2.52] {
            lands.push(block(x, x + 1.02, y - 1.8, y + 1.8, -2.90, 0.42));
        }
    }
    for (y, at) in [(1.50, front), (D - 2.52, rear)] {
        for &x in at {
            lands.push(block(x - 2.0, x + 2.0, y, y + 1.02, -2.9, 0.42));
        }
    }
    lands
}

/// The plate before anything is cut from it.
pub fn slab(case: &Case) -> M {
    block(2.05, case.width - 2.05, 2.05, D - 2.05, -1.6, switch::SEAT)
}

/// Rounds the corners of a plate and rebates it behind the lip: a flush seat under the neck, clear of the
/// inner walls below.
pub fn rebate(case: &Case, plate: &M) -> M {
    let w = case.width;
    let ring = rr(2.05, w - 2.05, 2.05, D - 2.05, [0.95; 4]);
    let inner = rr(2.30, w - 2.30, 2.30, D - 2.30, [0.9; 4]);
    let q = plate ^ &loft(&[(&ring, -2.0), (&ring, 6.0)]);
    &q - &(&block(1.0, w - 1.0, 1.0, D - 1.0, -3., 0.42) - &loft(&[(&inner, -4.0), (&inner, 1.0)]))
}

/// The plate with its openings and the fills under covers.
pub fn plate(case: &Case, cuts: &[M], fills: &[M]) -> M {
    rebate(case, &(&(&slab(case) - &union(cuts)) + &union(fills)))
}

const SET: f64 = 2.05;
const INNER: f64 = 3.05;
/// Lower and upper end of the wall round the keys.
pub const NECK: f64 = 0.42;
pub const WALL_TOP: f64 = 4.50;

/// The wall round the keys, on top of the plate.
pub fn wall(case: &Case) -> M {
    let w = case.width;
    let cut = rr(SET, w - SET, SET, D - SET, [0.95; 4]);
    &loft(&[(&cut, NECK), (&cut, WALL_TOP)]) - &block(INNER, w - INNER, INNER, D - INNER, 0.0, 6.0)
}

/// Air beside a long skirt.
pub const AIR: f64 = 0.35;

/// Room in the plate for the long skirts of the keys away from the case edge. `strips` are thin walls
/// removed with the grooves, as [x, end, y, rear]. `air` is the air at a front or rear edge of a key, where
/// one groove must be tighter than [`AIR`].
pub fn grooves<'a>(
    keys: impl IntoIterator<Item = &'a Key>,
    strips: &[[f64; 4]],
    air: impl Fn(&Key, char) -> f64,
) -> M {
    let z = 0.90;
    let mut q: Vec<_> = strips
        .iter()
        .map(|&[x, end, y, rear]| block(x, end, y, rear, z, 5.))
        .collect();
    let span = |p: f64, q: f64| (p.min(q), p.max(q));
    for key in keys {
        if key.cover() || (key.span != 1. && key.span != 1.5) {
            continue;
        }
        let (x, y) = (key.x, key.y);
        let h = key.span * U / 2. - 0.525;
        let (x0, x1) = (x - h - 0.53, x + h + 0.53);
        for e in key.edges.chars() {
            let s: f64 = if "rb".contains(e) { 1. } else { -1. };
            if "lr".contains(e) {
                let (a, b) = span(x + s * (h - 1.01 - AIR), x + s * (h + AIR));
                q.push(block(a, b, y - 9. - AIR, y + 9. + AIR, z, 5.));
            } else {
                let (a, b) = span(y + s * (7.99 - AIR), y + s * (9. + air(key, e)));
                q.push(block(x0, x1, a, b, z, 5.));
            }
        }
        if key.edges == "f" {
            // A press at the back edge swings the skirt inwards.
            let z = if y < 30. { z } else { 1.5 };
            q.push(block(x0, x1, y - 8.5, y - 7.35, z, 5.));
        }
    }
    union(&q)
}
