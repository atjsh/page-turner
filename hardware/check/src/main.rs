//! Check both carriers from the KiCad sources. All exports live in a temporary directory.
mod geometry;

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

fn artwork(path: &Path) -> Result<String> {
    // Export time is the only field allowed to differ between two plots of one board.
    let data = fs::read_to_string(path)?;
    ensure!(
        data.contains("TF.FileFunction,Copper"),
        "No copper in {}",
        path.display()
    );
    Ok(data
        .lines()
        .filter(|s| !s.starts_with("%TF.CreationDate,") && !s.starts_with("G04 Created by KiCad "))
        .collect::<Vec<_>>()
        .join("\n"))
}

fn check_fills(pcb: &Path, tmp: &Path) -> Result<()> {
    let mut plot = vec![
        "pcb",
        "export",
        "gerbers",
        "--no-protel-ext",
        "--layers",
        "F.Cu,B.Cu",
    ];
    kicad(&plot, pcb, &tmp.join("stored"))?;
    plot.push("--check-zones");
    kicad(&plot, pcb, &tmp.join("refilled"))?;
    let stem = pcb.file_stem().unwrap().to_string_lossy();
    for layer in ["F_Cu", "B_Cu"] {
        let file = format!("{stem}-{layer}.gbr");
        ensure!(
            artwork(&tmp.join("stored").join(&file))?
                == artwork(&tmp.join("refilled").join(&file))?,
            "Stored copper differs from a fresh fill on {layer}. Refill zones in KiCad and save the board."
        );
    }
    Ok(())
}

type Nets = BTreeMap<String, String>;

fn expected(th: bool) -> Nets {
    let mut map = Nets::new();
    let mut add = |net: &str, pins: &str| {
        for pin in pins.split_whitespace() {
            map.insert(pin.into(), net.into());
        }
    };
    add("CELL+", "BT1.1 C1.1 SW1.2 TP1.1");
    add("VSW", "SW1.3 TP2.1");
    add("3V3", "A1.12 TP3.1");
    add("GND", "A1.13 BT1.2 C1.2 C2.2 SW2.2 SW3.2 TP4.1");
    add("LEFT", "A1.2 SW2.1");
    add("RIGHT", "A1.4 SW3.1");
    add("NC", "A1.9 SW1.1");
    if th {
        add("3V3", "Q1.1 C2.1");
        add("USB5", "A1.14 Q1.2 R1.1");
        add("GND", "R1.2");
        add("VSW", "Q1.3");
    } else {
        add("CELL+", "C2.1");
        add("VSW", "C3.1 U1.1 U1.3");
        add("3V3", "C4.1 U1.5");
        add("GND", "C3.2 C4.2 U1.2");
        add("NC", "A1.3 A1.10 A1.11 U1.4");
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

fn check(dir: &Path, name: &str) -> Result<()> {
    let th = name == "prod2-th";
    let project = dir.join(name).join(name);
    let pcb = project.with_extension("kicad_pcb");
    let sch = project.with_extension("kicad_sch");
    let temp = tempfile::tempdir()?;
    let tmp = temp.path();
    kicad(
        &["sch", "erc", "--exit-code-violations"],
        &sch,
        &tmp.join("erc.rpt"),
    )?;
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
    let xml = tmp.join("net.xml");
    kicad(
        &["sch", "export", "netlist", "--format", "kicadxml"],
        &sch,
        &xml,
    )?;
    let nets = fs::read_to_string(xml)?;
    let target = expected(th);
    compare("schematic", &schematic(&Document::parse(&nets)?)?, &target)?;
    let ipc = tmp.join("board.xml");
    kicad(&["pcb", "export", "ipc2581", "--units", "mm"], &pcb, &ipc)?;
    let board = fs::read_to_string(ipc)?;
    let copper = geometry::Copper::read(&Document::parse(&board)?)?;
    compare("PCB", &copper.pins, &target)?;
    copper.check(th)?;
    println!(
        "{name}: ERC, stored fills, DRC, parity and {} connections OK",
        target.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../page-turner/pcb");
    for name in ["prod2-sm", "prod2-th"] {
        check(&dir, name).with_context(|| name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_mosfet_and_usb_on_the_wrong_board_are_rejected() {
        let mut th = expected(true);
        th.insert("Q1.1".into(), "VSW".into());
        th.insert("Q1.3".into(), "3V3".into());
        assert!(compare("PCB", &th, &expected(true)).is_err());
        let mut q = expected(false);
        q.insert("A1.14".into(), "USB5".into());
        assert!(compare("PCB", &q, &expected(false)).is_err());
    }
}
