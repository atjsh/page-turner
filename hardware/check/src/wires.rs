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
    let side = if right { "R" } else { "L" };
    let csv = fs::read_to_string(root.join("manual/wires.csv"))?;
    let keys = keys(root, side, &mut labels)?;
    verify(&csv, side, labels, pins, keys).context("wires.csv")
}

type Point = [f64; 3];
type Points = BTreeMap<String, Point>;

// Use the same IDs and positions that split::wiring checked against the switches.
fn keys(root: &Path, side: &str, labels: &mut Nets) -> Result<Points> {
    type Diode = (String, u8, f64, f64, f64, f64, f64, f64, f64);
    let mut diodes = BTreeMap::new();
    for row in csv::Reader::from_path(root.join("manual/diodes.csv"))?.deserialize::<Diode>() {
        let (id, _, x, y, z, u, v, tx, ty) = row?;
        let band = [x - 3. * u, y - 3. * v, z];
        ensure!(
            diodes.insert(id, (band, tx, ty)).is_none(),
            "Duplicate diode"
        );
    }
    let mut ends = Points::new();
    for row in csv::Reader::from_path(root.join("enclosure/keys.csv"))?.deserialize::<Nets>() {
        let k = row?;
        if k["side"] != side || k["key"] == "cover" {
            continue;
        }
        let n = k["position"].parse::<usize>()? + 101;
        let key = &k["key"];
        let (band, tx, ty) = diodes
            .remove(&k["id"])
            .with_context(|| format!("Missing diode for {key}"))?;
        // The two socket tabs are symmetric about the midpoint of the two switch pins.
        let (mut dx, mut dy) = (-5.9 - 3.8, 5.);
        for _ in 0..k["turn"].parse::<u16>()? / 90 {
            (dx, dy) = (-dy, dx);
        }
        let x = 2. * k["stem_x"].parse::<f64>()? + dx - tx;
        let y = 2. * k["stem_y"].parse::<f64>()? + dy - ty;
        let lift = match (side, key.as_str()) {
            ("R", "7") => 0.25,
            ("L", "Esc") => 0.12,
            ("L", "Space") => -0.34,
            _ => 0.,
        };
        labels.insert(format!("S {key}"), format!("D{n}.1"));
        labels.insert(format!("C {key}"), format!("SW{n}.1"));
        ends.insert(format!("S {key}"), band);
        ends.insert(format!("C {key}"), [x, y, -2.75 + lift]);
    }
    Ok(ends)
}

fn point(s: &str) -> Result<Point> {
    let xyz = s
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<f64>, _>>()?;
    ensure!(
        xyz.len() == 3 && xyz.iter().all(|v| v.is_finite()),
        "Invalid wire point {s}"
    );
    Ok([xyz[0], xyz[1], xyz[2]])
}

// The deck rises 3 degrees. The controller, J1 and J2 are level in desk coordinates.
fn desk([x, y, z]: Point) -> Point {
    let (s, c) = 3_f64.to_radians().sin_cos();
    [x, c * y - s * z, s * (y + 1.2) + c * (z + 4.92)]
}

fn near(a: Point, b: Point) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01)
}

// D0 and 5V share the rear row. The four Plus pads sit halfway between rows.
fn xiao(pin: &str, side: &str) -> Result<Point> {
    let cx = if side == "R" {
        8.75 * 19.05 - 10.85
    } else {
        10.85
    };
    let (x, i) = match pin {
        "D11" => (-8.9, 0.5),
        "D12" => (-8.9, 1.5),
        "D13" => (-8.9, 2.5),
        "D17" => (8.9, 5.5),
        n => match n.parse::<u8>()? {
            pad @ 1..=7 => (-8.2, f64::from(pad - 1)),
            pad @ 8..=14 => (8.2, f64::from(14 - pad)),
            _ => anyhow::bail!("Unknown XIAO pad {pin}"),
        },
    };
    Ok([cx + x, 90.31 - 2.54 * i, 3.1])
}

