//! Run `cargo run -p pcb-check` to verify KiCad 10 boards and hand-wired circuits.
//! Regenerate the Gerbers with `cargo run -p pcb-check -- --write-gerbers`.
mod geometry;
mod pro;
mod split;
mod vias;
mod wired;
mod wires;

use anyhow::{Context, Result, ensure};
use geo::{BoundingRect, Coord, LineString};
use pcb_check::gerber::{LAYERS, check_fills, check_gerbers};
use pcb_check::kicad;
use pro::Line;
use roxmltree::{Document, Node};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

type Nets = BTreeMap<String, String>;

fn connect(map: &mut Nets, net: &str, pins: &str) {
    for pin in pins.split_whitespace() {
        assert!(
            map.insert(pin.into(), net.into()).is_none(),
            "Duplicate expectation for {pin}"
        );
    }
}

// Page Turner Prod2-TH and both keyboard halves share the same
// slide, drain/source orientation, USB gate drive and ground return.
fn through_hole_supply(map: &mut Nets, usb: &str) {
    connect(map, "CELL+", "C1.1 SW1.2");
    connect(map, "VSW", "SW1.3 Q1.3");
    connect(map, "3V3", "A1.12 Q1.1 C2.1");
    connect(map, "GND", "A1.13 C1.2 C2.2 R1.2");
    connect(map, usb, "A1.14 Q1.2 R1.1");
    connect(map, "NC", "SW1.1");
}

fn expected(mount: Mount) -> Nets {
    let mut map = Nets::new();
    connect(&mut map, "CELL+", "BT1.1 TP1.1");
    connect(&mut map, "VSW", "TP2.1");
    connect(&mut map, "3V3", "TP3.1");
    connect(&mut map, "GND", "BT1.2 SW2.2 SW3.2 TP4.1");
    connect(&mut map, "LEFT", "A1.2 SW2.1");
    connect(&mut map, "RIGHT", "A1.4 SW3.1");
    connect(&mut map, "NC", "A1.9");
    if mount == Mount::ThroughHole {
        through_hole_supply(&mut map, "USB5");
    } else {
        connect(&mut map, "CELL+", "C1.1 C2.1 SW1.2");
        connect(&mut map, "VSW", "SW1.3 C3.1 U1.1 U1.3");
        connect(&mut map, "3V3", "A1.12 C4.1 U1.5");
        connect(&mut map, "GND", "A1.13 C1.2 C2.2 C3.2 C4.2 U1.2");
        connect(&mut map, "NC", "SW1.1 A1.3 A1.10 A1.11 U1.4");
    }
    map
}

fn net_name(name: &str) -> &str {
    if name.starts_with("unconnected-") {
        "NC"
    } else {
        name.trim_start_matches('/')
    }
}

fn schematic(doc: &Document) -> Result<Nets> {
    let mut pins = Nets::new();
    for net in doc.descendants().filter(|n| n.has_tag_name("net")) {
        let name = net_name(net.attribute("name").context("Unnamed net")?);
        for node in net.children().filter(|n| n.has_tag_name("node")) {
            let key = format!(
                "{}.{}",
                node.attribute("ref").context("Missing ref")?,
                node.attribute("pin").context("Missing pin")?
            );
            ensure!(
                pins.insert(key.clone(), name.into()).is_none(),
                "Duplicate {key}"
            );
        }
    }
    Ok(pins)
}

fn compare(source: &str, pins: &Nets, target: &Nets) -> Result<()> {
    for (key, want) in target {
        let actual = pins
            .get(key)
            .with_context(|| format!("{source} missing {key}"))?;
        ensure!(
            actual == want,
            "{source} {key} expected {want}, found {actual}"
        );
    }
    ensure!(pins.len() == target.len(), "{source} has unexpected pins");
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mount {
    Surface,
    ThroughHole,
}

#[derive(Clone, Copy)]
enum Board {
    PageTurner(Mount),
    Port,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    /// The Solid Keyboard Air is not divided.
    Whole,
}

impl Side {
    fn code(self) -> &'static str {
        match self {
            Self::Left => "L",
            Self::Right => "R",
            Self::Whole => "",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Whole => "solid",
        }
    }
    fn holds(self, key: &key_table::Key) -> bool {
        self == Self::Whole || key.side == self.code()
    }
    /// Rows and columns of its matrix.
    fn matrix(self) -> [usize; 2] {
        match self {
            Self::Left => [5, 6],
            Self::Right => [6, 6],
            Self::Whole => [8, 8],
        }
    }
}

