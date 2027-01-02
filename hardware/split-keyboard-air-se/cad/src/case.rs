//! The case of one half: a deck with its blank blocks over the board and a base under it. The deck hooks into the
//! rear of the base and turns down with the board, three screws from below close it.
#[path = "../../../keyboard-se/grip.rs"]
#[allow(dead_code)]
pub(crate) mod grip;
use crate::{places::*, plan};
use cad::{M, Parts, Shape as _, block, loft, rr, stabiliser, switch, union};
use keyboard::{
    Case, U,
    covers::shell as block_shell,
    cyl,
    fasteners::{ACROSS, hook, nut, screw},
    keys::Key,
    seats,
    shell::{self, NECK, lands, lip, pan, plate, relief, wall},
};

/// Length of the case screw below its head, the M1.6 x 5 of all keyboards.
pub const LENGTH: f64 = 5.0;
/// Deck between board and nut. The nut sits in a shallow pocket of the floor of its slot.
pub const SHELF: f64 = 0.85;
/// Height of a nut, and of the thread that stands out of it.
pub const NUT: f64 = 1.30;
const OUT: f64 = 0.35;
/// Floor and height of the slot of a nut.
const FLOOR: f64 = 1.10;
const SLOT: f64 = 1.65;
/// Tops of the posts stay this much below the board, so that the deck closes first.
const PLAY: f64 = 0.10;
/// Air before and behind the round jack.
const PUSH: f64 = 0.15;
pub struct Half {
    pub case: Case,
    pub deck: M,
    pub base: M,
    pub posts: Vec<P>,
    /// Bought parts and the board, by name.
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
    // At the edges of the case a ledge stands on the board.
    let (high, low) = (hollow(3.05), hollow(3.92));
    &(&solid - &loft(&[(&high, FLOOR), (&high, 7.95)]))
        - &loft(&[(&low, -1.), (&low, FLOOR + 0.01)])
}
/// A blank block: the look of the sliding cover of the Air, one piece with the deck and open below.
pub fn blank(key: &Key) -> M {
    let q = &block_shell(key.span, &key.edges) + &foot(key);
    q.translate(key.start, key.y - U / 2., 0.)
}

/// Bearing face of the head of a case screw: as low as the nut allows.
pub const BEARING: f64 = SHELF + NUT + OUT - LENGTH;
/// A case screw from below and its nut, tightened.
pub fn bolt([x, y, turn]: [f64; 3]) -> [M; 2] {
    let nut = nut(3.2, NUT).rotate(0., 0., turn).translate(x, y, SHELF);
    [screw(x, y, BEARING), nut]
}
/// Room for a nut at the origin.
fn hex(across: f64, low: f64, high: f64) -> M {
    nut(across, high - low).hull().translate(0., 0., low)
}
/// The block of the deck that holds a nut, and its room. Under a key it is `open`: the nut goes in from above.
fn nest([x, y, turn]: [f64; 3], open: bool) -> [M; 2] {
    let top = FLOOR + SLOT + 0.95;
    let step = ACROSS / (2. * 3f64.sqrt());
    // Tied to the walls in front and behind, not at the way of the nut.
    let mut body = cyl(0., 0., 3.0, 0., top);
    if !open {
        body.add(&block(-3.9, 0.6, -3.9, 3.9, 0., top));
        // The floor of the slot goes on to these walls, under the way of the nut.
        body.add(&block(0., 3.9, -3.9, 3.9, 0., FLOOR));
    }
    let (low, high) = (FLOOR, FLOOR + SLOT);
    let mut room = block(-step, 6., -ACROSS / 2., ACROSS / 2., low, high);
    room.add(&hex(ACROSS, SHELF, high));
    room.add(&cyl(0., 0., 1.0, -1., 4.2));
    if open {
        room.add(&block(3.2, 8.2, -2.2, 2.2, low, 9.));
    }
    [body, room].map(|q| q.rotate(0., 0., turn).translate(x, y, 0.))
}

