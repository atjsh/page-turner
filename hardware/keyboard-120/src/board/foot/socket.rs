//! USB-C socket G-Switch GT-USB-7040C, land pattern of its drawing. Its place is the middle of all its lands.
use super::{Foot, ours, pad, under};
use crate::P;

pub use keyboard_pro::board::socket::{BODY, MOUTH, RIM, SLOT, SOCKET, place};
use keyboard_pro::board::socket::{CONTACTS, LEGS, LONG, PEGS, SIZE, rear, tail};

pub fn socket() -> Foot {
    let (rear, tail) = (rear(), tail());
    let [mouth, x] = [rear + LEGS[0], LEGS[2]];
    let contact = |(n, x, w)| pad(n, x, tail, w, LONG);
    let legs = [-x, x].map(|x| [[x, rear], [x, rear - LEGS[1]]]);
    under(Foot {
        name: "GT-USB-7040C".into(),
        text: "USB-C socket G-Switch GT-USB-7040C",
        pads: CONTACTS.map(contact).into(),
        legs: legs.into_iter().flatten().map(|p| ("G", p)).collect(),
        holes: [-PEGS[0], PEGS[0]]
            .map(|x| [x, rear - PEGS[1], PEGS[2], PEGS[2]])
            .into(),
        body: Some(([-SIZE[0], SIZE[0], mouth - SIZE[1], mouth - SIZE[2]], BODY)),
        label: [0., tail - 1.7],
        turn: 180,
        model: ours("GT-USB-7040C"),
        ..Foot::default()
    })
}
/// Its legs on the board, x from its middle.
pub fn legs() -> Vec<P> {
    let y = place();
    socket().legs.iter().map(|l| [l.1[0], l.1[1] + y]).collect()
}
