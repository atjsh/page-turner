use crate::places::*;
#[path = "../../../keyboard-se/board.rs"]
mod shared;
pub use shared::*;
/// Hot-swap socket soldered by hand, without paste or placement.
pub const SOCKET: &str = "CPG135001S30";
/// Middle of the processor.
pub const CPU: [P; 3] = [[88.5, 14.2], [62., 14.2], [120.8, 14.2]];
/// Places of the parts of the ports, between the sockets.
pub const MOVED: [&[(&str, P)]; 3] = [
    &[
        ("R6", [92., 75.]),
        ("R7", [92., 74.]),
        ("R22", [96., 75.]),
        ("D94", [101., 74.]),
        ("R26", [88.5, 5.5]),
    ],
    &[
        ("R26", [62., 5.5]),
        ("U5", [31.3, 76.3]),
        ("D91", [8.6, 68.0]),
        ("R20", [18.2, 77.6]),
    ],
    &[
        ("R26", [120.8, 5.5]),
        ("U5", [138.8, 74.5]),
        ("U7", [147.8, 74.5]),
        ("R6", [151., 75.3]),
        ("R7", [151., 74.2]),
        ("R22", [154., 75.2]),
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
    if r == SOLID {
        // Both traces pass between the USB lands and the peg of 7, then through U5.
        let (a, b) = (pad("U5", input), pad("U5", output));
        if sign > 0. {
            line.push([x + 0.75, y - 0.32]);
        }
        line.extend(beside(
            &[
                [141.4, y - by],
                [141., y - by],
                [139.87, y - by - 1.13],
                [139.87, 79.],
                [138.8, 77.93],
                [138.8, 77.8],
            ],
            -sign * by,
        ));
        line.extend([[a[0], 77.01], a, b, [b[0], 72.72]]);
    } else {
        let centre = run[0][0];
        let lane = centre + sign * by;
        let slope = x - 0.75 - y;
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
        if r != 0 {
            let (a, b) = (pad("U5", input), pad("U5", output));
            line.extend([
                [lane, 79.],
                [a[0], 79. - (a[0] - lane).abs()],
                a,
                b,
                [b[0], 74.59],
            ]);
        }
    }
}
pub fn route(r: usize) -> &'static [P] {
    if r == SOLID {
        &[
            [138.8, 72.0],
            [139.5, 71.3],
            [139.5, 58.],
            [135.1, 53.6],
            [135.1, 38.1],
            [133., 36.],
            [133., 16.5],
            [131.95, 15.45],
            [127.3, 15.45],
        ]
    } else if r == 0 {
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
            [31.3, 73.8],
            [30., 72.5],
            [30., 69.2],
            [27.1, 66.3],
            [23.1, 66.3],
            [22.8, 66.],
            [22.8, 62.3],
            [30.4, 54.7],
            [40.8, 54.7],
            [46.6, 48.9],
            [46.6, 43.2],
            [54.1, 35.7],
            [57.8, 35.7],
            [63.5, 30.],
            [63.5, 24.4],
            [65.9, 22.],
            [72.8, 22.],
            [75., 19.8],
            [75., 16.45],
            [74., 15.45],
            [68.5, 15.45],
        ]
    }
}
