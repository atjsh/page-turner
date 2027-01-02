//! The case of the Split Keyboard Air. `half` draws one half with everything in it, `prints` the parts to print.
pub use crate::places::*;
use anyhow::Result;
use cad::*;
use keyboard::{
    bay::{Bay, Place, Post, bay},
    board::{self, EDGES},
    covers,
    fasteners::*,
    keys::{self, Key},
    seats::*,
    shell::*,
    xiao::{self, Side, xiao},
    *,
};
use rayon::prelude::*;
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// The middle of the place for a magnet ring in the bottom of each half.
pub const RING: [[f64; 2]; 2] = [[67.725, 56.702], [86.9625, 57.702]];
pub const RING_RADIUS: f64 = 31.;
/// The battery holders.
pub const CELLS: [[f64; 2]; 2] = [[17.61, 88.1], [60.0, 149.0775]];
/// Case screws: x, y and the way the nut slides out. Each half starts under a key and ends under a cover with a
/// sliding shoe.
pub const BOSSES: [&[[f64; 3]]; 2] = [
    &[
        [24.95, 70.82, 225.],
        [128., 69.78, 0.],
        [131.3625, 42.50, 90.],
    ],
    &[[141.90, 69.84, 315.], [6.75, 42.50, 18.]],
];
pub const HOOKS: [[f64; 3]; 2] = [[57.15, 95.25, 114.30], [23., 65., 85.725]];
/// Stops of the board on the right half: x, and whether at its rear edge.
pub const CARRIER_LANDS: [(f64, bool); 2] = [(105.0, false), (78.0, true)];
/// The raised dot in R20 tells it from L26. The shared covers have their own.
const DOT: [f64; 2] = [5.62, 52.30];

pub fn enclosure() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../enclosure")
}
pub static KEYS: LazyLock<Vec<Key>> =
    LazyLock::new(|| keys::keys(enclosure().join("keys.csv")).expect("keys.csv"));

/// The left half is 0, the right one 1.
pub fn case(r: usize) -> Case {
    Case {
        frame: Frame {
            depth: DEPTH,
            pocket: 0.50,
        },
        width: WIDTH[r] * U,
    }
}
pub fn rows(r: usize) -> impl Iterator<Item = &'static Key> {
    KEYS.iter().filter(move |k| k.id.starts_with(["L", "R"][r]))
}
/// Place of the shared board in the floor frame.
pub fn shift(r: usize) -> [f64; 2] {
    [BOARD_X[r], 0.]
}
/// x of the controller.
pub fn controller(r: usize) -> f64 {
    [PORT, case(1).width - PORT][r]
}
/// How much higher a switch stands than the others.
pub fn lift(key: &Key) -> f64 {
    match key.id.as_str() {
        "R01" => 0.25,
        "L00" => 0.12,
        _ => 0.,
    }
}

/// Place for a round magnet ring in the bottom, with a small chamfer.
pub fn pocket(case: &Case, r: usize) -> M {
    let (deep, a) = (case.frame.pocket, RING_RADIUS);
    let q = &M::cylinder(1. + deep, a, a, 256, false).translate(0., 0., -1.)
        + &M::cylinder(0.30, a + 0.30, a, 256, false).translate(0., 0., -0.10);
    case.frame.local(&q.translate(RING[r][0], RING[r][1], 0.))
}

