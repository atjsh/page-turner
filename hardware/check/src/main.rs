//! Run `cargo run -p pcb-check` to verify KiCad 10 boards and hand-wired circuits.
//! Regenerate the two bare-board sets with `cargo run -p pcb-check -- --write-gerbers`.
mod geometry;
mod split;
mod wires;

use anyhow::{Context, Result, ensure};
use roxmltree::Document;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

fn kicad(args: &[&str], input: &Path, output: &Path) -> Result<()> {
    let cli = env::var_os("KICAD_CLI")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mac = Path::new("/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli");
            if cfg!(target_os = "macos") && mac.is_file() {
                mac.to_owned()
            } else {
                "kicad-cli".into()
            }
        });
    let run = Command::new(&cli)
        .args(args)
        .arg("--output")
        .arg(output)
        .arg(input)
        .output()
        .with_context(|| {
            format!(
                "Cannot run {}. Set KICAD_CLI to the KiCad 10 executable",
                cli.display()
            )
        })?;
    ensure!(
        run.status.success(),
        "KiCad {} failed\n{}{}{}",
        args.join(" "),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr),
        fs::read_to_string(output).unwrap_or_default()
    );
    Ok(())
}

// KiCad puts the time and its own version in both Gerber and Excellon headers.
fn artwork(path: &Path) -> Result<String> {
    let mut out = String::new();
    for line in fs::read_to_string(path)?.lines() {
        if line.starts_with("G04 Created by KiCad ")
            || line.starts_with("; DRILL file KiCad ")
            || line.contains("#@! TF.CreationDate,")
            || line.contains("#@! TF.GenerationSoftware,")
        {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

fn check_fills(pcb: &Path, tmp: &Path) -> Result<()> {
    let stored = tmp.join("stored");
    let refilled = tmp.join("refilled");
    let mut plot = vec![
        "pcb",
        "export",
        "gerbers",
        "--no-x2",
        "--subtract-soldermask",
        "--layers",
        "F.Cu,B.Cu,F.Mask,B.Mask,F.Silkscreen,B.Silkscreen,Edge.Cuts",
    ];
    kicad(&plot, pcb, &stored)?;
    plot.push("--check-zones");
    kicad(&plot, pcb, &refilled)?;
    let stem = pcb.file_stem().unwrap().to_string_lossy();
    for layer in ["F_Cu.gtl", "B_Cu.gbl"] {
        let file = format!("{stem}-{layer}");
        let copper = artwork(&stored.join(&file))?;
        ensure!(
            copper.contains("TF.FileFunction,Copper"),
            "No copper in {file}"
        );
        ensure!(
            copper == artwork(&refilled.join(&file))?,
            "Stored copper differs from a fresh fill on {layer}. Refill zones in KiCad and save the board."
        );
    }
    Ok(())
}

fn check_gerbers(pcb: &Path, plots: &Path) -> Result<()> {
    kicad(
        &["pcb", "export", "drill", "--excellon-separate-th"],
        pcb,
        plots,
    )?;
    let dir = pcb.with_file_name("gerber");
    let write = env::args().nth(1).as_deref() == Some("--write-gerbers");
    if write {
        fs::create_dir_all(&dir)?;
    }
    let mut expected = BTreeMap::new();
    for file in fs::read_dir(plots)? {
        let file = file?;
        let path = file.path();
        if path.extension().is_some_and(|ext| ext == "gbrjob") {
            continue;
        }
        let data = artwork(&path)?;
        // KiCad emits an empty NPTH file on boards with only plated holes.
        if path.to_string_lossy().ends_with("-NPTH.drl") && !data.contains("\nX") {
            continue;
        }
        if write {
            fs::write(dir.join(file.file_name()), &data)?;
        }
        expected.insert(file.file_name(), data);
    }
    for file in fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
        let file = file?;
        ensure!(
            expected.remove(&file.file_name()).as_ref() == Some(&fs::read_to_string(file.path())?),
            "{} unexpected or stale. Run cargo run -p pcb-check -- --write-gerbers",
            file.path().display()
        );
    }
    ensure!(
        expected.is_empty(),
        "Missing Gerbers in {}: {:?}",
        dir.display(),
        expected.keys()
    );
    Ok(())
}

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
}

impl Side {
    fn code(self) -> &'static str {
        if self == Self::Right { "R" } else { "L" }
    }
    fn name(self) -> &'static str {
        if self == Self::Right { "right" } else { "left" }
    }
    fn rows(self) -> usize {
        if self == Self::Right { 6 } else { 5 }
    }
}

