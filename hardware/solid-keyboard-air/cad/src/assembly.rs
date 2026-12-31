//! Puts the keyboard together by calculation, and checks the tables of its manual against the case.
use crate::{case::*, enclosure, holds::*};
use anyhow::{Context, Result, ensure};
use cad::{M, Parts, TOUCH, block, leaded, overlap, sweep::*, union};
use glam::DVec3;
use key_table::{Diode, WireRow};
use keyboard::leads::{self, WIRE};
use keyboard::{Case, board, covers, fasteners, keys::Key, moves::*};
use rayon::prelude::*;
use std::{fs, path::PathBuf};

fn manual(name: &str) -> PathBuf {
    enclosure().join("../manual").join(name)
}

pub struct Model {
    pub case: Case,
    solid: Solid,
    /// Everything but switches and caps, in the key frame.
    pub all: Parts,
    /// The same in the floor frame.
    pub floor: Parts,
    diodes: Vec<Diode>,
    wires: Vec<WireRow>,
}

impl Model {
    fn new() -> Result<Self> {
        let (case, solid) = (case(), build(0.2, covers::BEAMS[0].1)?);
        let mut all = solid.others.clone();
        let module =
            ["inboard", "inshell", "inshield"].map(|name| all.shift_remove(name).expect("XIAO"));
        for (name, q) in [
            ("base", solid.base.clone()),
            ("deck", solid.deck.clone()),
            (
                "doors",
                union(&solid.bays.each_ref().map(|b| b.door.clone())),
            ),
            ("XIAO", union(&module)),
        ] {
            all.insert(name.into(), q);
        }
        let floor = all
            .iter()
            .map(|(name, q)| (name.clone(), case.frame.to_floor(q)))
            .collect();
        let mut diodes = csv::Reader::from_path(manual("diodes.csv"))?;
        let mut wires = csv::Reader::from_path(manual("wires.csv"))?;
        Ok(Self {
            diodes: diodes.deserialize().collect::<Result<_, _>>()?,
            wires: wires.deserialize().collect::<Result<_, _>>()?,
            case,
            solid,
            all,
            floor,
        })
    }
    pub fn keys(&self) -> Vec<&Key> {
        self.solid.keys.iter().filter(|k| !k.cover()).collect()
    }
    fn covers(&self) -> impl Iterator<Item = &Key> {
        self.solid.keys.iter().filter(|k| k.cover())
    }
}

/// What goes into the base from above, in this order.
fn into_base(m: &Model) -> Result<Vec<Report>> {
    let slider = [
        [0., -3.6, 12.],
        [0., -3.6, 0.1],
        [0., -0.7, 0.1],
        [0., 0., 0.],
    ];
    let module = [[0., -3.15, 11.], [0., -3.15, SHORT], [0., 0., SHORT]];
    // Not the way of the Split Keyboard Air, whose ledges for the rear hooks lie higher.
    let way: [Pose; 9] = [
        [-22., 0., -3., 14.],
        [-22., 0., -3., 3.2],
        [-22., 0., -1.2, 2.],
        [-10., 0., -0.7, 2.],
        [-4., 0., -0.5, 2.],
        [-4., 0., -0.5, 0.35],
        [-2., 0., -0.27, 0.35],
        [0., 0., 0., 0.35],
        [0.; 4],
    ];
    let pivot = [0., board::EDGES.rear + BOARD[1], board::BOTTOM];
    let carrier = joined(&only(&m.floor, &["board", "packages", "switch", "lever"]));
    let still = |names: &[&str]| only(&m.floor, names);
    let steps = |way: &[[f64; 3]]| cad::sweep::steps(way, 8);
    let way = cad::sweep::steps(&way, 20);
    let mut room = Report::new("Board on its way                 nominal   adverse");
    // The last two legs lead between the stops and onto the seat.
    let around = still(&["base", "slider", "XIAO", "nuts"]);
    let gap = nearest(&carrier, pivot, &way[..=120], &joined(&around));
    note(&mut room, "Board to the parts around it", gap, ERROR);
    Ok(vec![
        room,
        slide(
            "slider",
            &m.floor["slider"],
            &steps(&slider),
            still(&["base"]),
        ),
        slide(
            "XIAO",
            &m.floor["XIAO"],
            &steps(&module),
            still(&["base", "slider"]),
        ),
        path("board and switch", &carrier, pivot, &way, around),
    ])
}

