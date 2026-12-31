//! The right half, with the USB outlet for the left half.
use keyboard_pro::{Cell, Column, Design, Extra, Module, board::foot};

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
                x: -12.2,
                y: 71.75,
                step: 2.1,
                names: -1.,
                pins: &["1", "D11"],
            },
            Column {
                x: -9.1,
                y: 75.95,
                step: 2.1,
                names: -1.,
                pins: &["2", "D12", "3", "D13"],
            },
            Column {
                x: -6.0,
                y: 75.95,
                step: 2.1,
                names: -1.,
                pins: &["4", "5", "6", "7"],
            },
            Column {
                x: 7.54,
                y: 72.1,
                step: 2.0,
                names: -1.,
                pins: &["14", "13", "12", "11"],
            },
            Column {
                x: 4.71,
                y: 74.1,
                step: 2.0,
                names: -1.,
                pins: &["10", "9", "D17", "8"],
            },
        ],
        #[rustfmt::skip]
        pins: &[
            ("1", "S0"), ("2", "S1"), ("3", "S2"), ("4", "S3"), ("D13", "S4"), ("D17", "S5"),
            ("7", "C0"), ("8", "C1"), ("9", "C2"), ("10", "C3"), ("11", "C4"), ("D11", "C5"),
            ("5", "D4"), ("6", "D5"), ("D12", "D12"),
        ],
        antenna: [-4.6, 4.0],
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
    beside_cell: &["R07"],
    beside_module: &["R08"],
    names: &[("R18", -2.6), ("R43", 2.0)],
    heading: 60.0,
    #[rustfmt::skip]
    extra: &[
        part("J2", "Adafruit 4396", foot::outlet, [10.85, 76.6, 0.], &[("V", "OUT"), ("CC1", "CC1"), ("CC2", "CC2"), ("G", "GND")]),
        part("F1", "0.16A 30V", foot::fuse, [65.5, 74.6, 0.], &[("1", "5V"), ("2", "FUSED")]),
        part("K1", "AQY211EHAX", foot::relay, [6.6, 48.0, 90.], &[("1", "A"), ("2", "GND"), ("3", "OUT"), ("4", "FUSED")]),
        part("R3", "330R", foot::r0805, [14.0, 57.15, 0.], &[("1", "A"), ("2", "D12")]),
        part("R2", "10k", foot::r0805, [8.0, 57.15, 0.], &[("1", "GND"), ("2", "OUT")]),
        part("D21", "BAT54W", foot::diode, [34.0, 57.15, 0.], &[("1", "CC1"), ("2", "D4")]),
        part("D22", "BAT54W", foot::diode, [42.0, 57.15, 0.], &[("1", "CC2"), ("2", "D5")]),
    ],
    thin: [[380, 0, 5634], [138, 76, 497]],
};

const fn part(
    id: &'static str,
    value: &'static str,
    foot: fn() -> foot::Foot,
    at: [f64; 3],
    nets: &'static [(&'static str, &'static str)],
) -> Extra {
    Extra {
        id,
        value,
        foot,
        at,
        nets,
        // Only the outlet is fitted by hand.
        mpn: "4396",
    }
}
