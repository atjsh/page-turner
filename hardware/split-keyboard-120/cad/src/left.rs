//! The left half.
use keyboard_120::{Cell, Design};
use keyboard_pro::board::circuit;

pub const DESIGN: Design = Design {
    root: crate::ROOT,
    table: crate::KEYS,
    name: "left",
    prefix: "left-",
    title: "Split Keyboard 120, left half",
    side: "L",
    units: 7.25,
    column: 0,
    module: 13.2,
    symbol: "XIAO_Left",
    pins: circuit::LEFT,
    outlet: None,
    switch: 37.1,
    supply: 45.0,
    cells: [
        Cell {
            x: 15.8,
            side: -1.,
            cut: [0., 31.0],
            wires: 33.2,
        },
        Cell {
            x: 91.2,
            side: -1.,
            cut: [77.4, 107.0],
            wires: 75.0,
        },
    ],
    screws: &[
        [28.575, 66.675],
        [104.775, 66.675],
        [71.4375, 47.625],
        [42.8625, 28.575],
        [119.0625, 28.575],
    ],
    hold: [[71.4375, 47.625], [119.0625, 28.575]],
    hooks: &[57.15, 95.25, 114.3],
    space: 118.45,
    blades: &[128.4],
    tooling: [[7.0, 68.25], [131.1125, 88.25], [7.0, 27.5]],
    diodes: &[("L00", [26.9, 76.4])],
    single: &["L20", "L41", "L42", "L44"],
};
