//! What a board without cells changes in the case: USB sockets that the case holds, ribs that carry the board evenly,
//! and nuts over a closed floor.
use super::*;
use crate::{
    Wired,
    board::foot::{
        jack::{self, AXIS, MOUTH},
        round::{self, BODY, NOSE},
    },
};
use keyboard::{cyl, fasteners};

/// Air between the board and its stops.
const AIR: f64 = 0.30;
/// Air under the round jack.
const UNDER: f64 = 0.15;
/// Half the thickness of a rib.
const RIB: f64 = 0.5;
/// Rows of domes from the front; the posts of the rear one stand a little before their domes.
const ROWS: [f64; 5] = [0.5 * U, 1.5 * U, 2.5 * U, 3.5 * U, 4.5 * U - 1.2];
/// The stops beside the tongue of a socket, from its middle, and how far they reach along the board.
const STOP: P = [jack::TONGUE + AIR, jack::TONGUE + AIR + 3.];
/// The board lies on a seat on each side of a socket, free of its joints.
const SEAT: f64 = 5.25;

/// A USB-C socket under the board.
pub(super) fn socket(x: f64) -> M {
    let z = BOARD_LOW;
    let [half, high, deep] = jack::SHELL;
    let shell = port(x, z - AXIS, 2. * half, high, MOUTH - deep, MOUTH, 1.5);
    let tails = block(
        x - 3.5,
        x + 3.5,
        MOUTH - jack::DEEP,
        MOUTH - deep,
        z - 0.3,
        z,
    );
    let legs = jack::LEGS.map(|[a, y, _, d]| {
        let d = d / 2.;
        block(
            x + a - 0.3,
            x + a + 0.3,
            MOUTH - y - d,
            MOUTH - y + d,
            z - 0.5,
            BOARD_TOP,
        )
    });
    &(&shell + &tails) + &union(&legs)
}

/// The way of a plug and the room of the socket in the rear wall.
pub(super) fn opening(x: f64) -> M {
    let axis = BOARD_LOW - AXIS;
    let behind = |half: f64, z: f64, top: f64| {
        block(
            x - half,
            x + half,
            90.,
            93.65,
            BOARD_LOW + z,
            BOARD_LOW + top,
        )
    };
    union(&[
        port(x, axis, 10.36, 4.22, 91.5, Y + 3., 1.72),
        // The shell, and the tongue of the board over it.
        behind(SEAT, -jack::SHELL[1] - 0.45, 0.),
        behind(STOP[0], -0.1, BOARD + 0.1),
    ])
}

/// The round jack for the other half, under the board.
pub(crate) fn link(x: f64) -> M {
    let (z, [w, high, deep]) = (BOARD_LOW, BODY);
    let (end, x0) = (round::MOUTH - NOSE[1], x + round::SIDE);
    let body = block(x0 - w / 2., x0 + w / 2., end - deep, end, z - high, z);
    let nose = along(x, NOSE[0], end - 0.01, round::MOUTH);
    let hole = along(x, 3.6, end - 9., round::MOUTH + 1.);
    &(&body + &nose) - &hole
}
/// A rod on its axis, from and to in y.
fn along(x: f64, d: f64, y: f64, y2: f64) -> M {
    let rod = M::cylinder(y2 - y, d / 2., d / 2., 96, false);
    rod.rotate(-90., 0., 0.)
        .translate(x, y, BOARD_LOW - round::AXIS)
}
/// Its hole in the rear wall, and its room in the floor and behind the wall.
pub(super) fn round_opening(x: f64) -> M {
    let (z, [w, high, deep]) = (BOARD_LOW, BODY);
    let (end, x0) = (round::MOUTH - NOSE[1], x + round::SIDE);
    let half = w / 2. + AIR;
    let room = block(
        x0 - half,
        x0 + half,
        end - deep - AIR,
        end + AIR,
        z - high - UNDER,
        z + 0.1,
    );
    // Its contacts stand out at the sides, flat on the board.
    let leads = block(
        x0 - LEADS,
        x0 + LEADS,
        end - deep - AIR,
        end + AIR,
        z - 0.8,
        z + 0.1,
    );
    &(&along(x, NOSE[0] + 0.8, 91.5, Y + 3.) + &room) + &leads
}
/// Half the width over its contacts and their solder, with air.
const LEADS: f64 = 4.85;
/// A rib before the end of the jack takes the push of a plug. It is low enough for the board to swing in over it.
fn tail(x: f64) -> M {
    let (y, x) = (round::MOUTH - NOSE[1] - BODY[2] - AIR, x + round::SIDE);
    block(x - 3., x + 3., y - 2.5, y, -20., BOARD_LOW - 2.0)
}
/// A collar between the shoulder of the jack and the rear wall takes the pull. The hole for the nose goes through it.
fn collar(x: f64) -> M {
    let (y, x) = (round::MOUTH - NOSE[1] + AIR, x + round::SIDE);
    block(x - 4.5, x + 4.5, y, 94., -20., BOARD_LOW - 0.1)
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
    out.extend([tail(design.link), collar(design.link)]);
    // The seats of the round jack begin beside its contacts.
    let link = (
        design.link,
        [LEADS + round::SIDE.abs() + 0.1, BODY[0] / 2. + 5.],
        0.,
    );
    let computer = design.computer.map(|x| (x, STOP, 0.9));
    for (x, stop, seat) in computer.into_iter().chain([link]) {
        for s in [-1., 1.] {
            let side = |a: f64, b: f64, y: f64, y2: f64, top: f64| {
                let (a, b) = (x + s * a, x + s * b);
                block(a.min(b), a.max(b), y, y2, -20., top)
            };
            let high = BOARD_TOP - 0.1;
            out.extend([
                side(stop[0] - seat, stop[1], 86., 92.5, BOARD_LOW),
                // Against a pull at the cable and a push from the side.
                side(stop[0], stop[1], crate::board::REAR + AIR, 94., high),
                // Against the push of a plug, at the front edge of the board.
                side(2., 6., 1.5, crate::board::EDGE - AIR, high),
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
