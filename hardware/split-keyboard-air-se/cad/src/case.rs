//! The case of one half: the deck of the Air with its switches, wires and blank blocks, and a base that carries the
//! small board at its rear wall. The deck hooks into the rear of the base and turns down, three screws from below
//! close it.
use crate::{places::*, plan};
use cad::{M, Parts, Shape as _, block, loft, rr, switch, union};
use keyboard::{
    Case, D, U,
    covers::shell as block_shell,
    cyl,
    fasteners::{ACROSS, hook, nut},
    keys::Key,
    seats::{self, LID},
    shell::{self, NECK, lands, lip, pan, plate, relief, wall},
};

/// Screw M1.6 x 6 pan head: length below the head, and the head.
pub const LENGTH: f64 = 6.0;
const HEAD: [f64; 2] = [1.60, 0.82];
/// Deck under a nut.
const SHELF: f64 = 1.10;
/// Height of the slot of a nut.
const SLOT: f64 = 1.65;
/// Air over the jack and over the board under what holds them down.
pub const HOLD: f64 = 0.25;
/// Air before and behind the round jack and the board.
pub const PUSH: f64 = 0.15;
/// Opening of the USB port round its shell.
pub const OPENING: [f64; 2] = [9.80, 4.10];
/// Round hole for a plug of the cable between the halves.
const LINK_HOLE: f64 = 2.90;

pub struct Half {
    pub case: Case,
    pub deck: M,
    pub base: M,
    /// Bought parts and the board, by name, in the key frame.
    pub parts: Parts,
}

/// Plain block inside a blank.
fn foot(key: &Key) -> M {
    let (w, h) = (key.span * U, U);
    let has = |c: char| key.edges.contains(c);
    // Behind the neck at the edges of the case, else with the outside of the block.
    let d = |c: char| if has(c) { 2.05 } else { 0.525 };
    let (a, b, c, e) = (d('l'), w - d('r'), d('f'), h - d('b'));
    let t = 1.11;
    // Stays clear of the seat in the base, as the plate does.
    let out = rr(a, b, c, e, [0.60; 4]);
    let low = |c: char, v: f64| if has(c) { 2.92 } else { v };
    let under = rr(
        low('l', a),
        w - low('r', w - b),
        low('f', c),
        h - low('b', h - e),
        [0.60; 4],
    );
    let hollow = |edge: f64| {
        let d = |c: char, v: f64| if has(c) { edge } else { v + t };
        let (l, r) = (d('l', a), w - d('r', w - b));
        rr(l, r, d('f', c), h - d('b', h - e), [0.30; 4])
    };
    let solid = &loft(&[(&out, NECK), (&out, 8.0)]) + &loft(&[(&under, 0.), (&under, 1.1)]);
    // A narrow block is solid.
    if w < 9. {
        return solid;
    }
    let (high, low) = (hollow(3.05), hollow(3.92));
    &(&solid - &loft(&[(&high, SHELF), (&high, 7.95)]))
        - &loft(&[(&low, -1.), (&low, SHELF + 0.01)])
}
/// A blank block: the look of the sliding cover of the Air, one piece with the deck and open below.
pub fn blank(key: &Key) -> M {
    let q = &block_shell(key.span, &key.edges) + &foot(key);
    q.translate(key.start, key.y - U / 2., 0.)
}

