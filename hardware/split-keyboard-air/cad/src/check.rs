//! Checks the published prints of the case and puts each half together by calculation. An error is one
//! displacement of 0.30 mm between two parts, not a sum of several.
mod fit;

use crate::case::*;
use crate::outlet::breakout;
use anyhow::{Context, Result, ensure};
use cad::sweep::*;
use cad::*;
use key_table::Diode;
use keyboard::{
    Case, board, covers, fasteners,
    guide::wires::{self, Wire},
    keys::Key,
    moves::*,
    prints,
};
use rayon::prelude::*;
use std::path::PathBuf;

type Test = fn(&Model) -> Result<Vec<Report>>;

/// One half with all that is built into it.
struct Model {
    r: usize,
    case: Case,
    half: Half,
    /// Everything that is in the closed case, in the key frame.
    all: Parts,
    /// The same in the floor frame.
    floor: Parts,
    /// The folder of the published prints.
    prints: PathBuf,
    /// The wires that lie in this half.
    wires: Vec<Wire>,
    /// The diodes of both halves.
    diodes: Vec<Diode>,
}

impl Model {
    fn new(r: usize) -> Result<Self> {
        let (case, half) = (case(r), half(r));
        let mut all = half.parts.clone();
        let modules = ["inboard", "inshell", "inshield"]
            .map(|name| all.shift_remove(name).expect("the controller"));
        all.insert("controller".into(), union(&modules));
        let (pcb, bodies, solder) = board::carrier(&case, r == 1, shift(r));
        let [a, b] = &half.bays;
        let lids: Vec<_> = rows(r).filter(|k| k.cover()).map(lid).collect();
        for (name, q) in [
            ("base", half.base.clone()),
            ("deck", half.deck.clone()),
            ("holder", &a.holder + &b.holder),
            ("wire", &a.wire + &b.wire),
            ("door", &a.door + &b.door),
            ("coin", &a.coin + &b.coin),
            ("door bolts", &a.screw + &b.screw),
            ("door nuts", &a.nut + &b.nut),
            ("lids", union(&lids)),
            ("pcb", pcb),
            ("packages", &joined(&bodies) + &solder),
        ] {
            all.insert(name.into(), q);
        }
        if r == 1 {
            let part = breakout(&case);
            let part = union(&[part.shell, part.wings, part.anchors, part.lands]);
            all.insert("outlet".into(), case.frame.from_floor(&part));
        }
        // Manifold works a shape out when it is first asked for it, and each copy in another frame by itself.
        let shapes: Vec<_> = all.values().chain([&half.bare, &half.flat]).collect();
        shapes.into_par_iter().for_each(|q| {
            let _ = q.num_tri();
        });
        let floor = all
            .iter()
            .map(|(name, q)| (name.clone(), case.frame.to_floor(q)));
        let mut wires = wires::read(&manual("wires.csv"))?;
        wires.retain(|w| w.half == ["L", "R"][r]);
        let mut diodes = csv::Reader::from_path(manual("diodes.csv"))?;
        Ok(Self {
            floor: floor.collect(),
            diodes: diodes.deserialize().collect::<Result<_, _>>()?,
            wires,
            prints: enclosure().join("stl"),
            r,
            case,
            half,
            all,
        })
    }

    fn keys(&self) -> impl Iterator<Item = &'static Key> {
        rows(self.r).filter(|k| !k.cover())
    }

    fn covers(&self) -> impl Iterator<Item = &'static Key> {
        rows(self.r).filter(|k| k.cover())
    }

    /// What lies in the open base, bottom first.
    fn stock(&self) -> Vec<&'static str> {
        let mut names = vec!["base", "controller", "button"];
        names.extend((self.r == 1).then_some("outlet"));
        names
    }
}

/// These parts, all of which must exist.
fn some(parts: &Parts, names: &[&str]) -> Parts {
    let named = names
        .iter()
        .map(|&name| (name.to_owned(), parts[name].clone()));
    named.collect()
}

fn manual(name: &str) -> PathBuf {
    enclosure().join("../manual").join(name)
}

