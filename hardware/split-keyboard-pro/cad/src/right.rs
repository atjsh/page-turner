//! The right half, with the USB outlet for the left half.
use keyboard_pro::{
    Cell, Column, Design, Extra, Module,
    board::{circuit, foot},
};

const WIDTH: f64 = 166.6875;

pub const DESIGN: Design = Design {
    root: crate::ROOT,
    name: "right",
    prefix: "right-",
    title: "Split Keyboard Pro, right half",
    side: "R",
    units: 8.75,
    column: 6,
    module: Module {
        x: WIDTH - 11.5,
        symbol: "XIAO_Right",
        foot: "XIAO_wires_right",
        model: "xiao-right",
        columns: &[
            Column {
                x: -9.6,
                y: 77.3,
                step: 2.0,
                names: -1.,
                pins: &["1", "D11", "2", "D12", "3"],
            },
            Column {
                x: -6.4,
                y: 76.7,
                step: 1.85,
                names: 1.,
                pins: &["D13", "4", "5", "6", "7"],
            },
            // Leave the socket of Del between the two groups.
            Column {
                x: 7.54,
                y: 90.65,
                step: 2.05,
                names: -1.,
                pins: &["8", "D17", "9"],
            },
            Column {
                x: 7.54,
                y: 76.5,
                step: 2.05,
                names: -1.,
                pins: &["10", "11", "12", "13", "14"],
            },
        ],
        pins: circuit::RIGHT,
        antenna: [-4.6, 4.6],
        // The socket of Del leaves less room for the post.
        slot: [155.3, 159.7],
    },
    outlet: Some(10.85),
    switch: 32.05,
    supply: 24.0,
    cells: [
        Cell {
            x: 68.,
            side: 1.,
            screw: 55.24,
            cut: Some([51.2, 82.7]),
            wires: [87.0, 14.0],
            turned: false,
        },
        Cell {
            x: 149.0775,
            side: 1.,
            screw: WIDTH - 29.,
            cut: None,
            wires: [129.0, 19.6],
            turned: false,
        },
    ],
    // The first is the second one of the left half.
    doors: [None, Some("door-2")],
    screws: &[[23.8, 57.6], [141.9, 59.2], [38.1, 37.6], [118., 37.3]],
    hooks: &[33.3375, 52.3875, 90.4875, 128.5875, 147.6375],
    ring: Some([86.96, 57.70]),
    tooling: [[20.5, 90.0], [161.5, 26.0], [5.0, 8.25]],
    diodes: &[
        ("R01", [33.97, 81.0, 90.]),
        ("R07", [115.4, 57.15, 0.]),
        ("R08", [130.4, 57.15, 0.]),
        ("R15", [100.65, 62.0, 90.]),
        ("R18", [149.0, 57.15, 0.]),
        ("R27", [129.0, 47.625, 90.]),
        ("R30", [12.3, 38.1, 0.]),
        ("R31", [37.47, 28.6, 90.]),
        ("R37", [145.0, 30.5, 90.]),
        ("R40", [38.3, 10.6, 90.]),
        ("R43", [117.6, 10.6, 90.]),
    ],
    // The shorter outer solder tab also clears the edge beside Del.
    beside_cell: &["R07", "R08"],
    beside_module: &[],
    names: &[("R18", -2.6), ("R43", 2.0)],
    heading: 60.0,
    extra: &[
        part("F1", foot::fuse, [65.5, 74.6, 0.]),
        part("K1", foot::relay, [6.6, 48.0, 90.]),
        part("R3", foot::r0805, [14.0, 57.15, 0.]),
        part("R2", foot::r0805, [8.0, 57.15, 0.]),
        part("D21", foot::diode, [34.0, 57.15, 0.]),
        part("D22", foot::diode, [42.0, 57.15, 0.]),
    ],
    thin: [[380, 0, 5634], [138, 76, 22]],
};

const fn part(id: &'static str, foot: fn() -> foot::Foot, at: [f64; 3]) -> Extra {
    Extra { id, foot, at }
}
