//! What a key needs in the plate and under it.
use crate::{keys::Key, *};
use cad::stabiliser::{BEHIND, stab};

/// Height of the lid over the housings of a stabiliser.
pub const LID: f64 = switch::SEAT - 1.20;

/// Plan of the switch turned by `turn`, 0 = pins at the left: two halves of the body and two pads,
/// each as [x, end, y, rear].
pub fn rects(turn: i32) -> [[f64; 4]; 4] {
    const BODY: [f64; 2] = [-2.325, 2.325];
    const PAD: [f64; 2] = [-1.3, 1.3];
    let [p2, p1] = switch::PINS;
    [
        (p1, BODY, p1[1] - 2.275, p1[1] + 2.5),
        (p2, BODY, p2[1] - 2.5, p2[1] + 2.275),
        (p1, PAD, p1[1] - 4.875, p1[1] - 2.275),
        (p2, PAD, p2[1] + 2.275, p2[1] + 4.875),
    ]
    .map(|(pin, width, y, rear)| {
        let [a, b] = rot([pin[0] + width[0], y], turn);
        let [c, d] = rot([pin[0] + width[1], rear], turn);
        [a.min(c), a.max(c), b.min(d), b.max(d)]
    })
}

pub struct Seat {
    /// Openings in the plate, in the order to join them.
    pub cuts: Vec<M>,
    /// Room round the body and the pins under the plate.
    pub socket: M,
    /// The peg of the switch.
    pub peg: M,
}

/// Room round the body and the pins of a switch under the plate.
pub fn socket(x: f64, y: f64, turn: i32, lift: f64) -> M {
    let mut parts: Vec<_> = rects(turn)
        .iter()
        .enumerate()
        .map(|(i, &[a, end, b, rear])| {
            let (z, top) = if i < 2 { (-3.4, -1.6) } else { (-2.5, -2.2) };
            block(x + a, x + end, y + b, y + rear, z + lift, top + lift)
        })
        .collect();
    for pin in switch::PINS {
        let [a, b] = rot(pin, turn);
        parts.push(cyl(x + a, y + b, 1.45, -1.7 + lift, -0.35 + lift));
        parts.push(cyl(x + a, y + b, 0.45, -3.0, 0.));
    }
    union(&parts)
}

/// The seat of a switch that stands `lift` higher than the others.
pub fn seat(case: &Case, key: &Key, lift: f64) -> Seat {
    let ([x, y], turn, w) = (key.stem, key.turn, case.width);
    let edge = |e| key.edges.contains(e);
    let mut cuts = vec![
        block(
            (x - 7.125).max(3.008),
            (x + 7.125).min(w - 3.008),
            (y - 7.125).max(3.008),
            (y + 7.125).min(D - 3.008),
            0.,
            5.,
        ),
        // Room below the plate for the two catches, which lie across the pins.
        if turn % 180 != 0 {
            block(x - 7.5, x + 7.5, y - 3.5, y + 3.5, 0., 1.1)
        } else {
            block(x - 3.5, x + 3.5, y - 7.5, y + 7.5, 0., 1.1)
        },
        cyl(x, y, 2.70, -2., 0.),
    ];
    // Open the throat inward below the butt seat, leaving the neck face solid.
    if edge('l') && x < 11. {
        cuts.push(block(1.0, 3.80, y - 7.135, y + 7.135, 0.0, 0.42));
    }
    if edge('r') && w - x < 11. {
        cuts.push(block(w - 3.80, w - 1., y - 7.135, y + 7.135, 0.0, 0.42));
    }
    if edge('b') {
        cuts.push(block(x - 7.135, x + 7.135, D - 3.80, D - 1.0, 0.0, 0.42));
    }
    if edge('f') && y < 15. {
        cuts.push(block(x - 7.135, x + 7.135, 1.0, 3.80, 0.0, 0.42));
    }
    let [a, b] = switch::PINS;
    for pin in [b, a] {
        let [a, b] = rot(pin, turn);
        cuts.push(cyl(x + a, y + b, 1.70, -2., 0.));
    }
    if edge('b') && turn == 270 {
        // A pin bore points to the rear wall. Open it to the tray edge instead of a 0.33 mm fin.
        cuts.push(block(x - 1.70, x + 1.70, y + 5.9, D, -2., 0.));
    }
    if lift > 0. {
        cuts.push(block(x - 9.2, x + 9.2, y - 9.2, y + 9.2, -2., -1.6 + lift));
    }
    Seat {
        cuts,
        socket: socket(x, y, turn, lift),
        peg: switch::peg().translate(x, y, 0.),
    }
}

/// The usual place of the foot under a socket: the middle of the body.
pub fn spot(key: &Key) -> [f64; 2] {
    let [a, b, ..] = rects(key.turn);
    [
        key.stem[0] + (a[0].min(b[0]) + a[1].max(b[1])) / 2.,
        key.stem[1] + (a[2].min(b[2]) + a[3].max(b[3])) / 2.,
    ]
}

