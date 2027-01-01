//! Parts of the Solid Keyboard Air for the drawings and 3D steps of its guides: var/manual/solid-keyboard-air.glb and
//! solid-keyboard-air.routes.json. See keyboard::guide. The names of the case and what lies in it begin with S/,
//! those of the board in the case with Power/, those round the finished keyboard with Use/.
use crate::{case::*, enclosure};
use anyhow::{Result, ensure};
use cad::leaded::tube;
use glam::dvec3;
use key_table::Diode;
use keyboard::{
    Case, covers,
    guide::{
        Guide, Kit, board, desk,
        unit::{Layout, Unit, behind},
        wires::{self, WIRE, rounded},
    },
};

/// What stands where.
pub fn unit<'a>(case: &'a Case, all: &'a Solid) -> Unit<'a> {
    Unit {
        layout: Layout {
            tag: "S",
            case,
            deck: &all.deck,
            base: &all.base,
            keys: all.keys.iter().collect(),
            both: true,
            lift,
            dot: covers::dot,
        },
        slider: &all.others["slider"],
        bays: &all.bays,
        // The positive tab of the left one points to the left.
        cells: CELLS.map(|(x, side)| [x, if side < 0. { 180. } else { 0. }]),
        screws: SCREWS.map(|[x, y, turn, _]| [x, y, turn]).to_vec(),
        port: PORT,
        wall: None,
        edge: &[
            ("D11", -1.09, 6.35),
            ("D12", -1.09, 3.81),
            ("D17", 1.09, -6.35),
            ("D18", 1.09, -3.81),
            ("D19", 1.09, -1.27),
        ],
        plus: true,
        doors: ["0", "1"],
    }
}

/// The case with everything in it.
fn solid(g: &mut Guide, kit: &Kit) -> Result<()> {
    let manual = enclosure().join("../manual");
    let mut table = csv::Reader::from_path(manual.join("diodes.csv"))?;
    let diodes: Vec<Diode> = table.deserialize().collect::<Result<_, _>>()?;
    let (case, all) = (case(), build(0.2, covers::BEAMS[0].1)?);
    let unit = unit(&case, &all);
    ensure!(
        diodes.len() == unit.keys.iter().filter(|k| !k.cover()).count(),
        "every key has a diode"
    );
    let wires = wires::read(&manual.join("wires.csv"))?;
    unit.shell(g);
    unit.inside(g, &wires, &diodes, kit)?;
    // Where S1 passes under a diode, as it lies there. On the other drawings all wires lie on top of the parts.
    for w in wires.iter().filter(|w| w.name == "S1" && w.step > 4) {
        // The small steps of the route would only make it look rough so close by.
        let mut way = vec![w.route[0]];
        for &p in &w.route {
            if p.distance(way[way.len() - 1]) > 1.2 {
                way.push(p);
            }
        }
        way.push(w.route[w.route.len() - 1]);
        let way = tube(&rounded(&way, 1.5), WIRE);
        g.key(format!("S/Close/S1/{}", w.step), way);
    }
    board::board(g, kit);
    board::parts(g);
    board::letters(g)?;
    board::populated(g, BOARD);
    g.parts.retain(|name, _| !name.starts_with("Port/"));
    behind(g, "S", &["Power"], BENCH);
    wires::tabs(g, kit, &wires, &[("", "1", true), ("", "2", false)]);
    wires::join(g, &wires, |_| "S")
}

pub fn write() -> Result<()> {
    let kit = Kit::new(&enclosure().join("../../keyboard/key-names.json"))?;
    let mut g = Guide::new(case().frame, |_| 0.);
    solid(&mut g, &kit)?;
    let [low, high] = g.parts["S/Base"].bounds();
    desk::gaps(&mut g, "S", [low[0], high[0]]);
    let port = dvec3(PORT, g.frame.rear() + 0.01, 3.87);
    desk::computer(&mut g, port);
    g.write("solid-keyboard-air")
}
