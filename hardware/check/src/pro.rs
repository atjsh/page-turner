//! The circuit of the Pro and 120 keyboards against the key table and ZMK. They use the pins of the Air keyboards.
use super::{
    Nets, Side, connect,
    split::{Pads, Parts, field, key_pins, module, source, transform, xiao},
};
use anyhow::{Context, Result, ensure};
use pcb_check::{all, text};
use roxmltree::Document;
use std::{fs, path::Path};

/// The two lines of keyboards with everything on one board.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Pro,
    /// Contact fields under rubber domes, with the keys of Air and the numbers of its switches.
    Dome,
}

/// The pins of a XIAO in the library, which carry the names of the GPIOs.
fn pads(root: &Path, side: Side) -> Result<Pads> {
    let library = fs::read_to_string(root.join("../library/Carrier.kicad_sym"))?;
    let library = lexpr::from_str(&library)?;
    let symbol = all(&library, "symbol").find(|s| text(s, 1).ok() == Some(xiao(side)));
    let mut out = vec![];
    for unit in all(symbol.context("No XIAO in the library")?, "symbol") {
        for pin in all(unit, "pin") {
            let word = |key| text(pcb_check::field(pin, key)?, 1).map(str::to_owned);
            out.push((word("name")?, word("number")?));
        }
    }
    Ok(out)
}

/// Checks the parts of the schematic, and gives the net of every pin.
pub fn nets(doc: &Document, root: &Path, line: Line, side: Side) -> Result<Nets> {
    let mut parts = Parts::read(doc);
    let mut map = Nets::new();
    let mut fitted = vec![
        ("D1", "BAT54W", "C7502705"),
        ("D2", "BAT54W", "C7502705"),
        ("R1", "270R", "C17590"),
        ("R4", "10R", "C17415"),
        ("C1", "100u 6.3V", "C15008"),
        ("C3", "100u 6.3V", "C15008"),
        ("C2", "4.7u 25V", "C1779"),
        ("Q1", "SI2301CDS", "C10487"),
        ("SW1", "SSSS811101", "C109335"),
        ("BT1", "CR2032", ""),
        ("BT2", "CR2032", ""),
    ];
    for (net, pins) in [
        ("B1", "BT1.1 D1.2"),
        ("B2", "BT2.1 D2.2"),
        ("CELL+", "D1.1 D2.1 R4.1 SW1.2"),
        ("BUF", "R4.2 C1.1 C3.1"),
        ("VSW", "SW1.1 Q1.3"),
        ("5V", "A1.14 Q1.1 R1.1"),
        ("3V3", "A1.12 Q1.2 C2.1"),
        ("GND", "A1.13 BT1.2 BT2.2 C1.2 C2.2 C3.2 R1.2"),
        ("NC", "SW1.3"),
    ] {
        connect(&mut map, net, pins);
    }
    if side == Side::Right {
        // The bought outlet has wires, the socket of a 120 is placed.
        let (socket, value, lcsc) = match line {
            Line::Pro => ("J2", "Adafruit 4396", ""),
            Line::Dome => ("A3", "GT-USB-7040C", "C5447091"),
        };
        fitted.extend([
            (socket, value, lcsc),
            ("F1", "0.16A 30V", "C369156"),
            ("K1", "AQY211EHAX", "C129282"),
            ("R2", "10k", "C17414"),
            ("R3", "330R", "C17630"),
            ("D21", "BAT54W", "C7502705"),
            ("D22", "BAT54W", "C7502705"),
        ]);
        for (net, pins) in [
            ("D12", "R3.2"),
            ("A", "R3.1 K1.1"),
            ("5V", "F1.1"),
            ("FUSED", "F1.2 K1.4"),
            ("OUT", "K1.3 J2.V R2.2"),
            ("GND", "J2.G K1.2 R2.1"),
            ("D4", "D21.2"),
            ("CC1", "J2.CC1 D21.1"),
            ("D5", "D22.2"),
            ("CC2", "J2.CC2 D22.1"),
        ] {
            connect(&mut map, net, &pins.replace("J2", socket));
        }
    }
    for (id, value, lcsc) in fitted {
        field(parts.take(id, value)?, "LCSC", lcsc)?;
    }
    let (plus, first) = match side {
        Side::Left => ("", 0),
        Side::Right => (" Plus", 6),
        Side::Whole => (" Plus", 0),
    };
    parts.take("A1", &format!("XIAO nRF52840{plus}"))?;

    let firmware = root.join("../../firmware");
    let (product, matrix) = match side {
        Side::Whole => ("solid", side.matrix()),
        _ => ("split", [6, 12]),
    };
    let board = firmware.join(format!(
        "{product}-keyboard-air/boards/{product}_keyboard_air/{product}_keyboard_air"
    ));
    let own = match side {
        Side::Whole => board.with_extension("dts"),
        _ => board.with_file_name(format!("split_keyboard_air_{}.dts", side.name())),
    };
    let outlet = source(&firmware.join("split-keyboard-air/port.c"))?;
    let mut pins = Nets::new();
    module(&pads(root, side)?, &source(&own)?, &outlet, side, &mut pins)?;
    for (pin, net) in pins {
        let net = match net.as_str() {
            "PORT_ON" => "D12",
            "SENSE1" => "D4",
            "SENSE2" => "D5",
            same => same,
        };
        connect(&mut map, net, &pin);
    }

    let rc = transform(&source(&board.with_extension("dtsi"))?, matrix)?;
    let table = match line {
        Line::Pro => root.join("enclosure/keys.csv"),
        Line::Dome => root.join(format!("../{product}-keyboard-air/enclosure/keys.csv")),
    };
    let keys = key_table::read(&table)?;
    ensure!(rc.len() == keys.len(), "Unexpected firmware positions");
    let mut order: Vec<_> = keys.iter().zip(rc).collect();
    if line == Line::Pro {
        // The parts of a board are counted along the rows, the left side first.
        order.sort_by_key(|(key, _)| &key.side);
    }
    let (switch, diode) = match line {
        Line::Pro => ("C41430893", ["1N4148W", "C81598"]),
        Line::Dome => ("", ["BAT54W", "C7502705"]),
    };
    let mut n = 0;
    for (key, place) in order {
        let id = &key.id;
        let (r, c) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        ensure!(
            (r, c) == place,
            "{id} differs from its place in the firmware"
        );
        if !side.holds(key) {
            n += usize::from(line == Line::Dome);
            continue;
        }
        field(
            parts.take(&format!("SW{}", 101 + n), &key.name)?,
            "LCSC",
            switch,
        )?;
        field(
            parts.take(&format!("D{}", 101 + n), diode[0])?,
            "LCSC",
            diode[1],
        )?;
        key_pins(&mut map, id, n, r, c - first);
        n += 1;
    }
    parts.finish()?;
    Ok(map)
}
