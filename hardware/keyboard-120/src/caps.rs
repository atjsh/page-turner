//! The caps in the look of the Air keyboards: skirt, shoulder, crown with a cylindrical dish. At an edge of the case
//! the skirt reaches lower as a lip. The middle of a cap is at the origin.
pub mod wire;
use crate::{key, stack::*};
use cad::*;
use keyboard::{U, keys::Key};
use wire::{RAIL, Wire};

/// Sag of the dish on wide caps. The guide needs the height beside the middle.
const WIDE_SAG: f64 = 0.4;
/// Height of the crown over the shoulder.
const CROWN: f64 = 2.5;
/// Top of the neck of the case, inside the skirts: 0.24 over the lower edge of the lips, 0.35 under the shoulder of
/// a pressed cap.
pub const NECK_TOP: f64 = 3.86 - 0.05;
/// Outside of the neck from the edge of the keys, and its thickness where a key stands behind it.
pub const APRON: f64 = 1.825;
pub const WALL: f64 = 0.7;
/// Thickness of a lip.
const EDGE_SKIN: f64 = 0.75;
/// Half depth of a skirt and its wall.
const HALF: f64 = 9.0;
const SKIN: f64 = 1.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Cap {
    pub units: f64,
    /// Edges of the case it lies at, of "bflr".
    pub edges: String,
    /// The guide from the middle of the cap.
    pub guide: f64,
    pub space: bool,
    /// A bar on F and J.
    pub bar: bool,
    pub wire: Option<Wire>,
    /// Blades of the deck beside the dome that keep a Space bar from tilting to front and rear.
    pub blades: Vec<f64>,
}
impl Cap {
    /// `guide` and `blades` as in the case.
    pub fn of(k: &Key, guide: f64, blades: &[f64]) -> Self {
        let space = k.name == "Space";
        let blades = blades.iter().filter(|_| space);
        Self {
            units: k.span,
            edges: k.edges.clone(),
            guide: guide - k.x,
            space,
            bar: k.cap == "1u-bar",
            wire: Wire::of(k.span),
            blades: blades.map(|b| b - k.x).collect(),
        }
    }
    pub fn half(&self) -> f64 {
        self.units * U / 2. - 0.525
    }
    fn at(&self, edge: char) -> bool {
        self.edges.contains(edge)
    }
}

/// The highest edge of a cap.
pub fn top(f: &Fit) -> f64 {
    f.over() - key::rise(key::CORNERS) + ROOF + SAG
}
pub fn shoulder(f: &Fit) -> f64 {
    top(f) - CROWN
}

/// Skirt and shoulder as they are seen, also for the blank blocks: `x0` to `x1` and `y0` to `y1`.
fn skirt(x: [f64; 2], y: [f64; 2], edges: &str, low: f64, high: f64) -> M {
    let corner = |r: f64, big: f64| {
        ["rb", "lb", "lf", "rf"].map(|p| {
            if p.chars().all(|c| edges.contains(c)) {
                big
            } else {
                r
            }
        })
    };
    let ring = |i: f64, r: f64, big: f64, z: f64| {
        let ring = rr(x[0] + i, x[1] - i, y[0] + i, y[1] - i, corner(r, big));
        (ring, z)
    };
    loft(&[
        ring(0.10, 0.5, 2.2, low),
        ring(0., 0.6, 2.3, low + 0.12),
        ring(0., 0.6, 2.3, high - 0.30),
        ring(0.09, 0.6, 2.2, high - 0.09),
        ring(0.30, 0.6, 2.0, high),
    ])
}
/// The same with its lips.
pub fn lipped(x: [f64; 2], y: [f64; 2], edges: &str, low: f64, high: f64) -> M {
    let long = skirt(x, y, edges, low - LIP, high);
    let (far, up) = (999., low + 0.3);
    let strips = edges.chars().map(|e| match e {
        'f' => block(-far, far, y[0], y[0] + EDGE_SKIN, -9., up),
        'b' => block(-far, far, y[1] - EDGE_SKIN, y[1], -9., up),
        'l' => block(x[0], x[0] + EDGE_SKIN, -far, far, -9., up),
        _ => block(x[1] - EDGE_SKIN, x[1], -far, far, -9., up),
    });
    &skirt(x, y, edges, low, high) + &(&long ^ &union(&strips.collect::<Vec<_>>()))
}

