//! cargo run --release -p solid-keyboard-120-cad -- prints | check | boards | check-boards | web
use keyboard_120::{
    Cell, Design, Inside,
    Pass::{Beside, Flat, Loose, Round},
    Wireless, piece,
};
use keyboard_pro::board::circuit;

const WIDTH: f64 = 285.75;

const DESIGN: Design = Design {
    root: concat!(env!("CARGO_MANIFEST_DIR"), "/.."),
    // The keys are those of Solid Keyboard Air.
    table: concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../solid-keyboard-air/enclosure/keys.csv"
    ),
    name: "solid",
    prefix: "",
    title: "Solid Keyboard 120",
    side: "",
    units: 15.0,
    column: 0,
    inside: Inside::Wireless(Wireless {
        module: WIDTH / 2.,
        symbol: "XIAO_Solid",
        pins: circuit::SOLID,
        outlet: None,
        switch: 19.95,
        supply: 45.0,
        cells: [
            Cell {
                x: 15.8,
                side: -1.,
                cut: [0., 31.0],
                wires: 33.2,
            },
            Cell {
                x: WIDTH - 15.8,
                side: 1.,
                cut: [254.75, WIDTH],
                wires: 252.4,
            },
        ],
    }),
    screws: &[
        ([27.1, 58.5], Loose),
        ([105.3, 58.3], Flat),
        ([181.8, 58.3], Loose),
        ([258.4, 58.5], Round),
        ([104.0, 15.0], Beside),
        ([181.75, 15.0], Beside),
    ],
    space: 142.875,
    blades: &[129.9, 155.9],
    tooling: [[14.75, 86.0], [271.75, 88.25], [7.0, 27.5]],
    diodes: &[("R01", [158.0, 76.4])],
    single: &[
        piece(&["LWin", "LAlt"], &["L41", "L42"]),
        piece(&["RWin", "Menu"], &["R42", "R43"]),
        piece(&["N5", "N6"], &["R07", "R08"]),
        piece(&["N4"], &["R40"]),
        piece(&["N1"], &["L20"]),
        piece(&["N2"], &["R36"]),
        piece(&["N3"], &["R37"]),
    ],
};

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[DESIGN])
}
