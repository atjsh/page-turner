//! What a board without cells changes in the case: USB sockets that the case holds, ribs that carry the board evenly,
//! and nuts over a closed floor.
use super::*;
use crate::{
    Wired,
    board::{
        EDGE, REAR,
        foot::{
            jack::{self, AXIS, MOUTH},
            round::{self, BODY, NOSE},
        },
    },
};
use keyboard::{cyl, fasteners};
use keyboard_pro::grip;

/// Air between the board and its stops.
const AIR: f64 = 0.30;
/// Air under the round jack.
const UNDER: f64 = 0.15;
/// Half the thickness of a rib.
const RIB: f64 = 0.5;
/// Rows of domes from the front; the ribs of the rear one stand a little before their domes.
const ROWS: [f64; 5] = [0.5 * U, 1.5 * U, 2.5 * U, 3.5 * U, 4.5 * U - 1.2];
/// The stops beside the tongue of a socket, from its middle, and how far they reach along the board.
const STOP: P = [jack::TONGUE + AIR, jack::TONGUE + AIR + 3.];
/// Half the room of the shell of a socket. The board lies on a seat on each side of it, free of its joints.
const SHELL: f64 = 5.25;
/// The opening for the round jack.
const HOLE: f64 = 2.93;
/// Half the width over the contacts of the round jack and their solder, with air.
const LEADS: f64 = 4.85;
/// Wall that stays whole round every opening.
const RIM: f64 = 0.80;

/// A USB-C socket under the board with its mouth at y.
pub(super) fn socket(x: f64, mouth: f64) -> M {
    let z = BOARD_LOW;
    let [half, high, deep] = jack::SHELL;
    let shell = port(x, z - AXIS, 2. * half, high, mouth - deep, mouth, 1.5);
    let end = mouth - jack::DEEP;
    let tails = block(x - 3.5, x + 3.5, end, mouth - deep, z - 0.3, z);
    let legs = jack::LEGS.map(|[a, y, _, d]| {
        let (x, y, d) = (x + a, mouth - y, d / 2.);
        block(x - 0.3, x + 0.3, y - d, y + d, z - 0.5, BOARD_TOP)
    });
    &(&shell + &tails) + &union(&legs)
}

/// The round jack for the other half, under the board.
pub(crate) fn link(x: f64) -> M {
    let (z, [w, high, deep]) = (BOARD_LOW, BODY);
    let (end, x0) = (round::MOUTH - NOSE[1], x + round::SIDE);
    let body = block(x0 - w / 2., x0 + w / 2., end - deep, end, z - high, z);
    let nose = along(x, NOSE[0] / 2., end - 0.01, round::MOUTH);
    let hole = along(x, 1.8, end - 9., round::MOUTH + 1.);
    &(&body + &nose) - &hole
}
/// A rod on its axis, from and to in y.
fn along(x: f64, r: f64, y: f64, y2: f64) -> M {
    let rod = M::cylinder(y2 - y, r, r, 96, false);
    rod.rotate(-90., 0., 0.)
        .translate(x, y, BOARD_LOW - round::AXIS)
}

/// What the sockets need behind the wall and over the floor.
pub(super) fn rooms(design: &Wired) -> M {
    let z = BOARD_LOW;
    let mut all = vec![];
    let shell = -jack::SHELL[1] - 0.45;
    if let Some(x) = design.computer {
        let end = jack::END + AIR;
        let (half, tongue) = (SHELL, STOP[0]);
        // Also through the rib of the rear row, for the way in.
        all.push(block(x - half, x + half, 83.5, end, z + shell, z + 0.01));
        let (low, high) = (z - 0.1, BOARD_TOP + 0.1);
        all.push(block(x - tongue, x + tongue, 90., end, low, high));
    }
    if let Some(x) = design.service {
        let (y, end) = (jack::INSIDE - jack::DEEP - AIR, jack::INSIDE + AIR);
        all.push(block(x - SHELL, x + SHELL, y, end, z + shell, z + 0.1));
    }
    if let Some(x) = design.link {
        let (end, x0) = (round::MOUTH - NOSE[1] + AIR, x + round::SIDE);
        // Sideways its nose meets the wall first.
        let (tail, half) = (
            end - BODY[2] - 2. * AIR,
            BODY[0] / 2. + HOLE - NOSE[0] / 2. + 0.05,
        );
        let low = z - BODY[1] - UNDER;
        all.push(block(x0 - half, x0 + half, tail, end, low, z + 0.1));
        // Its contacts stand out at the sides, flat on the board.
        all.push(block(x - LEADS, x + LEADS, tail, end, z - 0.8, z + 0.1));
    }
    union(&all)
}

