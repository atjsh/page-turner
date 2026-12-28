//! Check Split Keyboard parts and connections against the key table and ZMK.
//! Run with `cargo run -p pcb-check`.
use super::{Nets, connect};
use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

// Check values as well as connectivity. KiCad parity alone allows a changed
// component to pass when the same change is made on both sides.
struct Parts<'a>(BTreeMap<&'a str, Node<'a, 'a>>);
impl<'a> Parts<'a> {
    fn read(doc: &'a Document) -> Self {
        Self(
            doc.descendants()
                .filter(|n| n.has_tag_name("comp"))
                .filter_map(|n| Some((n.attribute("ref")?, n)))
                .collect(),
        )
    }
    fn take(&mut self, reference: &str, value: &str) -> Result<Node<'a, 'a>> {
        let node = self
            .0
            .remove(reference)
            .with_context(|| format!("Missing {reference}"))?;
        let got = node
            .children()
            .find(|n| n.has_tag_name("value"))
            .and_then(|n| n.text());
        ensure!(
            got == Some(value),
            "{reference} expected {value}, got {got:?}"
        );
        Ok(node)
    }
    fn finish(self) -> Result<()> {
        ensure!(self.0.is_empty(), "Unexpected parts: {:?}", self.0.keys());
        Ok(())
    }
}

fn field(part: Node, key: &str, value: &str) -> Result<()> {
    let f = part
        .children()
        .find(|n| n.has_tag_name("property") && n.attribute("name") == Some(key));
    ensure!(
        f.and_then(|n| n.attribute("value")) == Some(value),
        "{:?} expected {key} = {value}",
        part.attribute("ref")
    );
    Ok(())
}

pub fn port(doc: &Document) -> Result<Nets> {
    let mut parts = Parts::read(doc);
    for (refs, value, height) in [
        ("U1 U2", "LM393P", "5.08"),
        ("Q1 Q2", "2N7000", "4.19"),
        ("K1", "AQY211EH", "3.4"),
        ("F1", "PTR060V0010-BK", "3.5"),
        ("R1 R2 R6 R7", "56k", "2.1"),
        ("R3 R11", "10k", "2.1"),
        ("R4 R8 R9", "1k5", "2.1"),
        ("R5 R10", "560", "2.1"),
        ("C1 C2 C3 C4", "100n", "2.41"),
    ] {
        for r in refs.split_whitespace() {
            field(parts.take(r, value)?, "Height", height)?;
        }
    }
    parts.take("J1", "XIAO 5V")?;
    parts.take("J2", "Adafruit 4396")?;
    parts.finish()?;
    let mut map = Nets::new();
    for (net, pins) in [
        (
            "IN",
            "J1.1 F1.1 U1.8 U2.8 C1.2 C2.2 R1.1 R2.1 R3.1 R6.1 R7.1 R10.1",
        ),
        (
            "GND",
            "J1.2 J2.4 U1.4 U2.4 Q1.1 Q2.1 C1.1 C2.1 C3.1 C4.1 R5.2 R11.2",
        ),
        ("FUSED", "F1.2 K1.4"),
        ("OUT", "K1.3 J2.2 R11.1"),
        ("A", "R10.2 K1.1"),
        ("K", "K1.2 Q1.3 Q2.3"),
        ("CC1", "J2.1 R1.2 U1.3 U1.6"),
        ("CC2", "J2.3 R2.2 U2.3 U2.6"),
        ("HI", "R3.2 R4.1 U1.5 U2.5"),
        ("LO", "R4.2 R5.1 U1.2 U2.2"),
        ("W1", "U1.1 U1.7 R6.2 R8.1"),
        ("W2", "U2.1 U2.7 R7.2 R9.1"),
        ("G1", "R8.2 Q1.2 C3.2"),
        ("G2", "R9.2 Q2.2 C4.2"),
    ] {
        connect(&mut map, net, pins);
    }
    Ok(map)
}

fn power(parts: &mut Parts, right: bool) -> Result<Nets> {
    let mut map = Nets::new();
    for (ref_id, value) in [
        ("BT1", "CR2032"),
        ("BT2", "CR2032"),
        ("D1", "BAT85S"),
        ("D2", "BAT85S"),
        ("SW1", "EG1218"),
        ("C1", "100u 6.3V"),
        ("C2", "22u"),
        ("Q1", "LP0701N3-G"),
        ("R1", "330"),
    ] {
        parts.take(ref_id, value)?;
    }
    for (net, pins) in [
        ("CELL_1", "BT1.1 D1.2"),
        ("CELL_2", "BT2.1 D2.2"),
        ("CELL+", "D1.1 D2.1"),
        ("GND", "BT1.2 BT2.2"),
    ] {
        connect(&mut map, net, pins);
    }
    super::through_hole_supply(&mut map, "VBUS");
    if right {
        parts.take("A2", "right-port")?;
        parts.take("A3", "Adafruit 4396")?;
        connect(&mut map, "VBUS", "A2.J1.1");
        connect(&mut map, "GND", "A2.J1.2 A2.J2.4 A3.G");
        connect(&mut map, "CC1", "A2.J2.1 A3.A5");
        connect(&mut map, "OUT", "A2.J2.2 A3.V");
        connect(&mut map, "CC2", "A2.J2.3 A3.B5");
    }
    Ok(map)
}