// Only board projects have a layout. Do not infer this from a possibly missing PCB file.
#[derive(Clone, Copy)]
enum Project {
    Layout(Board),
    Wiring(Side),
    /// One board with all parts on it.
    Whole(Line, Side),
    /// The wired Air on four layers, with hand-soldered sockets.
    AirSe(Side),
    ProSe(Side),
}

impl Project {
    fn path(self) -> (&'static str, &'static str) {
        match self {
            Self::Layout(Board::PageTurner(Mount::Surface)) => ("page-turner", "prod2-sm"),
            Self::Layout(Board::PageTurner(Mount::ThroughHole)) => ("page-turner", "prod2-th"),
            Self::Layout(Board::Port) => ("keyboard", "board"),
            Self::Wiring(Side::Whole) => ("solid-keyboard-air", "solid"),
            Self::Wiring(side) => ("split-keyboard-air", side.name()),
            Self::Whole(Line::Pro, Side::Whole) => ("solid-keyboard-pro", "solid"),
            Self::Whole(Line::Pro, side) => ("split-keyboard-pro", side.name()),
            Self::Whole(Line::Dome, Side::Whole) => ("solid-keyboard-120", "solid"),
            Self::Whole(Line::Dome, side) => ("split-keyboard-120", side.name()),
            Self::ProSe(Side::Whole) => ("solid-keyboard-pro-se", "solid"),
            Self::ProSe(side) => ("split-keyboard-pro-se", side.name()),
            Self::AirSe(Side::Whole) => ("solid-keyboard-air-se", "solid"),
            Self::AirSe(side) => ("split-keyboard-air-se", side.name()),
        }
    }
}

fn point(n: Node, x: &str, y: &str) -> Option<Coord> {
    let x = n.attribute(x)?.parse().ok()?;
    let y = n.attribute(y)?.parse().ok()?;
    Some(Coord { x, y })
}

// IPC-2581 exports both board and footprint lettering as strokes in board coordinates.
// The text Location is zero. Match each pad to the nearest word centre, per face.
fn legends(doc: &Document, kind: Board) -> Result<()> {
    let layer = |name: &str| {
        doc.descendants()
            .find(|n| n.has_tag_name("LayerFeature") && n.attribute("layerRef") == Some(name))
            .with_context(|| format!("Missing {name}"))
    };
    let port = matches!(kind, Board::Port);
    let sm = matches!(kind, Board::PageTurner(Mount::Surface));
    let mut pads = Vec::new();
    // Only the power switch of the shared board lies on the front alone.
    let front = layer("F.Cu")?
        .descendants()
        .filter(|n| port && n.attribute("componentRef") == Some("SW1"));
    let back = layer("B.Cu")?.descendants();
    for pin in back.chain(front).filter(|n| n.has_tag_name("PinRef")) {
        let part = pin.attribute("componentRef").context("Missing reference")?;
        let number = pin.attribute("pin").context("Missing pin")?;
        let pad = pin.parent().context("Missing pad")?;
        let Some(name) = pad.parent().and_then(|n| n.attribute("net")) else {
            continue;
        };
        let net = net_name(name);
        let key = format!("{part}.{number}");
        let label = match (key.as_str(), net) {
            ("C1.1" | "C1.2", _) if sm => continue,
            ("C1.1" | "BT1.1", _) => "+",
            ("C1.2" | "BT1.2", _) => "-",
            ("TP1.1", "CELL+") if sm => "+",
            ("TP1.1", "CELL+") => "B+",
            ("TP2.1", "VSW") => "IN",
            ("TP3.1", "3V3") => "3V",
            ("TP4.1", "GND") => "G",
            ("Q1.1", _) if !port => "S",
            ("Q1.2", _) if !port => "G",
            ("Q1.3", _) if !port => "D",
            ("SW1.1", "NC") if port => "OFF",
            ("SW1.2", "CELL+") if port => "SW1",
            ("SW1.3", "VSW") if port => "ON",
            _ if !part.starts_with('J') => continue,
            ("J4.3", "GND") => "G2",
            ("J4.4", "GND") => "G3",
            (_, "BT1") => "B1",
            (_, "BT2") => "B2",
            (_, "OUT") => "V",
            (_, "CC1") => "A5",
            (_, "CC2") => "B5",
            (_, "GND") => "G",
            _ => net,
        };
        let at = pad
            .children()
            .find_map(|n| point(n, "x", "y"))
            .context("Missing pad location")?;
        pads.push((key, net, label, at));
    }
    let sides: &[&str] = if port {
        &["F.Silkscreen", "B.Silkscreen"]
    } else {
        &["B.Silkscreen"]
    };
    for side in sides {
        let silk = layer(side)?;
        let mut words = Vec::new();
        for text in silk
            .descendants()
            .filter(|n| n.attribute("name") == Some("TEXT"))
        {
            let word = text.attribute("value").context("Missing legend")?;
            let strokes = text.parent().context("Missing text set")?.descendants();
            let vertices = strokes
                .filter(|n| !n.has_tag_name("Location"))
                .flat_map(|n| {
                    let line = [point(n, "startX", "startY"), point(n, "endX", "endY")];
                    point(n, "x", "y")
                        .into_iter()
                        .chain(line.into_iter().flatten())
                });
            let bounds = LineString::from_iter(vertices)
                .bounding_rect()
                .context("Empty legend")?;
            words.push((word, bounds.center()));
        }
        let other = if port {
            [("USB   RIGHT ONLY", 1), ("1", 2)]
        } else {
            [("ON", 1), ("OFF", 1)]
        };
        let mut counts = BTreeMap::from(other);
        for (key, net, want, at) in &pads {
            let distance = |p: &Coord| (at.x - p.x).hypot(at.y - p.y);
            let (got, centre) = words
                .iter()
                .min_by(|a, b| distance(&a.1).total_cmp(&distance(&b.1)))
                .context("No lettering")?;
            // The furthest labels are the Page Turner battery signs at 3.41 mm.
            let gap = distance(centre);
            ensure!(
                got == want && gap < 3.5,
                "{side}: {key} ({net}) expects {want}, nearest is {got} at {gap:.2} mm"
            );
            *counts.entry(*want).or_default() += 1;
        }
        for (word, count) in counts {
            ensure!(
                words.iter().filter(|(w, _)| *w == word).count() == count,
                "{side}: expected {count} × {word}"
            );
        }
    }
    Ok(())
}