/// Bearing face of the head of a case screw: 1.5 over the bottom, or higher where the nut needs the thread.
pub fn bearing(case: &Case, y: f64) -> f64 {
    (bottom(case, y) + 1.50).max(SHELF + SLOT + 0.30 - LENGTH)
}
/// A case screw from below and its nut.
fn bolt(case: &Case, [x, y, turn]: [f64; 3]) -> [M; 2] {
    let z = bearing(case, y);
    let [r, h] = HEAD;
    let cross = &block(-1.1, 1.1, -0.2, 0.2, -1., -0.3) + &block(-0.2, 0.2, -1.1, 1.1, -1., -0.3);
    let head = &cyl(0., 0., r, -h, 0.) - &cross;
    let screw = &head + &cyl(0., 0., 0.8, -0.1, LENGTH);
    let nut = nut(3.2, 1.30)
        .rotate(0., 0., turn)
        .translate(x, y, SHELF + 0.10);
    [screw.translate(x, y, z), nut]
}
/// The block of the deck that holds a nut, and its room. Under a key it is `open`: the nut goes in from above.
fn nest([x, y, turn]: [f64; 3], open: bool) -> [M; 2] {
    let top = SHELF + SLOT + 0.95;
    let step = ACROSS / (2. * 3f64.sqrt());
    // Tied to the walls in front and behind, not at the way of the nut.
    let mut body = cyl(0., 0., 3.0, -1.6, top);
    if !open {
        body.add(&block(-3.9, 0.6, -3.9, 3.9, 0., top));
    }
    let (low, high) = (SHELF, SHELF + SLOT);
    let mut room = block(-step, 6., -ACROSS / 2., ACROSS / 2., low, high);
    room.add(&nut(ACROSS, SLOT).hull().translate(0., 0., low));
    room.add(&cyl(0., 0., 1.0, -3., 4.2));
    if open {
        room.add(&block(3.2, 8.2, -2.2, 2.2, low, 9.));
    }
    [body, room].map(|q| q.rotate(0., 0., turn).translate(x, y, 0.))
}

struct Deck {
    plate: M,
    socket: M,
    peg: M,
    stab: M,
    feet: M,
}

/// The plate of the Air without the recesses of its cells, and what stands under its switches.
fn deck(case: &Case, r: usize) -> Deck {
    let w = case.width;
    let mut holes = vec![];
    let (mut sockets, mut pegs, mut stabs, mut feet) = (vec![], vec![], vec![], vec![]);
    for key in real(r) {
        let ([_, y], id) = (key.stem, key.id.as_str());
        let s = seats::seat(case, key, lift(key));
        holes.extend(s.cuts);
        if let (Some(at), Some(s)) = (key.stabiliser, seats::stabiliser(case, key, f64::INFINITY)) {
            holes.extend(s.cuts);
            stabs.push(s.part);
            feet.push(s.feet);
            // Here the wire holders reach the openings of B, right Shift and Fn.
            let near: &[f64] = match id {
                "L44" => &at[1..],
                "R27" => &at,
                _ => &[],
            };
            let side = if key.wire_rear() { 1. } else { -1. };
            let (a, b): (f64, f64) = (y + side * 10., y + side * 11.15);
            for u in near {
                holes.push(block(u - 1.8, u + 1.8, a.min(b), a.max(b), -9., LID + 0.15));
            }
        }
        sockets.push(s.socket);
        pegs.push(s.peg);
        let [x, y] = plan::foot(key);
        feet.push(seats::foot(case, [x, y], lift(key)));
    }
    // Trunk channels where the wires of the Air approach the underside: y and x from, to.
    let channels: [&[[f64; 3]]; 2] = [
        &[[U, 4.6, 103.0], [38.1, 129., w - 4.6]],
        &[
            [U, 52., w - 4.6],
            [38.1, 4.6, 12.],
            [38.1, 74., 113.],
            [57.15, 108., w - 38.],
        ],
    ];
    for &[y, x, end] in channels[r].iter().chain(&[[76.2, 4.6, w - 4.6]]) {
        let mut q = block(x, end, y - 1.05, y + 1.05, -2., 0.0);
        if y < 70. {
            // Leave room for the wires between rows.
            q.cut(&block(0., w, y + 0.05, y + 2., -0.12, 1.));
            if r == 1 {
                let from = if y == U { 62. } else { 0. };
                q.cut(&block(from, w, y + 0.05, y + 2., -0.70, 1.));
            } else if y == U {
                q.cut(&block(33., 74.8, y + 0.05, y + 2., -0.4, 1.));
            }
        }
        if r == 1 && y == U {
            // Keep the Option pin beside the wire channel.
            q.cut(&cyl(124.7875, 15.715, 2.73, -2., 1.));
        }
        holes.push(q);
    }
    // Remove isolated ends of the under-seat cut at the two rear corners.
    holes.push(block(1.0, 3.8, D - 3.8, D - 1.0, 0.0, 0.42));
    if r == 1 {
        holes.push(block(w - 3.8, w - 1.0, D - 3.8, D - 1.0, 0.0, 0.42));
        // Heat clearance at the free solder tab of 7.
        holes.push(block(13.40, 14.70, 78.90, 82.55, -2., -1.35));
        // No fin between the blank block beside it and its raised seat.
        holes.push(block(14.2, 14.70, 75.0, 94.0, -2., -1.35));
    }
    // The plate under a blank block goes, its foot stands there.
    for key in blanks(r) {
        let (x, y) = (key.start, key.y - U / 2.);
        let hole = rr(
            x + 0.8,
            x + key.span * U - 0.8,
            y + 0.8,
            y + U - 0.8,
            [1.0; 4],
        );
        holes.push(loft(&[(&hole, -3.), (&hole, 5.)]));
        // Below the keys no rim is left of it.
        holes.push(block(x, x + key.span * U, y, y + U, -3., 0.));
    }
    Deck {
        plate: plate(case, &holes, &[]),
        socket: union(&sockets),
        peg: union(&pegs),
        stab: union(&stabs),
        feet: union(&feet),
    }
}

