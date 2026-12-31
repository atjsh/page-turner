//! What the keyboards of the Pro line share: MX switches in sockets on one board, which JLCPCB fits, and the
//! case around it. Frames as in the crate `keyboard`, seen from above also for parts on the underside.
//! A product gives a `Design` for each of its boards.
pub mod board;
pub mod caps;
pub mod case;
pub mod check;
pub mod cli;
pub mod mx;
pub mod prints;
pub mod seat;
pub mod web;
use anyhow::Result;
use board::foot::Foot;
use keyboard::keys::{self, Key};
use std::path::{Path, PathBuf};

pub type P = [f64; 2];

/// A coin cell in the floor.
pub struct Cell {
    /// Middle of its holder.
    pub x: f64,
    /// Side of the positive tab: -1 to the left, 1 to the right.
    pub side: f64,
    /// x of the door screw.
    pub screw: f64,
    /// Opening of the board over it, x from and to. None at an end of the case, where it is always the same.
    pub cut: Option<P>,
    /// Pads of its two wires, and whether plus is the right one.
    pub wires: P,
    pub turned: bool,
}

/// Wire pads of the XIAO in one column from the rear to the front.
pub struct Column {
    /// First pad from the middle of the XIAO, y on the board, and the step.
    pub x: f64,
    pub y: f64,
    pub step: f64,
    /// Side of the printed names.
    pub names: f64,
    pub pins: &'static [&'static str],
}

/// The XIAO in the case and its wires to the board. The pins run from the port to the front, first down the
/// outer column, so that no wires cross.
pub struct Module {
    pub x: f64,
    /// Names of its symbol, footprint and model in hardware/library.
    pub symbol: &'static str,
    pub foot: &'static str,
    pub model: &'static str,
    pub columns: &'static [Column],
    /// Net of each pin besides the supply.
    pub pins: &'static [(&'static str, &'static str)],
    /// No copper over its antenna, x from its middle.
    pub antenna: P,
    /// Slot of the board for the post of the deck that holds it down, x from and to.
    pub slot: P,
}

/// A part that only one board has.
pub struct Extra {
    pub id: &'static str,
    pub value: &'static str,
    pub foot: fn() -> Foot,
    /// x, y and turn.
    pub at: [f64; 3],
    pub nets: &'static [(&'static str, &'static str)],
    /// Number of a part that is fitted by hand.
    pub mpn: &'static str,
}

/// One board with its case.
pub struct Design {
    /// Folder of the product.
    pub root: &'static str,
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
    pub module: Module,
    /// Middle of the bought USB outlet, if it has one.
    pub outlet: Option<f64>,
    /// Middle of the power switch, and place of the first part of the supply.
    pub switch: f64,
    pub supply: f64,
    pub cells: [Cell; 2],
    /// Names of the prints of their doors, none for one that the other half has.
    pub doors: [Option<&'static str>; 2],
    pub screws: &'static [P],
    /// Toes of the deck behind the rear row.
    pub hooks: &'static [f64],
    /// Middle of a magnet ring.
    pub ring: Option<P>,
    /// Holes for the placing machine.
    pub tooling: [P; 3],
    /// Diodes beside their usual place: x, y, turn. Turn 90 has the ring to the front.
    pub diodes: &'static [(&'static str, [f64; 3])],
    /// Sockets with narrower pads.
    pub beside_cell: &'static [&'static str],
    pub beside_module: &'static [&'static str],
    /// Printed names beside their usual place, x from the switch.
    pub names: &'static [(&'static str, f64)],
    /// x of the printed title.
    pub heading: f64,
    pub extra: &'static [Extra],
    /// Rays along x, y and z through known thin places of base and deck, see `check`.
    pub thin: [[usize; 3]; 2],
}

impl Design {
    pub fn enclosure(&self) -> PathBuf {
        Path::new(self.root).join("enclosure")
    }
    /// The table of the keys.
    pub fn table(&self) -> PathBuf {
        self.enclosure().join("keys.csv")
    }
    /// Its keys and blank blocks.
    pub fn keys(&self) -> Result<Vec<Key>> {
        let all = keys::keys(self.table())?.into_iter();
        Ok(all.filter(|k| k.id.starts_with(self.side)).collect())
    }
    pub fn stl(&self, name: &str) -> PathBuf {
        self.enclosure()
            .join(format!("stl/{}{name}.stl", self.prefix))
    }
    /// A file of its board.
    pub fn file(&self, name: &str) -> PathBuf {
        let folder = Path::new(self.root).join("pcb").join(self.name);
        folder.join(name)
    }
    pub fn width(&self) -> f64 {
        self.units * keyboard::U
    }
}