// Only board projects have a layout. Do not infer this from a possibly missing PCB file.
#[derive(Clone, Copy)]
enum Project {
    Layout(Board),
    Wiring(Side),
}

impl Project {
    fn path(self) -> (&'static str, &'static str) {
        match self {
            Self::Layout(Board::PageTurner(Mount::Surface)) => ("page-turner", "prod2-sm"),
            Self::Layout(Board::PageTurner(Mount::ThroughHole)) => ("page-turner", "prod2-th"),
            Self::Layout(Board::Port) => ("split-keyboard", "right-port"),
            Self::Wiring(side) => ("split-keyboard", side.name()),
        }
    }
}

/// The words on a board are the assembly guide, and KiCad does not compare them with anything.
fn legends(board: &str, kind: Board) -> Result<()> {
    let expected: &[(&str, usize)] = match kind {
        Board::PageTurner(Mount::ThroughHole) => &[
            ("ON", 1),
            ("OFF", 1),
            ("+", 2),
            ("-", 2),
            ("S", 1),
            ("G", 2),
            ("D", 1),
        ],
        Board::PageTurner(Mount::Surface) => &[("ON", 1), ("OFF", 1), ("+", 2), ("-", 1)],
        Board::Port => &[
            ("D12", 2),
            ("5V", 2),
            ("G", 4),
            ("D4", 2),
            ("D5", 2),
            ("A5", 2),
            ("V", 2),
            ("B5", 2),
            ("1", 2),
        ],
    };
    for &(text, count) in expected {
        let found = ["fp_text user", "gr_text"]
            .iter()
            .map(|kind| board.matches(&format!("({kind} \"{text}\"")).count())
            .sum::<usize>();
        ensure!(found == count, "legend {text}: {found}, expected {count}");
    }
    Ok(())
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
    let board_kind = match project {
        Project::Wiring(side) => {
            let count = split::wiring(&doc, &root, side)?;
            ensure!(!pcb.exists(), "Hand wiring must not have a PCB");
            println!(
                "Split Keyboard {name}: ERC, matrix, GPIOs, power, wires.csv and {count} connections OK"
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
    legends(&fs::read_to_string(&pcb)?, board_kind)?;
    check_fills(&pcb, tmp)?;
    // Check the stored board itself. Rebuilding it for DRC can hide stale islands.
    kicad(
        &[
            "pcb",
            "drc",
            "--all-track-errors",
            "--schematic-parity",
            "--exit-code-violations",
        ],
        &pcb,
        &tmp.join("drc.rpt"),
    )?;
    let ipc = tmp.join("board.xml");
    kicad(&["pcb", "export", "ipc2581", "--units", "mm"], &pcb, &ipc)?;
    let board = fs::read_to_string(ipc)?;
    let copper = geometry::Copper::read(&Document::parse(&board)?, board_kind)?;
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
    ] {
        check(&hardware, project).with_context(|| project.path().1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_reversed_legend_is_rejected() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../split-keyboard/pcb/right-port/right-port.kicad_pcb");
        let board = fs::read_to_string(path).unwrap();
        assert!(legends(&board, Board::Port).is_ok());
        let wrong = board.replacen("\"D12\"", "\"D11\"", 1);
        assert!(legends(&wrong, Board::Port).is_err());
    }
}