/// The holders go into the deck, then the deck with all it carries onto the base.
fn closing(m: &Model) -> Result<Vec<Report>> {
    let [a, b] = &m.solid.bays;
    let holders = &a.high + &b.high;
    let lying = m.case.frame.to_floor(&holders);
    let carried = [
        "deck",
        "sockets",
        "pegs",
        "stabilisers",
        "holder wires",
        "door nuts",
    ];
    // The supply wires stay in the base, the others hang from the deck. Two kinds are loose on the way and left
    // out: those from the XIAO, which still lead back to the base, and those of the holders.
    let (mut hanging, mut lying_wires) = (vec![], vec![]);
    for (wire, tube) in m.wires.iter().zip(tubes(m, BARE)?) {
        match (&*wire.from, &*wire.to) {
            (from, to) if from.starts_with("XIAO ") && to.starts_with("board ") => {
                lying_wires.push(tube);
            }
            (from, _) if from.starts_with("XIAO ") || from.starts_with("holder ") => {}
            _ => hanging.push(tube),
        }
    }
    ensure!(lying_wires.len() == 3, "{} supply wires", lying_wires.len());
    hanging.extend(m.diodes.iter().flat_map(leads::diode));
    let loaded = &(&holders + &joined(&only(&m.all, &carried))) + &union(&hanging);
    let still = [
        "base", "XIAO", "slider", "board", "packages", "switch", "lever", "nuts",
    ];
    let mut still = only(&m.all, &still);
    still.insert("supply wires".into(), union(&lying_wires));
    let toes = union(&HOOKS.map(|x| fasteners::hook(x)[0].clone()));
    let below = joined(&still);
    Ok(vec![
        rise(
            "inverted holders",
            &lying,
            [-10., 0.],
            15,
            only(&m.floor, &["deck"]),
        ),
        close(&loaded, still),
        swing(&toes, &below),
    ])
}

/// Changing the cells of the closed case.
fn cells(m: &Model) -> Result<Vec<Report>> {
    let still = [
        "base",
        "deck",
        "sockets",
        "packages",
        "stabilisers",
        "holder wires",
    ];
    let still = only(&m.floor, &still);
    let bays = m.solid.bays.iter().zip(CELLS).enumerate();
    let reports =
        bays.flat_map(|(i, (bay, (x, side)))| cell(i + 1, &m.case.frame, bay, x, side, &still));
    Ok(reports.collect())
}

fn covers_and_stabilisers(m: &Model) -> Result<Vec<Report>> {
    let mut still = only(&m.all, &["stabilisers", "packages"]);
    still.insert("deck".into(), m.solid.bare.clone());
    let slide = |key: &Key| cover(key, &m.all[&format!("cover {}", key.id)], &still);
    let mut out: Vec<_> = m.covers().map(slide).collect();
    let (deck, stabs) = (&m.all["deck"], &m.all["stabilisers"]);
    for key in m.keys() {
        out.extend(
            stabiliser(key, lift(key), deck, stabs)
                .into_iter()
                .flatten(),
        );
    }
    Ok(out)
}

fn screws(m: &Model) -> Result<Vec<Report>> {
    let (base, deck) = (&m.all["base"], &m.all["deck"]);
    let mut reports = vec![slots()];
    reports.extend(SCREWS.map(|[x, y, turn, _]| case_screw([x, y, turn], base, deck)));
    let mut doors = Report::new("Cells and doors                  nominal   adverse");
    for (i, bay) in m.solid.bays.iter().enumerate() {
        let (holder, n) = (&bay.holder + &bay.lugs, i + 1);
        gap(
            &mut doors,
            &format!("Holder {n} to door"),
            &holder,
            &bay.door,
            0.35,
        );
        gap(
            &mut doors,
            &format!("Cell {n} to door"),
            &bay.coin,
            &bay.door,
            1.,
        );
        // 24 MPa in the rim at a pull of 100 N, 23 in the Split Keyboard Air with its larger ledges.
        reports.push(door_screw(&m.case.frame, bay, base, deck, [2.30, 1.80]));
    }
    reports.push(doors);
    Ok(reports)
}

