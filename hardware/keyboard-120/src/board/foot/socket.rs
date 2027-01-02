//! USB-C socket HRO TYPE-C-31-M-12, land pattern of KiCad. Its place is the middle of its body.
use super::{Foot, ours, pad, under};
use crate::P;

use keyboard_pro::board::socket::{CONTACTS, LEG, LEGS, LONG, MIDDLE, PEGS, TAIL, width};
pub use keyboard_pro::board::socket::{
    EDGE, FACE, MOUTH, RIM, SIZE, SLOT, SOCKET, TONGUE, VALUE, open, place, shell,
};

pub fn socket() -> Foot {
    let legs = [-LEG, LEG].map(|x| LEGS.map(|[y, long]| ("SH", [x, y], long)));
    let half = SIZE[0] / 2.;
    under(Foot {
        name: "USB_C_HRO".into(),
        text: "USB-C socket HRO TYPE-C-31-M-12",
        pads: CONTACTS
            .map(|(n, x)| pad(n, x, TAIL, width(x), LONG))
            .into(),
        legs: legs.into_iter().flatten().collect(),
        holes: [-PEGS[0], PEGS[0]]
            .map(|x| [x, PEGS[1], PEGS[2], PEGS[2]])
            .into(),
        body: Some(([-half, half, MIDDLE - SIZE[2], MIDDLE], SIZE[1])),
        label: [0., TAIL - 1.7],
        turn: 180,
        model: ours("USB_C_HRO"),
        ..Foot::default()
    })
}
/// Copper round a leg.
pub fn ring(long: f64) -> P {
    [SLOT, long].map(|v| v + 2. * RIM)
}
/// Its legs on the board, x from its middle, with the length of their slots.
pub fn legs() -> Vec<(P, f64)> {
    let y = place();
    let of = |l: &(_, P, f64)| ([l.1[0], l.1[1] + y], l.2);
    socket().legs.iter().map(of).collect()
}
