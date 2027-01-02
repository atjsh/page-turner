//! USB-C socket HRO TYPE-C-31-M-12 under a board, its mouth in the rear wall. Land pattern of KiCad, as one looks at
//! the part, y to its mouth. Its place is the middle of its body.
use super::foot::{Foot, Kind, Pad};
use cad::{M, port};

pub const VALUE: &str = "TYPE-C-31-M-12";
/// y of its mouth, where the one of the XIAO ends too.
pub const MOUTH: f64 = 94.55;
/// Face of the case under the grip of a plug.
pub const FACE: f64 = MOUTH - 0.19;
/// From its place to its mouth.
pub const MIDDLE: f64 = 3.65;
/// Its shell: width, height and length. The board carries it on its upper side.
pub const SIZE: [f64; 3] = [8.94, 3.26, 7.35];
/// Round corners of the shell.
pub const ROUND: f64 = 1.3;
/// Axis of its port under the board.
pub const SOCKET: f64 = SIZE[1] / 2.;
/// Its contacts: name and x. They are 1.45 long, those of the supply 0.6 wide and the others 0.3.
pub const CONTACTS: [(&str, f64); 12] = [
    ("A12", -3.25),
    ("A9", -2.45),
    ("B5", -1.75),
    ("A8", -1.25),
    ("B6", -0.75),
    ("A7", -0.25),
    ("A6", 0.25),
    ("B7", 0.75),
    ("A5", 1.25),
    ("B8", 1.75),
    ("A4", 2.45),
    ("A1", 3.25),
];
pub const TAIL: f64 = -4.045;
pub const LONG: f64 = 1.45;
/// Its legs: x beside the axis, then y and length of a slot. The slots are 0.6 wide with a ring of copper round them.
pub const LEG: f64 = 4.32;
pub const LEGS: [[f64; 2]; 2] = [[-3.13, 1.7], [1.05, 1.2]];
pub const SLOT: f64 = 0.6;
pub const RIM: f64 = 0.2;
/// Its two pegs: beside the axis, y, and their hole.
pub const PEGS: [f64; 3] = [2.89, -2.6, 0.65];
/// The board ends here under it, and half the width of that tongue.
pub const EDGE: f64 = MOUTH - 1.4;
pub const TONGUE: f64 = 5.6;

pub const NAME: &str = "USB_C_HRO_under";
/// y of its place on the board.
pub fn place() -> f64 {
    MOUTH - MIDDLE
}
/// Its shell under a board whose lower side is at `low`.
pub fn shell(x: f64, low: f64) -> M {
    let [w, h, long] = SIZE;
    port(x, low - SOCKET, w, h, MOUTH - long, MOUTH, ROUND)
}
pub fn width(x: f64) -> f64 {
    if x.abs() > 2. { 0.6 } else { 0.3 }
}
/// Name in the sheet of a contact that stays open.
pub fn open(n: &str) -> Option<&'static str> {
    match n {
        "A6" | "B6" => Some("D+"),
        "A7" | "B7" => Some("D-"),
        "A8" => Some("SBU1"),
        "B8" => Some("SBU2"),
        _ => None,
    }
}
/// On the underside, seen from above as all footprints of the Pro line.
pub fn socket() -> Foot {
    let contact = |(n, x): (&'static str, f64)| Pad {
        n,
        x: -x,
        y: TAIL,
        w: width(x),
        h: LONG,
        kind: Kind::Smd,
    };
    let mut pads: Vec<_> = CONTACTS.into_iter().map(contact).collect();
    for s in [-1., 1.] {
        pads.extend(LEGS.map(|[y, long]| Pad {
            n: "SH",
            x: s * LEG,
            y,
            w: SLOT + 2. * RIM,
            h: long + 2. * RIM,
            kind: Kind::Slot(SLOT, long),
        }));
        pads.push(Pad {
            n: "",
            x: s * PEGS[0],
            y: PEGS[1],
            w: PEGS[2],
            h: PEGS[2],
            kind: Kind::Bare,
        });
    }
    let half = SIZE[0] / 2.;
    Foot {
        name: NAME,
        text: "USB-C socket HRO TYPE-C-31-M-12 on the underside, mouth to the rear",
        pads,
        under: vec![[-half, half, MIDDLE - SIZE[2], MIDDLE, SIZE[1]]],
        model: Some((
            "${KIPRJMOD}/../../../library/models/USB_C_HRO.wrl".into(),
            [0., 0., -1.6],
            [0., 180., 0.],
        )),
        // At 0 its mouth is down.
        zero: &[("A5", -1.25, 4.045), ("B5", 1.75, 4.045)],
        ..Foot::default()
    }
}
