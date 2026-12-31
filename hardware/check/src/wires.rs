//! Follow the assembly guide's wires through the KiCad netlist. Run cargo run -p pcb-check.
use super::{Nets, Side, split::label};
use crate::geometry::{WIRE_END, drill};
use anyhow::{Context, Result, bail, ensure};
use key_table::{Diode, Key, WireRow};
use roxmltree::Document;
use std::{collections::BTreeMap, fs, path::Path};

#[path = "../../split-keyboard-air/cad/src/places.rs"]
mod places;

#[path = "../../solid-keyboard-air/cad/src/places.rs"]
mod solid;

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
    for (i, k) in keys.iter().enumerate().filter(|(_, k)| side.holds(k)) {
        let n = i + 101;
        let key = &label(side, k);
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
            (Side::Left | Side::Whole, "Esc") => 0.12,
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

// The deck rises 3 degrees. The controller, J1 and J2 are level, in the floor frame of the case.
fn floor([x, y, z]: Point, side: Side) -> Point {
    let depth = if side == Side::Whole {
        solid::DEPTH
    } else {
        places::DEPTH
    };
    let (s, c) = 3_f64.to_radians().sin_cos();
    [x, c * y - s * z, s * (y + 1.2) + c * (z + depth)]
}

fn near(a: Point, b: Point) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01)
}

// D0 and 5V share the rear row. The pads on the edges sit halfway between rows.
fn xiao(pin: &str, side: Side) -> Result<Point> {
    let (cx, rear) = match side {
        Side::Left => (places::PORT, 90.378),
        Side::Right => (places::WIDTH[1] * 19.05 - places::PORT, 90.378),
        Side::Whole => (solid::WIDTH / 2. * 19.05, 90.304),
    };
    let (x, i) = match pin {
        "D11" => (-8.9, 0.5),
        "D12" => (-8.9, 1.5),
        "D13" => (-8.9, 2.5),
        "D17" if side == Side::Whole => (8.9, 5.5),
        "D18" => (8.9, 4.5),
        "D19" => (8.9, 3.5),
        // The side wall of the case leaves room for the wire only from the inner edge of this pad.
        "D17" => (8.36, 5.5),
        n => match n.parse::<u8>()? {
            pad @ 1..=7 => (-8.2, f64::from(pad - 1)),
            pad @ 8..=14 => (8.2, f64::from(14 - pad)),
            _ => bail!("Unknown XIAO pad {pin}"),
        },
    };
    Ok([cx + x, rear - 2.54 * i, 3.1])
}

fn endpoints(path: &str) -> Option<(&str, &str)> {
    let (first, rest) = path.split_once("; ")?;
    Some((first, rest.rsplit("; ").next()?))
}