/// What goes into the base from above, in this order.
fn into_base(m: &Model) -> Result<Vec<Report>> {
    let q = |name: &str| &m.floor[name];
    let pan = || some(&m.floor, &["base"]);
    // The controller goes in beside the pins of its board, then under its stop.
    let x = [1., -1.][m.r];
    let controller = [
        [x, -3.15, 11.],
        [x, -3.15, 2.],
        [0., -3.15, 2.],
        [0., -3.15, SHORT],
        [0., 0., SHORT],
    ];
    let knob = [
        [0., -4.25, 12.],
        [0., -4.25, 0.1],
        [0., -0.7, 0.1],
        [0., 0., 0.],
    ];
    let mut reports = vec![
        slide("knob", q("button"), &steps(&knob, 6), pan()),
        slide("XIAO", q("controller"), &steps(&controller, 6), pan()),
    ];
    if m.r == 1 {
        let way = [[0., -3.15, 11.], [0., -3.15, SHORT], [0., 0., SHORT]];
        reports.push(slide("4396", q("outlet"), &steps(&way, 6), pan()));
    }

    // The rear edge stays low under the three ledges, and the switch enters the open fork from above. The
    // way is the one of the guide.
    let tracks = std::fs::read_to_string(manual("tracks.json"))?;
    let track = &serde_json::from_str::<serde_json::Value>(&tracks)?["Board"];
    let numbers = |v: &serde_json::Value| serde_json::from_value::<Vec<f64>>(v.clone());
    let pivot = [0., board::EDGES.rear, board::BOTTOM];
    let own = numbers(&track["pivot"])?;
    ensure!(
        own.len() == 3 && own.iter().zip(pivot).all(|(a, b)| (a - b).abs() < 1e-4),
        "the board turns about {own:?} in tracks.json, not {pivot:?}"
    );
    ensure!(
        numbers(&track["axis"])? == [1., 0., 0.],
        "axis of the board"
    );
    let way: Vec<[f64; 5]> = serde_json::from_value(track["keys"].clone())?;
    ensure!(
        way.last() == Some(&[1., 0., 0., 0., 0.]),
        "end of the board"
    );
    let way: Vec<Pose> = way
        .iter()
        .map(|&[_, angle, x, y, z]| [angle, x, y, z])
        .collect();
    let board = joined(&some(&m.floor, &["pcb", "packages", "switch", "lever"]));
    let mut still = m.stock();
    still.push("nut");
    let still = some(&m.floor, &still);
    reports.push(path(
        "board and switch",
        &board,
        pivot,
        &steps(&way, 20),
        still,
    ));
    Ok(reports)
}

/// The holders go into the deck, then the deck with all it carries onto the base.
fn closing(m: &Model) -> Result<Vec<Report>> {
    let [a, b] = &m.half.bays;
    let holders = &a.high + &b.high;
    let lying = m.case.frame.to_floor(&holders);
    let deck = some(&m.floor, &["deck"]);
    let carried = ["deck", "socket", "peg", "stab", "wire", "door nuts"];
    let loaded = &holders + &joined(&some(&m.all, &carried));
    let mut still = m.stock();
    still.extend(["pcb", "packages", "switch", "lever", "nut"]);
    let still = some(&m.all, &still);
    let toes = union(&HOOKS[m.r].map(|x| fasteners::hook(x)[0].clone()));
    // The hooks swing past the wires of the board before they reach their seat.
    let below = &joined(&still) + &fit::board_wires(m)?;
    let mut seat =
        Report::new("Contacts on a single 0.30 mm shift at the seat (+x +y +z -x -y -z)");
    let level = m.case.frame.to_floor(&loaded);
    for (what, q, on) in [
        ("XIAO", &m.floor["controller"], "base"),
        ("holders on deck", &lying, "deck"),
        ("knob", &m.floor["button"], "base"),
        ("deck", &level, "base"),
    ] {
        seat.notes.push(contacts(what, q, &m.floor[on]));
    }
    Ok(vec![
        rise("inverted holders", &lying, [-10., 0.], 15, deck),
        close(&loaded, still),
        swing(&toes, &below),
        seat,
    ])
}

