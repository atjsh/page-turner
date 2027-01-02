//! The right half, with the USB outlet for the left half.
use keyboard_120::{
    Cell, Design, Inside,
    Pass::{Beside, Flat, Round},
    Wireless, piece,
};
use keyboard_pro::board::circuit;

const WIDTH: f64 = 166.6875;

pub const DESIGN: Design = Design {
    root: crate::ROOT,
    table: crate::KEYS,
    name: "right",
    prefix: "right-",
    title: "Split Keyboard 120, right half",
    side: "R",
    units: 8.75,
    column: 6,
    inside: Inside::Wireless(Wireless {
        module: 153.5,
        symbol: "XIAO_Right",
        pins: circuit::RIGHT,
        outlet: Some(10.85),
        switch: 31.3,
        supply: 90.0,
        cells: [
            Cell {
                x: 73.2,
                side: 1.,
                cut: [57.8, 88.4],
                wires: 55.4,
            },
            Cell {
                x: 150.8875,
                side: 1.,
                cut: [135.7, WIDTH],
                wires: 133.4,
            },
        ],
    }),
    screws: &[
        ([62.7375, 58.3], Flat),
        ([139.3375, 58.5], Round),
        ([9.5, 15.0], Beside),
    ],
    space: 34.0,
    blades: &[21.0, 47.0],
    tooling: [[7.0, 82.75], [159.6875, 68.25], [7.0, 24.0]],
    diodes: &[("R08", [138.1, 76.4])],
    single: &[
        piece(&["RWin", "Menu"], &["R42", "R43"]),
        piece(&["Home", "PgUp"], &["R07", "R08"]),
        piece(&["N2"], &["R40"]),
        piece(&["N3"], &["R36"]),
        piece(&["N4"], &["R30"]),
        piece(&["N5"], &["R37"]),
    ],
};