/// Allow for print shrinkage at the ends while keeping the two catches engaged in the deck.
fn hole(case: &Case, r: usize, key: &Key) -> Vec<M> {
    let [x, y] = key.stem;
    let more = (0.003 * (x - case.width / 2.).abs()).min(0.25);
    // At the ends a rim of 0.80 stays.
    let keep = 3.725;
    let (a, b) = (
        (x - 7.125 - more).max(keep),
        (x + 7.125 + more).min(case.width - keep),
    );
    let mut wide = block(a, b, y - 7.125, y + 7.125, -1., 5.);
    if key.turn % 180 != 0 {
        let half = 7.125 + more.min(0.05);
        for s in [-1., 1.] {
            let (p, q) = (x + s * half, x + s * 9.);
            wide.cut(&block(
                p.min(q),
                p.max(q),
                y - 2.9,
                y + 2.9,
                1.1,
                switch::SEAT,
            ));
        }
    }
    let mut cuts = seats::seat(case, key, 0.).cuts;
    if r == SOLID {
        if key.edges.contains('b') {
            cuts.push(block(a, b, 91., 96., -1., 0.42));
        }
        if key.edges.contains('f') && y < 15. {
            cuts.push(block(a, b, 0., 4., -1., 0.42));
        }
    }
    cuts.push(wide);
    cuts
}

/// Back the rear wall between the Esc socket and the first board stop.
fn rear_return(r: usize) -> P {
    if r == SOLID { [14., 23.5] } else { [23., 51.] }
}

