//! The right half, with the USB outlet for the left half.
use keyboard_120::{Cell, Design};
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
    module: 153.5,
    symbol: "XIAO_Right",
    pins: circuit::RIGHT,
    outlet: Some(10.85),
    switch: 31.3,
    supply: 90.0,
    cells: [
        Cell {
            x: 72.2,
            side: 1.,
            cut: [56.8, 86.2],
            wires: 54.4,
        },
        Cell {
            x: 150.8875,
            side: 1.,
            cut: [135.7, WIDTH],
            wires: 133.4,
        },
    ],
    screws: &[
        [23.8125, 66.675],
        [138.1125, 66.675],
        [85.725, 47.625],
        [19.05, 28.575],
        [147.6375, 28.575],
    ],
    hold: [[85.725, 47.625], [19.05, 28.575]],
    hooks: &[52.39, 71.44, 109.54],
    space: 34.0,
    blades: &[21.0, 47.0],
    tooling: [[7.0, 82.75], [159.6875, 68.25], [7.0, 24.0]],
    diodes: &[("R08", [138.1, 76.4])],
    single: &["R07", "R08", "R30", "R36", "R37", "R40", "R42", "R43"],
};
