//! Locations on the board, seen from below.
use crate::places::*;
#[path = "../../../keyboard-se/board.rs"]
mod shared;
pub use shared::*;
pub const MX: bool = true;
pub const SOCKET: &str = keyboard_pro::board::SOCKET.0;
pub const PLACED: &str = "";
pub const TITLES: [&str; 3] = ["", "", "Page Turner Pro SE"];
pub const CPU: [P; 3] = [[0., -12.6]; 3];
/// The BOOT button from the processor. It is within reach once the left keycap is off.
pub const BUTTON_AT: [(P, bool); 3] = [([8.55, 22.6], false); 3];
const PARTS: &[(&str, P)] = &[
    ("U3", [-10.35, 9.6]),
    ("C15", [-7.65, 11.4]),
    ("C16", [-7.65, 9.4]),
    ("R22", [-7.8, 13.6]),
    ("U5", [0., 9.9]),
    ("U7", [-3.6, 9.9]),
    ("R6", [-3.6, 7.75]),
    ("R7", [3.3, 9.9]),
    ("R26", [10.6, -12.]),
    ("C10", [5.6, -16.5]),
    ("C17", [5.1, -17.55]),
    // Between the sockets.
    ("TP1", [0.4, 2.]),
    ("TP2", [2.2, 2.]),
    ("TP3", [0.4, 4.]),
    ("TP4", [-1.4, 5.4]),
    ("TP5", [0.4, 5.9]),
];
pub const MOVED: [&[(&str, P)]; 2] = [PARTS; 2];
pub fn route(_: usize) -> &'static [P] {
    &[
        [0., 6.9],
        [0., -0.7],
        [7.05, -7.75],
        [7.05, -10.8],
        [6.5, -11.35],
    ]
}
pub fn input(_: usize, sign: f64, by: f64, pad: &impl Fn(&str, &str) -> P, line: &mut Vec<P>) {
    let (a, b) = if sign < 0. { ("4", "3") } else { ("6", "1") };
    let (a, b) = (pad("U5", a), pad("U5", b));
    let lane = sign * by;
    line.extend([[a[0], a[1] + 0.9], a, b]);
    // The turns of the pair are shorter for one line, which goes to its lane by a detour.
    let down = if sign < 0. { 0.25 } else { (b[0] - lane).abs() };
    line.extend([[b[0], 7.1 + down], [lane, 7.1]]);
}