fn deck(case: &Case, r: usize) -> M {
    let mut cuts: Vec<M> = real(r).flat_map(|k| hole(case, r, k)).collect();
    for key in real(r) {
        if let Some(s) = seats::stabiliser(case, key, f64::INFINITY) {
            cuts.extend(s.cuts);
        }
        // Here the wire holders reach the openings of B, right Shift and Fn.
        let near: &[f64] = match (key.id.as_str(), &key.stabiliser) {
            ("L44", Some(at)) => &at[1..],
            ("R27", Some(at)) => at,
            _ => &[],
        };
        let side = if key.wire_rear() { 1. } else { -1. };
        let (a, b): (f64, f64) = (key.stem[1] + side * 10., key.stem[1] + side * 11.15);
        for u in near {
            cuts.push(block(
                u - 1.8,
                u + 1.8,
                a.min(b),
                a.max(b),
                -9.,
                seats::LID + 0.15,
            ));
        }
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
        cuts.push(loft(&[(&hole, -3.), (&hole, 5.)]));
    }
    // Crossbars under the wide caps leave the switch shoulders on the original seat.
    let mut ribs = vec![];
    let mut rib = |a, b, c, d, h| ribs.push(block(a, b, c, d, 2., h));
    if r != 1 {
        rib(79., if r == SOLID { 100.25 } else { 101.7 }, 4.45, 16., 3.7);
        if r == SOLID {
            rib(4., 58., 75.65, 76.75, 2.4);
            rib(185.5, 207., 4.45, 16., 3.7);
            rib(109.5, 133., 4.45, 16., 3.3);
            rib(152.75, 176.25, 4.45, 16., 3.3);
        }
        rib(3.2, 6.3, 60., 73., 3.15);
        rib(22.3, 25.8, 60., 73., 3.15);
        rib(3.2, 12.7, 41., 54., if r == SOLID { 3.7 } else { 3.2 });
        rib(28.6, 30.2, 41., 54., 3.2);
        rib(34., 89., 40.28, 41.18, 3.50);
        rib(36.4, 39.8, 88.9, 92.8, 2.78);
        rib(18.7, 20.7, 88.9, 92.8, 2.78);
    } else {
        rib(12.3, 26., 4.45, 16., 3.7);
        rib(42., 79.3, 4.45, 16., 3.7);
        rib(93., 96.9, 4.45, 16., 3.2);
        rib(112.6, 116.5, 4.45, 16., 3.2);
    }
    let mut q = plate(case, &cuts, &ribs);
    q.cut(&relief(case, 0.40));
    // A strip between a groove and the opening beside it is removed together with the groove.
    let strips: &[[f64; 4]] = [
        &[[31.5, 35.3, 37.9, 38.4]] as &[_],
        &[],
        &[[31.5, 35.3, 37.9, 38.4], [135.9, 138.6, 19., 38.6]],
    ][r];
    q.cut(&shell::grooves(real(r), strips, |key, _| {
        if key.id == "L34" { 0.305 } else { shell::AIR }
    }));
    q.add(&wall(case));
    // Spread a pull on Space from its front clip into the ribs either side.
    if r == SOLID {
        for (x, end) in [(109.5, 134.7), (151.05, 176.25)] {
            q.add(&block(x, end, 2.8, 8., 2., 4.0));
        }
        q.add(&block(110., 175., 2.8, 3.22, 1.1, 4.5));
        q.add(&block(138.4, 147.35, 2.8, 3.55, 1.1, 4.5));
    }
    // Widen the root of the first hook under a pull on Tab.
    if r != 1 {
        q.add(&block(4., 51., 92.12, 93.20, NECK, shell::WALL_TOP));
    }
    q = q.trim_by_plane([0., 0., 1.], 0.);
    if r != 1 {
        let [a, b] = rear_return(r);
        q.add(&block(a, b, 92.2, 93.2, 0., 0.6));
        q.add(&block(a, b, 92.705, 93.505, -1.55, 0.25));
    }
    q.add(&union(&blanks(r).map(blank).collect::<Vec<_>>()));
    for &at in SCREWS[r] {
        let on = |k: &&Key| {
            (k.start..k.start + k.span * U).contains(&at[0]) && (k.y - at[1]).abs() < U / 2.
        };
        let [body, room] = if vertical(at) {
            let [x, y, angle] = at;
            // A wall of 0.80 stays to the throat of the switch.
            let tight = hex(ACROSS - 0.14, SHELF, 2.);
            [
                cyl(x, y, 2., 0., 1.),
                &(&hex(ACROSS, FLOOR, 7.) + &tight)
                    .rotate(0., 0., angle)
                    .translate(x, y, 0.)
                    + &cyl(x, y, 1., -1., 4.2),
            ]
        } else {
            nest(at, real(r).any(|k| on(&k)))
        };
        // Inside the seat in the base.
        q.add(&(&body ^ &block(2.95, case.width - 2.95, 2.95, 99., 0., 9.)));
        q.cut(&room);
    }
    for &x in HOOKS[r] {
        q.add(&toe(x));
    }
    q
}

/// A toe of the deck, through its notch in the board and under the ledge of the base.
fn toe(x: f64) -> M {
    // Only the narrow stem passes between the switches above the Esc socket.
    if x == ESC_HOOK {
        return &block(18.5, 21.2, 90.30, 91.6, -5.58, 2.2)
            + &block(x - TOE, x + TOE, 90.35, 93.05, -5.58, -4.30);
    }
    let toe = &hook(x)[0] + &block(x - TOE, x + TOE, 89.05, 90.51, -2., 1.6);
    &toe ^ &block(x - TOE, x + TOE, 80., 99., -20., 9.)
}

/// Round hole for a plug of the cable between the halves, its edge broken.
const LINK_HOLE: f64 = 2.81;
/// A cylinder along y.
pub fn along(x: f64, z: f64, radius: [f64; 2], from: f64, to: f64) -> M {
    let q = M::cylinder(to - from, radius[0], radius[1], 96, false);
    q.rotate(-90., 0., 0.).translate(x, from, z)
}

