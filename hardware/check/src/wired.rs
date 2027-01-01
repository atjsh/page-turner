//! The wired keyboards: the matrix against the key table, and the controller and its supply pin by pin.
use super::{
    Nets, Side, connect,
    split::{Parts, field, key_pins},
};
use anyhow::{Context, Result, bail, ensure};
use roxmltree::Document;
use std::{fs, path::Path};

/// Pins of the RP2040 from its data sheet: GPIO 2 to 7 for the rows, 8 to 13 for the columns.
const ROWS: [usize; 6] = [4, 5, 6, 7, 8, 9];
const COLUMNS: [usize; 6] = [11, 12, 13, 14, 15, 16];

/// The controller alone, which both keyboards share.
fn controller() -> Nets {
    let mut map = Nets::new();
    for (net, pins) in [
        (
            "3V3",
            "U1.1 U1.10 U1.22 U1.33 U1.42 U1.43 U1.44 U1.48 U1.49",
        ),
        ("1V1", "U1.23 U1.45 U1.50"),
        ("GND", "U1.19 U1.57"),
        ("TX", "U1.2"),
        ("RX", "U1.3"),
        ("IO0", "U1.53 U2.5"),
        ("IO1", "U1.55 U2.2"),
        ("IO2", "U1.54 U2.3"),
        ("IO3", "U1.51 U2.7"),
        ("CLK", "U1.52 U2.6"),
        ("CS", "U1.56 U2.1"),
    ] {
        connect(&mut map, net, pins);
    }
    map
}

/// Rows and columns with their pins at the controller.
fn matrix(map: &mut Nets, rows: [bool; 6], columns: [bool; 6]) {
    for (net, used, pins) in [("S", rows, ROWS), ("C", columns, COLUMNS)] {
        for (i, pin) in pins.into_iter().enumerate().filter(|(i, _)| used[*i]) {
            connect(map, &format!("{net}{i}"), &format!("U1.{pin}"));
        }
    }
}

fn compare(map: &Nets, got: &Nets) -> Result<()> {
    for (pin, net) in map {
        let has = got.get(pin).with_context(|| format!("no pin {pin}"))?;
        ensure!(has == net, "{pin} is on {has} instead of {net}");
    }
    Ok(())
}

/// What the schematic must hold at least. `got` are all its nets.
pub fn check(doc: &Document, root: &Path, side: Side, got: &Nets) -> Result<usize> {
    let mut map = controller();
    let first = match side {
        Side::Right => 6,
        _ => 0,
    };
    let mut parts = Parts::read(doc);
    let keys = key_table::read(&root.join("../split-keyboard-air/enclosure/keys.csv"))?;
    let (mut rows, mut columns) = ([false; 6], [false; 6]);
    for (n, key) in keys.iter().enumerate().filter(|(_, key)| side.holds(key)) {
        let (r, c): (usize, usize) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        let c = c - first;
        (rows[r], columns[c]) = (true, true);
        parts.take(&format!("SW{}", 101 + n), &key.name)?;
        let diode = parts.take(&format!("D{}", 101 + n), "BAT54W")?;
        field(diode, "LCSC", "C7502705")?;
        key_pins(&mut map, &key.id, n, r, c);
    }
    matrix(&mut map, rows, columns);
    compare(&map, got)?;
    Ok(got.len())
}

/// The keys hang on wires here: each hole of the board against its wire in wires.csv and the key at its end.
pub fn holes(root: &Path, side: Side, got: &Nets) -> Result<usize> {
    let mut map = controller();
    let first = if side == Side::Right { 6 } else { 0 };
    let keys = key_table::read(&root.join("../split-keyboard-air/enclosure/keys.csv"))?;
    let (mut rows, mut columns) = ([false; 6], [false; 6]);
    for key in keys.iter().filter(|key| side.holds(key)) {
        rows[key.matrix_row.parse::<usize>()?] = true;
        columns[key.matrix_col.parse::<usize>()? - first] = true;
    }
    matrix(&mut map, rows, columns);
    let wires = fs::read_to_string(root.join("manual/wires.csv"))?;
    let mut count = 0;
    for line in wires.lines().skip(1) {
        let field: Vec<_> = line.split(',').collect();
        let [half, net, _, from, to, ..] = field[..] else {
            bail!("Short line in wires.csv: {line}");
        };
        let Some(hole) = from.strip_prefix("J3 ").filter(|_| half == side.code()) else {
            continue;
        };
        connect(&mut map, net, &format!("J3.{hole}"));
        let key = keys.iter().find(|key| side.holds(key) && key.name == to);
        let key = key.with_context(|| format!("No key {to}"))?;
        let (r, c): (usize, usize) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        ensure!(
            net == format!("S{r}") || net == format!("C{}", c - first),
            "The wire of {net} ends at {to}"
        );
        count += 1;
    }
    let lines = rows.iter().chain(&columns).filter(|used| **used).count();
    ensure!(count == lines, "{count} wires for {lines} rows and columns");
    compare(&map, got)?;
    Ok(got.len())
}
