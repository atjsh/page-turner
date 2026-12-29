//! Follow the assembly guide's wires through the KiCad netlist. Run cargo run -p pcb-check.
use super::Nets;
use anyhow::{Context, Result, ensure};
use roxmltree::Document;
use std::{collections::BTreeMap, fs, path::Path};

pub fn check(doc: &Document, root: &Path, right: bool, mut pins: Nets) -> Result<()> {
    // The switch/diode joints and the unused pin were checked in split::wiring.
    pins.retain(|_, net| net != "NC" && !net.starts_with("K_"));
    let mut labels = Nets::new();
    for node in doc
        .descendants()
        .filter(|n| n.has_tag_name("node") && n.attribute("ref") == Some("A1"))
    {
        let pad = node
            .attribute("pinfunction")
            .context("Missing XIAO pad")?
            .split('_')
            .next()
            .unwrap();
        labels.insert(
            format!("XIAO {pad}"),
            format!("A1.{}", node.attribute("pin").unwrap()),
        );
    }
    for sw in doc.descendants().filter(|n| n.has_tag_name("comp")) {
        if let Some(n) = sw
            .attribute("ref")
            .unwrap()
            .strip_prefix("SW")
            .filter(|n| *n != "1")
        {
            let key = sw
                .children()
                .find(|n| n.has_tag_name("value"))
                .and_then(|n| n.text())
                .context("Missing key")?;
            labels.insert(format!("S {key}"), format!("D{n}.1"));
            labels.insert(format!("C {key}"), format!("SW{n}.1"));
        }
    }
    let csv = fs::read_to_string(root.join("manual/wires.csv"))?;
    verify(&csv, if right { "R" } else { "L" }, labels, pins).context("wires.csv")
}

