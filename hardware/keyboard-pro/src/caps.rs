//! Keycaps for the MX stem in the look of the Air caps: same dish, ledge and crown, longer skirts. `SHAPES` is
//! every shape that exists, a keyboard picks its caps by name. A cap is centred on itself, z as in the key frame.
use crate::{
    case::GROW,
    mx::{self, PLATE, STEM, TRAVEL},
};
use anyhow::{Context, Result};
use cad::{M, Shape as _, block, loft, rr, union};
use keyboard::{U, cyl, keys::Key, shell::NECK};
pub use keycaps::{Shape, Top};

/// Lower edge of the skirt at the outside of the case, of the other skirts, and the ledge.
pub const LONG: f64 = NECK + TRAVEL + 0.30;
pub const SHORT: f64 = PLATE + 1.0 + TRAVEL + 0.30;
/// The skirt on the side toward which a switch stands off the middle.
pub const HIGH: f64 = 9.35;
pub const LEDGE: f64 = 12.35;
pub const TOP: f64 = 14.90;
const SAG: f64 = 0.80;
const CEILING: f64 = mx::HOUSING + TRAVEL + 0.20;
const WALL: f64 = 1.02;
/// Air round and over the housing of a pressed switch, as far as the wall of the cap stays this thick.
const AIR: f64 = 0.45;
const LEAST: f64 = 0.96;
/// The same at the crease between crown and ledge, slantwise.
const CREASE: f64 = 0.85;
/// Slot for the arms of the stem, 1.17 and 1.31 thick. One width, because some caps lie turned.
pub const SLOTS: [(&str, f64); 3] = [("", 1.22), ("-tight", 1.12), ("-wide", 1.32)];
/// Upper end of the wall round the keys. A pressed skirt reaches 4.3 lower.
pub const RIM: f64 = LONG + 0.20;

#[rustfmt::skip]
pub const SHAPES: [Shape; 14] = {
    use Top::{Bar, Dish, Flat};
    const fn s(name: &'static str, units: f64, edges: &'static str, [dx, dy]: [f64; 2], top: Top,
               stems: Option<[f64; 2]>) -> Shape {
        Shape { name, units, edges, dx, dy, top, stems, marks: None }
    }
    [
        s("1u-corner-left",  1.,   "bl", [1.1, -1.1],      Dish, None),
        s("1u-rear",         1.,   "b",  [0., -1.1],       Dish, None),
        s("1u",              1.,   "",   [0., 0.],         Dish, None),
        s("1.5u-side",       1.5,  "l",  [0., 0.],         Dish, None),
        s("1.75u-side",      1.75, "l",  [0., 0.],         Dish, None),
        s("1u-bar",          1.,   "",   [0., 0.],         Bar,  None),
        s("2.25u",           2.25, "l",  [-2.8, 1.1],      Dish, Some([-14.70625, 9.10625])),
        s("1u-side",         1.,   "r",  [-1.1, 0.],       Dish, None),
        s("1.5u-front",      1.5,  "f",  [0., 1.1],        Dish, None),
        s("3.25u",           3.25, "fr", [11.29375, 1.1],  Flat, Some([-0.6125, 23.2])),
        s("1u-corner-right", 1.,   "br", [-1.1, -1.1],     Dish, None),
        s("1.75u",           1.75, "",   [0., 0.],         Dish, None),
        s("4.75u",           4.75, "fl", [-18.24375, 1.1], Flat, Some([-37.29375, 0.80625])),
        s("7u",              7.,   "f",  [0., 1.1],        Flat, Some([-57.15, 57.15])),
    ]
};

pub fn shape(name: &str) -> Result<Shape> {
    let found = SHAPES.iter().find(|s| s.name == name);
    found.copied().with_context(|| format!("No cap {name}"))
}

pub fn outside(half: f64, edges: &str, crown: bool, flat: bool) -> M {
    let ring = |inset: f64, radius: [f64; 4], z: f64| {
        let (x, y) = (half - inset, 9. - inset);
        (rr(-x, x, -y, y, radius), z)
    };
    let corners = |small: f64, large: f64| {
        ["rb", "lb", "lf", "rf"].map(|p| {
            if p.chars().all(|c| edges.contains(c)) {
                large
            } else {
                small
            }
        })
    };
    let h = LEDGE;
    let skirt = loft(&[
        ring(0.10, corners(0.50, 2.20), LONG),
        ring(0., corners(0.60, 2.30), LONG + 0.12),
        ring(0., corners(0.60, 2.30), h - 0.30),
        ring(0.09, corners(0.60, 2.20), h - 0.09),
        ring(0.30, corners(0.60, 2.00), h),
    ]);
    if !crown {
        return skirt;
    }
    let rings = [
        (1.15, 2.6, h - 0.01),
        (1.45, 2.3, h + 0.09),
        (1.66, 2.1, h + 0.30),
        (1.75, 2.0, h + 0.60),
        (1.87, 1.88, TOP - 0.45),
        (1.95, 1.80, TOP - 0.20),
        (2.17, 1.58, TOP - 0.05),
        (2.45, 1.30, TOP),
    ];
    let mut top = loft(&rings.map(|(i, r, z)| ring(i, [r; 4], z)));
    if !flat {
        let r = (half - 1.90).powi(2) / (2. * SAG) + SAG / 2.;
        let dish = M::cylinder(60., r, r, 256, false).rotate(90., 0., 0.);
        top.cut(&dish.translate(0., 30., TOP - SAG + r));
    }
    &skirt + &top
}