fn route(row: &WireRow, side: Side) -> Result<(Point, Point)> {
    let (start, end) = endpoints(&row.route).context("Empty section")?;
    let (a, b) = (point(start)?, point(end)?);
    let holder = row.from.starts_with("holder ");
    let matrix = row.from.starts_with("XIAO ") && !row.to.starts_with("board ");
    if holder || matrix {
        let bench = if side == Side::Whole {
            solid::BENCH
        } else {
            places::BENCH
        };
        let [x, y, z] = floor(if holder { b } else { a }, side);
        let (pad, join) = endpoints(&row.bench).context("Missing open route")?;
        ensure!(
            near(point(pad)?, [x, bench[0] - y, bench[1] - z]),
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
    // that cad/src/guide.rs uses to draw the leads. Only the first left holder turns.
    for (label, pin, left, right, whole) in [
        ("holder 1 +", "BT1.1", 3.83, 73.78, 3.83),
        ("holder 1 -", "BT1.2", 28.79, 48.82, 28.79),
        ("holder 2 +", "BT2.1", 101.88, 162.8575, 281.92),
        ("holder 2 -", "BT2.2", 76.92, 137.8975, 256.96),
    ] {
        labels.insert(label.into(), pin.into());
        let end = match side {
            Side::Left => [left, 13.672, 0.466],
            Side::Right => [right, 13.672, 0.466],
            Side::Whole => [whole, 13.745, 1.862],
        };
        ends.insert(label.into(), end);
    }
    for (i, pad) in ["A5", "V", "B5", "G"].iter().enumerate() {
        labels.insert(format!("USB {pad}"), format!("A2.J2.{}", i + 1));
        labels.insert(format!("4396 {pad}"), format!("A3.{pad}"));
    }
    let supply = if side == Side::Right { "J1" } else { "J4" };
    for (j, holes) in [
        ("J1", "D12 D4 D5 5V G"),
        ("J3", "B1 B2 3V3"),
        ("J4", "5V G G2 G3"),
    ] {
        for (i, hole) in holes.split_whitespace().enumerate() {
            if j == supply || !matches!(hole, "5V" | "G") {
                labels.insert(format!("board {hole}"), format!("A2.{j}.{}", i + 1));
            }
        }
    }
}
fn wire_net(wire: &str) -> Result<&str> {
    Ok(match wire {
        "BT1" => "CELL_1",
        "BT2" => "CELL_2",
        "5V" | "board 5V" => "VBUS",
        "board D12" => "PORT_ON",
        "board D4" => "SENSE1",
        "board D5" => "SENSE2",
        "board G" | "outlet G" | "GND 1" | "GND 2" => "GND",
        "outlet A5" => "CC1",
        "outlet B5" => "CC2",
        "outlet V" => "OUT",
        "GND" | "3V3" => wire,
        _ if matches!(wire.as_bytes(), [b'S' | b'C', b'0'..=b'7']) => wire,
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
            matches!(row.half.as_str(), "L" | "R") != (side == Side::Whole),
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
        let (a, b) = route(&row, side).with_context(|| format!("{wire}/{i}"))?;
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
            ensure!(
                near(floor(a, side), xiao(pad, side)?),
                "{wire}: misplaced {from}"
            );
        }
        let net = wire_net(wire)?;
        let mut take = |label: &str, contact: Point| -> Result<()> {
            let pin = labels
                .get(label)
                .with_context(|| format!("{wire}/{i}: unknown end {label}"))?;
            if let Some(pad) = pin.strip_prefix("A2.") {
                let (hole, _) = drill(pad)?;
                let [x, y] = match side {
                    Side::Left => [places::BOARD_X[0], 0.],
                    Side::Right => [places::BOARD_X[1], 0.],
                    Side::Whole => solid::BOARD,
                };
                ensure!(
                    near(floor(contact, side), [hole.x() + x, hole.y() + y, WIRE_END]),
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
        if let Some(pad) = wire.strip_prefix("outlet ") {
            ensure!(
                i == 1 && from == format!("board {pad}") && to == format!("4396 {pad}"),
                "Wrong ends on {wire}"
            );
            take(&format!("USB {pad}"), a)?;
            take(to, b)?;
        } else if wire.len() == 2 && wire.starts_with(['S', 'C']) {
            if i == 1 {
                ensure!(from.starts_with("XIAO "), "Wrong start of {wire}");
                take(from, a)?;
            }
            take(&format!("{} {to}", &wire[..1]), b)?;
        } else {
            ensure!(
                i == 1
                    && to.starts_with("board ")
                    && ["XIAO ", "holder "].iter().any(|x| from.starts_with(*x)),
                "Wrong ends on {wire}"
            );
            if let Some(holder) = wire.strip_prefix("GND ") {
                ensure!(
                    from == format!("holder {holder} -")
                        && to
                            == if holder == "1" {
                                "board G2"
                            } else {
                                "board G3"
                            },
                    "Wrong holder ground"
                );
            }
            take(from, a)?;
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
L,S0,1,XIAO D0,A,2.65 90.09 -7.9; 1 2 3,2.65 99.602 6.4; 1 2 3
L,S0,2,A,B,1 2 3; 2 2 3,
L,S1,1,XIAO D1,C,2.65 87.55 -7.77; 3 2 3,2.65 102.142 6.4; 3 2 3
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
        let split = include_str!("../../split-keyboard-air/manual/wires.csv");
        let solid = include_str!("../../solid-keyboard-air/manual/wires.csv");
        for (side, csv) in [
            (Side::Left, split),
            (Side::Right, split),
            (Side::Whole, solid),
        ] {
            let mut pins = Nets::new();
            connect(&mut pins, "CELL_1", "BT1.1 A2.J3.1");
            connect(&mut pins, "CELL_2", "BT2.1 A2.J3.2");
            connect(&mut pins, "GND", "BT1.2 BT2.2 A2.J4.3 A2.J4.4");
            let data = csv
                .lines()
                .filter(|s| {
                    s.starts_with("half,")
                        || matches!(s.split(',').nth(1), Some("BT1" | "BT2" | "GND 1" | "GND 2"))
                })
                .collect::<Vec<_>>()
                .join("\n");
            let test = |s: &str| verify(s, side, Nets::new(), pins.clone(), Points::new());
            test(&data).unwrap();
            for (a, b) in [
                ("board B1", "board B2"),
                ("holder 1 -", "holder 2 -"),
                ("board G2", "board G3"),
            ] {
                let swapped = data.replace(a, "TEMP").replace(b, a).replace("TEMP", b);
                assert!(test(&swapped).is_err());
            }
        }
    }
    #[test]
    fn misplaced_ends_and_routes() {
        for wrong in [
            ROWS.replace("90.09", "87.55"),
            ROWS.replace("99.602", "102.142"),
            ROWS.replace("A,B,1", "A,B,2"),
            ROWS.replace(",A,", ",temp,")
                .replace(",B,", ",A,")
                .replace(",temp,", ",B,"),
        ] {
            assert!(check(&wrong, false).is_err());
        }
    }
}
