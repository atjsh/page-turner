//! Follow the assembly guide's wires through the KiCad netlist. Run cargo run -p pcb-check.
use super::{Nets, Side};
use crate::geometry::{WIRE_END, drill};
use anyhow::{Context, Result, bail, ensure};
use key_table::{Diode, Key, WireRow};
use roxmltree::Document;
use std::{collections::BTreeMap, fs, path::Path};

pub fn check(doc: &Document, root: &Path, side: Side, mut pins: Nets, keys: &[Key]) -> Result<()> {
    // The switch/diode joints and the unused pin were checked in split::wiring.
    pins.retain(|_, net| net != "NC" && !net.starts_with("K_"));
    let mut labels = Nets::new();
    for node in doc
        .descendants()
        .filter(|n| n.has_tag_name("node") && n.attribute("ref") == Some("A1"))
    {
        let function = node.attribute("pinfunction").context("Missing XIAO pad")?;
        let pad = function.split('_').next().unwrap();
        let pin = node.attribute("pin").context("Missing pin")?;
        labels.insert(format!("XIAO {pad}"), format!("A1.{pin}"));
    }
    let mut diodes = BTreeMap::new();
    for row in csv::Reader::from_path(root.join("manual/diodes.csv"))?.deserialize::<Diode>() {
        let d = row?;
        let band = [d.x - 3. * d.way_x, d.y - 3. * d.way_y, d.z];
        ensure!(
            diodes.insert(d.key, (band, d.tab_x, d.tab_y)).is_none(),
            "Duplicate diode"
        );
    }
    let mut ends = Points::new();
    for (i, k) in keys
        .iter()
        .enumerate()
        .filter(|(_, k)| k.side == side.code())
    {
        let n = i + 101;
        let key = &k.name;
        let (band, tx, ty) = diodes
            .remove(&k.id)
            .with_context(|| format!("Missing diode for {key}"))?;
        // The two socket tabs are symmetric about the midpoint of the two switch pins.
        let (mut dx, mut dy) = (-5.9 - 3.8, 5.);
        for _ in 0..k.turn.context("Missing switch rotation")? / 90 {
            (dx, dy) = (-dy, dx);
        }
        let x = 2. * k.stem_x.context("Missing stem_x")? + dx - tx;
        let y = 2. * k.stem_y.context("Missing stem_y")? + dy - ty;
        let lift = match (side, key.as_str()) {
            (Side::Right, "7") => 0.25,
            (Side::Left, "Esc") => 0.12,
            (Side::Left, "Space") => -0.34,
            _ => 0.,
        };
        labels.insert(format!("S {key}"), format!("D{n}.1"));
        labels.insert(format!("C {key}"), format!("SW{n}.1"));
        ends.insert(format!("S {key}"), band);
        ends.insert(format!("C {key}"), [x, y, -2.75 + lift]);
    }
    let csv = fs::read_to_string(root.join("manual/wires.csv"))?;
    verify(&csv, side, labels, pins, ends).context("wires.csv")
}

type Point = [f64; 3];
type Points = BTreeMap<String, Point>;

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
fn xiao(pin: &str, side: Side) -> Result<Point> {
    let cx = if side == Side::Right {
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
            _ => bail!("Unknown XIAO pad {pin}"),
        },
    };
    Ok([cx + x, 90.31 - 2.54 * i, 3.1])
}

fn endpoints(path: &str) -> Option<(&str, &str)> {
    let (first, rest) = path.split_once("; ")?;
    Some((first, rest.rsplit("; ").next()?))
}

fn route(row: &WireRow) -> Result<(Point, Point)> {
    let (start, end) = endpoints(&row.route).context("Empty section")?;
    let (a, b) = (point(start)?, point(end)?);
    if (row.from.starts_with("XIAO ") || row.from.starts_with("switch "))
        && !row.to.starts_with("J1 ")
    {
        // The open base faces the deck across a 2 mm gap (manual/parts.py).
        let [x, y, z] = desk(a);
        let (pad, join) = endpoints(&row.bench).context("Missing open route")?;
        ensure!(
            near(point(pad)?, [x, 189.977 - y, 9.5 - z]),
            "Wrong starting pad on bench"
        );
        ensure!(
            row.route.split("; ").any(|p| p == join),
            "Open route misses closed route"
        );
    } else {
        ensure!(row.bench.is_empty(), "Unexpected open route");
    }
    Ok((a, b))
}