fn usb(x: f64, grow: f64, y: f64, y2: f64) -> M {
    let (w, h) = (10.36 + 2. * grow, 4.22 + 2. * grow);
    port(x, BOARD_LOW - AXIS, w, h, y, y2, 1.72 + grow)
}
/// The openings of the rear wall. That for the computer has the seat for a thick grip of all wired keyboards; the wall
/// round the jack is plain.
pub(super) fn openings(design: &Wired) -> M {
    let (mut all, end) = (vec![], Y + 3.);
    if let Some(x) = design.computer {
        all.push(usb(x, 0., 91.5, end));
        all.push(grip::usb(x, BOARD_LOW - AXIS, grip::USB_FACE));
    }
    all.extend(design.link.map(|x| along(x, HOLE, 91.5, end)));
    union(&all)
}

/// A rib before the end of the jack takes the push of a plug. It is low enough for the board to swing in over it.
fn tail(x: f64) -> M {
    let (y, x) = (round::MOUTH - NOSE[1] - BODY[2] - AIR, x + round::SIDE);
    block(x - 3., x + 3., y - 2.5, y, -20., BOARD_LOW - 2.3)
}

/// A post for a screw reaches through the board up to here, so that there is enough of it over the nut.
pub(super) const POST: f64 = BOARD_TOP + 0.35;

/// Its upper part. Over the board it stays clear of the sheet.
pub(super) fn post(site: &Site, [x, y]: P) -> M {
    let post = cyl(x, y, SLEEVE[0], -20., POST);
    let sheet = crate::cut::sheet(site.design).expect("the keys of the design");
    let near = |q: C| {
        prism(
            &q.offset(AIR + 0.05, JoinType::Miter, 2., 0),
            BOARD_TOP - 0.05,
            POST + 1.,
        )
    };
    &post - &union(&sheet.into_iter().map(near).collect::<Vec<_>>())
}

/// Ribs under the rows of domes, seats and stops for the sockets.
pub(super) fn stands(site: &Site, design: &Wired) -> Vec<M> {
    let w = site.case.width;
    let rib = |y: f64| block(1.5, w - 1.5, y - RIB, y + RIB, -20., BOARD_LOW);
    let mut out: Vec<_> = ROWS.map(rib).into();
    out.extend(design.link.map(tail));
    // The seats of the round jack begin beside its contacts.
    let beside = [LEADS + AIR, BODY[0] / 2. + 5.];
    let link = design.link.map(|x| (x, beside, 0.));
    let computer = design.computer.map(|x| (x, STOP, 0.6));
    for (x, stop, seat) in computer.into_iter().chain(link) {
        for s in [-1., 1.] {
            let side = |a: f64, b: f64, y: f64, y2: f64, top: f64| {
                let (a, b) = (x + s * a, x + s * b);
                block(a.min(b), a.max(b), y, y2, -20., top)
            };
            let high = BOARD_TOP - 0.1;
            // Lower beside the round jack, whose nose goes into its hole before the board is down.
            let edge = high - if seat > 0. { 0. } else { 0.6 };
            out.extend([
                side(stop[0] - seat, stop[1], 86., 92.5, BOARD_LOW),
                // Against a pull at the cable and a push from the side.
                side(stop[0], stop[1], REAR + AIR, 94., edge),
                // Against the push of a plug, at the front edge of the board.
                side(2., 6., 1.5, EDGE - AIR, high),
            ]);
        }
    }
    out
}

/// Room for a nut, put in from the side under the board.
pub(super) fn slot([x, y]: P, low: f64) -> M {
    let nut = fasteners::nut(3.62, 1.5).hull();
    let slot =
        &block(-1.0, 6., -1.81, 1.81, low - 0.1, low + 1.4) + &nut.translate(0., 0., low - 0.1);
    slot.translate(x, y, 0.)
}

