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
pub const CPU: [P; 3] = [[86., 12.4], [66., 12.4], [17.3, 14.2]];
pub const MOVED: [&[(&str, P)]; 3] = [
    &[
        ("R6", [131.0, 43.]),
        ("R7", [131., 42.]),
        ("R22", [130., 58.5]),
        ("D94", [130., 61.]),
        ("R26", [86., 4.25]),
    ],
    &[
        ("R26", [66., 4.25]),
        ("U5", [33.8, 75.]),
        ("D91", [5.9, 66.3]),
        ("R20", [17.9, 77.55]),
    ],
    &[
        ("R26", [17.3, 5.5]),
        ("U5", [20.2, 75.]),
        ("U7", [14.5, 75.]),
        ("R6", [9.5, 75.3]),
        ("R7", [9.5, 74.2]),
        ("R22", [25., 75.2]),
    ],
];
pub fn route(r: usize) -> &'static [P] {
    match r {
        SOLID => &[
            [20.2, 72.5],
            [24., 68.7],
            [24., 60.],
            [25.8, 58.2],
            [25.8, 39.],
            [28.35, 36.45],
            [28.35, 17.],
            [26.8, 15.45],
            [23.8, 15.45],
        ],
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
            [33.8, 72.5],
            [33.8, 72.4],
            [38., 68.2],
            [39.8, 68.2],
            [41.8, 66.2],
            [44.6, 66.2],
            [44.8, 66.],
            [44.8, 63.6],
            [44.4, 63.2],
            [44.4, 58.2],
            [54.4, 48.2],
            [54.4, 45.2],
            [55., 44.6],
            [56.6, 44.6],
            [67., 34.2],
            [67., 31.8],
            [67.6, 31.2],
            [69.2, 31.2],
            [70.2, 30.2],
            [70.2, 26.4],
            [79., 17.6],
            [79., 15.],
            [77.65, 13.65],
            [72.5, 13.65],
        ],
    }
}
pub fn input(r: usize, sign: f64, by: f64, pad: &impl Fn(&str, &str) -> P, line: &mut Vec<P>) {
    let lane = route(r)[0][0] + sign * by;
    let [x, y] = line[1];
    if r == 0 {
        let [x, y] = line[0];
        line[1] = [x - 1.1, y];
        return;
    }
    line.push([lane, y - (lane - x).abs()]);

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
