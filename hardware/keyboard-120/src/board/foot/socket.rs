//! USB-C socket G-Switch GT-USB-7040C, land pattern of its drawing. Its place is the middle of all its lands.
use super::{Foot, ours, pad, under};
use crate::P;

/// y of its mouth, where the one of the XIAO ends too.
pub const MOUTH: f64 = 94.55;
/// Middle of the rear legs before the mouth, from there to the front ones, and the middle of a leg beside the axis.
const LEGS: [f64; 3] = [3.10, 3.00, 4.895];
/// Slot of a leg and the ring of copper round it, wide so that much paste flows into the slot.
pub const SLOT: P = [0.50, 1.20];
pub const RIM: f64 = 0.50;
/// Half its width, its length, how far the mouth stands out of the body.
const SIZE: [f64; 3] = [5.0, 7.85, 1.20];
/// Height of the body under the board, and of the axis of its port.
pub const BODY: f64 = 4.66;
pub const SOCKET: f64 = 2.38;

pub fn socket() -> Foot {
    let rear = (LEGS[1] + 1.76 + 0.85 - SLOT[1] / 2. - RIM) / 2.;
    let tail = rear - LEGS[1] - 1.76;
    let [mouth, x] = [rear + LEGS[0], LEGS[2]];
    let contact = |(n, x, w)| pad(n, x, tail, w, 1.7);
    let contacts = [
        ("G", -2.75, 0.80),
        ("V", -1.52, 0.76),
        ("CC2", -0.5, 0.70),
        ("CC1", 0.5, 0.70),
        ("V", 1.52, 0.76),
        ("G", 2.75, 0.80),
    ];
    let legs = [-x, x].map(|x| [[x, rear], [x, rear - LEGS[1]]]);
    under(Foot {
        name: "GT-USB-7040C".into(),
        text: "USB-C socket G-Switch GT-USB-7040C",
        pads: contacts.map(contact).into(),
        legs: legs.into_iter().flatten().map(|p| ("G", p)).collect(),
        holes: [-3.25, 3.25].map(|x| [x, rear - 2.9, 0.95, 0.95]).into(),
        body: Some(([-SIZE[0], SIZE[0], mouth - SIZE[1], mouth - SIZE[2]], BODY)),
        label: [0., tail - 1.7],
        turn: 180,
        model: ours("GT-USB-7040C"),
        ..Foot::default()
    })
}
/// y of its place on the board.
pub fn place() -> f64 {
    MOUTH - LEGS[0] - socket().legs[0].1[1]
}
/// Its legs on the board, x from its middle.
pub fn legs() -> Vec<P> {
    let y = place();
    socket().legs.iter().map(|l| [l.1[0], l.1[1] + y]).collect()
}
