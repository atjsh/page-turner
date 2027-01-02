//! What the keyboards of the 120 line share: rubber domes and the upper contact foil of a K120 on one board with
//! contact fields, printed guides and caps, and the case around them. Frames as in the crate `keyboard`.
//! A product gives a `Design` for each of its boards.
pub mod board;
/// The BOOT button of all wired keyboards.
#[path = "../../keyboard-se/button.rs"]
pub mod button;
pub mod caps;
pub mod case;
pub mod check;
pub mod cli;
pub mod cut;
mod guide;
pub mod key;
pub mod measured;
/// Ports of all wired keyboards.
#[path = "../../keyboard-se/ports.rs"]
#[allow(dead_code)]
mod rear;
use board::wired::se;
pub mod ports {
    pub use crate::rear::{HOST_X, SOLID_X};
    /// The round jack from the inner end of each half: its contacts keep their distance from the edge of the board.
    pub const LINK: f64 = 7.90;
}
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
    /// The same with the nut over a closed floor. The posts place the board.
    Post,
    /// Through a hole that the K120 has for its own screws, in a sleeve of the deck. Two of them place the board:
    /// this one on all sides,
    Round,
    /// this one to front and rear only,
    Flat,
    /// and a further one not at all.
    Loose,
}

impl Pass {
    pub fn beside(self) -> bool {
        matches!(self, Self::Beside | Self::Post)
    }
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

/// What a wireless board needs besides its keys.
pub struct Wireless {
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
}
/// What a board without cells needs, which has its controller on it and lives on USB.
pub struct Wired {
    /// Middle of the chip with what belongs to it.
    pub chip: P,
    /// Middle of the USB socket for the computer, if it has one, and of the round jack for the other half.
    pub computer: Option<f64>,
    pub link: Option<f64>,
    /// Middle of a USB socket for the firmware that stays inside the case.
    pub service: Option<f64>,
    /// Parts beside their usual place.
    pub moved: &'static [(&'static str, P)],
    /// Middles of the cells of the wireless keyboard whose cutting plan it shares.
    pub plan: P,
    /// How much higher the rear wall stands over the desk than the front wall, by the distance between them.
    pub taper: f64,
}
pub enum Inside {
    Wireless(Wireless),
    Wired(Wired),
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
    pub inside: Inside,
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
    pub fn wireless(&self) -> Option<&Wireless> {
        match &self.inside {
            Inside::Wireless(w) => Some(w),
            Inside::Wired(_) => None,
        }
    }
    pub fn wired(&self) -> Option<&Wired> {
        match &self.inside {
            Inside::Wireless(_) => None,
            Inside::Wired(w) => Some(w),
        }
    }
    /// The wedge under the floor.
    pub fn taper(&self) -> f64 {
        self.wired().map_or(TAPER, |w| w.taper)
    }
    /// The coin cells in its floor.
    pub fn cells(&self) -> &[Cell] {
        self.wireless().map_or(&[], |w| &w.cells)
    }
    /// x of the places that the cutting plan leaves free for cells.
    pub const fn free(&self) -> P {
        match &self.inside {
            Inside::Wireless(w) => [w.cells[0].x, w.cells[1].x],
            Inside::Wired(w) => w.plan,
        }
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
pub fn desk(p: glam::DVec3, taper: f64) -> glam::DVec3 {
    let pivot = glam::dvec3(0., PIVOT, 0.);
    pivot + glam::DMat3::from_rotation_x(taper.atan()) * (p - pivot)
}