pub fn build(c: &Cap, f: &Fit) -> M {
    let (h, top, ledge) = (c.half(), top(f), shoulder(f));
    let skirt = lipped([-h, h], [-HALF, HALF], &c.edges, f.skirt(), ledge);
    let ring = |i: f64, r: f64, z: f64| (rr(-h + i, h - i, -HALF + i, HALF - i, [r; 4]), ledge + z);
    let mut crown = loft(&[
        ring(1.4, 2.6, -0.01),
        ring(1.7, 2.3, 0.09),
        ring(1.91, 2.09, 0.30),
        ring(2., 2., 0.6),
        ring(2.12, 1.88, 2.05),
        ring(2.2, 1.8, 2.3),
        ring(2.42, 1.58, 2.45),
        ring(2.7, 1.3, 2.5),
    ]);
    let sag = if c.units > 1. { WIDE_SAG } else { SAG };
    let surface = |z: f64| key::dish(h - 2.15, sag, z).translate(0., 0., -sag);
    if !c.space {
        crown.cut(&surface(top));
    }
    // The room inside follows the roof.
    let mut room = prism(
        &rect(2. * h - 6., 2. * HALF - 6., 0., 0., 0.8),
        0.,
        top - ROOF,
    );
    if c.space {
        room = room.trim_by_plane([0., 0., -1.], -f.over());
    } else {
        room.cut(&surface(top - ROOF));
    }
    let under = rect(2. * (h - SKIN), 2. * (HALF - SKIN), 0., 0., 0.8);
    let hollow = &room + &prism(&under, 0., ledge - 0.95);
    let mut q = &(&skirt + &crown) - &hollow;
    // An arch in the sides between two keys, over the head of a screw and for a key puller.
    for (side, s) in [('l', -1.), ('r', 1.)] {
        if !c.at(side) {
            let (a, b): (f64, f64) = (s * (h - SKIN - 0.1), s * (h + 1.));
            let (up, roof) = (f.skirt() + 1.2, f.skirt() + 2.);
            let arch = [
                [-2.6, 0.],
                [2.6, 0.],
                [2.6, up],
                [1.8, roof],
                [-1.8, roof],
                [-2.6, up],
            ];
            let arch = along_y(&arch, a.min(b), a.max(b)).rotate(0., 0., -90.);
            q.cut(&arch.mirror([0., 1., 0.]));
        }
    }
    let up = NECK_TOP + STROKE + 0.35;
    for e in c.edges.chars() {
        q.cut(&neck(c, e, up));
        for lip in lip_ends(c, e) {
            q.cut(&prism(&C::from_simple_polygon(&lip), 0., up));
        }
    }
    let solid = (&skirt + &crown).simplify(0.0001);
    let mut inner = inside(c, f, &hollow);
    if let (Some(w), true) = (c.wire, c.space) {
        // The bar runs through the sleeve, from below, and the lugs of the deck get room in the roof.
        let ([y, z], [lug, _], r) = (w.bar(true), wire::lug(true), w.r() + 0.1);
        inner.cut(&block(
            c.guide - 7.5,
            c.guide + 7.5,
            y - r + 0.08,
            y + r,
            -9.,
            z,
        ));
        for x in [-w.half, w.half] {
            let (low, high) = (f.over() - 0.2, f.over() + 0.34);
            q.cut(&block(x - 1.95, x + 1.95, lug - 0.9, lug + 0.9, low, high));
        }
    }
    if let Some(w) = c.wire {
        let clips = wire::clips(c, &w, f);
        q.cut(&clips.way);
        inner.cut(&clips.way);
        inner.cut(&clips.bend);
        inner.add(&clips.solid);
    }
    q.add(&(&inner ^ &solid));
    // Legs and hooks hang out of the skirt.
    q.add(&inner.trim_by_plane([0., 0., -1.], -(ledge - 0.9)));
    if c.bar {
        let z = top - SAG;
        q.add(&block(-2.45, 2.45, -5., -4.35, z - 0.1, z + 0.42));
    }
    q.simplify(0.0005)
}

