//! cargo run --release -p split-keyboard-120-se-cad -- prints | check | boards | check-boards | web
//! Split Keyboard 120 on a cable. Keys, caps, wires and the cutting plan are those of Split Keyboard 120.
use keyboard_120::{
    Design, Inside,
    Pass::{Flat, Post, Round},
    Wired, ports,
};
use split_keyboard_120_cad::{left, right};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
/// Higher at the rear than the others, for the plug of the cable between the halves.
const TAPER: f64 = 1.6 / 94.;

const LEFT: Design = Design {
    root: ROOT,
    title: "Split Keyboard 120 SE, left half",
    inside: Inside::Wired(Wired {
        chip: [76.2, 75.6],
        computer: None,
        link: Some(7.25 * 19.05 - ports::LINK),
        service: Some(95.25),
        moved: &[
            ("D93", [130.3, 69.2]),
            ("D94", [98.6, 72.0]),
            ("R6", [99.0, 79.3]),
            ("R7", [99.0, 78.2]),
        ],
        plan: left::DESIGN.free(),
        taper: TAPER,
    }),
    screws: &[
        ([27.1, 58.5], Flat),
        ([105.3, 58.3], Round),
        ([104.5, 14.0], Post),
        ([29.9, 9.525], Post),
    ],
    tooling: [[7.0, 57.0], [131.1, 57.0], [7.0, 19.0]],
    diodes: &[],
    ..left::DESIGN
};
const RIGHT: Design = Design {
    root: ROOT,
    title: "Split Keyboard 120 SE, right half",
    inside: Inside::Wired(Wired {
        chip: [109.5, 75.6],
        computer: Some(ports::HOST_X),
        link: Some(ports::LINK),
        service: None,
        moved: &[("D91", [14.0, 72.6]), ("D92", [14.0, 70.4])],
        plan: right::DESIGN.free(),
        taper: TAPER,
    }),
    screws: &[
        ([62.7375, 58.3], Flat),
        ([139.3375, 58.5], Round),
        ([9.5, 14.0], Post),
        ([82.0, 14.0], Post),
        ([136.8, 9.525], Post),
    ],
    tooling: [[7.0, 57.0], [159.7, 57.0], [7.0, 19.0]],
    diodes: &[("R01", [33.3, 82.7])],
    ..right::DESIGN
};

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[LEFT, RIGHT])
}
