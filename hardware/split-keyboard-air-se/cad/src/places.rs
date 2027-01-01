//! Where things lie in both halves. The keys, their wires and diodes are those of the Split Keyboard Air, in its key
//! frame. The small board lies level in the base, so its places are in the floor frame: the floor is at z = 1.
use keyboard::{
    Case, Frame, PORT_Z, U,
    keys::{self, Key},
    slope,
};
use std::{path::PathBuf, sync::LazyLock};

pub type P = [f64; 2];

/// Height of the switch plane at the front above the floor frame. The Air has 6.22.
pub const DEPTH: f64 = 5.80;
/// Depth of the place for a magnet ring.
pub const POCKET: f64 = 0.50;
pub const WIDTH: [f64; 2] = [7.25, 8.75];
/// Thickness of the board and the height of its lower side.
pub const THICK: f64 = 1.60;
pub const LOW: f64 = 1.60;
pub const TOP: f64 = LOW + THICK;
/// The round jacks for the cable between the halves, as far from the inner end on both: x and the height of the axis.
pub const LINK: [f64; 2] = [130.4125, 7.70];
pub const LINK_Z: f64 = TOP + 1.85;
/// Its shoulder and its tail behind the mouth, the two sides of its body from the axis, and its height.
pub const SHOULDER: f64 = 1.90;
pub const TAIL: f64 = SHOULDER + 12.10;
pub const LINK_SIDES: [f64; 2] = [-2.95, 3.35];
pub const LINK_HIGH: f64 = 3.70;
/// The USB port of the right half: x, the height of its middle, and its mouth inside the outside of the wall.
pub const PORT: f64 = 22.00;
pub const PORT_HIGH: f64 = TOP + 1.63;
pub const SET_BACK: f64 = 0.10;
/// A second USB port on the left board, under the blank block: for the firmware only, before the board goes in. From
/// the inner end, and its mouth before the front edge.
pub const SERVICE: f64 = 8.60;
pub const PROUD: f64 = 1.30;
/// How far the board reaches before its front edge there.
pub const TONGUE: f64 = 1.00;
/// The board: two rectangles from the inner end of the case to the same front edge. The first reaches the rear edge,
/// the second is the band between the two rear rows. Their widths, where the band begins and where both end behind the
/// mouth of the jack.
pub const INNER: f64 = 2.80;
pub const FIELD: [f64; 2] = [30.00, 34.10];
pub const BAND: [f64; 2] = [45.30, 53.20];
pub const BEHIND: f64 = 17.40;
pub const FRONT: f64 = 28.80;
/// Rear edge of the board behind the mouth, and of its ear under the USB port.
pub const EDGE: f64 = 3.05;
pub const EAR: f64 = 1.40;
pub const EAR_HALF: f64 = 5.60;
/// The key whose foot passes the board, and the slot for it: half width, and how far it reaches before and behind
/// the middle of the foot.
pub const THROUGH: [&str; 2] = ["L06", "R01"];
pub const SLOT: [f64; 3] = [2.90, 3.30, 4.50];
/// Toes of the deck behind the rear row.
pub const HOOKS: [&[f64]; 2] = [&[38.10, 76.20, 123.00], &[14.30, 71.4375, 128.5875]];
/// Half the width of a toe.
pub const TOE: f64 = 2.00;
/// Case screws from below: x, y and the way its nut slides out of the deck. The last one lies under the wide space bar,
/// the others under a blank block.
pub const SCREWS: [&[[f64; 3]]; 2] = [
    &[[6.60, 6.60, 0.], [132.55, 47.625, 90.], [99.0, 6.0, 180.]],
    &[[160.0875, 6.60, 180.], [5.55, 47.625, 90.], [44.6, 6.0, 0.]],
];
/// The place for a magnet ring, as in the Air.
pub const RING: [P; 2] = [[67.725, 56.702], [86.9625, 57.702]];
pub const RING_RADIUS: f64 = 31.;

/// The keys are those of the Split Keyboard Air.
pub static KEYS: LazyLock<Vec<Key>> = LazyLock::new(|| keys::keys(table()).expect("keys.csv"));
pub fn table() -> PathBuf {
    air().join("enclosure/keys.csv")
}
pub fn air() -> PathBuf {
    root().join("../split-keyboard-air")
}
pub fn root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}
pub fn side(r: usize) -> &'static str {
    ["left", "right"][r]
}
/// Keys and blank blocks of a half, 0 is the left one.
pub fn rows(r: usize) -> impl Iterator<Item = &'static Key> {
    KEYS.iter().filter(move |k| k.id.starts_with(["L", "R"][r]))
}
pub fn real(r: usize) -> impl Iterator<Item = &'static Key> {
    rows(r).filter(|k| !k.cover())
}
pub fn blanks(r: usize) -> impl Iterator<Item = &'static Key> {
    rows(r).filter(|k| k.cover())
}
pub const FRAME: Frame = Frame {
    depth: DEPTH,
    pocket: POCKET,
};
pub fn case(r: usize) -> Case {
    Case {
        frame: FRAME,
        width: WIDTH[r] * U,
    }
}
/// How much higher a switch stands than the others, as in the Air.
pub fn lift(key: &Key) -> f64 {
    match key.id.as_str() {
        "R01" => 0.25,
        "L00" => 0.12,
        _ => 0.,
    }
}
/// The bottom of the case at y, in the key frame.
pub fn bottom(case: &Case, y: f64) -> f64 {
    case.frame.floor(y) - case.frame.pocket / slope().0
}
/// y of the outside of the rear wall at the height of the round jacks, in the floor frame: their mouth.
pub fn mouth() -> f64 {
    let (c, s) = slope();
    FRAME.rear() - (LINK_Z - PORT_Z) * s / c
}
/// x in a half of a place given from its inner end.
pub fn inward(r: usize, x: f64) -> f64 {
    if r == 0 { WIDTH[0] * U - x } else { x }
}
/// A rectangle of the floor frame, x from, x to, y from, y to, from distances to the inner end and behind the mouth.
pub fn rect(r: usize, [a, b]: [f64; 2], [far, near]: [f64; 2]) -> [f64; 4] {
    let (p, q) = (inward(r, a), inward(r, b));
    [p.min(q), p.max(q), mouth() - far, mouth() - near]
}