// Only literal properties in the product's own devicetree sources are needed.
// Do not treat a commented-out value as a pin assignment.
fn property<'a>(source: &'a str, key: &str) -> Result<&'a str> {
    let mut found = source.split(';').filter_map(|line| {
        let (left, right) = line.rsplit_once('=')?;
        (left.split_whitespace().last() == Some(key)).then_some(right.trim())
    });
    let result = found
        .next()
        .with_context(|| format!("Missing devicetree property {key}"))?;
    ensure!(found.next().is_none(), "Ambiguous property {key}");
    Ok(result)
}
fn source(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)?
        .lines()
        .map(|s| s.split("//").next().unwrap())
        .collect::<Vec<_>>()
        .join("\n"))
}
fn transform(text: &str) -> Result<Vec<(usize, usize)>> {
    ensure!(
        property(text, "rows")? == "<6>" && property(text, "columns")? == "<12>",
        "Wrong transform dimensions"
    );
    let raw: String = property(text, "map")?.split_whitespace().collect();
    let mut rc = Vec::new();
    let mut s = raw.strip_prefix('<').context("Matrix map")?;
    while s != ">" {
        let (pair, rest) = s
            .strip_prefix("RC(")
            .and_then(|p| p.split_once(')'))
            .context("Expected RC(row, col)")?;
        let (r, c) = pair.split_once(',').context("Invalid matrix position")?;
        rc.push((r.parse()?, c.parse()?));
        s = rest;
    }
    ensure!(rc.len() == 63, "Expected 63 firmware positions");
    Ok(rc)
}

fn module(doc: &Document, text: &str, right: bool, map: &mut Nets) -> Result<()> {
    let n = if right { 6 } else { 5 };
    ensure!(
        property(text, "diode-direction")? == "\"col2row\"",
        "Diode direction must be col2row"
    );
    if right {
        ensure!(
            property(text, "col-offset")? == "<6>",
            "Right column offset must be 6"
        );
    } else {
        ensure!(
            !text.contains("col-offset"),
            "Left columns must start at zero"
        );
    }
    // Pad 12 is the supply. D11 on the Plus is an underside pad.
    let module = if right {
        "XIAO_nRF52840_Plus_Wired"
    } else {
        "XIAO_nRF52840_Standard_Wired"
    };
    let pins = doc
        .descendants()
        .find(|x| x.has_tag_name("libpart") && x.attribute("part") == Some(module))
        .context("Wrong XIAO symbol")?;
    for (prop, prefix, start, len) in [("row-gpios", "S", 0, n), ("col-gpios", "C", n, 6)] {
        let gpio = property(text, prop)?;
        let list: Vec<_> = gpio.split(',').map(str::trim).collect();
        ensure!(list.len() == len, "Wrong {prop} count");
        for (i, entry) in list.into_iter().enumerate() {
            let d = start + i;
            let id = if d == 11 {
                "D11".into()
            } else {
                (d + 1).to_string()
            };
            let pin = pins
                .descendants()
                .find(|p| p.has_tag_name("pin") && p.attribute("num") == Some(&id))
                .context("Module pad absent")?;
            let mut fields = entry
                .strip_prefix("<&gpio")
                .context("Expected GPIO")?
                .split_whitespace();
            let port: u8 = fields.next().context("GPIO port")?.parse()?;
            let bit: u8 = fields.next().context("GPIO index")?.parse()?;
            let expected = format!("D{d}_/_P{port}.{bit:02}");
            ensure!(
                pin.attribute("name") == Some(&expected),
                "{prop}[{i}] differs from A1.{id} ({expected})"
            );
            let flags = fields.collect::<String>();
            let want = if prefix == "S" {
                "(GPIO_ACTIVE_HIGH|GPIO_PULL_DOWN)>"
            } else {
                "GPIO_ACTIVE_HIGH>"
            };
            ensure!(flags == want, "Wrong scan polarity on {id}");
            connect(map, &format!("{prefix}{i}"), &format!("A1.{id}"));
        }
    }
    Ok(())
}

fn key_pins(map: &mut Nets, id: &str, position: usize, r: usize, c: usize) {
    let n = position + 101;
    connect(map, &format!("C{c}"), &format!("SW{n}.1"));
    connect(map, &format!("K_{id}"), &format!("SW{n}.2 D{n}.2"));
    connect(map, &format!("S{r}"), &format!("D{n}.1"));
}