/// Checks the stored board itself. Rebuilding it for DRC can hide stale islands.
fn check_rules(pcb: &Path, tmp: &Path) -> Result<()> {
    let args = [
        "pcb",
        "drc",
        "--all-track-errors",
        "--schematic-parity",
        "--exit-code-violations",
    ];
    kicad(&args, pcb, &tmp.join("drc.rpt"))
}

fn check(hardware: &Path, project: Project) -> Result<()> {
    let (product, name) = project.path();
    let root = hardware.join(product);
    let path = root.join("pcb").join(name).join(name);
    let pcb = path.with_extension("kicad_pcb");
    let sch = path.with_extension("kicad_sch");
    let temp = tempfile::tempdir()?;
    let tmp = temp.path();
    kicad(
        &["sch", "erc", "--exit-code-violations"],
        &sch,
        &tmp.join("erc.rpt"),
    )?;
    let xml = tmp.join("net.xml");
    kicad(
        &["sch", "export", "netlist", "--format", "kicadxml"],
        &sch,
        &xml,
    )?;
    let data = fs::read_to_string(xml)?;
    let doc = Document::parse(&data)?;
    if pcb.exists() {
        let found = vias::in_pads(&pcb, matches!(project, Project::AirSe(_)))?;
        let list = found.iter().cloned().collect::<Vec<_>>().join(" ");
        // The boards made before this rule keep their vias and are only named.
        ensure!(
            found.is_empty() || !matches!(project, Project::AirSe(_) | Project::ProSe(_)),
            "Vias in solder pads: {list}"
        );
        println!(
            "{product} {name}: {} solder pads with a via {list}",
            found.len()
        );
    }
    let board_kind = match project {
        Project::Wiring(side) => {
            let count = split::wiring(&doc, &root, side)?;
            ensure!(!pcb.exists(), "Hand wiring must not have a PCB");
            println!(
                "{product} {name}: ERC, matrix, GPIOs, power, wires.csv and {count} connections OK"
            );
            return Ok(());
        }
        Project::Whole(line, side) => {
            let target = pro::nets(&doc, &root, line, side)?;
            compare("schematic", &schematic(&doc)?, &target)?;
            // The small parts are soldered at the factory, so there is a stencil too.
            check_fills(&pcb, tmp, &format!("{LAYERS},B.Paste"))?;
            check_rules(&pcb, tmp)?;
            check_gerbers(&pcb, &tmp.join("refilled"))?;
            println!(
                "{product} {name}: ERC, matrix, GPIOs, stored fills, DRC, parity and {} connections OK",
                target.len()
            );
            return Ok(());
        }
        Project::AirSe(side) | Project::ProSe(side) => {
            let pins = schematic(&doc)?;
            let count = wired::check(
                &doc,
                &root,
                side,
                &pins,
                matches!(project, Project::ProSe(_)),
            )?;
            check_fills(&pcb, tmp, &format!("{LAYERS},B.Paste,In1.Cu,In2.Cu"))?;
            check_rules(&pcb, tmp)?;
            check_gerbers(&pcb, &tmp.join("refilled"))?;
            println!(
                "{product} {name}: ERC, matrix, controller, stored fills, DRC, parity and {count} connections OK"
            );
            return Ok(());
        }
        Project::Layout(board) => board,
    };
    let target = match board_kind {
        Board::PageTurner(mount) => expected(mount),
        Board::Port => split::port(&doc)?,
    };
    compare("schematic", &schematic(&doc)?, &target)?;
    check_fills(&pcb, tmp, LAYERS)?;
    check_rules(&pcb, tmp)?;
    let ipc = tmp.join("board.xml");
    kicad(&["pcb", "export", "ipc2581", "--units", "mm"], &pcb, &ipc)?;
    let board = fs::read_to_string(ipc)?;
    let ipc = Document::parse(&board)?;
    let origin = if matches!(board_kind, Board::Port) {
        pcb_check::SPLIT_ORIGIN
    } else {
        pcb_check::PAGE_ORIGIN
    };
    let drawing = pcb_check::Board::read(&pcb, origin)?;
    let copper = geometry::Copper::read(&ipc, board_kind, &drawing)?;
    legends(&ipc, board_kind)?;
    compare("PCB", &copper.pins, &target)?;
    copper.check(board_kind)?;
    if matches!(
        board_kind,
        Board::PageTurner(Mount::ThroughHole) | Board::Port
    ) {
        check_gerbers(&pcb, &tmp.join("refilled"))?;
    }
    println!(
        "{name}: ERC, stored fills, DRC, parity and {} connections OK",
        target.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let hardware = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for project in [
        Project::Layout(Board::PageTurner(Mount::Surface)),
        Project::Layout(Board::PageTurner(Mount::ThroughHole)),
        Project::Layout(Board::Port),
        Project::Wiring(Side::Left),
        Project::Wiring(Side::Right),
        Project::Wiring(Side::Whole),
        Project::Whole(Line::Pro, Side::Left),
        Project::Whole(Line::Pro, Side::Right),
        Project::Whole(Line::Pro, Side::Whole),
        Project::Whole(Line::Dome, Side::Left),
        Project::Whole(Line::Dome, Side::Right),
        Project::Whole(Line::Dome, Side::Whole),
        Project::AirSe(Side::Left),
        Project::AirSe(Side::Right),
        Project::AirSe(Side::Whole),
        Project::ProSe(Side::Whole),
        Project::ProSe(Side::Left),
        Project::ProSe(Side::Right),
    ] {
        check(&hardware, project).with_context(|| project.path().1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_solid_air_se() -> Result<()> {
        check(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
            Project::AirSe(Side::Whole),
        )
    }

    #[test]
    fn reversed_mosfet_and_usb_on_the_wrong_board_are_rejected() {
        let mut th = expected(Mount::ThroughHole);
        th.insert("Q1.1".into(), "VSW".into());
        th.insert("Q1.3".into(), "3V3".into());
        assert!(compare("PCB", &th, &expected(Mount::ThroughHole)).is_err());
        let mut q = expected(Mount::Surface);
        q.insert("A1.14".into(), "USB5".into());
        assert!(compare("PCB", &q, &expected(Mount::Surface)).is_err());
    }

    #[test]
    fn swapped_legends_on_either_face_are_rejected() -> Result<()> {
        let board = include_str!("../../keyboard/pcb/board/board.kicad_pcb");
        let dir = tempfile::tempdir()?;
        let pcb = dir.path().join("test.kicad_pcb");
        let xml = dir.path().join("test.xml");
        let check = |data: &str| -> Result<bool> {
            fs::write(&pcb, data)?;
            kicad(&["pcb", "export", "ipc2581", "--units", "mm"], &pcb, &xml)?;
            let data = fs::read_to_string(&xml)?;
            Ok(legends(&Document::parse(&data)?, Board::Port).is_ok())
        };
        assert!(check(board)?);
        assert!(!check(
            &board.replace(r#"(gr_text "ON""#, r#"(gr_text "OFF""#)
        )?);
        for (a, b) in [("B1", "B2"), ("+", "-")] {
            let label = |s| format!("(gr_text \"{s}\"");
            let (a, b) = (label(a), label(b));
            let positions = |s: &str| [board.find(s).unwrap(), board.rfind(s).unwrap()];
            for (i, j) in positions(&a).into_iter().zip(positions(&b)) {
                let mut bad = board.to_owned();
                bad.replace_range(i..i + a.len(), &b);
                bad.replace_range(j..j + b.len(), &a);
                assert!(!check(&bad)?, "{a} and {b} at {i} and {j}");
            }
        }
        Ok(())
    }
}
