//! The caps through their stroke: against the case, against each other when they lean, and the wires of the wide keys.
use super::{SMALL, hit};
use crate::{caps, caps::wire::Wire, case, case::Unit, key, stack::*};
use cad::{M, Parts, block, overlap};
use keyboard::{D, keys::Key};
use rayon::prelude::*;

/// A pressed cap at the edge of the case may stand off by this to any side, and as far too low.
const PLAY: f64 = 0.29;
/// Degrees a cap leans in its guide. A wire holds a wide one.
const LEAN: f64 = 4.;
/// The base may stand off the deck by this.
const ERROR: f64 = 0.3;

struct Cap<'a> {
    key: &'a Key,
    at: [f64; 2],
    id: &'a str,
    solid: &'a M,
}

/// Down through the stroke, straight.
fn stroke(c: &Cap, fixed: &Parts) -> Option<String> {
    let steps = (0..=6).map(|s| STROKE * f64::from(s) / 6.);
    let parts = || {
        let moving = |n: &str| n == "dome feet" || n.starts_with("wire");
        fixed.iter().filter(move |(n, _)| !moving(n))
    };
    steps
        .flat_map(|down| parts().map(move |p| (down, p)))
        .find_map(|(down, (n, q))| {
            let what = format!("{} down {down:.1} and {n}", c.id);
            hit(&what, &c.solid.translate(0., 0., -down), q)
        })
}

/// Longest arm and least thickness of a wire that goes into the finished prints.
const ARM: f64 = 10.9;
const THIN: f64 = 1.1;

/// The wire of a wide key turns in the deck and in the clips of its cap, also the widest and the narrowest that the
/// guide allows.
fn wire(u: &Unit, c: &Cap) -> Vec<String> {
    let cap = u.site.cap(c.key);
    let Some(w) = cap.wire else { return vec![] };
    let at = [c.key.x, c.key.y];
    let air = w.air(cap.space);
    let wires = [
        w,
        Wire {
            half: w.half - air,
            arm: ARM,
            ..w
        },
        Wire {
            half: w.half + air,
            arm: ARM,
            ..w
        },
        Wire {
            half: w.half - air,
            thick: THIN,
            ..w
        },
        Wire {
            half: w.half + air,
            thick: THIN,
            ..w
        },
    ];
    let steps = [0., STROKE / 2., STROKE];
    let steps = wires.iter().flat_map(|w| steps.map(|down| (*w, down)));
    let one = |(w, down): (Wire, f64)| {
        let cap = caps::Cap {
            wire: Some(w),
            ..cap.clone()
        };
        let wire = case::wire(&cap, at, down)?;
        let size = [2. * w.half, w.arm, w.thick];
        let what = |n| format!("wire {size:.1?} of {} down {down} and {n}", c.id);
        hit(&what("the deck"), &wire, &u.deck)
            .or_else(|| hit(&what("its cap"), &wire, &c.solid.translate(0., 0., -down)))
    };
    steps.filter_map(one).collect()
}

/// What guides a cap in the deck, its tube and all that stands higher than the neck, then the rest of the deck round it
/// and the base.
fn near(u: &Unit, c: &Cap) -> [M; 3] {
    let ([x, y], half) = (c.at, c.key.span * keyboard::U / 2. + 1.);
    let around = block(c.key.x - half, c.key.x + half, y - 11., y + 11., -3., 30.);
    let deck = &u.deck ^ &around;
    let tube = key::guide(&fit(&c.key.edges)).tube.translate(x, y, 0.);
    let guide = &tube + &deck.trim_by_plane([0., 0., 1.], caps::NECK_TOP + 0.01);
    [guide.clone(), &deck - &guide, &u.base ^ &around]
}