/// Spread the load at the edge of the stand. The middle stays open and the rear steps
/// down under the carrier. On the right the band widens the existing board seat.
pub fn ring_band(case: &Case, r: usize) -> M {
    use cad::Place as _;
    let [x, y] = RING[r];
    let (outer, inner) = (RING_RADIUS + 4., RING_RADIUS - 12.);
    let disc = |radius, bottom, top| {
        M::cylinder(top - bottom, radius, radius, 128, false).translate(x, y, bottom)
    };
    let mut band = &disc(outer, 0.8, [1.9, 2.3][r]) - &disc(inner, 0., 4.);
    band.cut(&block(0., case.width, 0., 28., 0., 4.));
    band.cut(&block(0., case.width, 68.3, D, board::BOTTOM - 0.30, 4.));
    if r == 1 {
        // The carrier slides rearwards into place. Stop short of the copper under J1.
        let pad = &board::PCB.parts["J1"].pads[0];
        let rear = pad.y - pad.d / 2. - 0.8;
        // The original lands set the height. Leave the wider face just clear on insertion.
        let seat = block(68.45, 104., 75., rear, 0.9, board::BOTTOM - moves::SHORT);
        band.add(&(&seat ^ &disc(outer, 0., 3.)));
        let stop = CARRIER_LANDS[0].0;
        band.cut(&block(
            stop - 1.,
            stop + 3.,
            EDGES.front - 2.,
            EDGES.front + 0.4,
            0.,
            5.,
        ));
    }

    // C1 hangs over the board. Leave the original floor beneath it and the clipped leads.
    let [dx, dy] = shift(r);
    let cap = &board::PCB.parts["C1"];
    let [a, b, front, rear] = cap.fab[0];
    let room = cap.place(block(a - 1., b + 1., front - 1., rear + 1., 0., 5.));
    band.cut(&room.translate(dx, dy, 0.));
    for (name, part) in &board::PCB.parts {
        if name.starts_with('J') || name == "SW1" {
            continue;
        }
        for pad in part.pads.iter().filter(|p| board::used(name, p, r == 1)) {
            let radius = pad.w / 2. + 0.80;
            let (u, v) = (pad.x + dx, pad.y + dy);
            band.cut(&M::cylinder(5., radius, radius, 128, false).translate(u, v, 0.));
        }
    }
    case.frame.from_floor(&band)
}

/// Room in the deck for a holder. The front and rear edges and the edge at its positive shelf keep it in place, the
/// roof holds it down. Leads cross its back and go down behind the arc of the negative side.
fn recess(case: &Case, x: f64) -> M {
    let s = if x == CELLS[0][0] { -1. } else { 1. };
    let room = |a: f64, b: f64, y: f64, rear: f64, top: f64| {
        let (p, q) = (x + s * a, x + s * b);
        block(p.min(q), p.max(q), y, rear, -2., top)
    };
    let mut q = &room(-11.50, 13.30, 5.10, 21.50, 7.17) + &room(-12., 0., 11.55, 21.50, 7.17);
    q.add(&(&room(-12.36, 15.20, 11.55, 15.05, 8.05) + &room(-12.36, -9., 11.06, 15.54, 8.05)));
    q.add(&(&room(-5., 5., 2.50, 6., 6.06) + &cyl(x, 13.30, 10.35, -2., 6.06)));
    case.frame.low(&q)
}

struct Deck {
    plate: M,
    socket: M,
    peg: M,
    stab: M,
    feet: M,
}

