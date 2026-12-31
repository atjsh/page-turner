//! cargo run --release -p solid-keyboard-pro-cad -- prints | check | boards | check-boards
use keyboard_pro::{Cell, Column, Design, Module};

const WIDTH: f64 = 285.75;

const DESIGN: Design = Design {
    root: concat!(env!("CARGO_MANIFEST_DIR"), "/.."),
    name: "solid",
    prefix: "",
    title: "Solid Keyboard Pro",
    side: "",
    units: 15.,
    column: 0,
    module: Module {
        x: WIDTH / 2.,
        symbol: "XIAO_Solid",
        foot: "XIAO_wires_Solid",
        model: "xiao-solid",
        columns: &[
            Column {
                x: -12.2,
                y: 71.75,
                step: 2.1,
                names: -1.,
                pins: &["1"],
            },
            Column {
                x: -9.1,
                y: 75.95,
                step: 2.1,
                names: -1.,
                pins: &["D11", "2", "D12", "3"],
            },
            Column {
                x: -6.0,
                y: 75.95,
                step: 2.1,
                names: -1.,
                pins: &["4", "5", "6", "7"],
            },
            Column {
                x: 12.2,
                y: 71.75,
                step: 2.1,
                names: 1.,
                pins: &["14", "13"],
            },
            Column {
                x: 9.1,
                y: 75.95,
                step: 2.1,
                names: 1.,
                pins: &["12", "11", "D19", "10"],
            },
            Column {
                x: 6.0,
                y: 75.95,
                step: 2.1,
                names: 1.,
                pins: &["D18", "9", "D17", "8"],
            },
        ],
        #[rustfmt::skip]
        pins: &[
            ("1", "S0"), ("D11", "S1"), ("2", "S2"), ("D12", "S3"), ("3", "S4"), ("4", "S5"), ("5", "S6"), ("6", "S7"),
            ("7", "C0"), ("8", "C1"), ("D17", "C2"), ("9", "C3"), ("D18", "C4"), ("10", "C5"), ("D19", "C6"), ("11", "C7"),
        ],
        antenna: [-4.6, 4.6],
        slot: [WIDTH / 2. - 3., WIDTH / 2. + 3.],
    },
    outlet: None,
    switch: 20.70,
    supply: 36.5,
    cells: [
        Cell {
            x: 17.61,
            side: -1.,
            screw: 29.,
            cut: None,
            wires: [37.9, 20.0],
            turned: false,
        },
        Cell {
            x: WIDTH - 17.61,
            side: 1.,
            screw: WIDTH - 29.,
            cut: None,
            wires: [248.0, 19.6],
            turned: true,
        },
    ],
    doors: [Some("door-1"), Some("door-2")],
    screws: &[
        [27.4, 57.15],
        [123.8, 57.6],
        [181., 57.6],
        [259.55, 60.8],
        [77., 18.4],
        [210., 18.4],
        [137.6, 37.6],
    ],
    hooks: &[19.05, 38.1, 76.2, 114.30, 171.45, 209.55, 247.65, 266.70],
    ring: None,
    tooling: [[5.0, 90.0], [280.5, 26.0], [11.5, 24.5]],
    diodes: &[
        ("L00", [13.0, 75.6, 0.]),
        ("L10", [26.5, 66.675, 90.]),
        ("L20", [27.6, 47.625, 90.]),
        ("L06", [123.8, 75.6, 0.]),
        ("L30", [38.5, 29.5, 90.]),
        ("L35", [136.9, 28.6, 90.]),
        ("L42", [50.4, 10.6, 90.]),
        ("R01", [160.0, 75.6, 0.]),
        ("R07", [257.2, 75.6, 0.]),
        ("R08", [275.0, 75.6, 0.]),
        ("R11", [143.51, 63.8, 90.]),
        ("R17", [257.81, 68.4, 90.]),
        ("R18", [281.5, 66.0, 90.]),
        ("R27", [247.9, 47.625, 90.]),
        ("R37", [264.1, 30.5, 90.]),
        ("R43", [236.4, 10.6, 90.]),
    ],
    beside_cell: &["L41"],
    beside_module: &[],
    names: &[("L01", -3.6), ("L41", 2.0), ("R12", -7.2), ("R43", 2.0)],
    heading: 90.0,
    extra: &[],
    thin: [[498, 0, 9847], [34, 98, 567]],
};

fn main() -> anyhow::Result<()> {
    keyboard_pro::cli::run(&[DESIGN])
}