/// A block of the floor frame in the key frame.
fn level(case: &Case, [a, b, c, d]: plan::Rect, z: f64, top: f64) -> M {
    case.frame.from_floor(&block(a, b, c, d, z, top))
}

/// Posts of the deck over the two ends of the board, clear of parts and wires: from the inner end, from the rear, half
/// their width and depth. Without them a push on a plug lifts that end.
const POSTS: [[[f64; 4]; 2]; 2] = [
    [[46.7, 21.5, 1.5, 1.5], [14.9, 26.5, 1.0, 1.0]],
    [[48.75, 20.75, 1.2, 0.8], [4.2, 25.8, 0.9, 0.9]],
];

/// What hangs from the deck and keeps the jack and the board down.
fn holds(case: &Case, r: usize) -> M {
    let (x, m) = (LINK[r], mouth());
    let over = level(
        case,
        [x - 1.5, x + 1.5, m - TAIL + 2.0, m - SHOULDER - 2.5],
        TOP + LINK_HIGH + HOLD,
        20.,
    );
    let mut all = vec![];
    if r == 0 {
        // Under the plate beside the last key.
        all.push(&over ^ &block(0., case.width, 0., D, -20., -1.0));
    } else {
        // A beam from wall to wall of the blank block above it.
        all.push(&over ^ &block(0., case.width, 0., D, -20., 0.5));
        all.push(block(x - 1.5, x + 1.5, 77.2, 92.0, 0., 3.0));
    }
    for [u, far, wide, deep] in POSTS[r] {
        let (x, y) = (inward(r, u), m - far);
        let plan = [x - wide, x + wide, y - deep, y + deep];
        let post = level(case, plan, TOP + HOLD, 20.);
        all.push(&post ^ &block(0., case.width, 0., D, -20., -1.0));
    }
    union(&all)
}

fn top(case: &Case, r: usize, plate: M) -> M {
    let mut q = plate;
    q.cut(&relief(case, 0.40));
    // A strip between a groove and the opening beside it is removed together with the groove.
    let strips: &[[f64; 4]] = [&[[31.5, 35.3, 37.9, 38.4]] as &[_], &[]][r];
    q.cut(&shell::grooves(real(r), strips, |key, _| {
        if key.id == "L34" { 0.305 } else { shell::AIR }
    }));
    q.add(&wall(case));
    q.add(&union(&blanks(r).map(blank).collect::<Vec<_>>()));
    for &at in SCREWS[r] {
        let on = |k: &&Key| {
            (k.start..k.start + k.span * U).contains(&at[0]) && (k.y - at[1]).abs() < U / 2.
        };
        let [body, room] = nest(at, real(r).any(|k| on(&k)));
        // Inside the seat in the base.
        q.add(&(&body ^ &block(2.95, case.width - 2.95, 2.95, 99., -2., 9.)));
        q.cut(&room);
    }
    for &x in HOOKS[r] {
        q.add(&toe(x));
    }
    q.add(&holds(case, r));
    q
}

