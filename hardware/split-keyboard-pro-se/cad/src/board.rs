//! Locations on the Pro boards. The left service port faces the split.
use crate::places::*;
#[path = "../../../keyboard-se/board.rs"]
mod shared;
pub use shared::*;
pub const MX: bool = true;
pub const SOCKET: &str = keyboard_pro::board::SOCKET.0;
pub const PLACED: &str = keyboard_pro::board::SOCKET.1;
pub const TITLES: [&str; 3] = [
    "Split Keyboard Pro SE, left half",
    "Split Keyboard Pro SE, right half",
    "Solid Keyboard Pro SE",
];
pub const CPU: [P; 3] = [[86., 12.4], [148., 12.4], [USB[SOLID], 12.4]];
/// Middle of the BOOT button from the processor, and whether its leads run from front to rear.
pub const BUTTON_AT: [(P, bool); 3] = [([4., 9.5], true), ([0.5, 10.5], false), ([2., 9.], true)];
pub const MOVED: [&[(&str, P)]; 2] = [
    &[
        ("R6", [131.0, 43.]),
        ("R7", [131., 42.]),
        ("R22", [130., 58.5]),
        ("D94", [130., 61.]),
        ("R26", [86., 4.25]),
    ],
    &[
        ("R26", [148., 4.25]),
        ("U5", [147.6, 75.]),
        ("U7", [141., 75.]),
        ("R6", [137., 75.3]),
        ("R7", [137., 74.2]),
        ("R22", [152., 75.2]),
        ("D91", [5.9, 66.3]),
        ("R20", [17.9, 77.55]),
    ],
];
pub fn route(r: usize) -> &'static [P] {
    match r {
        0 => &[
            [124.8, 52.],
            [115.4, 52.],
            [111.4, 48.],
            [111.4, 44.4],
            [108.2, 41.2],
            [108.2, 33.6],
            [110.2, 31.6],
            [111.6, 31.6],
            [112.2, 31.],
            [112.2, 26.2],
            [107.6, 21.6],
            [104., 21.6],
            [98., 15.6],
            [98., 15.],
            [96.65, 13.65],
            [92.5, 13.65],
        ],
        _ => &[
            [147.6, 72.5],
            [147.6, 68.7],
            [149.6, 66.7],
            [149.6, 65.0],
            [157.2, 57.4],
            [157.2, 46.2],
            [157.7, 45.7],
            [157.7, 35.9],
            [156.3, 34.5],
            [156.3, 32.2],
            [159.7, 28.8],
            [159.7, 15.3],
            [158.05, 13.65],
            [154.5, 13.65],
        ],
    }
}
pub fn input(r: usize, sign: f64, by: f64, pad: &impl Fn(&str, &str) -> P, line: &mut Vec<P>) {
    let lane = route(r)[0][0] + offset(r) + sign * by;
    let [x, y] = line[1];
    if r == 0 {
        let [x, y] = line[0];
        line[1] = [x - 1.1, y];
        return;
    }
    if sign < 0. {
        // Match D+ before the pair passes between the switch pads.
        line.extend([
            [146.24 + offset(r), 84.595],
            [146.24 + offset(r), 84.495],
            [lane, 83.295],
        ]);
    } else {
        line.push([lane, y - (lane - x).abs()]);
    }

    let (a, b) = if sign < 0. { ("4", "3") } else { ("6", "1") };
    let (a, b) = (pad("U5", a), pad("U5", b));
    line.extend([
        [lane, a[1] + 1.8],
        [a[0], a[1] + 1.01],
        a,
        b,
        [b[0], b[1] - 0.58],
    ]);
}