/// Changing the cells of the closed case.
fn cells(m: &Model) -> Result<Vec<Report>> {
    let still = ["base", "deck", "socket", "packages", "stab", "wire"];
    let still = some(&m.floor, &still);
    let bays = m.half.bays.iter().zip(CELLS[m.r]).enumerate();
    let reports = bays.flat_map(|(i, (bay, x))| {
        let side = place(&m.case, x).side;
        cell(i + 1, &m.case.frame, bay, x, side, &still)
    });
    Ok(reports.collect())
}

fn slides(m: &Model) -> Result<Vec<Report>> {
    let mut still = some(&m.all, &["stab", "packages"]);
    still.insert("deck".into(), m.half.bare.clone());
    let slide = |key: &Key| {
        let mut still = still.clone();
        for other in m.covers().filter(|other| other.id != key.id) {
            let catch = covers::hook(other, 0.20, covers::BEAMS[0].1);
            still.insert(format!("spring catch of {}", other.id), catch);
            // R10 goes on before R00 and L16 before L07.
            let later = [("R10", "R00"), ("L16", "L07")];
            if !later.contains(&(key.id.as_str(), other.id.as_str())) {
                still.insert(format!("cover {}", other.id), lid(other));
            }
        }
        cover(key, &lid(key), &still)
    };
    Ok(m.covers().map(slide).collect())
}

fn stabilisers(m: &Model) -> Result<Vec<Report>> {
    let (deck, stabs) = (&m.all["deck"], &m.all["stab"]);
    let reports = m.keys().filter_map(|k| stabiliser(k, lift(k), deck, stabs));
    Ok(reports.flatten().collect())
}

/// Checks the halves, 0 for the left one.
pub fn check(halves: &[usize]) -> Result<()> {
    let models: Vec<_> = halves
        .par_iter()
        .map(|&r| Model::new(r))
        .collect::<Result<_>>()?;
    let tests: [Test; 12] = [
        fit::diodes,
        fit::files,
        fit::neck,
        fit::overlaps,
        fit::screws,
        fit::gaps,
        fit::wires,
        into_base,
        closing,
        cells,
        slides,
        stabilisers,
    ];
    let jobs = models
        .par_iter()
        .flat_map(|m| tests.par_iter().map(move |test| test(m)));
    let reports: Vec<_> = jobs.collect::<Result<_>>()?;
    let mut faults = 0;
    for (m, reports) in models.iter().zip(reports.chunks(tests.len())) {
        println!("{}", ["Left", "Right"][m.r]);
        for report in reports.iter().flatten() {
            report.print();
            faults += report.faults.len();
        }
    }
    ensure!(faults == 0, "{faults} faults");
    println!("Nominal paths clear. Gauge the wire ends and the plug shoulder.");
    println!(
        "Push in each stabiliser before the socket of its key. Check the return at both ends."
    );
    Ok(())
}

/// Run them with `--release`: a spoiled part must be found, with its name.
#[cfg(test)]
mod tests {
    use super::*;

    fn left() -> Model {
        Model::new(0).unwrap()
    }

    impl Model {
        /// Another shape for a part, given in the floor frame.
        fn with(mut self, name: &str, change: impl Fn(&M) -> M) -> Self {
            let q = change(&self.floor[name]);
            self.all.insert(name.into(), self.case.frame.from_floor(&q));
            self.floor.insert(name.into(), q);
            self
        }
    }

    /// A lump, given in the floor frame.
    fn lump(x: f64, y: f64, z: f64, size: f64) -> M {
        block(x, x + size, y, y + size, z, z + size)
    }

    fn finds(reports: Vec<Report>, what: &str, fault: &str) {
        let found = reports.iter().filter(|r| r.what.contains(what));
        let faults: Vec<_> = found.flat_map(|r| &r.faults).collect();
        let all: Vec<_> = reports.iter().map(|r| (&r.what, &r.faults)).collect();
        assert!(
            faults.iter().any(|f| f.contains(fault)),
            "{what}: {fault} not in {all:#?}"
        );
    }