/// How well the base carries the board under each dome: the share of the foot of the dome that lies on it, and how far
/// the nearest support is from its middle.
pub(crate) fn support(u: &Unit) {
    let at = &u.base ^ &block(-9., 999., -9., 120., BOARD_LOW - 0.15, BOARD_LOW - 0.02);
    let seat = C::from_polygons(&at.project());
    let mut all: Vec<_> = u
        .site
        .real()
        .map(|k| {
            let [x, y] = u.site.design.dome(k);
            let disc = |r: f64| C::circle(r, 72).translate(x, y);
            let share = (&seat ^ &disc(5.)).area() / disc(5.).area();
            let near = (0..60)
                .map(|i| 0.1 + 0.1 * f64::from(i))
                .find(|r| (&seat ^ &disc(*r)).area() > 1e-4);
            (near.unwrap_or(9.), share, k.id.clone())
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let text = all
        .iter()
        .take(5)
        .map(|(d, s, n)| format!("{n} {d:.1} mm {:.0} %", s * 100.));
    println!(
        "  least support under a dome: {}",
        text.collect::<Vec<_>>().join(", ")
    );
}

/// Every opening is one clean shape in a whole wall, and thick grips seat over the desk.
pub(crate) fn ports(u: &Unit) -> Vec<String> {
    let (mut out, case) = (vec![], &u.base + &u.deck);
    let Some(design) = u.site.design.wired() else {
        return out;
    };
    let desk = |q: &M| {
        let low = |p: [f64; 3]| crate::desk(u.site.case.frame.level(p.into()), design.taper).z;
        let b = q.bounding_box().expect("a solid");
        let (a, c) = (b.min(), b.max());
        low([a[0], a[1], a[2]]).min(low([a[0], c[1], a[2]]))
    };
    let mut see = |what: String, hole: &M, rim: &M, grips: &[(f64, M)]| {
        let inside = overlap(hole, &u.base);
        let broken = (&(rim - hole) - &u.base).volume();
        if inside > TOUCH || broken > TOUCH {
            out.push(format!(
                "{what}: {inside:.3} in the opening, {broken:.3} of its rim gone"
            ));
        }
        for (size, q) in grips {
            let (gap, low) = (q.min_gap(&case, 1.), desk(q));
            println!("  {what}: grip {size} high, {gap:.3} to the case, {low:.3} over the desk");
            if gap < 0.05 || low < 0. {
                out.push(format!("{what}: a grip {size} high finds no room"));
            }
        }
    };
    if let Some(x) = design.computer {
        let (z, face) = (BOARD_LOW - AXIS, grip::USB_FACE);
        let one = |[w, h]: P| {
            let from = MOUTH + 0.11;
            let (w, h2) = (w / 2., h / 2.);
            (h, block(x - w, x + w, from, from + 35., z - h2, z + h2))
        };
        let grips = [[13., 7.], [15., 8.]].map(one);
        let hole = usb(x, 0., 92., MOUTH + 1.);
        see(
            format!("USB-C at {x}"),
            &hole,
            &usb(x, RIM, face - RIM, face),
            &grips,
        );
    }
    if let Some(x) = design.link {
        // The wall leans inwards a little below the seam.
        let face = 94.40;
        let grips = [10., 11.].map(|d| (d, along(x, d / 2., round::MOUTH, round::MOUTH + 25.)));
        let hole = along(x, HOLE, 93.5, round::MOUTH + 1.);
        see(
            format!("jack at {x}"),
            &hole,
            &along(x, HOLE + RIM, face - RIM, face),
            &grips,
        );
        // In the cold the case is shorter than the board: only the hole may hold the jack sideways.
        let side = HOLE - NOSE[0] / 2. - 0.01;
        let meets = [-side, side].map(|s| overlap(&link(x).translate(s, 0., 0.), &u.base));
        if meets.iter().any(|&v| v > TOUCH) {
            out.push(format!("jack at {x}: moved by {side:.2} it meets the base"));
        }
    }
    out
}
