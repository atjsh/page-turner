//! cargo run --release -p solid-keyboard-120-se-cad -- prints | check | boards | check-boards | web
//! Solid Keyboard 120 on a cable. Keys, caps, wires and the cutting plan are those of Solid Keyboard 120.
use keyboard_120::{
    Design, Inside,
    Pass::{Flat, Loose, Post, Round},
    TAPER, Wired, ports,
};
use solid_keyboard_120_cad::DESIGN;

const SOLID: Design = Design {
    root: concat!(env!("CARGO_MANIFEST_DIR"), "/.."),
    title: "Solid Keyboard 120 SE",
    inside: Inside::Wired(Wired {
        chip: [109.5 + ports::SOLID_X - ports::HOST_X, 75.6],
        computer: Some(ports::SOLID_X),
        link: None,
        service: None,
        moved: &[],
        plan: DESIGN.free(),
        taper: TAPER,
    }),
    screws: &[
        ([27.1, 58.5], Loose),
        ([105.3, 58.3], Flat),
        ([181.8, 58.3], Loose),
        ([258.4, 58.5], Round),
        ([29.9, 9.525], Post),
        ([104.0, 14.0], Post),
        ([181.75, 14.0], Post),
        ([255.8625, 9.525], Post),
    ],
    tooling: [[7.0, 57.0], [278.75, 57.0], [7.0, 19.0]],
    diodes: &[],
    ..DESIGN
};

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[SOLID])
}
