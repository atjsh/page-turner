//! USB-C socket G-Switch GT-USB-7040C under a board, its mouth in the rear wall. Land pattern of its drawing, as one
//! looks at the part, y to its mouth. Its place is the middle of all its lands.
use super::foot::{Foot, Kind, Pad};
use crate::P;

/// y of its mouth, where the one of the XIAO ends too.
pub const MOUTH: f64 = 94.55;
/// Middle of the rear legs before the mouth, from there to the front ones, and the middle of a leg beside the axis.
pub const LEGS: [f64; 3] = [3.10, 3.00, 4.895];
/// Slot of a leg and the ring of copper round it, wide so that much paste flows into the slot.
pub const SLOT: P = [0.50, 1.20];
pub const RIM: f64 = 0.50;
/// Half its width, its length, how far the mouth stands out of the body.
pub const SIZE: [f64; 3] = [5.0, 7.85, 1.20];
/// Height of the body under the board, and of the axis of its port.
pub const BODY: f64 = 4.66;
pub const SOCKET: f64 = 2.38;
/// Its contacts: name, x and width. They are 1.7 long.
pub const CONTACTS: [(&str, f64, f64); 6] = [
    ("G", -2.75, 0.80),
    ("V", -1.52, 0.76),
    ("CC2", -0.5, 0.70),
    ("CC1", 0.5, 0.70),
    ("V", 1.52, 0.76),
    ("G", 2.75, 0.80),
];
pub const LONG: f64 = 1.7;
/// Its two pegs: beside the axis, before the rear legs, and their hole.
pub const PEGS: [f64; 3] = [3.25, 2.9, 0.95];

/// y of the rear legs from its place.
pub fn rear() -> f64 {
    (LEGS[1] + 1.76 + 0.85 - SLOT[1] / 2. - RIM) / 2.
}
/// y of the middle of its contacts.
pub fn tail() -> f64 {
    rear() - LEGS[1] - 1.76
}
/// y of its place on the board.
pub fn place() -> f64 {
    MOUTH - LEGS[0] - rear()
}

/// Half the width of the tongue of the board under it.
pub const TONGUE: f64 = 6.0;

pub const NAME: &str = "GT-USB-7040C_under";
/// On the underside, seen from above as all footprints of the Pro line.
pub fn socket() -> Foot {
    let (rear, tail) = (rear(), tail());
    let mouth = rear + LEGS[0];
    let contact = |(n, x, w): (&'static str, f64, f64)| Pad {
        n,
        x: -x,
        y: tail,
        w,
        h: LONG,
        kind: Kind::Smd,
    };
    let leg = |x: f64, y: f64| Pad {
        n: "G",
        x,
        y,
        w: SLOT[0] + 2. * RIM,
        h: SLOT[1] + 2. * RIM,
        kind: Kind::Slot(SLOT[0], SLOT[1]),
    };
    let peg = |x: f64| Pad {
        n: "",
        x,
        y: rear - PEGS[1],
        w: PEGS[2],
        h: PEGS[2],
        kind: Kind::Bare,
    };
    let mut pads: Vec<_> = CONTACTS.into_iter().map(contact).collect();
    for x in [-LEGS[2], LEGS[2]] {
        pads.extend([leg(x, rear), leg(x, rear - LEGS[1])]);
    }
    pads.extend([-PEGS[0], PEGS[0]].map(peg));
    Foot {
        name: NAME,
        text: "USB-C socket G-Switch GT-USB-7040C on the underside, mouth to the rear",
        pads,
        under: vec![[-SIZE[0], SIZE[0], mouth - SIZE[1], mouth - SIZE[2], BODY]],
        model: Some((
            "${KIPRJMOD}/../../../library/models/GT-USB-7040C.wrl".into(),
            [0., 0., -1.6],
            [0., 180., 0.],
        )),
        // At 0 its mouth is down: the same turn at JLCPCB as in the 120 keyboards.
        zero: &[("CC1", -0.5, 2.505), ("CC2", 0.5, 2.505)],
        ..Foot::default()
    }
}