/// Pressed at the edge of the case, moved to all sides and too low. The front lips of the inner rows end their stroke on
/// the deck itself, together with the legs.
fn walls(u: &Unit, c: &Cap) -> Vec<String> {
    if c.key.edges.is_empty() {
        return vec![];
    }
    let [_, deck, base] = near(u, c);
    let (p, e) = (PLAY, caps::APRON + caps::WALL);
    let plate = block(e, u.site.case.width - e, e, D - e, -9., DECK + 0.01);
    let walls = &deck + &base;
    let low = &walls - &plate;
    let moves = [
        ([p, 0., 0.], &walls),
        ([-p, 0., 0.], &walls),
        ([0., p, 0.], &walls),
        ([0., -p, 0.], &walls),
        ([0., 0., -p], &low),
    ];
    let one = |([x, y, z], walls): ([f64; 3], &M)| {
        let q = c.solid.translate(x, y, z - STROKE);
        let what = format!("{} moved by {x} {y} {z} and the walls", c.id);
        hit(&what, &q, walls)
    };
    moves.into_iter().filter_map(one).collect()
}

/// At an edge of the case, moved and leaning to it as far as the guide alone lets it, with the base printed too close.
/// A wire holds a wide one.
fn loose(u: &Unit, c: &Cap) -> Vec<String> {
    let ([x, y], z) = (c.at, FIT.leg() + FIT.hold / 2.);
    let [guide, deck, base] = near(u, c);
    let side = |e: char| match e {
        'b' => [0., 1., 0.],
        'f' => [0., -1., 180.],
        'l' => [-1., 0., 90.],
        _ => [1., 0., -90.],
    };
    let step = if c.key.span > 2. { 0.5 } else { 2. };
    let mut out = vec![];
    for [to_x, to_y, turn] in c.key.edges.chars().map(side) {
        let base = base.translate(-ERROR * to_x, -ERROR * to_y, 0.);
        for (lean, down) in (-3..=3).flat_map(|i| [0., 1., 2.].map(|d| (step * f64::from(i), d))) {
            let q = c.solid.translate(-x, -y, -z).rotate(0., 0., -turn);
            let q = q.rotate(lean, 0., 0.).rotate(0., 0., turn);
            let at = |by: f64| q.translate(x + by * to_x, y + by * to_y, z - down);
            let places = (0..12).map(|i| 0.45 - 0.05 * f64::from(i));
            let Some(by) = places
                .into_iter()
                .find(|&by| overlap(&at(by), &guide) < SMALL)
            else {
                continue;
            };
            let what = format!("{} down {down} leaning {lean} moved {by:.2}", c.id);
            out.extend(hit(&format!("{what} and the deck"), &at(by), &deck));
            out.extend(hit(&format!("{what} and the base"), &at(by), &base));
        }
    }
    out
}

/// Leaning in eight directions, up and down, beside neighbours at rest.
fn lean(c: &Cap, all: &[Cap]) -> Vec<String> {
    let ([x, y], z) = (c.at, FIT.leg() + FIT.hold / 2.);
    let by = if c.key.span > 2. { LEAN / 4. } else { LEAN };
    let near = |o: &&Cap| {
        let gap = (o.key.x - c.key.x).abs() - (o.key.span + c.key.span) / 2. * keyboard::U;
        o.id != c.id && gap < 2. && (o.key.y - c.key.y).abs() < 20.
    };
    let near: Vec<_> = all.iter().filter(near).collect();
    let mut out = vec![];
    for i in 0..8 {
        let turn = f64::from(i) * 45.;
        let q = c.solid.translate(-x, -y, -z).rotate(0., 0., -turn);
        let q = q.rotate(by, 0., 0.).rotate(0., 0., turn);
        for down in [0., STROKE] {
            let q = q.translate(x, y, z - down);
            let met = near.iter().filter(|o| overlap(&q, o.solid) > SMALL);
            out.extend(met.map(|o| format!("{} down {down} leaning to {turn} and {}", c.id, o.id)));
        }
    }
    out
}

pub fn check(u: &Unit, fixed: &Parts) -> Vec<String> {
    let all: Vec<_> = u.site.real().zip(&u.caps).collect();
    let all: Vec<_> = all
        .into_iter()
        .map(|(key, (id, solid, _))| Cap {
            key,
            at: u.site.design.dome(key),
            id,
            solid,
        })
        .collect();
    let one = |c: &Cap| {
        let mut out: Vec<_> = stroke(c, fixed).into_iter().collect();
        out.extend(wire(u, c));
        out.extend(walls(u, c));
        out.extend(loose(u, c));
        out.extend(lean(c, &all));
        out
    };
    all.par_iter().flat_map_iter(one).collect()
}