fn base(case: &Case, r: usize, posts: &[P]) -> M {
    let frame = &case.frame;
    let w = case.width;
    let bodies = plan::bodies(r);
    let mut q = pan(case, &[]);
    let mut lip = lip(case);
    if r != 0 {
        let x = USB[r];
        let half = EAR_HALF + 0.35;
        lip.cut(&block(x - half, x + half, 90., 99., -2., 1.));
        q.cut(&block(
            x - half,
            x + half,
            92.,
            EAR[r] + if r == 1 { 0.30 } else { 0.35 },
            LOW_CUT,
            1.,
        ));
        q.cut(&cad::port(x, PORT_Z, 10.36, 4.22, 91., 97., 1.72));
    }
    q.add(&lip);
    // The round jack: its shoulder pulls on the wall, its tail pushes on a rib.
    if r != SOLID {
        let x = LINK[r];
        let under = |y: f64| frame.floor(y) + 0.6;
        q.add(&block(
            x - 4.2,
            x + 4.2,
            SHOULDER + PUSH,
            94.,
            under(94.),
            plan::LOW - 0.35,
        ));
        // The rib is low, as the tail comes down in front of it. It stands beside the socket of the last key.
        let (a, b) = if r == 0 {
            (x - 1.3, x + 3.)
        } else {
            (x - 3., x + 1.3)
        };
        q.add(&block(
            a,
            b,
            TAIL - PUSH - 3.5,
            TAIL - PUSH,
            under(TAIL),
            plan::LOW - LINK_HIGH + 0.7,
        ));

        // Support the body from below and tie the rear wall into the floor.
        q.add(&block(
            x - 3.,
            x + 3.,
            TAIL + 0.5,
            94.,
            under(94.),
            plan::LOW - LINK_HIGH - 0.35,
        ));
        q.cut(&along(x, LINK_Z, [LINK_HOLE; 2], 91., 99.));
    }
    let [front, rear]: [&[f64]; 2] = match r {
        0 => [&[38.1, 76.2, 114.3], &[19.7, 57.15, 86.0]],
        SOLID => [
            &[38.1, 76.2, 114.3, 171.45, 209.55, 247.65],
            &[26., 46., 95.25, 190.5, 228.6, 276.],
        ],
        _ => [&[19.0, 64.0, 119.1], &[43.0, 80.9, 109.5, 157.0]],
    };
    for land in lands(case, front, rear) {
        q.add(&land);
    }
    let floor = |y: f64| frame.floor(y) + 0.6;
    if r == SOLID {
        // Tie the long plain wall between the Esc and 3 hooks into the floor.
        q.add(&block(24., 51., 89., 94., floor(89.), -4.));
    }
    // Under the front rows the parts come close to the floor: a post beside them has no foot.
    let g = 0.35;
    let low: Vec<&plan::Body> = bodies.iter().filter(|b| b.at[3] + g < 40.).collect();
    let columns: Vec<M> = low
        .iter()
        .map(|b| {
            block(
                b.at[0] - g,
                b.at[1] + g,
                b.at[2] - g,
                b.at[3] + g,
                -30.,
                plan::LOW,
            )
        })
        .collect();
    let columns = union(&columns);
    for &[x, y] in posts {
        let z = floor(y);
        q.add(&cyl(x, y, plan::POST, z, plan::LOW - PLAY));
        let foot =
            M::cylinder(1.6, plan::POST + 0.8, plan::POST, 32, false).translate(x, y, z + 0.3);
        if (&foot ^ &columns).is_empty() {
            q.add(&foot);
        }
    }
    for &[x, y, _] in SCREWS[r] {
        q.add(&cyl(x, y, 3.10, floor(y), plan::LOW - 0.05));
    }
    for &x in HOOKS[r] {
        if x == ESC_HOOK {
            q.add(&block(x - TOE, x + TOE, 92.02, 93.69, -3.775, -1.96));
        } else {
            q.add(&hook(x)[1]);
        }
    }
    // Under the front row the floor gives way to sockets, never below 1.0.
    let least = frame.from_floor(&block(-9., w + 9., -9., 120., 1.01 - frame.pocket, 30.));
    let room = |b: &&plan::Body| {
        let [a, c, d, e] = b.at;
        block(
            a - g,
            c + g,
            d - g,
            e + g,
            plan::LOW - b.high - g,
            plan::LOW,
        )
    };
    let rooms: Vec<M> = low.iter().map(room).collect();
    q.cut(&(&union(&rooms) ^ &least));
    // Spread a press in the pocket into the posts. Stay below the sockets at the shallow end.
    if r != SOLID {
        let [x, y] = ring(r);
        let radius = RING_RADIUS + 6.;
        let backing = M::cylinder(1.6, radius, radius, 128, false).translate(x, y, 0.75);
        q.add(
            &frame
                .from_floor(&backing)
                .trim_by_plane([0., 0., -1.], THICK + plan::SOCKET + g),
        );
        // The place of the magnet ring.
        let (deep, a) = (frame.pocket, RING_RADIUS);
        let ring = &M::cylinder(1. + deep, a, a, 256, false).translate(0., 0., -1.)
            + &M::cylinder(0.30, a + 0.30, a, 256, false).translate(0., 0., -0.10);
        q.cut(&frame.local(&ring.translate(x, y, 0.)));
    }
    for &[x, y, _] in SCREWS[r] {
        q.cut(&cyl(x, y, 1.95, BEARING - 9., BEARING));
        q.cut(&cyl(x, y, 0.95, BEARING - 1., 2.));
    }
    if r != 1 {
        // Recess for the return under the left rear hook.
        let [a, b] = rear_return(r);
        q.cut(&block(a - 0.4, b + 0.4, 92.45, 93.69, -1.9, 0.5));
    }
    // Rounded outside last: nothing stands out of it.
    let base = &q ^ &shell::outer(case);
    if r == SOLID {
        &base.trim_by_plane([0., -1., 0.], -MOUTH[r] - 0.05)
            - &grip::usb(USB[r], PORT_Z, grip::USB_FACE + 0.04)
    } else {
        let mut base = &base - &grip::jack(LINK[r], LINK_Z, 94.25);
        if r == 1 {
            base.cut(&grip::usb(USB[r], PORT_Z, grip::USB_FACE));
        }
        base
    }
}
/// Lower end of the pocket for the ear of the board in the rear wall.
const LOW_CUT: f64 = plan::LOW - 0.25;