/// The skirts stand out by 0.16 below the ledge where another key follows, as in Air: narrower gaps.
fn lips(half: f64, edges: &str) -> M {
    let g = |c: char| if edges.contains(c) { 0. } else { 0.16 };
    let ring = |on: f64, z: f64| {
        let (l, r, f, b) = (g('l') * on, g('r') * on, g('f') * on, g('b') * on);
        (rr(-half - l, half + r, -9. - f, 9. + b, [0.6; 4]), z)
    };
    let q = loft(&[
        ring(1., SHORT),
        ring(1., LEDGE - 1.6),
        ring(0., LEDGE - 0.6),
    ]);
    // They end 3.1 before the outside of the case.
    let e = |c: char| if edges.contains(c) { 3.1 } else { -1. };
    &q ^ &block(
        -half + e('l'),
        half - e('r'),
        -9. + e('f'),
        9. - e('b'),
        0.,
        20.,
    )
}

/// Takes the skirt away where the case, the plate or the wall round the keys would meet it.
fn trimmed(q: M, half: f64, edges: &str, at: [f64; 2]) -> M {
    let has = |c: char| edges.contains(c);
    // Below the short skirts only the walls at the case edges stay.
    let inner = |c: char, d: f64| if has(c) { d } else { -1. };
    let (l, r) = (-half + inner('l', 1.01), half - inner('r', 1.01));
    let (f, b) = (-9. + inner('f', 1.01), 9. - inner('b', 1.01));
    let mut cut = vec![block(l, r, f, b, 0., SHORT)];
    // The rounded corner keeps its thickness.
    let round = 1.29;
    if (has('l') || has('r')) && (has('f') || has('b')) {
        let x = if has('l') { l } else { r };
        let y = if has('f') { f } else { b };
        let (sx, sy) = (
            if has('l') { 1. } else { -1. },
            if has('f') { 1. } else { -1. },
        );
        let (cx, cy) = (x + sx * round, y + sy * round);
        let corner = block(x.min(cx), x.max(cx), y.min(cy), y.max(cy), 0., SHORT);
        cut[0].cut(&(&corner - &cyl(cx, cy, round, -1., SHORT + 1.)));
    }
    // Beside the housing of a switch off the middle.
    let [dx, dy] = at;
    let near = |a: f64, b: f64| {
        if b < 0. {
            (-a - 1., -a + 1.6)
        } else {
            (a - 1.6, a + 1.)
        }
    };
    if dy.abs() > 0.5 {
        let (y, end) = near(9., dy);
        cut.push(block(dx - 8.2, dx + 8.2, y, end, 0., HIGH));
    }
    if dx.abs() > 0.5 && half < 10. {
        let (x, end) = near(half, dx);
        cut.push(block(x, end, dy - 8.2, dy + 8.2, 0., HIGH));
    }
    // Over the wall round the keys.
    let z = RIM + TRAVEL + 0.30;
    for (c, x, y) in [
        ('l', [-half + 1.01, -half + 3.0], [-10., 10.]),
        ('r', [half - 3.0, half - 1.01], [-10., 10.]),
        ('f', [-half - 1., half + 1.], [-7.99, -6.0]),
        ('b', [-half - 1., half + 1.], [6.0, 7.99]),
    ] {
        if !has(c) {
            continue;
        }
        let mut q = block(x[0], x[1], y[0], y[1], 0., z);
        // The long skirt of the other edge stays.
        for (o, keep) in [
            ('l', block(-half - 1., -half + 1.01, -10., 10., -1., 20.)),
            ('r', block(half - 1.01, half + 1., -10., 10., -1., 20.)),
            ('f', block(-half - 1., half + 1., -10., -7.99, -1., 20.)),
            ('b', block(-half - 1., half + 1., 7.99, 10., -1., 20.)),
        ] {
            if has(o) {
                q.cut(&keep);
            }
        }
        cut.push(q);
    }
    &q - &union(&cut)
}

fn post(at: [f64; 2], top: f64, z: f64, slot: f64) -> M {
    let a = slot / 2.;
    let cross = &block(-3., 3., -a, a, 0., top + 0.05) + &block(-a, a, -3., 3., 0., top + 0.05);
    let q = M::cylinder(CEILING + 0.6 - z, 2.75, 2.75, 64, false).translate(0., 0., z);
    (&q - &cross).translate(at[0], at[1], 0.)
}

