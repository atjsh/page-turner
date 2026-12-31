//! MX switch, its socket Kailh CPG151101S11 and the stabilisers as solids in the key frame, plate top at z 2.20.
//! The wider of the two sides of a housing counts for both.
use cad::{M, block, loft, rr, union};
use keyboard::cyl;

/// Top of the plate.
pub const PLATE: f64 = 2.20;
/// Upper side of the board.
pub const BOARD: f64 = PLATE - 5.0;
pub const THICK: f64 = 1.6;
pub const TRAVEL: f64 = 4.0;
/// Highest point of the housing and of the stem.
pub const HOUSING: f64 = BOARD + 11.6;
pub const STEM: f64 = BOARD + 15.2;

/// Half size in x and y of the upper housing by height above the plate.
pub const UPPER: [(f64, f64, f64); 9] = [
    (1.0, 7.35, 7.35),
    (1.94, 6.95, 7.00),
    (2.74, 6.60, 6.70),
    (3.54, 6.25, 6.40),
    (4.34, 5.90, 6.10),
    (5.14, 5.50, 5.70),
    (5.94, 5.20, 4.95),
    (6.20, 4.60, 4.40),
    (6.60, 3.80, 3.80),
];

fn box2(x: f64, y: f64, r: f64) -> Vec<[f64; 2]> {
    rr(-x, x, -y, y, [r; 4])
}
/// The upper housing, `grow` larger on all sides and higher.
pub fn upper([grow, high]: [f64; 2]) -> M {
    let rings: Vec<_> = UPPER
        .iter()
        .map(|&(h, x, y)| (box2(x + grow, y + grow, 0.6 + grow), PLATE + h + high))
        .collect();
    loft(&rings)
}
/// Flange on the plate.
pub fn flange(grow: f64) -> M {
    let r = box2(7.8 + grow, 7.8 + grow, 0.8);
    loft(&[(&r, PLATE), (&r, PLATE + 1.0 + grow)])
}
/// The body from the board to the plate, without its catches.
pub fn lower() -> M {
    let low = box2(6.35, 6.93, 0.6);
    let top = box2(6.98, 6.98, 0.6);
    loft(&[
        (&low, BOARD),
        (&low, BOARD + 0.9),
        (&top, BOARD + 3.4),
        (&top, PLATE),
    ])
}
pub fn housing() -> M {
    let low = lower();
    let q = union(&[low, flange(0.), upper([0.; 2])]);
    // Collar of the stem
    &q - &block(-3.5, 3.5, -2.9, 2.9, PLATE + 2., HOUSING + 1.)
}
pub fn stem() -> M {
    let z = PLATE + 6.2;
    union(&[
        block(-2.0, 2.0, -0.585, 0.585, z, STEM),
        block(-0.655, 0.655, -2.0, 2.0, z, STEM),
        block(-3.3, 3.3, -2.7, 2.7, PLATE + 2.0, PLATE + 2.2),
        block(-2.6, 2.6, -2.0, 2.0, PLATE + 2.1, z + 0.1),
    ])
}
/// The pins, which reach through the board.
pub fn pins() -> M {
    let pin = |x, y| cyl(x, y, 0.7, BOARD - 3.3, BOARD + 0.1);
    &pin(-3.81, 2.54) + &pin(2.54, 5.08)
}
/// Pegs and contacts below the board, and the socket with its tabs and solder.
pub fn below() -> M {
    let low = BOARD - THICK;
    let mut q = vec![pegs(0.).translate(0., 0., low)];
    q.push(socket(0.).translate(0., 0., low));
    union(&q)
}
/// The pegs below the board, from z 0 as the socket.
pub fn pegs(grow: f64) -> M {
    union(
        &[(0., 1.95), (-5.08, 0.85), (5.08, 0.85)]
            .map(|(x, r)| cyl(x, 0., r + grow, THICK - 3.3 - grow, THICK)),
    )
}
/// The socket hangs from z 0.
pub fn socket(grow: f64) -> M {
    let g = grow;
    union(&[
        block(-5.90 - g, 1.5, 0.60 - g, 4.45 + g, -1.85 - g, 0.),
        block(0.2, 5.0 + g, 1.90 - g, 6.90 + g, -1.85 - g, 0.),
        block(-8.00 - g, -5.5, 1.25 - g, 3.85 + g, -1.85 - g, 0.),
        block(4.5, 6.90 + g, 3.80 - g, 6.35 + g, -1.85 - g, 0.),
    ])
}
/// Housing, stem and what is below the board.
pub fn switch(turn: i32) -> [M; 3] {
    [housing(), stem(), below()].map(|q| q.rotate(0., 0., turn as f64))
}

/// Body of one stabiliser stand, wire at -y.
pub fn stand() -> M {
    let b = |y: f64, rear: f64, z: f64, top: f64| block(-3.4, 3.4, y, rear, BOARD + z, BOARD + top);
    union(&[
        b(-10.5, 8.2, 0., 2.4),
        b(-8.3, 6.3, 2.4, 3.5),
        b(-5.5, 5.5, 3.5, 6.5),
        b(-4.7, 4.6, 6.5, 7.5),
        cyl(0., 6.985, 1.9, BOARD - THICK - 1.6, BOARD - THICK),
        cyl(0., -8.255, 1.95, BOARD - 2.85, BOARD),
    ])
}
pub fn stand_stem() -> M {
    let z = BOARD + 11.9;
    union(&[
        block(-2.2, 2.2, -2.9, 2.9, BOARD + 7.0, z),
        block(-2.0, 2.0, -0.585, 0.585, z, BOARD + 15.45),
        block(-0.655, 0.655, -2.0, 2.0, z, BOARD + 15.45),
    ])
}
/// Both stands at a key, their wire to the rear, their stems, and the arms of the wire that move with them.
pub fn stabiliser([a, b]: [f64; 2], y: f64) -> [M; 4] {
    let put = |q: M, x: f64| q.scale(1., -1., 1.).translate(x, y, 0.);
    let wire = block(a - 0.8, b + 0.8, -8.75, -7.15, BOARD + 0.8, BOARD + 2.4);
    // Highest while the key is up.
    let arm = |x: f64| {
        let end = |y: f64, z: f64| M::sphere(0.8, 24).translate(x, y, BOARD + z);
        (&end(-7.6, 1.82) + &end(1.2, 7.50)).hull()
    };
    // In the front row the deck holds the front foot down, there is no room for the head of a screw.
    let mut one = stand();
    if y < 15. {
        one = &one.trim_by_plane([0., 0., 1.], BOARD - THICK)
            + &cyl(0., -8.255, 1.95, BOARD - 2.85, BOARD);
    }
    let stands = &put(one.clone(), a) + &put(one, b);
    let turned = |q: M| q.scale(1., -1., 1.).translate(0., y, 0.);
    let stems = &put(stand_stem(), a) + &put(stand_stem(), b);
    [stands, turned(wire), stems, turned(&arm(a) + &arm(b))]
}