    /// Writes `spoiled` in place of one print of the left half and checks that file.
    fn file(name: &str, spoil: impl Fn(&dyn Fn(&str) -> M) -> M) -> Vec<Report> {
        let (mut m, folder) = (left(), tempfile::tempdir().unwrap());
        let published = |name: &str| read(m.prints.join(format!("{name}.stl"))).unwrap();
        let q = spoil(&published);
        write(folder.path().join(format!("{name}.stl")), &q).unwrap();
        m.prints = folder.path().into();
        vec![fit::file(&m, name, &printed(0, &m.half)[name]).unwrap()]
    }

    #[test]
    fn thin_wall() {
        // A rib of 0.9 mm on the floor, in the desk frame.
        let rib = block(70., 70.9, 40., 60., 1., 5.);
        let reports = file("left-base", |read| &read("left-base") + &rib);
        finds(reports, "left-base", "along x, a wall of 0.90000 mm");
    }

    #[test]
    fn thin_ring_band() {
        for name in ["left-base", "left-base-flat"] {
            let reports = file(name, |read| {
                &read(name) - &block(65., 70., 30., 34., 2.30, 2.50)
            });
            finds(reports, name, "ring band missing or too thin");
        }
    }

    #[test]
    fn stale_file() {
        let notch = lump(20., 6., -0.1, 0.5);
        let reports = file("left-door-1", |read| &read("left-door-1") - &notch);
        finds(reports, "left-door-1", "mm³ apart from the drawn part");
    }

    #[test]
    fn wrong_file() {
        let reports = file("left-deck", |read| read("left-deck-flex"));
        finds(reports, "left-deck", "beam under L07: 1.030 mm");
        let reports = file("left-base", |read| read("left-base-flat"));
        finds(reports, "left-base", "ring pocket");
    }

    #[test]
    fn missing_file() {
        let mut m = left();
        m.prints = "nowhere".into();
        finds(
            fit::files(&m).unwrap(),
            "cover-L07.stl",
            "nowhere/cover-L07.stl",
        );
    }

    #[test]
    fn thin_door_post() {
        let m = left();
        let bay = &m.half.bays[0];
        let frame = &m.case.frame;
        let deck = frame.world(&m.all["deck"]);
        assert!(door_post(frame, bay, &deck).is_empty());
        let [x, y] = bay.xy;
        let slot = block(x - 2.5, x + 4., y - 2.6, y - 2.4, 0., 20.);
        assert!(!door_post(frame, bay, &(&deck - &frame.world(&frame.low(&slot)))).is_empty());
    }

    #[test]
    fn hole_in_the_neck() {
        let m = left().with("deck", |q| q - &block(60., 61., 0., 8., 10., 13.));
        finds(fit::neck(&m).unwrap(), "neck", "gap in it, latched");
    }

    #[test]
    fn missing_gap() {
        let m = left().with("pcb", |q| q.translate(0., 0., 0.1));
        let reports = fit::gaps(&m).unwrap();
        finds(reports, "Clearances", "PCB to deck: 0.25");
        let m = left().with("base", |q| q.translate(0., 0., 0.05));
        let reports = fit::gaps(&m).unwrap();
        finds(reports, "Clearances", "stab to base: 0.10");
    }

    #[test]
    fn overlapping_parts() {
        let m = left().with("pcb", |q| q.translate(0., 0., 0.5));
        let reports = fit::overlaps(&m).unwrap();
        finds(reports, "without overlap", "deck and pcb overlap");
        let [x, y] = m.keys().next().unwrap().stem;
        let m = left().with("deck", |q| {
            q + &m.case.frame.to_floor(&lump(x + 6., y, 0.2, 1.))
        });
        let reports = fit::overlaps(&m).unwrap();
        finds(reports, "switches", "L00 does not go into the deck");
    }

    #[test]
    fn wire_and_diode_too_close() {
        let mut m = left();
        for wire in &mut m.wires {
            if wire.name == "BT1" {
                wire.route.iter_mut().for_each(|p| p.z += 0.05);
            }
        }
        finds(fit::wires(&m).unwrap(), "Wires", "BT1 exit to deck: 0.27");
        let reports = fit::wires(&m).unwrap();
        assert!(reports[0].faults.iter().all(|f| !f.contains("board stop")));
        for wire in &mut m.wires {
            wire.route.iter_mut().for_each(|p| p.x += 1.);
        }
        finds(fit::wires(&m).unwrap(), "Wires", "to a board stop");
        m.diodes[0].z += 0.5;
        finds(
            fit::diodes(&m).unwrap(),
            "diodes",
            "L00 diode to L00 socket",
        );
    }