/// Room for the neck of the case behind the lip at the edge `e`.
fn neck(c: &Cap, e: char, up: f64) -> M {
    let h = c.half();
    let ends = |half: f64, low: char, high: char| {
        let end = |e: char| half + if c.at(e) { -SKIN } else { 1. };
        (-end(low), end(high))
    };
    // At the rear the teeth of the base reach further in.
    let deep = if e == 'b' { 4.4 } else { 3.3 };
    let across = |half: f64, s: f64| {
        let (a, b) = (s * (half - EDGE_SKIN), s * (half - deep));
        (a.min(b), a.max(b))
    };
    let s = if "fl".contains(e) { -1. } else { 1. };
    if "fb".contains(e) {
        let ((l, r), (y, y2)) = (ends(h, 'l', 'r'), across(HALF, s));
        block(l, r, y, y2, 0., up)
    } else {
        let ((l, r), (x, x2)) = (ends(HALF, 'f', 'b'), across(h, s));
        block(x, x2, l, r, 0., up)
    }
}
/// A key that turns a little in its guide comes nearest to the neck with the ends of its lip, so the lip gets
/// thinner there. Gives what is cut from it.
fn lip_ends(c: &Cap, e: char) -> Vec<Vec<[f64; 2]>> {
    let lying = "fb".contains(e);
    let (wide, side) = if lying {
        (c.half(), HALF)
    } else {
        (HALF, c.half())
    };
    let k = if "fl".contains(e) { -1. } else { 1. };
    let ends = if lying {
        [('l', -1.), ('r', 1.)]
    } else {
        [('f', -1.), ('b', 1.)]
    };
    let free = ends.into_iter().filter(|(next, _)| !c.at(*next));
    free.map(|(_, s)| {
        let a = EDGE_SKIN;
        let p = [
            [wide - 5., a],
            [wide + 0.1, a - 0.15],
            [wide + 0.1, a + 0.1],
            [wide - 5., a + 0.1],
        ];
        let place = |[u, v]: [f64; 2]| {
            if lying {
                [s * u, k * (side - v)]
            } else {
                [k * (side - v), s * u]
            }
        };
        let mut p = p.map(place).to_vec();
        if s * k * if lying { 1. } else { -1. } > 0. {
            p.reverse();
        }
        p
    })
    .collect()
}

/// Sleeve with its legs and hooks, ribs and rails.
fn inside(c: &Cap, f: &Fit, hollow: &M) -> M {
    let (h, top, ledge) = (c.half(), top(f), shoulder(f));
    let mut inner = key::inside(f, top).translate(c.guide, 0., 0.);
    for e in c.edges.chars() {
        // The wire of a Space bar runs close behind this wall, so it stays thicker. The wall at the rear belongs to the
        // base, which may stand closer.
        let s = match e {
            _ if c.space => key::SLEEVE - 0.25,
            'b' => key::SLEEVE - 0.50,
            _ => key::SLEEVE - 0.30,
        };
        let up = f.skirt() + 9.;
        inner.cut(&match e {
            'f' => block(-99., 99., -9., -s, 0., up),
            'b' => block(-99., 99., s, 9., 0., up),
            'l' if c.guide - s < -h + 3. => block(-h, c.guide - s, -9., 9., 0., up),
            'r' if c.guide + s > h - 3. => block(c.guide + s, h, -9., 9., 0., up),
            _ => continue,
        });
    }
    let sided = c.units == key::SIDED;
    if c.units > 1. {
        // Ribs carry the roof beside the guide.
        let side = if sided { 9.2 } else { 6.5 };
        let mut rib = &block(-h + 2.5, h - 2.5, -0.5, 0.5, ledge - 0.95, top)
            - &block(c.guide - side, c.guide + side, -9., 9., 0., top);
        if let Some(w) = c.wire {
            rib = &rib
                - &union(&[-w.half, w.half].map(|x| block(x - 3.1, x + 3.1, -9., 9., 0., 30.)));
        }
        inner.add(&(&rib ^ hollow).trim_by_plane([0., 0., 1.], f.guide() + 1.6));
    }
    for &b in &c.blades {
        inner.cut(&block(b - 2.6, b + 2.6, -0.9, 0.9, 0., f.over()));
        for (y, y2) in [(-1.8, -0.9), (0.9, 1.8)] {
            inner.add(&block(b - 2.3, b + 2.3, y, y2, f.skirt(), top));
        }
    }
    // Two rails beside each lug of the wire, or beside the outer walls of a key without one, keep the cap from
    // turning about its guide.
    let rails = match c.wire {
        Some(w) => Some(([w.half - RAIL[0], w.half - RAIL[1]], wire::lug(c.space))),
        None if sided => Some(([key::SLEEVE + 0.4, key::SLEEVE + 1.5], [0., key::SIDES])),
        None => None,
    };
    if let Some(([a, b], [y, half])) = rails {
        // Without a wire a key leans more: the rails end higher over the deck.
        let low = f.skirt() + if c.wire.is_none() { 1.2 } else { 0. };
        for (x, x2) in [(-b, -a), (a, b)] {
            for t in [-1., 1.] {
                let (p, q) = (y + t * (half + 0.3), y + t * (half + 1.2));
                inner.add(&block(x, x2, p.min(q), p.max(q), low, top));
            }
        }
    }
    inner
}
