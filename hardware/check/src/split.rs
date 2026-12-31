//! Check the parts and connections of the Split and Solid Keyboard Air against the key table and ZMK.
//! Run with `cargo run -p pcb-check`.
use super::{Nets, Side, connect};
use anyhow::{Context, Result, ensure};
use key_table::Key;
use roxmltree::{Document, Node};
use std::{collections::BTreeMap, fs, path::Path};

// Check values as well as connectivity. KiCad parity alone allows a changed
// component to pass when the same change is made on both sides.
pub struct Parts<'a>(BTreeMap<&'a str, Node<'a, 'a>>);
impl<'a> Parts<'a> {
    pub fn read(doc: &'a Document) -> Self {
        Self(
            doc.descendants()
                .filter(|n| n.has_tag_name("comp"))
                .filter_map(|n| Some((n.attribute("ref")?, n)))
                .collect(),
        )
    }
    pub fn take(&mut self, reference: &str, value: &str) -> Result<Node<'a, 'a>> {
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
    pub fn finish(self) -> Result<()> {
        ensure!(self.0.is_empty(), "Unexpected parts: {:?}", self.0.keys());
        Ok(())
    }
}

pub fn field(part: Node, key: &str, value: &str) -> Result<()> {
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
    for (r, value, height, fit) in [
        ("D1", "BAT85S", "2.1", "Both"),
        ("D2", "BAT85S", "2.1", "Both"),
        ("R1", "270R 1/4W", "2.6", "Both"),
        ("Q1", "LP0701N3-G", "3.6", "Both"),
        ("C1", "100u 6.3V", "5.3", "Both"),
        ("C2", "4.7u 25V", "3.2", "Both"),
        ("K1", "AQY211EH", "3.4", "Right"),
        ("F1", "PTR060V0010-BK", "3.5", "Right"),
        ("R3", "330", "2.1", "Right"),
        ("R2", "10k", "2.1", "Right"),
        ("D21", "BAT85S", "2.1", "Right"),
        ("D22", "BAT85S", "2.1", "Right"),
    ] {
        let part = parts.take(r, value)?;
        field(part, "Height", height)?;
        field(part, "Fit", fit)?;
    }
    for (r, v) in [
        ("J1", "XIAO"),
        ("J2", "Adafruit 4396"),
        ("J3", "Signals"),
        ("J4", "Supply"),
    ] {
        field(parts.take(r, v)?, "Fit", "Wire")?;
    }
    field(parts.take("SW1", "SSSS811101")?, "Fit", "Both")?;
    parts.finish()?;
    let mut map = Nets::new();
    for (net, pins) in [
        ("D12", "J1.1 R3.2"),
        ("A", "R3.1 K1.1"),
        ("5V", "F1.1 J1.4 J4.1 Q1.2 R1.1"),
        ("FUSED", "F1.2 K1.4"),
        ("OUT", "K1.3 J2.2 R2.2"),
        ("GND", "J1.5 J2.4 K1.2 R2.1 J4.2 J4.3 J4.4 C1.2 C2.2 R1.2"),
        ("D4", "J1.2 D21.2"),
        ("CC1", "J2.1 D21.1"),
        ("D5", "J1.3 D22.2"),
        ("CC2", "J2.3 D22.1"),
        ("BT1", "J3.1 D1.2"),
        ("BT2", "J3.2 D2.2"),
        ("CELL+", "D1.1 D2.1 C1.1 SW1.2"),
        ("VSW", "SW1.3 Q1.3"),
        ("NC", "SW1.1"),
        ("3V3", "J3.3 Q1.1 C2.1"),
    ] {
        connect(&mut map, net, pins);
    }
    Ok(map)
}
fn power(parts: &mut Parts, side: Side) -> Result<Nets> {
    let mut map = Nets::new();
    for (r, v) in [("A2", "Board"), ("BT1", "CR2032"), ("BT2", "CR2032")] {
        parts.take(r, v)?;
    }
    for (net, pins) in [
        ("CELL_1", "BT1.1 A2.J3.1"),
        ("CELL_2", "BT2.1 A2.J3.2"),
        ("GND", "A1.13 BT1.2 BT2.2 A2.J4.3 A2.J4.4"),
        ("3V3", "A1.12 A2.J3.3"),
        ("VBUS", "A1.14"),
    ] {
        connect(&mut map, net, pins);
    }
    if side != Side::Right {
        connect(&mut map, "VBUS", "A2.J4.1");
        connect(&mut map, "GND", "A2.J4.2");
        connect(
            &mut map,
            "NC",
            "A2.J1.1 A2.J1.2 A2.J1.3 A2.J1.4 A2.J1.5 A2.J2.1 A2.J2.2 A2.J2.3 A2.J2.4",
        );
    } else {
        connect(&mut map, "NC", "A2.J4.1 A2.J4.2");
        parts.take("A3", "Adafruit 4396")?;
        connect(&mut map, "PORT_ON", "A2.J1.1");
        connect(&mut map, "VBUS", "A2.J1.4");
        connect(&mut map, "GND", "A2.J1.5 A2.J2.4 A3.G");
        connect(&mut map, "SENSE1", "A2.J1.2");
        connect(&mut map, "SENSE2", "A2.J1.3");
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
pub fn source(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)?
        .lines()
        .map(|s| s.split("//").next().unwrap())
        .collect::<Vec<_>>()
        .join("\n"))
}
pub fn transform(text: &str, [rows, columns]: [usize; 2]) -> Result<Vec<(usize, usize)>> {
    ensure!(
        property(text, "rows")? == format!("<{rows}>")
            && property(text, "columns")? == format!("<{columns}>"),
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
    Ok(rc)
}

/// Name and module pad of every pin of the XIAO. The names in the symbol have the GPIO.
pub type Pads = Vec<(String, String)>;
fn pads(doc: &Document, side: Side) -> Result<Pads> {
    let pins = doc
        .descendants()
        .find(|x| x.has_tag_name("libpart") && x.attribute("part") == Some(xiao(side)))
        .context("Wrong XIAO symbol")?;
    let pins = pins.descendants().filter(|p| p.has_tag_name("pin"));
    let pad = |p: Node| Some((p.attribute("name")?.into(), p.attribute("num")?.into()));
    Ok(pins.filter_map(pad).collect())
}

/// Symbol of its XIAO in Carrier.kicad_sym.
pub fn xiao(side: Side) -> &'static str {
    match side {
        Side::Left => "XIAO_nRF52840_Standard_Wired",
        Side::Right => "XIAO_nRF52840_Plus_Wired",
        Side::Whole => "XIAO_nRF52840_Plus_All",
    }
}

pub fn module(pads: &Pads, text: &str, outlet: &str, side: Side, map: &mut Nets) -> Result<()> {
    ensure!(
        property(text, "diode-direction")? == "\"col2row\"",
        "Diode direction must be col2row"
    );
    if side == Side::Right {
        ensure!(
            property(text, "col-offset")? == "<6>",
            "Right column offset must be 6"
        );
    } else {
        ensure!(
            !text.contains("col-offset"),
            "Its columns must start at zero"
        );
    }
    let pad = |port: u8, bit: u8| -> Result<&str> {
        let gpio = format!("/_P{port}.{bit:02}");
        let found = pads
            .iter()
            .find(|p| p.0.replace(' ', "_").replace("__", "_").ends_with(&gpio));
        found
            .map(|p| p.1.as_str())
            .with_context(|| format!("No module pad for P{port}.{bit:02}"))
    };
    let [rows, columns] = side.matrix();
    for (prop, prefix, len) in [("row-gpios", "S", rows), ("col-gpios", "C", columns)] {
        let gpio = property(text, prop)?;
        let list: Vec<_> = gpio.split(',').map(str::trim).collect();
        ensure!(list.len() == len, "Wrong {prop} count");
        for (i, entry) in list.into_iter().enumerate() {
            let mut fields = entry
                .strip_prefix("<&gpio")
                .context("Expected GPIO")?
                .split_whitespace();
            let port: u8 = fields.next().context("GPIO port")?.parse()?;
            let id = pad(port, fields.next().context("GPIO index")?.parse()?)?;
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
    if side == Side::Right {
        // Its pins on port 0 for the outlet, and the ADC inputs that belong to them.
        for (net, name) in [
            ("PORT_ON", "PORT_ON_PIN = "),
            ("SENSE1", "SENSE1_PIN = "),
            ("SENSE2", "SENSE2_PIN = "),
        ] {
            let (_, rest) = outlet.split_once(name).context("Missing pin in port.c")?;
            let digits = rest.split(|c: char| !c.is_ascii_digit()).next().unwrap();
            let bit: u8 = digits.parse()?;
            connect(map, net, &format!("A1.{}", pad(0, bit)?));
            if let Some(i) = net.strip_prefix("SENSE") {
                // AIN0 to AIN3 are P0.02 to P0.05.
                let (_, channel) = text
                    .split_once(&format!("cc{i}:"))
                    .context("No ADC channel")?;
                let channel = channel.split('}').next().unwrap();
                // The limits in port.h are shares of the supply, read with the pull-up on.
                for want in [
                    &format!("zephyr,input-positive = <NRF_SAADC_AIN{}>", bit - 2),
                    "zephyr,gain = \"ADC_GAIN_1_4\"",
                    "zephyr,reference = \"ADC_REF_VDD_1_4\"",
                ] {
                    ensure!(
                        channel.contains(want),
                        "Wrong ADC setting for {net}: {want}"
                    );
                }
                ensure!(
                    outlet.contains("on ? NRF_GPIO_PIN_PULLUP :"),
                    "No pull-up on {net}"
                );
            }
        }
    }
    Ok(())
}

pub fn key_pins(map: &mut Nets, id: &str, position: usize, r: usize, c: usize) {
    let n = position + 101;
    connect(map, &format!("C{c}"), &format!("SW{n}.1"));
    connect(map, &format!("K_{id}"), &format!("SW{n}.2 D{n}.2"));
    connect(map, &format!("S{r}"), &format!("D{n}.1"));
}

/// Name of a key in the schematic and in wires.csv. The Solid Keyboard Air has both keys of these pairs.
pub fn label(side: Side, key: &Key) -> String {
    match key.name.as_str() {
        name @ ("Shift" | "Option" | "Command") if side == Side::Whole => key.side.clone() + name,
        name => name.into(),
    }
}

pub fn wiring(doc: &Document, root: &Path, side: Side) -> Result<usize> {
    let mut parts = Parts::read(doc);
    let (offset, count, module_value) = match side {
        Side::Right => (6, 34, "XIAO nRF52840 Plus"),
        Side::Left => (0, 28, "XIAO nRF52840"),
        Side::Whole => (0, 60, "XIAO nRF52840 Plus"),
    };
    parts.take("A1", module_value)?;
    let mut map = power(&mut parts, side)?;
    let firmware = root.join("../../firmware");
    let (text, positions, matrix) = if side == Side::Whole {
        // Its two pads for NFC and two more stay free.
        connect(&mut map, "NC", "A1.D13 A1.D14 A1.D15 A1.D16");
        let board =
            firmware.join("solid-keyboard-air/boards/solid_keyboard_air/solid_keyboard_air");
        (board.with_extension("dts"), board, side.matrix())
    } else {
        let board =
            firmware.join("split-keyboard-air/boards/split_keyboard_air/split_keyboard_air");
        let half = board.with_file_name(format!("split_keyboard_air_{}.dts", side.name()));
        (half, board, [6, 12])
    };
    let outlet = source(&firmware.join("split-keyboard-air/port.c"))?;
    module(&pads(doc, side)?, &source(&text)?, &outlet, side, &mut map)?;
    let rc = transform(&source(&positions.with_extension("dtsi"))?, matrix)?;
    let keys = key_table::read(&root.join("enclosure/keys.csv"))?;
    ensure!(rc.len() == keys.len(), "Unexpected firmware positions");
    let [rows, columns] = side.matrix();
    let mut cells = std::collections::BTreeSet::new();
    let mut used = 0;
    for (position, key) in keys.iter().enumerate() {
        let id = &key.id;
        let (r, c) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        ensure!(cells.insert((r, c)), "Duplicate matrix location for {id}");
        ensure!(
            rc.get(position) == Some(&(r, c)),
            "{id} differs from firmware position {position}"
        );
        if !side.holds(key) {
            continue;
        }
        ensure!(
            r < rows && (offset..offset + columns).contains(&c),
            "Invalid matrix cell for {id}"
        );
        let sw = format!("SW{}", position + 101);
        let diode = format!("D{}", position + 101);
        let switch = parts.take(&sw, &label(side, key))?;
        field(switch, "ID", id)?;
        field(switch, "MPN", "CPG1353S01D01-07")?;
        field(switch, "Socket", "KH-PS-1702-35")?;
        parts.take(&diode, "1N4148")?;
        key_pins(&mut map, id, position, r, c - offset);
        used += 1;
    }
    ensure!(used == count, "Unexpected key or cover count");
    parts.finish()?;
    let pins = super::schematic(doc)?;
    super::compare("schematic", &pins, &map)?;
    super::wires::check(doc, root, side, pins, &keys)?;
    Ok(map.len())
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
    fn reject_wrong_direction_and_wrong_gpio() {
        let library = include_str!("../../library/Carrier.kicad_sym");
        let (_, symbol) = library.split_once("XIAO_nRF52840_Plus_Wired").unwrap();
        // Only the pads and names matter here. The netlist writes a line for a space.
        let pins: String = symbol
            .split("(name \"D")
            .skip(1)
            .take(15)
            .map(|p| {
                let name = p.split('"').next().unwrap().replace("  ", "_");
                let pad = p
                    .split("(number \"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap();
                format!(r#"<pin num="{pad}" name="D{name}"/>"#)
            })
            .collect();
        let xml = format!(r#"<libpart part="XIAO_nRF52840_Plus_Wired">{pins}</libpart>"#);
        let doc = Document::parse(&xml).unwrap();
        let firmware =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../firmware/split-keyboard-air");
        let dts = source(&firmware.join("boards/split_keyboard_air/split_keyboard_air_right.dts"))
            .unwrap();
        let outlet = source(&firmware.join("port.c")).unwrap();
        let scan = |text: &str, outlet: &str| {
            let mut map = Nets::new();
            module(
                &pads(&doc, Side::Right).unwrap(),
                text,
                outlet,
                Side::Right,
                &mut map,
            )
            .map(|()| map)
        };
        let good = scan(&dts, &outlet).unwrap();
        assert_eq!(
            (good["A1.D13"].as_str(), good["A1.5"].as_str()),
            ("S4", "SENSE1")
        );
        assert!(scan(&dts.replace("col2row", "row2col"), &outlet).is_err());
        assert!(scan(&dts.replace("&gpio0 15", "&gpio0 20"), &outlet).is_err());
        assert!(scan(&dts.replace("AIN2", "AIN4"), &outlet).is_err());
        assert_ne!(
            scan(&dts.replace("&gpio0 28", "&gpio0 31"), &outlet).ok(),
            Some(good)
        );
    }
}
