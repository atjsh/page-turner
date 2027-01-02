pub use crate::se::P;
use crate::{left, right, solid};
use anyhow::Result;
use keyboard::keys::Key;
use keyboard_pro::Design;
use std::{path::PathBuf, sync::LazyLock};

#[path = "../../../keyboard-se/ports.rs"]
mod ports;

pub const SOLID: usize = 2;
/// Port coordinates from the left and front. The left service socket faces +x.
pub const USB: [f64; 3] = [134.9, ports::HOST_X, ports::SOLID_X];
pub const LINK: P = [130.4, ports::LINK_X];
/// The jack nose clears a straight grip at the drafted rear wall.
pub const RIM: f64 = 95.04;
/// Inside the drafted rear wall at the bottom of each opening.
pub const WALL: f64 = 94.40;
pub const MOUTH: [f64; 3] = [52.2, WALL, WALL];
pub const REAR: f64 = 92.40;
pub const SCREW_HOLE: f64 = 2.2;
pub const TOOL_HOLE: f64 = 1.152;
pub const TOOLING: [[P; 3]; 3] = [
    [[22.25, 90.], [131., 40.], [5., 6.]],
    [[20.5, 90.], [161.5, 26.], [5., 8.25]],
    [[5., 90.], [280.5, 26.], [5., 6.]],
];
pub const HOOKS: [&[f64]; 3] = [
    left::DESIGN.hooks,
    &[52.3875, 90.4875, 128.5875, 147.6375],
    &[38.1, 76.2, 114.3, 133.35, 171.45, 209.55, 247.65, 266.70],
];
/// Original through screws plus support for the long front webs and the end keys.
pub const SCREWS: [&[P]; 3] = [
    &[
        left::DESIGN.screws[0],
        left::DESIGN.screws[1],
        left::DESIGN.screws[2],
        left::DESIGN.screws[3],
        [50.0, 18.0],
        [100.5, 12.5],
    ],
    &[
        right::DESIGN.screws[0],
        right::DESIGN.screws[1],
        right::DESIGN.screws[2],
        right::DESIGN.screws[3],
        [14.0, 12.5],
        [84.0, 12.5],
        [142.5, 23.0],
    ],
    &[
        solid::DESIGN.screws[0],
        solid::DESIGN.screws[1],
        solid::DESIGN.screws[2],
        solid::DESIGN.screws[3],
        solid::DESIGN.screws[4],
        solid::DESIGN.screws[5],
        solid::DESIGN.screws[6],
        [51.5, 18.6],
        [128.5, 11.7],
        [263.0, 21.5],
    ],
];
static DESIGNS: [Design; 3] = [
    Design {
        hooks: HOOKS[0],
        screws: SCREWS[0],
        ..left::DESIGN
    },
    Design {
        hooks: HOOKS[1],
        screws: SCREWS[1],
        ..right::DESIGN
    },
    Design {
        hooks: HOOKS[2],
        screws: SCREWS[2],
        ..solid::DESIGN
    },
];
pub fn design(r: usize) -> &'static Design {
    &DESIGNS[r]
}
pub fn side(r: usize) -> &'static str {
    design(r).name
}
/// Start of the names of its prints.
pub fn prefix(r: usize) -> &'static str {
    ["left-", "right-", ""][r]
}
pub fn product(r: usize) -> &'static str {
    if r == SOLID {
        "solid-keyboard-pro-se"
    } else {
        "split-keyboard-pro-se"
    }
}
pub fn root(r: usize) -> PathBuf {
    PathBuf::from(design(r).root).join("..").join(product(r))
}
static KEYS: LazyLock<[Vec<Key>; 3]> = LazyLock::new(|| {
    DESIGNS.each_ref().map(|d| {
        let mut keys = d.keys().expect("Pro keys");
        if d.name == "solid" {
            // Turn Del like the right half to clear the USB shield.
            keys.iter_mut().find(|k| k.id == "R08").unwrap().turn = 180;
        }
        if d.side == "L" {
            // Turn the 6 socket away from the jack. Pro caps have a symmetric cross.
            keys.iter_mut().find(|k| k.id == "L06").unwrap().turn = 90;
        }
        keys
    })
});
pub fn keys(r: usize) -> &'static [Key] {
    &KEYS[r]
}
pub fn real(r: usize) -> impl Iterator<Item = &'static Key> {
    KEYS[r].iter().filter(|k| !k.cover())
}
pub fn matrix(r: usize) -> Result<Vec<(usize, String, usize, usize)>> {
    let d = design(r);
    key_table::read(&d.table())?
        .iter()
        .enumerate()
        .filter(|(_, k)| real(r).any(|q| q.id == k.id))
        .map(|(n, k)| {
            Ok((
                n + 101,
                k.id.clone(),
                k.matrix_row.parse()?,
                k.matrix_col.parse::<usize>()? - d.column,
            ))
        })
        .collect()
}