/// A toe of the deck, under the ledge of the base.
pub fn toe(x: f64) -> M {
    let [toe, _] = hook(x);
    // Pulling Tab loads the first left toe. Keep its full width.
    if x == HOOKS[0][0] {
        return toe;
    }
    &toe ^ &block(x - TOE, x + TOE, 80., 99., -20., 9.)
}

/// A cylinder along y in the floor frame.
fn along(x: f64, z: f64, radius: f64, from: f64, to: f64) -> M {
    let q = M::cylinder(to - from, radius, radius, 96, false);
    q.rotate(-90., 0., 0.).translate(x, from, z)
}

/// Places under the board that carry it: under the jack, under the port, and away from the wire holes.
pub fn rests(r: usize) -> Vec<plan::Rect> {
    let m = mouth();
    let x = LINK[r];
    let mut out = vec![[x - 3.0, x + 3.0, m - TAIL, m - 2.2]];
    if r == 1 {
        out.push([PORT - 4.0, PORT + 4.0, m - 8.0, m - EAR - 0.2]);
    }
    let far = FRONT;
    out.push(rect(r, [INNER + 0.3, INNER + 3.3], [far - 5.0, far - 8.0]));
    let wide = INNER + BAND[r];
    out.push(rect(r, [wide - 3.3, wide - 0.3], [far - 5.0, far - 8.0]));
    let wide = INNER + FIELD[r];
    out.push(rect(r, [wide - 11.3, wide - 8.7], [EDGE + 3.5, EDGE + 0.5]));
    out
}

/// Ribs that stop the board: two in front of it, one of them before the jack, and a corner behind its outer end. Plugs
/// push the board against the first and turn it into the corner.
fn ribs(r: usize) -> [plan::Rect; 4] {
    let end = INNER + BAND[r];
    let before = |u: f64, edge: f64| {
        let far = edge + PUSH;
        rect(r, [u, u + 8.0], [far + 1.6, far])
    };
    let near = BEHIND - PUSH;
    [
        // On the left under the service port, where the board reaches farther.
        [before(3.6, FRONT + TONGUE), before(INNER + 4.0, FRONT)][r],
        before(end - 14.0, FRONT),
        rect(r, [end - 4.0, end + PUSH + 1.6], [near, near - 1.6]),
        rect(
            r,
            [end + PUSH, end + PUSH + 1.6],
            [BEHIND + 4.0, near - 1.6],
        ),
    ]
}

