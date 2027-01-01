//! cargo run --release -p split-keyboard-120-se-cad -- prints | check | boards | check-boards | web
//! Split Keyboard 120 on a cable. Keys, caps, wires and the cutting plan are those of Split Keyboard 120.
use keyboard_120::{
    Design, Inside,
    Pass::{Flat, Post, Round},
    Wired,
};
use split_keyboard_120_cad::{left, right};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const LEFT: Design = Design {
    root: ROOT,
    title: "Split Keyboard 120 SE, left half",
    inside: Inside::Wired(Wired {
        chip: [70.0, 75.6],
        computer: None,
        link: 114.3,
        moved: &[],
        pair: &[],
        plan: left::DESIGN.free(),
    }),
    screws: &[
        ([27.1, 58.5], Flat),
        ([105.3, 58.3], Round),
        ([104.5, 14.0], Post),
        ([29.9, 9.525], Post),
    ],
    tooling: [[7.0, 57.0], [131.1, 57.0], [7.0, 19.0]],
    diodes: &[("L03", [57.15, 82.7]), ("L04", [76.2, 82.7])],
    ..left::DESIGN
};
const RIGHT: Design = Design {
    root: ROOT,
    title: "Split Keyboard 120 SE, right half",
    inside: Inside::Wired(Wired {
        chip: [103.0, 75.6],
        computer: Some(147.64),
        link: 10.85,
        // Off the inner edge of the board.
        moved: &[("D91", [5.85, 72.7]), ("D92", [5.85, 70.7])],
        pair: &[
            [148.94, 79.95],
            [148.94, 75.6],
            [148.14, 74.8],
            [114.4, 74.8],
            [112.33, 76.87],
            [109.7, 76.87],
        ],
        plan: right::DESIGN.free(),
    }),
    screws: &[
        ([62.7375, 58.3], Flat),
        ([139.3375, 58.5], Round),
        ([9.5, 14.0], Post),
        ([136.8, 9.525], Post),
    ],
    tooling: [[7.0, 57.0], [159.7, 57.0], [7.0, 19.0]],
    diodes: &[
        ("R01", [33.3, 82.7]),
        ("R05", [90.5, 82.7]),
        ("R06", [109.5, 82.7]),
    ],
    ..right::DESIGN
};

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[LEFT, RIGHT])
}