/// A cross-shaped post on the floor, up to `top`.
pub fn post(case: &Case, x: f64, y: f64, top: f64) -> M {
    let z = case.frame.floor(y) + 0.50;
    &block(x - 2.4, x + 2.4, y - 0.6, y + 0.6, z, top)
        + &block(x - 0.6, x + 0.6, y - 1.7, y + 1.7, z, top)
}

/// The post that carries the socket of a switch.
pub fn foot(case: &Case, at: [f64; 2], lift: f64) -> M {
    post(case, at[0], at[1], -3.77 + lift)
}

pub struct Stabiliser {
    /// Openings in the plate, in the order to join them.
    pub cuts: Vec<M>,
    /// The bought part.
    pub part: M,
    /// Supports on the floor.
    pub feet: M,
}

fn placed(q: M, y: f64, rear: bool) -> M {
    let q = if rear { q } else { q.mirror([0., 1., 0.]) };
    q.translate(0., y, 0.)
}

/// Opening for the stabiliser. Only its housings and the legs of the wire pass the lid.
fn opening(at: [f64; 2], y: f64, rear: bool) -> M {
    let c = BEHIND + 0.45;
    let mut q = vec![block(
        at[0] - 0.8,
        at[1] + 0.8,
        c + 6.51,
        c + 8.11,
        -9.,
        LID + 0.10,
    )];
    for x in at {
        q.push(block(x - 3.25, x + 3.25, c - 3.45, c + 3.45, -9., 9.));
        q.push(block(x - 1.8, x + 1.8, c + 3., c + 8., -9., 9.));
        q.push(block(x - 3.80, x + 3.80, c - 3.95, c + 3.95, -9., LID));
        q.push(block(x - 1.8, x + 1.8, c, c + 9.16, -9., LID + 0.15));
    }
    placed(union(&q), y, rear)
}

/// Bars beside each slider, 0.15 below the flanges. The bottom of the stroke rests on them.
fn supports(case: &Case, at: [f64; 2], y: f64, rear: bool) -> M {
    let c = BEHIND + 0.45;
    let z = case.frame.floor(y) + 0.4;
    let q: Vec<_> = at
        .into_iter()
        .flat_map(|x| [x - 3.40, x + 2.35])
        .map(|a| block(a, a + 1.05, c - 3.10, c + 3.20, z, LID - 1.15))
        .collect();
    placed(union(&q), y, rear)
}

/// The stabiliser of a wide key, none for the others. The thin walls beside it are cleared from the switch
/// to the stem, but at most `webs` in x.
pub fn stabiliser(case: &Case, key: &Key, webs: f64) -> Option<Stabiliser> {
    let at = key.stabiliser?;
    let ([x, y], rear) = (key.stem, key.wire_rear());
    let side: f64 = if rear { 1. } else { -1. };
    let [[a, b], [u, v]] = switch::PINS.map(|p| rot(p, key.turn));
    let far = at[usize::from(u > 0.)];
    let stem = if (far - x).abs() > webs {
        x + webs.copysign(u)
    } else {
        far
    };
    let span = |p: f64, q: f64| (p.min(q), p.max(q));
    // Merge thin walls between the switch, its pins, the housings and the wire.
    let (y0, y1) = span(y + side * 7.0, y + side * 8.0);
    let (x0, x1) = span(x + u, stem - 3.7_f64.copysign(u));
    let (y2, y3) = span(y + b, y + side * 7.1);
    Some(Stabiliser {
        cuts: vec![
            opening(at, y, rear),
            block(x - 8.4, x + 8.4, y0, y1, -9., LID + 0.10),
            block(x0, x1, y + v - 1.2, y + v + 1.2, -2., 0.),
            block(x + a - 1.7, x + a + 1.7, y2, y3, -2., 0.),
        ],
        part: union(&stab(at, y, rear, switch::SEAT)),
        feet: supports(case, at, y, rear),
    })
}

/// Fills of the plate under a cover, along its case edges. None for a key.
pub fn under_cover(case: &Case, key: &Key) -> Vec<M> {
    let mut fills = vec![];
    if !key.cover() {
        return fills;
    }
    let (w, x, y) = (case.width, key.start, key.y - U / 2.);
    let end = x + key.span * U;
    let (z, top) = (0.42, 4.25);
    let edge = |e| key.edges.contains(e);
    if edge('f') {
        fills.push(block(x.max(2.05), (w - 2.05).min(end), 2.05, 3.05, z, top));
    }
    let (front, rear) = (y.max(2.05), (y + U).min(D - 2.05));
    if edge('r') {
        fills.push(block(w - 3.05, w - 2.05, front, rear, z, top));
    }
    if edge('l') {
        fills.push(block(2.05, 3.05, front, rear, z, top));
    }
    if edge('b') {
        let (x, end) = (x.max(2.05), end.min(w - 2.05));
        fills.push(block(x, end, D - 3.05, D - 2.05, z, top));
    }
    fills
}