/// What lies deeper than the walls below the sides and the top of a cap.
fn within(outside: &M) -> M {
    let turns = |n: usize| (0..n).map(move |i| i as f64 * std::f64::consts::TAU / n as f64);
    let ways = [
        (16, 0f64, LEAST),
        (16, 25., CREASE),
        (16, 50., CREASE),
        (8, 70., CREASE),
        (1, 90., LEAST),
    ];
    let ways = ways
        .into_iter()
        .flat_map(|(n, up, wall)| turns(n).map(move |a| (a, up.to_radians(), wall)));
    ways.fold(outside.clone(), |q, (a, up, wall)| {
        let flat = wall * up.cos();
        &q ^ &outside.translate(flat * a.cos(), flat * a.sin(), -wall * up.sin())
    })
}

/// Half the width. Caps at the two ends of the case are wider.
fn half(k: &Shape) -> f64 {
    k.half()
        + if k.edges.contains(['l', 'r']) {
            GROW / 2.
        } else {
            0.
        }
}

/// A cap whose stems have slots of this width.
pub fn build(k: &Shape, slot: f64) -> M {
    let half = half(k);
    // From the middle of the wider cap.
    let aside = match k.edges {
        e if e.contains('l') => GROW / 2.,
        e if e.contains('r') => -GROW / 2.,
        _ => 0.,
    };
    let at = [k.dx + aside, k.dy];
    let whole = outside(half, k.edges, true, k.top == Top::Flat);
    let mut q = trimmed(&whole + &lips(half, k.edges), half, k.edges, at);
    let ring = |inset: f64, r: f64, z: f64| {
        let (x, y) = (half - inset, 9. - inset);
        (rr(-x, x, -y, y, [r; 4]), z)
    };
    let corners = ["rb", "lb", "lf", "rf"].map(|p| {
        if p.chars().all(|c| k.edges.contains(c)) {
            1.28
        } else {
            0.30
        }
    });
    let (x, y) = (half - WALL, 9. - WALL);
    let inner = rr(-x, x, -y, y, corners);
    let low = loft(&[(&inner, 0.), (&inner, LEDGE - 1.02)]);
    let high = loft(&[
        ring(2.95, 1.2, LEDGE - 1.10),
        ring(2.95, 1.2, LEDGE + 0.5),
        ring(3.10, 1.1, CEILING),
    ]);
    q.cut(&(&low + &high));
    // The same cap fits a switch turned by 90.
    let room = mx::upper([AIR; 2]);
    let room = (&room + &room.rotate(0., 0., 90.)).translate(at[0], at[1], TRAVEL);
    let room = &room ^ &within(&whole);
    q.cut(&room);
    q.add(&post(at, STEM, mx::HOUSING + 0.15, slot));
    for x in k.stems.into_iter().flatten() {
        q.add(&post(
            [x + aside, at[1]],
            mx::BOARD + 15.45,
            mx::BOARD + 12.05,
            slot,
        ));
    }
    if k.top == Top::Bar {
        q.add(&block(
            -2.45,
            2.45,
            -5.2,
            -4.55,
            TOP - 1.0,
            TOP - SAG + 0.42,
        ));
    }
    q
}

/// The cap as it lies on a keyboard.
pub fn cap(k: &Key) -> Result<M> {
    Ok(build(&shape(&k.cap)?.placed(k.turned), SLOTS[0].1))
}

/// A blank block of the deck in place of a key, with its feet down to the plate.
pub fn blank(k: &Key) -> M {
    let half = k.span * U / 2. - 0.525;
    let e = k.edges.as_str();
    let has = |c: char| e.contains(c);
    let shell = outside(half, e, false, true);
    let mut q = shell.clone();
    if half > 3. {
        let ring = |z: f64| (rr(-half + 1.1, half - 1.1, -7.9, 7.9, [1.2; 4]), z);
        q.cut(&loft(&[ring(0.), ring(LEDGE - 1.2)]));
    }
    // Inside of the wall round the keys, down to the plate.
    let d = 1.375; // neck from the outside of the skirt
    let (l, r) = (
        -half + if has('l') { d } else { 0. },
        half - if has('r') { d } else { 0. },
    );
    let (f, b) = (
        -9. + if has('f') { d } else { 0. },
        9. - if has('b') { d } else { 0. },
    );
    let foot = &block(l, r, f, b, NECK, LEDGE - 0.6)
        - &if half > 3. {
            block(l + 1.0, r - 1.0, f + 1.0, b - 1.0, NECK - 1., LEDGE - 1.2)
        } else {
            M::empty()
        };
    q.cut(&block(-half - 1., half + 1., -10., 10., 0., LONG));
    q.add(&foot);
    q.translate(k.x, k.y, 0.)
}