fn board_contacts(side: Side, labels: &mut Nets, ends: &mut Points) {
    // Solder points in the key frame, in mm. Keep these independent of the routes
    // that manual/parts.py uses to draw the leads. Only the first left holder turns.
    let tab = |x| [x, 13.66, 2.2];
    let switch = |x| [x, 81.2, -5.05];
    for (label, pin, left, right) in [
        ("part 2", "D1.2", [79.2, 5.1, 7.], [45.6, 7.9, -1.75]),
        ("part 3", "D2.2", [100.8, 5.1, 7.], [60.1, 15.5, -1.75]),
        ("part 4", "R1.1", [82.2, 10.3, 6.6], [56.5, 4.8, -1.4]),
        ("part 5", "R1.2", [92.8, 10.3, 6.6], [45.7, 4.8, -1.4]),
        ("part 6", "C2.2", [15.5, 17.1, 5.9], [53.4, 15.6, -0.6]),
        ("part 7", "C2.1", [15.5, 12.1, 5.9], [53.4, 10.6, -0.6]),
        ("part 8", "C1.1", [18., 6., 5.4], [59.5, 5.5, 5.]),
        ("part 9", "C1.2", [18., 8., 5.4], [59.5, 7.5, 5.]),
        ("part 10", "Q1.3", [11.5, 16.8, 5.9], [53.2, 15.3, 5.7]),
        ("part 11", "Q1.2", [11.5, 14.3, 5.9], [53.2, 12.8, 5.7]),
        ("part 12", "Q1.1", [11.5, 11.8, 5.9], [53.2, 10.3, 5.7]),
        ("holder 1 +", "BT1.1", tab(3.64), tab(91.6)),
        ("holder 1 -", "BT1.2", tab(28.9), tab(66.5)),
        ("holder 2 +", "BT2.1", tab(103.), tab(162.8)),
        ("holder 2 -", "BT2.2", tab(78.), tab(137.8)),
        ("switch 2", "SW1.2", switch(37.57), switch(129.12)),
        ("switch 3", "SW1.3", switch(35.07), switch(131.62)),
    ] {
        labels.insert(label.into(), pin.into());
        ends.insert(label.into(), if side == Side::Left { left } else { right });
    }
    for (i, pad) in ["D12", "D4", "D5", "5V", "G"].iter().enumerate() {
        labels.insert(format!("J1 {pad}"), format!("A2.J1.{}", i + 1));
    }
    for (i, pad) in ["A5", "V", "B5", "G"].iter().enumerate() {
        labels.insert(format!("board {pad}"), format!("A2.J2.{}", i + 1));
        labels.insert(format!("4396 {pad}"), format!("A3.{pad}"));
    }
}

fn wire_net(wire: &str) -> Result<&str> {
    Ok(match wire {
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
        _ => bail!("Unknown wire {wire}"),
    })
}