fn deck(case: &Case, r: usize) -> Deck {
    let w = case.width;
    let (mut holes, mut fills) = (vec![], vec![]);
    let (mut sockets, mut pegs, mut stabs, mut feet) = (vec![], vec![], vec![], vec![]);
    for key in rows(r) {
        if key.cover() {
            fills.extend(under_cover(case, key));
            continue;
        }
        let ([x, y], id) = (key.stem, key.id.as_str());
        let s = seat(case, key, lift(key));
        holes.extend(s.cuts);
        if matches!(id, "L30" | "R37") {
            // The recess of the outer cell ends below the front catch.
            holes.push(block(x - 3.5, x + 3.5, y - 7.5, y - 7.125, -0.25, 0.5));
        }
        if let (Some(at), Some(s)) = (key.stabiliser, stabiliser(case, key, f64::INFINITY)) {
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
        // The feet under the front row of the right half stand beside the board.
        let at = match id {
            "L00" | "R08" => continue,
            "R01" => [21.75, 80.325],
            "R02" => [40.3625, 80.325],
            "R03" => [59.4125, 80.325],
            "R04" => [78.4625, 80.325],
            "R05" => [97.5125, 80.325],
            _ => spot(key),
        };
        feet.push(foot(case, at, lift(key)));
    }
    // Trunk channels only where the harness approaches the underside: y and x from, to.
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
    // The cells sit in recesses from below. Their edges keep the holders in place.
    holes.extend(CELLS[r].map(|x| recess(case, x)));
    if r == 0 {
        // The leads of the outer cell pass the catch of Option.
        holes.push(block(29.0, 31.05, 11.0, 14.3, 0., 1.1));
    }
    // Remove isolated ends of the under-seat cut at the two rear corners.
    holes.push(block(1.0, 3.8, D - 3.8, D - 1.0, 0.0, 0.42));
    if r == 1 {
        holes.push(block(w - 3.8, w - 1.0, D - 3.8, D - 1.0, 0.0, 0.42));
        // Heat clearance at the free solder tab of 7.
        holes.push(block(13.40, 14.70, 78.90, 82.55, -2., -1.35));
    }
    Deck {
        plate: plate(case, &holes, &fills),
        socket: union(&sockets),
        peg: union(&pegs),
        stab: union(&stabs),
        feet: union(&feet),
    }
}

/// The bay of the holder at x.
pub fn place(case: &Case, x: f64) -> Place {
    let [first, last] = [CELLS[0][0], CELLS[1][1]];
    Place {
        x,
        back: 0.,
        side: if x == first { -1. } else { 1. },
        screw: match x {
            _ if x == first => 29.00,
            _ if x == last => case.width - 29.00,
            _ => x - 12.76,
        },
        end: x == first || x == last,
        play: 0.,
        post: Post {
            cheek: 7.50,
            cut: [-2.19, 4.95],
            pocket: 7.20,
            open: true,
        },
    }
}

/// What holds the board of the USB-C outlet: feet on the floor and stops that hang from the deck. It enters from
/// above and slides into the rear wall.
fn outlet(case: &Case) -> [M; 2] {
    let (x, f, frame) = (PORT, case.frame.rear(), &case.frame);
    let bx = |[a, b]: [f64; 2], c: f64, d: f64, h: f64, k: f64| {
        frame.from_floor(&block(x + a, x + b, f + c, f + d, h, k))
    };
    let down = |u: [f64; 2], c: f64, d: f64, h: f64, top: f64| {
        &bx(u, c, d, h, 11.0) ^ &block(x - 10., x + 10., 68., 95., -10., top)
    };
    let (mut feet, mut stops) = (vec![], vec![]);
    for s in [-1., 1.] {
        let ab = |u: f64, v: f64| {
            let (u, v): (f64, f64) = (u * s, v * s);
            [u.min(v), u.max(v)]
        };
        let out = if s < 0. { 9.16 } else { 9.70 };
        feet.push(bx(ab(5.70, 8.25), -16.0, -3.0, 0.42, 3.525));
        feet.push(bx(ab(8.15, out), -15.0, -4.0, 0.42, 4.8));
        feet.push(bx(ab(5.55, 7.60), -1.65, -0.70, 0.50, 4.86));
        stops.push(down(ab(5.32, 7.32), -4.65, -2.65, 5.47, -0.42));
    }
    // The outer stop meets the side wall. Blend the inner one into the floor.
    let roll = cyl(0., 0., 0.85, -1., 12.).rotate(-90., 0., 0.);
    let roll = frame.from_floor(&roll.translate(x + 10.55, f - 15., 1.85));
    feet.push(&bx([9.70, 10.55], -15., -4., 0.8, 1.85) - &roll);
    // Keep the ground wire clear on the inboard side.
    stops.push(down([-7.55, -5.55], -19.35, -17.35, 3.68, -0.42));
    // Join the root to the groove roof so the first layer of this stop has support.
    stops.push(down([6.15, 7.55], -18.51, -17.35, 3.68, 0.04));
    [union(&feet), union(&stops)]
}

/// The seats of controller and outlet and the opening of the power switch.
fn rear(case: &Case, r: usize, base: &mut M, plate: &mut M) {
    base.add(&board::cheeks(case, shift(r), 3.40));
    base.cut(&board::knob_opening(case, shift(r)));
    let full = Side {
        full: true,
        outer: false,
        rear: None,
    };
    let outer = Side {
        outer: true,
        ..full
    };
    let sides = match r {
        // The wires of the left half pass one stop and the antenna the other.
        0 => [
            Side {
                rear: Some([-7.30, -4.30, -25.82, -22.82]),
                ..full
            },
            Side {
                full: false,
                ..outer
            },
        ],
        _ => [outer, full],
    };
    let [feet, stops] = xiao::seat(case, controller(r), sides);
    base.add(&feet);
    plate.add(&stops);
    if r == 1 {
        let frame = &case.frame;
        let f = frame.rear();
        // Back the seat between the two breakout wings, leaving the opening level.
        let back = block(PORT - 8.8, PORT + 8.8, f - 1.2, f - 0.6, 0.9, 8.3);
        base.add(&frame.from_floor(&back));
        base.cut(&keyboard::shell::port(frame, PORT));
        base.cut(&frame.from_floor(&usb_seat(PORT, f, PORT_Z, 0.17)));
        let [feet, stops] = outlet(case);
        base.add(&feet);
        plate.add(&stops);
    }
}

/// The joint between base and deck, with its screws and nuts.
fn meet(case: &Case, r: usize, base: &mut M, plate: &mut M, bays: &[Bay]) -> [M; 2] {
    let mut lip = lip(case);
    let mut rel = relief(case, 0.40);
    // Keep both sides of the nut arch tied to the front wall.
    for b in bays {
        rel.cut(&b.post);
    }
    plate.cut(&rel);
    // Clear the rear sockets on the left and the carrier stops on the right.
    if r == 0 {
        lip.cut(&block(7.8, 14.20, 92.73, 93.02, -1.0, 0.44));
    } else {
        for (x, _) in CARRIER_LANDS.into_iter().filter(|land| land.1) {
            lip.cut(&block(x - 0.55, x + 2.55, 92.73, 93.02, -1.0, 0.44));
        }
    }
    base.add(&lip);
    let (front, back) = match r {
        0 => ([52.0, 105.0], [52.0, 105.0]),
        _ => ([41.5, 98.0], [61.0, 98.0]),
    };
    for land in lands(case, &front, &back) {
        base.add(&land);
    }
    for b in bays {
        base.cut(&b.notch);
    }
    let (mut bolts, mut nuts) = (vec![], vec![]);
    for (i, &[x, y, turn]) in BOSSES[r].iter().enumerate() {
        let [post, nut] = saddle(case, x, y, turn);
        base.add(&post);
        let mut round = guard(if i == 0 { 2.75 } else { 4.70 }, 0.);
        if i + 1 == BOSSES[r].len() {
            // Leave the quadrant swept by the cover shoe clear above the rim.
            let near = block(0., 4., 0., 4., 2.90, 5.);
            round.cut(&if r == 1 {
                near.mirror([1., 0., 0.])
            } else {
                near
            });
        }
        boss(plate, x, y, Some(round), 0.);
        bolts.push(bolt(x, y));
        nuts.push(nut);
    }
    for x in HOOKS[r] {
        let [toe, ledge] = hook(x);
        base.add(&ledge);
        plate.add(&toe);
    }
    [union(&bolts), union(&nuts)]
}

/// What holds the shared board. On the right half two existing stops also restrain the populated USB end.
fn supports(case: &Case, r: usize, base: &mut M, plate: &mut M) {
    base.add(&board::seat(case, r == 1, shift(r)));
    plate.add(&board::stops(case, r == 1, shift(r)));
    if r == 0 {
        return;
    }
    let low = |x: f64, end: f64, y: f64, rear: f64, z: f64, top: f64| {
        case.frame.from_floor(&block(x, end, y, rear, z, top))
    };
    let (gap, land) = (0.35, 1.30);
    let (edge, bottom, top) = (EDGES.rear, board::BOTTOM, board::top());
    for (x, at_rear) in CARRIER_LANDS {
        let y = if at_rear { edge - land } else { EDGES.front };
        let (x1, y1) = (x + 2.0, y + land);
        // Bridge the narrow cleft behind each stop of the board from the fixed side.
        let end = if at_rear { edge + 0.45 } else { y1 };
        base.add(&low(x, x1, y, end, 0.48, bottom));
        let from = if at_rear { y } else { y - 0.46 };
        plate.add(&low(x, x1, from, y1.min(edge - 0.29), top + gap, 9.60));
        if at_rear {
            plate.add(&low(x, x1, edge - 3., edge - 0.29, 6.92, 10.64));
            base.add(&low(x, x1, edge + gap, 94.28, 0.44, 2.80));
        } else {
            plate.add(&low(x, x1, y - 1.46, y - 0.36, bottom - 0.07, 9.60));
        }
    }
}

/// Room in the plate for the long skirts.
fn skirts(r: usize) -> M {
    // A strip between a groove and the opening beside it is removed together with the groove.
    let strips: &[[f64; 4]] = [&[[31.5, 35.3, 37.9, 38.4]] as &[_], &[]][r];
    // V stands 1 mm from the left Space.
    let air = |key: &Key, _| if key.id == "L34" { 0.305 } else { AIR };
    grooves(rows(r), strips, air)
}

/// One half in the key frame. The deck has its spring catches lifted by the covers.
pub struct Half {
    pub base: M,
    /// The base without the place for the magnet ring, for printers that cannot bridge it.
    pub flat: M,
    pub deck: M,
    /// The deck without spring catches.
    pub bare: M,
    pub bays: [Bay; 2],
    /// Screws, nuts, sockets, pegs, stabilisers, switch, lever, button and the controller.
    pub parts: Parts,
}

/// The deck with the spring catches of the covers, `lift` at their tips.
pub fn with_hooks(r: usize, bare: &M, lift: f64, beam: f64) -> M {
    let hooks: Vec<_> = rows(r)
        .filter(|k| k.cover())
        .map(|k| covers::hook(k, lift, beam))
        .collect();
    bare + &union(&hooks)
}

pub fn half(r: usize) -> Half {
    let case = &case(r);
    let Deck {
        mut plate,
        socket,
        peg,
        stab,
        feet,
    } = deck(case, r);
    let ports = match r {
        0 => vec![PORT],
        _ => vec![PORT, controller(1)],
    };
    let mut base = pan(case, &ports);
    let bays = CELLS[r].map(|x| bay(case, &place(case, x)));
    for b in &bays {
        base = &(&base - &b.opening) + &b.stand;
        plate = &(&(&plate - &b.socket_cut) + &b.post) - &b.nut_pocket;
    }
    base.add(&feet);
    rear(case, r, &mut base, &mut plate);
    let [screw, nut] = meet(case, r, &mut base, &mut plate, &bays);
    supports(case, r, &mut base, &mut plate);
    let bare = &(&plate - &skirts(r)) + &wall(case);
    let [switch, lever] = board::power_switch(case, shift(r));
    let mut parts: Parts = [
        ("screw", screw),
        ("nut", nut),
        ("socket", socket),
        ("peg", peg),
        ("stab", stab),
        ("switch", switch),
        ("lever", lever),
        ("button", board::slider(case, shift(r))),
    ]
    .map(|(name, q)| (name.to_owned(), q))
    .into();
    parts.extend(xiao(case, controller(r)));
    let band = ring_band(case, r);
    Half {
        base: &(&base - &pocket(case, r)) + &band,
        flat: &base + &band,
        deck: with_hooks(r, &bare, 0.2, covers::BEAMS[0].1),
        bare,
        bays,
        parts,
    }
}

/// The raised dot in a cover.
pub fn dot(key: &Key) -> Option<[f64; 2]> {
    (key.id == "R20").then_some(DOT).or(covers::dot(key))
}
pub fn lid(key: &Key) -> M {
    covers::lid(key, dot(key))
}

/// The parts of one half to print by file name, where they are in the key frame. The shared ones are in
/// `keyboard::prints`.
pub fn printed(r: usize, half: &Half) -> Parts {
    let side = ["left", "right"][r];
    let mut out = Parts::new();
    let mut put = |name: String, q: M| out.insert(name, q);
    put(format!("{side}-base"), half.base.clone());
    put(format!("{side}-base-flat"), half.flat.clone());
    for (name, beam) in covers::BEAMS {
        put(
            format!("{side}-{name}"),
            with_hooks(r, &half.bare, 0., beam),
        );
    }
    // The outer doors are handed. Both inner doors use the same print.
    put(format!("{side}-door-{}", 1 + r), half.bays[r].door.clone());
    if r == 0 {
        put("left-door-2-x2".into(), half.bays[1].door.clone());
    }
    for key in rows(r).filter(|k| k.cover() && k.cap.is_empty()) {
        put(format!("cover-{}", key.id), lid(key));
    }
    out
}

/// Writes the print files, in the desk frame.
pub fn prints(folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let halves: Vec<Parts> = [0, 1]
        .into_par_iter()
        .map(|r| printed(r, &half(r)))
        .collect();
    for (r, parts) in halves.iter().enumerate() {
        let frame = case(r).frame;
        for (name, q) in parts {
            let q = frame.world(q);
            anyhow::ensure!(
                q.status().is_ok() && q.decompose().len() == 1,
                "{name} is not one closed solid"
            );
            write(folder.join(format!("{name}.stl")), &q)?;
            println!("{name:18} {:8.4} cm³", q.volume() / 1000.);
        }
    }
    Ok(())
}
