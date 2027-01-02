//! The left half.
use keyboard_120::{
    Cell, Design, Inside,
    Pass::{Beside, Flat, Round},
    Wireless, piece,
};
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
    inside: Inside::Wireless(Wireless {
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
                x: 84.2,
                side: -1.,
                cut: [69.0, 100.0],
                wires: 66.6,
            },
        ],
    }),
    screws: &[
        ([27.1, 58.5], Flat),
        ([105.3, 58.3], Round),
        ([104.5, 15.0], Beside),
    ],
    space: 118.45,
    blades: &[128.4],
    tooling: [[7.0, 68.25], [131.1125, 88.25], [7.0, 27.5]],
    diodes: &[("L00", [26.9, 76.4])],
    single: &[
        piece(&["LWin", "LAlt"], &["L41", "L42"]),
        piece(&["Ins"], &["L20"]),
        piece(&["N1"], &["L44"]),
    ],
};