fn route(row: &Nets, from: &str, to: &str) -> Result<(Point, Point)> {
    let path = row.get("route").context("No route")?;
    let bench = row.get("bench").context("No bench column")?;
    let (start, rest) = path.split_once("; ").context("Empty section")?;
    let a = point(start)?;
    let b = point(rest.rsplit("; ").next().unwrap())?;
    if (from.starts_with("XIAO ") || from.starts_with("switch ")) && !to.starts_with("J1 ") {
        // The open base faces the deck across a 2 mm gap (manual/parts.py).
        let [x, y, z] = desk(a);
        let (pad, tail) = bench.split_once("; ").context("Missing open route")?;
        let join = tail.rsplit("; ").next().unwrap();
        ensure!(
            near(point(pad)?, [x, 189.977 - y, 9.5 - z]),
            "Wrong starting pad on bench"
        );
        ensure!(
            path.split("; ").any(|p| p == join),
            "Open route misses closed route"
        );
    } else {
        ensure!(bench.is_empty(), "Unexpected open route");
    }
    Ok((a, b))
}

fn verify(csv: &str, side: &str, mut labels: Nets, mut pins: Nets, keys: Points) -> Result<()> {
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
    let mut starts = Points::new();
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
        let (a, b) = route(&row, from, to).with_context(|| format!("{wire}/{i}"))?;
        let previous = last.insert(wire.to_owned(), (i, to.to_owned(), b));
        ensure!(
            match previous {
                None => i == 1,
                Some((j, end, p)) => i == j + 1 && from == end && a == p,
            },
            "Broken chain at {wire}/{i} from {from}"
        );
        if i == 1 && from.starts_with("XIAO ") {
            ensure!(
                *starts.entry(from.to_owned()).or_insert(a) == a,
                "Two positions for {from}"
            );
            let pin = labels.get(from).context("Unknown XIAO pad")?;
            ensure!(
                near(desk(a), xiao(&pin[3..], side)?),
                "{wire}: misplaced {from}"
            );
        }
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
            if let Some(pad) = pin.strip_prefix("A2.") {
                let (hole, _) = crate::geometry::drill(pad)?;
                let contact = if label == from { a } else { b };
                ensure!(
                    near(desk(contact), [hole.x(), hole.y(), 2.8]),
                    "{wire}: misplaced {label}"
                );
            }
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
            let key = format!("{} {to}", &wire[..1]);
            let target = keys
                .get(&key)
                .with_context(|| format!("Unknown tab {key}"))?;
            ensure!(near(b, *target), "{wire}/{i}: misplaced {to} at {b:?}");
            take(&key)?;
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
    const ROWS: &str = "half,wire,step,from,to,route,bench
L,S0,1,XIAO D0,A,2.65 90.09 -6.6; 1 2 3,2.65 99.67 6.4; 1 2 3
L,S0,2,A,B,1 2 3; 2 2 3,
L,S1,1,XIAO D1,C,2.65 87.55 -6.47; 3 2 3,2.65 102.21 6.4; 3 2 3
";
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
            Points::from([
                ("S A".into(), [1., 2., 3.]),
                ("S B".into(), [2., 2., 3.]),
                ("S C".into(), [3., 2., 3.]),
            ]),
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
        assert!(check(&ROWS.replace("L,S0,2,A,B,1 2 3; 2 2 3,\n", ""), false).is_err());
        assert!(check(&format!("{ROWS}L,S0,3,B,A,2 2 3; 1 2 3,\n"), false).is_err());
        assert!(check(&ROWS.replace("2,A,B", "2,XIAO D0,B"), false).is_err());
    }
    #[test]
    fn misplaced_ends_and_routes() {
        for wrong in [
            ROWS.replace("90.09", "87.55"),
            ROWS.replace("99.67", "102.21"),
            ROWS.replace("A,B,1", "A,B,2"),
            ROWS.replace(",A,", ",temp,")
                .replace(",B,", ",A,")
                .replace(",temp,", ",B,"),
        ] {
            assert!(check(&wrong, false).is_err());
        }
    }
}