    #[test]
    fn moved_screw() {
        let m = left();
        let (base, deck) = (&m.all["base"], &m.all["deck"]);
        let [x, y, turn] = BOSSES[0][0];
        finds(
            vec![case_screw([x + 0.5, y, turn], base, deck)],
            "Top screw",
            "head of the screw",
        );
        let mut bay = m.half.bays[0].clone();
        bay.xy[0] += 0.5;
        let reports = vec![door_screw(&m.case.frame, &bay, base, deck, fit::RIM)];
        finds(reports, "Door screw", "the longest screw in the deck");
    }

    #[test]
    fn lumps_in_the_base() {
        // One over the rear edge of the board, one before the slider and one behind the XIAO.
        let f = left().case.frame.rear();
        let lumps = [
            lump(80., board::EDGES.rear - 1., 6., 1.),
            lump(board::PCB.parts["SW1"].x + shift(0)[0], f - 4., 8., 1.),
            lump(PORT, f - 24., 4., 1.),
        ];
        let m = left().with("base", |q| q + &union(&lumps));
        for what in ["board and switch", "knob", "XIAO"] {
            finds(into_base(&m).unwrap(), what, ": base");
        }
    }

    #[test]
    fn lumps_under_the_deck() {
        // Before the rear edge the hooks swing past it, and one is in the room for a holder.
        let [x, ..] = HOOKS[0];
        let m = left().with("pcb", |q| q + &lump(x, 88., 4., 2.));
        finds(closing(&m).unwrap(), "loaded deck", ": pcb");
        finds(closing(&m).unwrap(), "Rear hook swing", "too close");
        let m = left().with("deck", |q| q + &lump(CELLS[0][0], 13., 6., 1.));
        finds(closing(&m).unwrap(), "inverted holders", ": deck");
    }

    #[test]
    fn door_too_near_the_holder_or_the_cell() {
        let mut m = left();
        let frame = &m.case.frame;
        let disc = frame.low(&keyboard::cyl(CELLS[0][0], 13.3, 9.7, 0.9, 1.5));
        m.half.bays[0].door.add(&disc);
        finds(
            fit::gaps(&m).unwrap(),
            "Clearances",
            "bay 1 max holder to door",
        );
        finds(cells(&m).unwrap(), "door 1", "lugs of the holder");

        let mut m = left();
        let disc = keyboard::cyl(CELLS[0][0], 13.3, 8.7, 0.9, 1.8);
        m.half.bays[0].door.add(&m.case.frame.low(&disc));
        finds(fit::gaps(&m).unwrap(), "Clearances", "cell 1 to door");
    }

    #[test]
    fn blocked_cell() {
        let m = left().with("base", |q| q + &lump(CELLS[0][0], 1., -0.5, 2.));
        finds(cells(&m).unwrap(), "door 1", ": base");
        let m = left().with("base", |q| q + &lump(CELLS[0][0], 13., -2., 1.));
        finds(cells(&m).unwrap(), "cell 1", ": base");
    }

    #[test]
    fn blocked_cover_and_stabiliser() {
        let mut m = left();
        // Where the shoe of the cover slides along.
        let key = m.covers().find(|k| k.id == "L40").unwrap();
        m.half.bare = &m.half.bare + &lump(key.start + 10., 1.5, 4.8, 0.5);
        finds(slides(&m).unwrap(), "L40 cover", "deck");
        let [x, _] = m.keys().find_map(|k| k.stabiliser).unwrap();
        let y = m.keys().find(|k| k.stabiliser.is_some()).unwrap().y;
        let bar = m.case.frame.to_floor(&lump(x, y, -2., 1.));
        let m = m.with("deck", |q| q + &bar);
        finds(stabilisers(&m).unwrap(), "stabiliser", ": deck");
    }
}
