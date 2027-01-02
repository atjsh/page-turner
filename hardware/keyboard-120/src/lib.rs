//! What the keyboards of the 120 line share: rubber domes and the upper contact foil of a K120 on one board with
//! contact fields, printed guides and caps, and the case around them. Frames as in the crate `keyboard`.
//! A product gives a `Design` for each of its boards.
pub mod board;
pub mod caps;
pub mod case;
pub mod check;
pub mod cli;
pub mod cut;
mod guide;
pub mod key;
pub mod measured;
pub mod prints;
pub mod stack;
pub mod web;
use anyhow::Result;
use keyboard::{
    Case, Frame,
    keys::{self, Key},
    slope,
};
use keyboard_pro::board::circuit::Nets;
use std::path::{Path, PathBuf};

pub type P = [f64; 2];

/// One or two domes in a piece of their own: their names on the K120 and the keys they go to.
pub struct Piece {
    pub domes: &'static [&'static str],
    pub keys: &'static [&'static str],
}
/// Short for the tables of the products.
pub const fn piece(domes: &'static [&'static str], keys: &'static [&'static str]) -> Piece {
    Piece { domes, keys }
}

/// How a screw of the case passes the sheet and the foils.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pass {
    /// Where no sheet lies. A post of the base comes up through the board.
    Beside,
    /// Through a hole that the K120 has for its own screws, in a sleeve of the deck. Two of them place the board:
    /// this one on all sides,
    Round,
    /// this one to front and rear only,
    Flat,
    /// and a further one not at all.
    Loose,
}

/// A coin cell in the floor.
pub struct Cell {
    /// Middle of the cell.
    pub x: f64,
    /// Side of the door screw: -1 to the left, 1 to the right. The positive tab points away from it.
    pub side: f64,
    /// Opening of the board over it, x from and to.
    pub cut: P,
    /// x of the pads of its two wires.
    pub wires: f64,
}

/// One board with its case.
pub struct Design {
    /// Folder of the product.
    pub root: &'static str,
    /// Table of its keys: the Air keyboards have the same.
    pub table: &'static str,
    /// Name of the board, and what its prints start with.
    pub name: &'static str,
    pub prefix: &'static str,
    pub title: &'static str,
    /// Side of its keys in the table, empty for all of them.
    pub side: &'static str,
    /// Width in units.
    pub units: f64,
    /// First column of its matrix in the table.
    pub column: usize,
    /// Middle of the XIAO, its symbol in hardware/library, and the net of each pin besides the supply.
    pub module: f64,
    pub symbol: &'static str,
    pub pins: Nets,
    /// Middle of the USB socket, if it has one.
    pub outlet: Option<f64>,
    /// Middle of the power switch, and of the first diode of the supply.
    pub switch: f64,
    pub supply: f64,
    pub cells: [Cell; 2],
    /// Screws of the case, and how each passes the sheet.
    pub screws: &'static [(P, Pass)],
    /// Dome of the Space bar, and the blades of the deck beside it.
    pub space: f64,
    pub blades: &'static [f64],
    /// Holes for the placing machine.
    pub tooling: [P; 3],
    /// Diodes beside their usual place.
    pub diodes: &'static [(&'static str, P)],
    /// The domes that are cut out singly or in pairs.
    pub single: &'static [Piece],
}

impl Design {
    pub fn width(&self) -> f64 {
        self.units * keyboard::U
    }
    /// Its keys and blank blocks.
    pub fn keys(&self) -> Result<Vec<Key>> {
        let all = keys::keys(self.table)?.into_iter();
        Ok(all.filter(|k| k.id.starts_with(self.side)).collect())
    }
    /// Middle of the dome of a key.
    pub fn dome(&self, k: &Key) -> P {
        [if k.name == "Space" { self.space } else { k.x }, k.y]
    }
    pub fn stl(&self, name: &str) -> PathBuf {
        let file = format!("enclosure/stl/{}{name}.stl", self.prefix);
        Path::new(self.root).join(file)
    }
    /// A file of its board.
    pub fn file(&self, name: &str) -> PathBuf {
        let folder = Path::new(self.root).join("pcb").join(self.name);
        folder.join(name)
    }
    pub fn case(&self) -> Case {
        Case {
            frame: frame(),
            width: self.width(),
        }
    }
}

/// One extra millimetre under the rear wall, tapering to zero at the front wall.
pub const PIVOT: f64 = 0.85;
pub const TAPER: f64 = 1. / 94.;

/// The inner floor frame stays common to the battery doors and the other keyboards.
pub fn frame() -> Frame {
    let (c, s) = slope();
    let height = stack::FRONT - stack::BOARD_LOW * c;
    Frame {
        depth: height / c - 1.2 * s / c,
        pocket: 0.,
    }
}

/// From the inner floor frame to the desk.
pub fn desk(p: glam::DVec3) -> glam::DVec3 {
    let pivot = glam::dvec3(0., PIVOT, 0.);
    pivot + glam::DMat3::from_rotation_x(TAPER.atan()) * (p - pivot)
}