fn verify(csv: &str, side: &str, mut labels: Nets, mut pins: Nets) -> Result<()> {
    let joints = "D1.1 D1.2 D2.2 R1.1 R1.2 C2.2 C2.1 C1.1 C1.2 Q1.3 Q1.2 Q1.1";
    for (i, pin) in joints.split_whitespace().enumerate() {
        labels.insert(format!("part {}", i + 1), pin.into());
    }
    for i in [1, 2] {
        labels.insert(format!("holder {i} +"), format!("BT{i}.1"));
        labels.insert(format!("holder {i} -"), format!("BT{i}.2"));
    }
    labels.insert("switch 2".into(), "SW1.2".into());
    labels.insert("switch 3".into(), "SW1.3".into());
    for (i, pad) in ["D12", "D4", "D5", "5V", "G"].iter().enumerate() {
        labels.insert(format!("J1 {pad}"), format!("A2.J1.{}", i + 1));
    }
    for (i, pad) in ["A5", "V", "B5", "G"].iter().enumerate() {
        labels.insert(format!("board {pad}"), format!("A2.J2.{}", i + 1));
        labels.insert(format!("4396 {pad}"), format!("A3.{pad}"));
    }
    let mut last = BTreeMap::new();
    for row in csv::Reader::from_reader(csv.as_bytes()).deserialize::<BTreeMap<String, String>>() {
        let row = row?;
        let [half, wire, step, from, to] = ["half", "wire", "step", "from", "to"]
            .map(|field| row.get(field).map_or("", String::as_str));
        ensure!(matches!(half, "L" | "R"), "Invalid half {half}");
        if half != side {
            continue;
        }
        let i = step
            .parse::<usize>()
            .with_context(|| format!("{wire}: invalid step"))?;
        ensure!(step == i.to_string(), "Noncanonical step on {wire}: {step}");
        let previous = last.insert(wire.to_owned(), (i, to.to_owned()));
        ensure!(
            match previous {
                None => i == 1,
                Some((j, end)) => i == j + 1 && from == end,
            },
            "Broken chain at {wire}/{i} from {from}"
        );
        let net = match wire {
            "BT1" => "CELL_1",
            "BT2" => "CELL_2",
            "5V" | "right-port 5V" => "VBUS",
            "right-port D12" => "PORT_ON",
            "right-port D4" => "SENSE1",
            "right-port D5" => "SENSE2",
            "right-port G" | "outlet G" => "GND",
            "outlet A5" => "CC1",
            "outlet B5" => "CC2",
            "outlet V" => "OUT",
            "GND" | "3V3" | "CELL+" | "VSW" => wire,
            _ if matches!(wire.as_bytes(), [b'S' | b'C', b'0'..=b'5']) => wire,
            _ => anyhow::bail!("Unknown wire {wire}"),
        };
        let mut take = |label: &str| -> Result<()> {
            let pin = labels
                .get(label)
                .with_context(|| format!("{wire}/{i}: unknown end {label}"))?;
            let actual = pins
                .remove(pin)
                .with_context(|| format!("{wire}/{i}: duplicate or absent {label} ({pin})"))?;
            ensure!(
                actual == net,
                "{wire}/{i}: {label} ({pin}) on {actual}, expected {net}"
            );
            Ok(())
        };
        // Each wire is one chain. Only the two supply pads branch, and right-port
        // copper (checked separately) joins the two G holes.
        if let Some(pad) = wire.strip_prefix("right-port ") {
            let xiao = if pad == "G" { "GND" } else { pad };
            ensure!(
                i == 1 && from == format!("XIAO {xiao}") && to == format!("J1 {pad}"),
                "Wrong ends on {wire}"
            );
            if !matches!(pad, "G" | "5V") {
                take(from)?;
            }
            take(to)?;
            continue;
        }
        if let Some(pad) = wire.strip_prefix("outlet ") {
            ensure!(
                i == 1 && from == format!("board {pad}") && to == format!("4396 {pad}"),
                "Wrong ends on {wire}"
            );
            take(from)?;
            take(to)?;
            continue;
        }
        if i == 1 {
            ensure!(
                from.starts_with("XIAO ") || from.starts_with("switch ") || from.ends_with(" +"),
                "Wrong start of {wire}"
            );
            take(from)?;
        }
        if wire.len() == 2 && wire.starts_with(['S', 'C']) {
            take(&format!("{} {to}", &wire[..1]))?;
        } else if from == "part 1" && to == "part 1" {
            // The two striped leads meet at joint 1 without another cut.
            ensure!(
                pins.remove("D2.1").as_deref() == Some(net),
                "Wrong or repeated joint 1"
            );
        } else {
            ensure!(
                to.starts_with("part ") || to.starts_with("holder "),
                "Wrong end on {wire}/{i}: {to}"
            );
            take(to)?;
        }
    }
    ensure!(pins.is_empty(), "Unreached pins: {pins:?}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connect;
    const ROWS: &str = "half,wire,step,from,to\nL,S0,1,XIAO D0,A\nL,S0,2,A,B\nL,S1,1,XIAO D1,C\n";
    fn check(rows: &str, change: bool) -> Result<()> {
        let mut pins = Nets::new();
        connect(&mut pins, "S0", "A1.1 D101.1 D102.1");
        connect(&mut pins, "S1", "A1.2 D103.1");
        if change {
            pins.insert("A1.1".into(), "S1".into());
        }
        let labels = [
            ("XIAO D0", "A1.1"),
            ("XIAO D1", "A1.2"),
            ("S A", "D101.1"),
            ("S B", "D102.1"),
            ("S C", "D103.1"),
        ];
        verify(
            rows,
            "L",
            labels.map(|(k, v)| (k.into(), v.into())).into(),
            pins,
        )
    }
    #[test]
    fn swapped_ends_or_changed_schematic_pin() {
        check(ROWS, false).unwrap();
        assert!(check(&ROWS.replace("A,B", "A,C").replace("D1,C", "D1,B"), false).is_err());
        assert!(check(ROWS, true).is_err());
    }
    #[test]
    fn missing_extra_or_disconnected_wire() {
        assert!(check(&ROWS.replace("L,S0,2,A,B\n", ""), false).is_err());
        assert!(check(&format!("{ROWS}L,S0,3,B,A\n"), false).is_err());
        assert!(check(&ROWS.replace("2,A,B", "2,XIAO D0,B"), false).is_err());
    }
}