fn verify(csv: &str, side: Side, mut labels: Nets, mut pins: Nets, mut ends: Points) -> Result<()> {
    board_contacts(side, &mut labels, &mut ends);
    let mut last = BTreeMap::new();
    let mut starts = Points::new();
    for row in csv::Reader::from_reader(csv.as_bytes()).deserialize::<WireRow>() {
        let row = row?;
        let (wire, from, to) = (row.wire.as_str(), row.from.as_str(), row.to.as_str());
        ensure!(
            matches!(row.half.as_str(), "L" | "R"),
            "Invalid half {}",
            row.half
        );
        if row.half != side.code() {
            continue;
        }
        let i = row
            .step
            .parse::<usize>()
            .with_context(|| format!("{wire}: invalid step"))?;
        ensure!(
            row.step == i.to_string(),
            "Noncanonical step on {wire}: {}",
            row.step
        );
        let (a, b) = route(&row).with_context(|| format!("{wire}/{i}"))?;
        let previous = last.insert(row.wire.clone(), (i, row.to.clone(), b));
        ensure!(
            match previous {
                None => i == 1,
                Some((j, end, p)) => i == j + 1 && from == end && a == p,
            },
            "Broken chain at {wire}/{i} from {from}"
        );
        if i == 1 && from.starts_with("XIAO ") {
            ensure!(
                *starts.entry(row.from.clone()).or_insert(a) == a,
                "Two positions for {from}"
            );
            let pin = labels.get(from).context("Unknown XIAO pad")?;
            let pad = pin.strip_prefix("A1.").context("Expected A1 pin")?;
            ensure!(near(desk(a), xiao(pad, side)?), "{wire}: misplaced {from}");
        }
        let net = wire_net(wire)?;
        let mut take = |label: &str, contact: Point| -> Result<()> {
            let pin = labels
                .get(label)
                .with_context(|| format!("{wire}/{i}: unknown end {label}"))?;
            if let Some(pad) = pin.strip_prefix("A2.") {
                let (hole, _) = drill(pad)?;
                ensure!(
                    near(desk(contact), [hole.x(), hole.y(), WIRE_END]),
                    "{wire}: misplaced {label}"
                );
            } else if !pin.starts_with("A1.") && !pin.starts_with("A3.") {
                let target = ends
                    .get(label)
                    .with_context(|| format!("Unknown contact {label}"))?;
                ensure!(
                    near(contact, *target),
                    "{wire}/{i}: misplaced {label} at {contact:?}"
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
                take(from, a)?;
            }
            take(to, b)?;
            continue;
        }
        if let Some(pad) = wire.strip_prefix("outlet ") {
            ensure!(
                i == 1 && from == format!("board {pad}") && to == format!("4396 {pad}"),
                "Wrong ends on {wire}"
            );
            take(from, a)?;
            take(to, b)?;
            continue;
        }
        if i == 1 {
            ensure!(
                from.starts_with("XIAO ") || from.starts_with("switch ") || from.ends_with(" +"),
                "Wrong start of {wire}"
            );
            take(from, a)?;
        }
        if wire.len() == 2 && wire.starts_with(['S', 'C']) {
            take(&format!("{} {to}", &wire[..1]), b)?;
        } else if to == "part 1" {
            // Both striped leads share this label. CELL+ reaches D2 first on the right.
            let (pin, target) = match (side, from == "part 1") {
                (Side::Left, false) => ("D1.1", [88.8, 5.1, 7.]),
                (Side::Left, true) => ("D2.1", [91.2, 5.1, 7.]),
                (Side::Right, false) => ("D2.1", [60.1, 5.7, -1.75]),
                (Side::Right, true) => ("D1.1", [55.6, 7.9, -1.75]),
            };
            ensure!(near(b, target), "{wire}/{i}: misplaced {pin} at {b:?}");
            ensure!(
                pins.remove(pin).as_deref() == Some(net),
                "Wrong or repeated joint 1"
            );
        } else {
            ensure!(
                to.starts_with("part ") || to.starts_with("holder "),
                "Wrong end on {wire}/{i}: {to}"
            );
            take(to, b)?;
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
            Side::Left,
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
    fn exchanged_battery_routes_and_supply_labels() {
        let csv = include_str!("../../split-keyboard/manual/wires.csv");
        let mut pins = Nets::new();
        crate::through_hole_supply(&mut pins, "VBUS");
        pins.remove("SW1.1");
        connect(&mut pins, "CELL_1", "BT1.1 D1.2");
        connect(&mut pins, "CELL_2", "BT2.1 D2.2");
        connect(&mut pins, "GND", "BT1.2 BT2.2");
        connect(&mut pins, "CELL+", "D1.1 D2.1");
        let labels: Nets = [("3V3", "12"), ("GND", "13"), ("5V", "14")]
            .map(|(pad, pin)| (format!("XIAO {pad}"), format!("A1.{pin}")))
            .into();
        for side in [Side::Left, Side::Right] {
            let check =
                |rows: &str| verify(rows, side, labels.clone(), pins.clone(), Points::new());
            let mut data = String::from(csv.lines().next().unwrap());
            let mut routes = BTreeMap::new();
            for line in csv.lines().skip(1) {
                let mut fields = line.split(',');
                if fields.next() != Some(side.code()) {
                    continue;
                }
                let wire = fields.next().unwrap();
                if matches!(wire, "3V3" | "5V" | "GND" | "BT1" | "BT2" | "CELL+" | "VSW") {
                    routes.insert(wire, fields.nth(3).unwrap());
                    data.push('\n');
                    data.push_str(line);
                }
            }
            check(&data).unwrap();
            for (a, b) in [
                (routes["BT1"], routes["BT2"]),
                ("part 7", "part 12"),
                ("part 11", "part 4"),
                ("part 6", "part 9"),
                ("holder 1 -", "holder 2 -"),
            ] {
                let swapped = data.replace(a, "TEMP").replace(b, a).replace("TEMP", b);
                let err = check(&swapped).unwrap_err();
                assert!(err.to_string().contains("misplaced"), "{err}");
            }
        }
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