pub fn half(r: usize) -> Half {
    let case = case(r);
    let posts = plan::posts(r);
    let base = base(&case, r, &posts);
    let deck = deck(&case, r);
    let bolts = SCREWS[r].iter().map(|&at| bolt(at));
    let (screws, nuts): (Vec<M>, Vec<M>) = bolts.map(|[a, b]| (a, b)).unzip();
    let stands = real(r).filter_map(|k| {
        let stand = stabiliser::stab(k.stabiliser?, k.stem[1], k.wire_rear(), switch::SEAT);
        Some(union(&stand))
    });
    let bodies = |turned: fn(&Key) -> M| union(&real(r).map(turned).collect::<Vec<_>>());
    let parts = [
        ("board", plan::board(r)),
        ("electronics", plan::parts(r)),
        ("switches", bodies(housing)),
        (
            "pegs",
            bodies(|k| switch::peg().translate(k.stem[0], k.stem[1], 0.)),
        ),
        ("stabilisers", union(&stands.collect::<Vec<_>>())),
        ("screws", union(&screws)),
        ("nuts", union(&nuts)),
    ];
    let parts = parts.map(|(name, q)| (name.to_owned(), q)).into();
    Half {
        case,
        deck,
        base,
        posts,
        parts,
    }
}
fn housing(k: &Key) -> M {
    switch::housing(k.turn.into()).translate(k.stem[0], k.stem[1], 0.)
}