fn base(case: &Case, r: usize, feet: &M) -> M {
    let frame = &case.frame;
    let w = case.width;
    let m = mouth();
    let mut q = pan(case, &[]);
    q.add(&lip(case));
    // The wall is thicker round the nose of the jack: its shoulder pulls on it.
    let x = LINK[r];
    q.add(&level(
        case,
        [x - 4.05, x + 4.05, m - SHOULDER + PUSH, m - 0.4],
        0.5,
        LINK_Z + 3.7,
    ));
    q.cut(&frame.from_floor(&along(x, LINK_Z, LINK_HOLE, m - 4., m + 3.)));
    // The nose comes in from above at an angle.
    let lean = along(0., 0., LINK_HOLE + 0.25, -4., 0.1).rotate(-18., 0., 0.);
    q.cut(&frame.from_floor(&lean.translate(x, m - 1.1, LINK_Z)));
    if r == 1 {
        let [a, b] = OPENING;
        let hole = cad::port(PORT, PORT_HIGH, a, b, m - 3., m + 3., 1.60);
        q.cut(&frame.from_floor(&hole));
    }
    let [front, rear]: [&[f64]; 2] = match r {
        0 => [&[38.1, 76.2, 114.3], &[19.7, 57.15, 95.25]],
        _ => [&[19.0, 64.0, 119.1], &[52.4, 90.5, 109.5, 157.0]],
    };
    for land in lands(case, front, rear) {
        q.add(&land);
    }
    q.add(feet);
    // Back the ring pocket through the centre for a finger press. Step down only under the board.
    let [rx, ry] = RING[r];
    let radius = RING_RADIUS + 4.;
    let mut backing =
        M::cylinder([1.9, 2.3][r] - 0.8, radius, radius, 128, false).translate(rx, ry, 0.8);
    backing.cut(&block(0., w, 0., 28., 0., 4.));
    let [a, b, front, rear] = rect(r, [0., INNER + BAND[r] + 2.], [FRONT + 2.5, 0.]);
    backing.cut(&block(a, b, front, rear, LOW - 0.30, 4.));
    q.add(&frame.from_floor(&backing));
    if r == 1 {
        // Fill the enclosed corner between the R03 foot and the curved backing.
        q.add(&level(case, [59.9, 60.2, 79.9, 80.2], 0.8, 2.3));
    }
    // The board lies on rests and stops at the ribs round it.
    for rest in rests(r) {
        q.add(&level(case, rest, 0.5, LOW));
    }
    for rib in ribs(r) {
        q.add(&level(case, rib, 0.5, TOP - 0.4));
    }
    // Room for the ends of the wires under the board.
    let wide = INNER + FIELD[r];
    q.cut(&level(
        case,
        rect(r, [wide - 8.4, wide], [EDGE + 16.5, EDGE + 0.8]),
        0.6,
        2.,
    ));
    let floor = |y: f64| frame.floor(y) + 0.6;
    for &[x, y, _] in SCREWS[r] {
        q.add(&cyl(x, y, 3.10, floor(y), -1.65));
    }
    for &x in HOOKS[r] {
        q.add(&hook(x)[1]);
    }
    // The place of the magnet ring.
    let (deep, a) = (frame.pocket, RING_RADIUS);
    let ring = &M::cylinder(1. + deep, a, a, 256, false).translate(0., 0., -1.)
        + &M::cylinder(0.30, a + 0.30, a, 256, false).translate(0., 0., -0.10);
    q.cut(&frame.local(&ring.translate(rx, ry, 0.)));
    for &[x, y, _] in SCREWS[r] {
        let z = bearing(case, y);
        q.cut(&cyl(x, y, 1.95, z - 9., z));
        q.cut(&cyl(x, y, 0.95, z - 1., 2.));
    }
    // Rounded outside last: nothing stands out of it.
    &q ^ &shell::outer(case)
}

pub fn half(r: usize) -> Half {
    let case = case(r);
    let Deck {
        plate,
        socket,
        peg,
        stab,
        feet,
    } = deck(&case, r);
    let base = base(&case, r, &feet);
    let deck = top(&case, r, plate);
    let bolts = SCREWS[r].iter().map(|&at| bolt(&case, at));
    let (screws, nuts): (Vec<M>, Vec<M>) = bolts.map(|[a, b]| (a, b)).unzip();
    let bodies = |turned: fn(&Key) -> M| union(&real(r).map(turned).collect::<Vec<_>>());
    let frame = &case.frame;
    let parts = [
        ("board", frame.from_floor(&plan::board(r))),
        ("electronics", frame.from_floor(&plan::parts(r))),
        ("switches", bodies(housing)),
        ("sockets", socket),
        ("pegs", peg),
        ("stabilisers", stab),
        ("screws", union(&screws)),
        ("nuts", union(&nuts)),
    ];
    let parts = parts.map(|(name, q)| (name.to_owned(), q)).into();
    Half {
        case,
        deck,
        base,
        parts,
    }
}
fn housing(k: &Key) -> M {
    switch::housing(k.turn.into()).translate(k.stem[0], k.stem[1], lift(k))
}