pub fn wiring(doc: &Document, root: &Path, right: bool) -> Result<Nets> {
    let mut parts = Parts::read(doc);
    let (side, half, offset, count, module_value) = if right {
        ("R", "right", 6, 34, "XIAO nRF52840 Plus")
    } else {
        ("L", "left", 0, 29, "XIAO nRF52840")
    };
    parts.take("A1", module_value)?;
    let mut map = power(&mut parts, right)?;
    let firmware = root.join("../../firmware/split-keyboard/boards/split_keyboard");
    let text = source(&firmware.join(format!("split_keyboard_{half}.dts")))?;
    module(doc, &text, right, &mut map)?;
    let rc = transform(&source(&firmware.join("split_keyboard.dtsi"))?)?;
    let mut ids = BTreeSet::new();
    let mut positions = BTreeSet::new();
    let mut cells = BTreeSet::new();
    let mut keys = csv::Reader::from_path(root.join("enclosure/keys.csv"))?;
    let mut used = 0;
    for result in keys.deserialize::<BTreeMap<String, String>>() {
        let row = result?;
        let get = |col: &str| {
            row.get(col)
                .map(String::as_str)
                .with_context(|| format!("Missing {col}"))
        };
        let id = get("id")?;
        ensure!(ids.insert(id.to_owned()), "Duplicate {id}");
        if get("key")? == "cover" {
            for col in ["position", "matrix_row", "matrix_col"] {
                ensure!(get(col)?.is_empty(), "Cover {id} has {col}");
            }
            continue;
        }
        let position = get("position")?.parse::<usize>()?;
        let r = get("matrix_row")?.parse::<usize>()?;
        let c = get("matrix_col")?.parse::<usize>()?;
        ensure!(
            positions.insert(position) && cells.insert((r, c)),
            "Duplicate matrix location for {id}"
        );
        ensure!(
            rc.get(position) == Some(&(r, c)),
            "{id} differs from firmware position {position}"
        );
        if get("side")? != side {
            continue;
        }
        ensure!(
            r < 5 + usize::from(right) && (offset..offset + 6).contains(&c),
            "Invalid matrix cell for {id}"
        );
        let sw = format!("SW{}", position + 101);
        let diode = format!("D{}", position + 101);
        let switch = parts.take(&sw, get("key")?)?;
        field(switch, "ID", id)?;
        field(switch, "MPN", "CPG1353S01D01-07")?;
        field(switch, "Socket", "KH-PS-1702-35")?;
        parts.take(&diode, "1N4148")?;
        key_pins(&mut map, id, position, r, c - offset);
        used += 1;
    }
    ensure!(
        used == count && positions.len() == 63 && ids.len() == 72,
        "Unexpected key or cover count"
    );
    parts.finish()?;
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_diode_does_not_match_key() {
        let mut target = Nets::new();
        key_pins(&mut target, "R01", 7, 0, 1);
        let doc = Document::parse(
            r#"<nets>
            <net name="/C1"><node ref="SW108" pin="1"/></net>
            <net name="/K_R01"><node ref="SW108" pin="2"/><node ref="D108" pin="1"/></net>
            <net name="/S0"><node ref="D108" pin="2"/></net>
        </nets>"#,
        )
        .unwrap();
        let swapped = crate::schematic(&doc).unwrap();
        assert!(crate::compare("matrix", &swapped, &target).is_err());
        assert_eq!(target["D108.1"], "S0");
        assert_eq!(target["SW108.1"], "C1");
    }

    #[test]
    fn reject_wrong_direction_and_wrong_underside_gpio() {
        let pins = [
            "P0.02", "P0.03", "P0.28", "P0.29", "P0.04", "P0.05", "P1.11", "P1.12", "P1.13",
            "P1.14", "P1.15", "P0.15",
        ];
        let pins: String = pins
            .iter()
            .enumerate()
            .map(|(i, gpio)| {
                let pad = if i == 11 {
                    "D11".into()
                } else {
                    (i + 1).to_string()
                };
                format!(r#"<pin num="{pad}" name="D{i}_/_{gpio}"/>"#)
            })
            .collect();
        let xml = format!(r#"<libpart part="XIAO_nRF52840_Plus_Wired">{pins}</libpart>"#);
        let doc = Document::parse(&xml).unwrap();
        let dts =
            source(&Path::new(env!("CARGO_MANIFEST_DIR")).join(
                "../../firmware/split-keyboard/boards/split_keyboard/split_keyboard_right.dts",
            ))
            .unwrap();
        let scan = |text: &str| module(&doc, text, true, &mut Nets::new());
        scan(&dts).unwrap();
        assert!(scan(&dts.replace("col2row", "row2col")).is_err());
        assert!(scan(&dts.replace("&gpio0 15", "&gpio0 19")).is_err());
    }
}
