//! Parts of the Split Keyboard Air for the drawings and 3D steps of its guides: var/manual/split-keyboard-air.glb and
//! split-keyboard-air.routes.json. The XIAO, power switch and cell come from the copy that the Blender run of
//! hardware/page-turner/manual/bought.py leaves in var/manual. Run that first.
//!
//! All in the floor frame, so the desk is at z = -0.5. The left half starts at x = 0, the right one at x = RIGHT.
//! Names begin with L/, R/, Port/ (right board), Power/ (left board), Outlet/ (Adafruit 4396) or Under/ (4396 turned
//! over). The other groups lie elsewhere: Bare/ one socket for each diode shape, Loose/ parts for the lists at the
//! start, Tab/ the holders on the bench with the wires at their tabs, each of which leaves the way it goes on in the
//! case, Reach/ and Reach left/ the XIAO on the bench, Bench/ the holders of the left half behind its board, Use/ what the user guide shows around the finished keyboard.
//! In both halves, Open/ are the wires while the deck stands up behind the base, Back/ is the open base behind the
//! deck, and Name/ marks each key.
//! wires.csv holds the routes and diodes.csv the diodes, both in the key frame.
pub mod board;
mod loose;

use crate::case::{self, *};
use anyhow::{Result, ensure};
use cad::{
    leaded::{between, tapered},
    *,
};
use glam::dvec3;
use key_table::Diode;
use keyboard::{
    Case, U,
    guide::{
        Guide, Kit,
        unit::{Layout, Unit, behind},
        wires::{self, Wire},
    },
};
use std::path::PathBuf;

pub const RIGHT: f64 = 7.25 * U + 5.;

/// Where a group of parts stands.
fn place(name: &str) -> f64 {
    let mut group = name.split('/');
    match group.next().unwrap() {
        "R" | "Port" | "Reach" | "Outlet" | "Under" => RIGHT,
        // Seen from below, 1 comes first.
        "Bare" => -240. - 30. * group.next().unwrap().parse::<f64>().unwrap(),
        "Loose" => -240.,
        _ => 0.,
    }
}

fn manual() -> PathBuf {
    enclosure().join("../manual")
}

/// What stands where in one half.
pub fn unit<'a>(r: usize, case: &'a Case, all: &'a Half) -> Unit<'a> {
    Unit {
        layout: Layout {
            tag: ["L", "R"][r],
            case,
            deck: &all.deck,
            base: &all.base,
            keys: rows(r).collect(),
            both: false,
            lift,
            dot,
        },
        slider: &all.parts["button"],
        bays: &all.bays,
        cells: CELLS[r].map(|x| [x, if x == CELLS[0][0] { 180. } else { 0. }]),
        screws: BOSSES[r].to_vec(),
        port: case::controller(r),
        wall: Some([-1., 1.][r]),
        edge: [
            &[][..],
            &[
                ("D11", -1.09, 6.35),
                ("D12", -1.09, 3.81),
                ("D13", -1.09, 1.27),
                ("D17", 1.09, -6.35),
            ],
        ][r],
        plus: r == 1,
        // Both inner doors use the same print.
        doors: [["L", "inner"], ["inner", "R"]][r],
    }
}

/// One half with its wires.
fn half(r: usize, wires: &[Wire], diodes: &[Diode], kit: &Kit) -> Result<Guide> {
    let (case, all) = (case::case(r), case::half(r));
    let mut g = Guide::new(case.frame, place);
    let unit = unit(r, &case, &all);
    unit.shell(&mut g);
    if r == 1 {
        // A toothpick at the slot of a nut for a battery door.
        let (tip, way) = (dvec3(137.69, 7.3, 5.0), dvec3(0.35, 0.6, -0.72));
        let stick = &tapered(tip, tip + way * 5., 0.3, 1.8, 24)
            + &between(tip + way * 5., tip + way * 55., 1.8, 20);
        g.floor("R/Toothpick", &stick);
        // The tape folded over the edge of the tab of Fn that faces Enter.
        g.floor("R/Fn tape", &block(150.68, 151.9, 36.4, 39.05, 5.6, 6.2));
    }
    unit.inside(&mut g, wires, diodes, kit)?;
    Ok(g)
}

pub fn write() -> Result<()> {
    let wires = wires::read(&manual().join("wires.csv"))?;
    let mut table = csv::Reader::from_path(manual().join("diodes.csv"))?;
    let diodes: Vec<Diode> = table.deserialize().collect::<Result<_, _>>()?;
    ensure!(diodes.len() == 62, "62 keys have a diode");
    let kit = Kit::new(&enclosure().join("../../keyboard/key-names.json"))?;
    // wires.csv lists the right half first. The wires of the outlet come with the board.
    let of = |s: &str| {
        let own = |w: &&Wire| w.half == s && !w.name.starts_with("outlet ");
        wires.iter().filter(own).cloned().collect::<Vec<_>>()
    };
    let (left, right) = rayon::join(
        || half(0, &of("L"), &diodes, &kit),
        || half(1, &of("R"), &diodes, &kit),
    );
    let mut g = left?;
    g.extend(right?);
    board::port(&mut g, &kit, &wires)?;
    board::power_wires(&mut g, &kit, &wires)?;
    board::bench(&mut g, &kit)?;
    behind(&mut g, "L", &["Power"], BENCH);
    behind(&mut g, "R", &["Port", "Outlet"], BENCH);
    loose::bare(&mut g, &diodes)?;
    let holders = [
        ("R", "1", false),
        ("R", "2", false),
        ("L", "1", true),
        ("L", "2", false),
    ];
    wires::tabs(&mut g, &kit, &wires, &holders);
    loose::loose(&mut g, &kit)?;
    loose::stands(&mut g);
    wires::join(&mut g, &wires, |half| half)?;
    g.write("split-keyboard-air")
}
