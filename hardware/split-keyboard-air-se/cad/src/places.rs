//! Where things lie in both halves, in the key frame: the board fills z -1.6 to 0, the keys stand on it.
use anyhow::Result;
use keyboard::{
    Case, Frame, U,
    keys::{self, Key},
};
use std::{path::PathBuf, sync::LazyLock};

#[path = "../../../keyboard-se/ports.rs"]
mod ports;

pub type P = [f64; 2];

/// Case over the desk at the front: from the top of the board down to the bottom.
pub const HEIGHT: f64 = 4.60;
/// Depth of the place for a magnet ring.
pub const POCKET: f64 = 0.50;
pub const WIDTH: [f64; 3] = [7.25, 8.75, 15.];
pub const SOLID: usize = 2;
/// Board between its front and rear edge, and its distance from the two ends of the case.
pub const FRONT: f64 = 2.85;
pub const REAR: f64 = 92.40;
pub const SIDE: f64 = 2.85;
pub const THICK: f64 = 1.60;
/// The board reaches this far to the rear at each port, with the mouth slightly beyond the edge.
pub const EAR: [f64; 3] = [90.60, 93.10, 93.10];
pub const EAR_HALF: f64 = 5.60;
pub const MOUTH: [f64; 3] = [EAR[0] + 1.10, EAR[1] + 1.30, 94.44];
/// Middle of a port below the top of the board.
pub const PORT_Z: f64 = -THICK - 1.63;
/// The service port stays inside the left base. The first gap after Esc is occupied by its socket.
pub const USB: [f64; 3] = [95.25, ports::HOST_X, 35.8];
/// The round jacks for the cable between the halves, as far from the inner end on both: x of the axis and its height.
pub const LINK: [f64; 2] = [130.4125, ports::LINK_X];
pub const LINK_Z: f64 = -THICK - 1.85;
/// Its rim, the shoulder and the tail of its body, the two sides of the body from the axis, and its height.
pub const RIM: f64 = 94.90;
pub const SHOULDER: f64 = RIM - 1.90;
pub const TAIL: f64 = SHOULDER - 12.10;
pub const LINK_SIDES: [f64; 2] = [-3.35, 2.95];
pub const LINK_HIGH: f64 = 3.70;
/// The shallower notch behind the socket of Esc.
pub const ESC_HOOK: f64 = 19.85;
/// Toes of the deck behind the rear row, between two keys.
pub const HOOKS: [&[f64]; 3] = [
    &[38.10, 76.20, 114.30],
    &[52.3875, 90.4875, 128.5875],
    &[
        ESC_HOOK, 57.15, 76.2, 114.3, 133.35, 152.4, 171.45, 209.55, 247.65,
    ],
];
/// Half the width of a toe and of its notch in the board.
pub const TOE: f64 = 2.50;
pub const NOTCH: f64 = 2.90;
/// First y of a notch.
pub const NOTCH_Y: f64 = 88.70;
/// Under Backspace the nut drops into the deck from above.
pub const BACKSPACE: [f64; 3] = [261.45, 68.8, 90.];
/// Closest support for the long Space, also loaded from above.
pub const SPACE: [f64; 3] = [154.25, 6.30, 90.];
pub fn vertical(at: [f64; 3]) -> bool {
    at == BACKSPACE || at == SPACE
}
/// Case screws from below: x, y and angle of the nut slot.
pub const SCREWS: [&[[f64; 3]]; 3] = [
    &[[6.60, 6.60, 0.], [132.55, 47.625, 90.], [99.0, 6.0, 180.]],
    &[[160.0875, 6.60, 180.], [5.55, 47.625, 90.], [44.6, 6.0, 0.]],
    &[
        [6.6, 6.6, 0.],
        [279.15, 6.6, 180.],
        [90., 6., 0.],
        [195.75, 6., 180.],
        [6.6, 47.625, 0.],
        BACKSPACE,
        SPACE,
    ],
];
/// Holes in the board for a case screw.
pub const SCREW_HOLE: f64 = 2.20;
/// Tooling holes of the factory.
pub const TOOLING: [&[P]; 3] = [
    &[[6.0, 56.0], [131.5, 58.0], [103.5, 5.5]],
    &[[5.5, 56.0], [161.0, 54.5], [17.5, 6.0]],
    &[[6., 56.], [280., 54.5], [16., 6.]],
];
pub const TOOL_HOLE: f64 = 1.152;
/// Radius of the pocket for the magnet ring.
pub const RING_RADIUS: f64 = 31.;

/// The keys are those of the Split Keyboard Air.
pub static KEYS: LazyLock<Vec<Key>> = LazyLock::new(|| keys::keys(table(0)).expect("keys.csv"));
static SOLID_KEYS: LazyLock<Vec<Key>> =
    LazyLock::new(|| keys::keys(table(SOLID)).expect("keys.csv"));
pub fn table(r: usize) -> PathBuf {
    root(r).join(if r == SOLID {
        "../solid-keyboard-air/enclosure/keys.csv"
    } else {
        "../split-keyboard-air/enclosure/keys.csv"
    })
}
pub fn product(r: usize) -> &'static str {
    if r == SOLID {
        "solid-keyboard-air-se"
    } else {
        "split-keyboard-air-se"
    }
}
pub fn root(r: usize) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(product(r))
}
pub fn side(r: usize) -> &'static str {
    ["left", "right", "solid"][r]
}
/// Start of the names of its prints.
pub fn prefix(r: usize) -> &'static str {
    ["left-", "right-", ""][r]
}
/// Keys and blank blocks of a half, 0 is the left one.
pub fn rows(r: usize) -> impl Iterator<Item = &'static Key> {
    let all = if r == SOLID { &SOLID_KEYS } else { &KEYS };
    all.iter()
        .filter(move |k| k.id.starts_with(["L", "R", ""][r]))
}
pub fn real(r: usize) -> impl Iterator<Item = &'static Key> {
    rows(r).filter(|k| !k.cover())
}
pub fn blanks(r: usize) -> impl Iterator<Item = &'static Key> {
    rows(r).filter(|k| k.cover())
}
pub fn case(r: usize) -> Case {
    let pocket = if r == SOLID { 0. } else { POCKET };
    Case {
        frame: Frame {
            depth: HEIGHT - pocket,
            pocket,
        },
        width: WIDTH[r] * U,
    }
}
pub fn ring(r: usize) -> P {
    [case(r).width / 2., keyboard::D / 2.]
}
/// The bottom of the case at y.
pub fn bottom(case: &Case, y: f64) -> f64 {
    case.frame.floor(y) - case.frame.pocket / keyboard::slope().0
}
/// Board reference number, key id, local row and column from zero.
pub fn matrix(r: usize) -> Result<Vec<(usize, String, usize, usize)>> {
    let all = key_table::read(&table(r))?;
    let own = all
        .iter()
        .enumerate()
        .filter(|(_, k)| real(r).any(|q| q.id == k.id));
    own.map(|(n, k)| {
        let col: usize = k.matrix_col.parse()?;
        Ok((
            n + 101,
            k.id.clone(),
            k.matrix_row.parse()?,
            if r == 1 { col - 6 } else { col },
        ))
    })
    .collect()
}
