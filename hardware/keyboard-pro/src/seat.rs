//! The seat of the XIAO: it lies level on feet of the floor, turns in below a lip over its USB shell, and its two
//! ends sit in trays with corners. A post of the deck reaches through a slot of the main board and keeps the front
//! end down. Flexible wires go to the main board from the open long sides.
use crate::P;
use cad::{M, block, loft, rr, union};
use keyboard::{Case, PORT_Z};

/// Underside and top of its board over the desk, as thick as it may be, and the top of its shield.
pub const Z: [f64; 3] = [1.12, 2.72, 4.72];
/// Its two ends before the rear wall, and half its width.
const ENDS: [f64; 2] = [22.475, 1.525];
const HALF: f64 = 8.89;
/// Air to the trays, to the lip and to the post.
const AIR: f64 = 0.20;
/// Middle of the post before the rear wall: in the gap of two rows, over the front edge of the shield.
const POST: f64 = 18.40;
/// Air to the ends of its slot.
const SLOT: f64 = 0.50;

/// Feet, trays and the lip, in the floor frame, `low` under the usual height.
pub fn seat([x, low]: P, f: f64) -> M {
    let mut q = vec![];
    for s in [-1., 1.] {
        let b = |a: f64, b: f64, y: f64, rear: f64| {
            block(
                x + (s * a).min(s * b),
                x + (s * a).max(s * b),
                f + y,
                f + rear,
                0.45,
                Z[0],
            )
        };
        q.push(b(2.10, 3.20, -7.1, -2.6));
        q.push(b(4.6, 6.0, -21.58, -17.58));
    }
    // The module comes in leaning, so its room is wider above.
    let room = |more: f64| {
        rr(
            x - HALF - more,
            x + HALF + more,
            f - ENDS[0] - more,
            f - ENDS[1] + more,
            [1.905 + more; 4],
        )
    };
    let room = loft(&[
        (&room(AIR), 0.),
        (&room(AIR), 2.0),
        (&room(AIR + 0.35), 2.7),
        (&room(AIR + 0.35), 9.),
    ]);
    let front = block(
        x - HALF - 2.4,
        x + HALF + 2.4,
        f - ENDS[0] - 1.6,
        f - 20.65,
        0.45,
        2.5,
    );
    let rear = block(x - HALF - 2.4, x + HALF + 2.4, f - 3.40, f - 0.9, 0.45, 2.5);
    q.push(&(&front + &rear) - &room);
    // Lip over the shell, and the wall that carries it
    let under = PORT_Z + 1.605 + AIR;
    let edge = f - ENDS[1] + AIR;
    q.push(block(
        x - 8.0,
        x + 8.0,
        f - 2.9,
        f - 0.7,
        under,
        under + 1.65,
    ));
    q.push(block(x - 9.0, x + 9.0, edge, f - 0.7, 0.45, under + 1.65));
    let seat = &union(&q)
        - &block(
            x - 5.18,
            x + 5.18,
            f - 4.,
            f,
            PORT_Z - 2.11,
            PORT_Z + 1.605 + AIR,
        );
    seat.translate(0., 0., -low)
}
/// The post of the deck, from its web down to the shield, in the slot of the board.
pub fn post(case: &Case, [from, to]: P, low: f64) -> M {
    let f = case.frame.rear();
    let q = block(
        from + SLOT,
        to - SLOT,
        f - POST - 0.75,
        f - POST + 0.75,
        Z[2] + AIR - low,
        30.,
    );
    let below = -(crate::mx::PLATE - 0.8);
    case.frame
        .from_floor(&q)
        .trim_by_plane([0., 0., -1.], below)
}
