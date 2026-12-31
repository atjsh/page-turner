//! The wires of the wide keys in the deck: how they move, their lugs and the room for them.
use super::*;
use crate::caps::wire::{RAIL, Wire, lug};

/// Hole of the lug of a wire, in y and z from the middle of its key: for every thickness where one of 1.2 has it.
pub fn hinge(w: &Wire, space: bool) -> P {
    let z = w.bar(space)[1] + w.r() - 0.6;
    [lug(space)[0], z - if space { 4.6 } else { 2.2 }]
}
/// Direction of an arm in y and z when the key is pressed by `down`.
fn slope(w: &Wire, space: bool, down: f64) -> P {
    let ([y, z], [y2, z2]) = (w.bar(space), hinge(w, space));
    let (y, z) = (y2 - y, z2 - z + down);
    let l = y.hypot(z);
    [y / l, z / l]
}

/// The wire of a cap at `at`, pressed by `down`.
pub fn wire(c: &Cap, [x, y]: P, down: f64) -> Option<M> {
    let w = c.wire?;
    let (half, [by, bz], [a, b]) = (w.half, w.bar(c.space), slope(&w, c.space, down));
    let ball = |side: f64, t: f64| {
        let ball = M::sphere(w.r(), 16);
        ball.translate(x + side, y + by + a * t, bz - down + b * t)
    };
    let rod = |a: M, b: M| (&a + &b).hull();
    Some(union(&[
        rod(ball(-half, 0.), ball(half, 0.)),
        rod(ball(-half, 0.), ball(-half, w.arm)),
        rod(ball(half, 0.), ball(half, w.arm)),
    ]))
}

/// The end of an arm turns and slides in it, and its hole widens to both sides for the turn. `inward` points to the
/// middle of the key. The wires bent for these keyboards sit closer than those of the K120.
fn lug_at(x: f64, y: f64, c: &Cap, w: &Wire, inward: f64) -> M {
    let ([ly, lz], [_, half], narrow) = (hinge(w, c.space), lug(c.space), w.narrow());
    let ly = y + ly;
    let r = w.r() + if c.space || narrow { 0.15 } else { 0.25 };
    let side = if narrow { 1.55 } else { 1.65 };
    let hole = |down: f64| {
        let [a, b] = slope(w, c.space, down);
        let at = |t: f64| M::sphere(r, 24).translate(x, ly + a * t, lz + b * t);
        (&at(-3.) + &at(3.)).hull()
    };
    let holes: Vec<_> = linspace(0., STROKE, 5).map(hole).collect();
    let top = lz + if c.space { 2.07 } else { r + 0.85 };
    let (a, b, low) = (x + inward, x + inward * RAIL[0], DECK - 0.5);
    let roof = top.min(FIT.guide() - 0.07);
    let rail = block(a.min(b), a.max(b), ly - half, ly + half, low, roof);
    &(&block(x - side, x + side, ly - half, ly + half, low, top) + &rail) - &union(&holes)
}

/// Cuts the room for the wire of a cap out of the deck and adds it to `rooms`. Gives the lugs that hold its two ends
/// and the posts it lies on while the cap is pressed over it; they go on when all rooms are cut.
pub fn room(deck: &mut M, rooms: &mut M, c: &Cap, [x, y]: P) -> Vec<M> {
    let Some(w) = c.wire else { return vec![] };
    let (half, [by, z]) = (w.half, w.bar(c.space));
    let low = z - STROKE;
    let back = if c.space { 0.95 } else { 1.5 };
    let way = block(
        x - half - 1.,
        x + half + 1.,
        y + by - 1.2,
        y + by + back,
        low - 0.9,
        20.,
    );
    deck.cut(&way);
    rooms.add(&way);
    // It follows the arm, which hangs lowest in front, or behind the lug.
    let arm = if c.space {
        vec![
            [y - 6.5, low - 0.95],
            [y + lug(true)[0], z - 5.5],
            [y + 6., z - 5.9],
            [y + 6., 20.],
            [y - 6.5, 20.],
        ]
    } else {
        vec![
            [y - 8.5, low - 0.95],
            [y + 4., low + 0.35],
            [y + 4., 20.],
            [y - 8.5, 20.],
        ]
    };
    // The wall at an edge of the case stays as thick as elsewhere.
    let wall = |e: char| match c.edges.contains(e) {
        true => c.half() + 0.525 - caps::APRON - caps::WALL,
        false => 99.,
    };
    for x2 in [x - half, x + half] {
        let end = along_y(&arm, -x2 - 1.3, -x2 + 1.3).rotate(0., 0., 90.);
        deck.cut(&end);
        rooms.add(&end);
        if !c.space {
            let (a, b) = ((x2 - 2.1).max(x - wall('l')), (x2 + 2.1).min(x + wall('r')));
            deck.cut(&block(a, b, y - 8.5, y - 4.5, low - 1.6, 20.));
        }
    }
    let mut lugs: Vec<_> = [(-1., 1.), (1., -1.)]
        .map(|(s, inward)| lug_at(x + s * half, y, c, &w, inward))
        .into();
    for x in [x - half, x + half] {
        let y = y + by;
        // Free of the shoulder in front of it, also when the cap leans, and of the finger behind it.
        let front = y - if c.space { 0.32 } else { 0.20 };
        let top = low - w.r() - 0.2;
        lugs.push(block(x - 0.8, x + 0.8, front, y + 0.48, SHEET_TOP, top));
        if c.space {
            lugs.push(block(
                x - 0.8,
                x + 0.8,
                y - 1.3,
                y,
                SHEET_TOP,
                caps::NECK_TOP,
            ));
        }
    }
    lugs
}