/// The slider on its whole way, with the play on either side of the lever, and the plug beside it.
fn slider(m: &Model) -> Result<Vec<Report>> {
    let mut report = Report::new("Slider and plug                  nominal   adverse");
    let way: Vec<_> = cad::linspace(-0.33, 1.83, 5)
        .map(|x| m.floor["slider"].translate(x, 0., 0.))
        .collect();
    let way = union(&way);
    for name in ["base", "deck", "board", "switch", "XIAO", "sockets"] {
        gap(
            &mut report,
            &format!("Slider to {name}"),
            &way,
            &m.floor[name],
            0.28,
        );
    }
    let f = m.case.frame.rear();
    // The grip of the plug is 12.4 x 6.5 and ends 0.12 behind the port.
    let plug = block(PORT - 6.2, PORT + 6.2, f + 0.12, f + 18.12, 1.075, 7.575);
    gap(&mut report, "Plug to base", &plug, &m.floor["base"], 0.045);
    gap(&mut report, "Plug to slider", &plug, &way, 11.);
    Ok(vec![report])
}

fn diodes(m: &Model) -> Result<Vec<Report>> {
    // R40 has no more room than the error of one part, which is enough: the leads are bent by hand.
    let mut report = leads::diodes(&m.keys(), lift, &m.diodes, ERROR)?;
    let [bodies, tabs]: [Vec<_>; 2] = {
        let (a, b) = m
            .diodes
            .iter()
            .map(leads::diode)
            .map(|[a, b]| (a, b))
            .unzip();
        [a, b]
    };
    for (i, d) in m.diodes.iter().enumerate() {
        let near = |q: &M| bodies[i].min_gap(q, 1.);
        for (name, q) in m.all.iter().filter(|(name, _)| *name != "sockets") {
            if near(q) < ERROR - 0.001 || overlap(&tabs[i], q) >= TOUCH {
                report
                    .faults
                    .push(format!("diode of {} to {name} {:.3} mm", d.key, near(q)));
            }
        }
        for (other, q) in m.diodes.iter().zip(&bodies).skip(i + 1) {
            report.expect(
                near(q) > ERROR,
                format!("diodes of {} and {}", d.key, other.key),
            );
        }
    }
    Ok(vec![report])
}

/// Every wire but for `bare` mm at its ends, in the key frame.
fn tubes(m: &Model, bare: f64) -> Result<Vec<M>> {
    let tube = |w: &WireRow| {
        let way: Vec<_> = w.way()?.into_iter().map(DVec3::from).collect();
        let ends =
            [way[0], way[way.len() - 1]].map(|p| M::sphere(bare, 24).translate(p.x, p.y, p.z));
        Ok(&leaded::wire(&way, WIRE) - &union(&ends))
    };
    m.wires.par_iter().map(tube).collect()
}

/// The insulation is off for so many mm at a solder joint.
const BARE: f64 = 1.3;

/// The wires lie against parts on purpose, but in none of them.
fn wires(m: &Model) -> Result<Vec<Report>> {
    /// Insulation gives way by so many mm³.
    const PRESSED: f64 = 0.02;
    let mut still = m.all.clone();
    let bodies = m.diodes.iter().map(|d| {
        let (at, way) = (DVec3::new(d.x, d.y, d.z), DVec3::new(d.way_x, d.way_y, 0.));
        leaded::between(at - way * 1.95, at + way * 1.95, 2.0, 20)
    });
    still.insert("diodes".into(), union(&bodies.collect::<Vec<_>>()));
    let tubes = tubes(m, BARE)?;
    let name = |i: usize| format!("{}/{}", m.wires[i].wire, m.wires[i].step);
    let mut report = Report::new(format!("{} ways of wires", tubes.len()));
    report.faults = (0..tubes.len())
        .into_par_iter()
        .flat_map_iter(|i| {
            let parts = still.iter().map(|(part, q)| (part.clone(), q));
            let own = &m.wires[i].wire;
            let others = (i + 1..tubes.len()).filter(|&j| m.wires[j].wire != *own);
            let others = others.map(|j| (name(j), &tubes[j]));
            let hits = parts.chain(others).filter_map(|(what, q)| {
                let volume = overlap(&tubes[i], q);
                (volume > PRESSED).then(|| format!("{} in {what}: {volume:.3} mm³", name(i)))
            });
            hits.collect::<Vec<_>>()
        })
        .collect();
    Ok(vec![report])
}

/// The numbers in parts.json are those of the case.
fn counts(m: &Model) -> Result<Vec<Report>> {
    let table: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(manual("parts.json"))?)?;
    let screws = SCREWS.len() + m.solid.bays.len();
    let wide = m.keys().iter().filter(|k| k.stabiliser.is_some()).count();
    let mut report = Report::new("parts.json");
    for (name, count) in [("stabiliser", wide), ("screw", screws), ("nut", screws)] {
        let listed = table[name]["count"].as_u64().context("no count")?;
        report.expect(
            listed == count as u64,
            format!("{listed} {name}s, not {count}"),
        );
    }
    Ok(vec![report])
}

