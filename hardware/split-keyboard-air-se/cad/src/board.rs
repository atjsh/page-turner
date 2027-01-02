use crate::places::*;
#[path = "../../../keyboard-se/board.rs"]
mod shared;
pub use shared::*;
/// Hot-swap socket soldered by hand, without paste or placement.
pub const SOCKET: &str = "CPG135001S30";
/// Middle of the processor.
pub const CPU: [P; 3] = [[88.5, 14.2], [146., 14.2], [USB[SOLID] - 2., 14.2]];
/// Middle of the BOOT button from the processor, and whether its leads run from front to rear.
pub const BUTTON_AT: [(P, bool); 3] = [
    ([-12.75, 5.5], true),
    ([-4.5, 11.], false),
    ([-4.5, 10.5], false),
];
/// Places of the parts of the ports, between the sockets.
pub const MOVED: [&[(&str, P)]; 2] = [
    &[
        ("R6", [92., 75.]),
        ("R7", [92., 74.]),
        ("R22", [96., 75.]),
        ("D94", [101., 74.]),
        ("R26", [88.5, 5.5]),
    ],
    &[
        ("R26", [146., 5.5]),
        ("U5", [144.6, 74.5]),
        ("U7", [149., 75.]),
        ("R6", [152., 75.3]),
        ("R7", [152., 74.2]),
        ("R22", [141., 74.8]),
        ("D91", [8.6, 68.0]),
        ("R20", [18.2, 77.6]),
    ],
];

pub const PLACED: &str = "";
pub const MX: bool = false;
pub const TITLES: [&str; 3] = [
    "Split Keyboard Air SE, left half",
    "Split Keyboard Air SE, right half",
    "Solid Keyboard Air SE",
];

fn input(r: usize, sign: f64, by: f64, pad: &impl Fn(&str, &str) -> P, line: &mut Vec<P>) {
    let x = USB[r];
    let y = line[1][1];
    let (input, output) = if sign < 0. { ("4", "3") } else { ("6", "1") };
    let run = route(r);
    let centre = run[0][0] + offset(r);
    let lane = centre + sign * by;
    let slope = x - 0.75 - y;
    if r != 0 {
        // Match the longer D+ fan-out in the space behind the Del socket.
        if sign < 0. {
            line.extend([
                [143.2 + offset(r), 81.555 + (MOUTH[r] - MOUTH[1])],
                [143.2 + offset(r), 81.1],
                [lane, 79.86],
            ]);
        } else {
            line.push([lane, y - (line[1][0] - lane)]);
        }
    } else {
        if sign > 0. {
            line.extend([
                [x + 0.75, y - 0.25],
                [x + 0.45, y - 0.55],
                [slope + 2. * by * 2f64.sqrt() + y - 0.55, y - 0.55],
            ]);
        }
        line.push([
            lane,
            lane - slope - if sign > 0. { 2. * by * 2f64.sqrt() } else { 0. },
        ]);
    }
    if r != 0 {
        let (a, b) = (pad("U5", input), pad("U5", output));
        let fan = 77.5;
        line.extend([
            [lane, fan],
            [a[0], fan - (a[0] - lane).abs()],
            a,
            b,
            [b[0], 72.79],
        ]);
    }
}
pub fn route(r: usize) -> &'static [P] {
    if r == 0 {
        &[
            [93.15, 81.1],
            [93.15, 80.5],
            [97.35, 76.3],
            [98., 76.3],
            [98.7, 75.6],
            [98.7, 65.9],
            [105.5, 59.1],
            [105.5, 39.1],
            [101., 34.6],
            [101., 16.5],
            [99.95, 15.45],
            [95., 15.45],
        ]
    } else {
        &[
            [144.6, 72.0],
            [144.6, 68.9],
            [150.1, 63.4],
            [150.1, 59.8],
            [157.8, 52.1],
            [158.6, 52.1],
            [160.8, 49.9],
            [160.8, 32.6],
            [161.5, 31.9],
            [161.5, 17.5],
            [159.45, 15.45],
            [152.5, 15.45],
        ]
    }
}