pub fn check() -> Result<()> {
    let m = Model::new()?;
    let tests = [
        into_base,
        closing,
        cells,
        covers_and_stabilisers,
        screws,
        slider,
        diodes,
        wires,
        counts,
        holds,
        length,
        opening,
    ];
    let reports: Vec<_> = tests
        .par_iter()
        .map(|test| test(&m))
        .collect::<Result<_>>()?;
    let mut faults = 0;
    for report in reports.iter().flatten() {
        report.print();
        faults += report.faults.len();
    }
    ensure!(faults == 0, "{faults} faults");
    Ok(())
}

/// Run them with `--release`: a spoiled part must be found, with its name.
#[cfg(test)]
mod tests {
    use super::*;

    impl Model {
        /// Adds a cube of 1 mm to a part, given in the floor frame.
        fn lump(mut self, name: &str, [x, y, z]: [f64; 3]) -> Self {
            let q = &self.floor[name] + &block(x, x + 1., y, y + 1., z, z + 1.);
            self.all.insert(name.into(), self.case.frame.from_floor(&q));
            self.floor.insert(name.into(), q);
            self
        }
    }

    fn finds(reports: Result<Vec<Report>>, what: &str, fault: &str) {
        let reports = reports.unwrap();
        let found = reports.iter().filter(|r| r.what.contains(what));
        let faults: Vec<_> = found.flat_map(|r| &r.faults).collect();
        assert!(
            faults.iter().any(|f| f.contains(fault)),
            "{what}: {fault} not in {faults:?}"
        );
    }

    #[test]
    fn lumps_in_the_way() {
        // Over the place of the board.
        let m = Model::new().unwrap().lump("base", [50., 80., 8.]);
        finds(into_base(&m), "board and switch", ": base");
        let m = Model::new().unwrap().lump("board", [HOOKS[0], 88., 4.]);
        finds(closing(&m), "Rear hook swing", "too close");
        let m = Model::new().unwrap().lump("base", [CELLS[0].0, 13., -2.]);
        finds(cells(&m), "cell 1", ": base");
    }

    #[test]
    fn floor_under_a_screw() {
        let [x, y, ..] = SCREWS[1];
        let mut m = Model::new().unwrap();
        let end = fasteners::head(y) - 5.5;
        let q = &m.all["base"] + &block(x - 1., x + 1., y - 1., y + 1., end, end + 0.2);
        m.all.insert("base".into(), q);
        finds(screws(&m), "x124.00", "the longest screw in the base");
    }

    #[test]
    fn missing_lip() {
        let mut m = Model::new().unwrap();
        let q = &m.all["base"] - &keyboard::shell::lip(&m.case);
        m.all.insert("base".into(), q);
        for side in ["deck right", "deck left", "deck back", "deck forward"] {
            finds(holds(&m), side, "place 1");
        }
    }

    #[test]
    fn missing_hook_and_raised_supply_wire() {
        let mut m = Model::new().unwrap();
        let q = &m.all["base"] - &fasteners::hook(HOOKS[3])[1];
        m.all.insert("base".into(), q);
        finds(holds(&m), "deck up", "place 4");
        let wire = |w: &&mut WireRow| w.from == "XIAO 5V";
        let wire = m.wires.iter_mut().find(wire).unwrap();
        let way = wire.way().unwrap();
        // As high as the hooks swing.
        let raised = way.iter().map(|[x, y, _]| format!("{x} {y} -1"));
        wire.route = raised.collect::<Vec<_>>().join("; ");
        finds(closing(&m), "loaded deck", "supply wires");
    }

    #[test]
    fn moved_diode_and_wire() {
        let mut m = Model::new().unwrap();
        m.diodes[0].z += 0.5;
        finds(diodes(&m), "60 diodes", "L00 diode to L00 socket");
        let way = m.wires[0].way().unwrap();
        let raised = way.iter().map(|[x, y, z]| format!("{x} {y} {}", z + 1.));
        m.wires[0].route = raised.collect::<Vec<_>>().join("; ");
        finds(wires(&m), "ways of wires", "S0/1 in deck");
    }
}
