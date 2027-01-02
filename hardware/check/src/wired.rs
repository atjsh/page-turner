//! The wired keyboards: the matrix against the key table, and the controller and its supply pin by pin.
use super::{
    Nets, Side, connect,
    split::{Parts, field, key_pins},
};
use anyhow::{Context, Result, ensure};
use roxmltree::Document;
use std::path::Path;

/// RP2040 GPIO 0 to 7 and 8 to 15. Split keyboards reserve the first and last pairs.
const ROWS: [usize; 8] = [2, 3, 4, 5, 6, 7, 8, 9];
const COLUMNS: [usize; 8] = [11, 12, 13, 14, 15, 16, 17, 18];

/// The controller alone, which both keyboards share.
fn controller() -> Nets {
    let mut map = Nets::new();
    for (net, pins) in [
        (
            "3V3",
            "U1.1 U1.10 U1.22 U1.33 U1.42 U1.43 U1.44 U1.48 U1.49",
        ),
        ("1V1", "U1.23 U1.45 U1.50"),
        ("GND", "U1.19 U1.57 SW1.2"),
        ("IO0", "U1.53 U2.5"),
        ("IO1", "U1.55 U2.2"),
        ("IO2", "U1.54 U2.3"),
        ("IO3", "U1.51 U2.7"),
        ("CLK", "U1.52 U2.6"),
        ("CS", "U1.56 U2.1 R26.2"),
        ("BOOT", "SW1.1 R26.1"),
    ] {
        connect(&mut map, net, pins);
    }
    map
}

/// The port to the computer and the supply behind it.
fn host(map: &mut Nets, parts: &mut Parts) -> Result<()> {
    field(parts.take("J1", "TYPE-C-31-M-12")?, "LCSC", "C165948")?;
    for (net, pins) in [
        ("GND", "J1.A1 J1.A12 J1.SH U3.2 U5.2 U7.2 R6.2 R7.2 TP1.1"),
        ("VBUS1", "J1.A4 J1.A9 R22.1 U5.5 U7.5"),
        ("5V", "R22.2 U3.1 U3.3"),
        ("3V3", "U3.5"),
        ("IN1", "J1.A5 R6.1 U7.1 U7.6"),
        ("IN2", "J1.B5 R7.1 U7.3 U7.4"),
        ("USB_M", "J1.A7 J1.B7 U5.3 U5.4 R4.1"),
        ("USB_P", "J1.A6 J1.B6 U5.1 U5.6 R5.1"),
        ("DM", "U1.46 R4.2"),
        ("DP", "U1.47 R5.2"),
    ] {
        connect(map, net, pins);
    }
    Ok(())
}

/// Rows and columns with their pins at the controller.
fn matrix(map: &mut Nets, side: Side, rows: [bool; 8], columns: [bool; 8]) {
    let pins = if side == Side::Whole {
        &ROWS[..]
    } else {
        connect(map, "TX", "U1.2");
        connect(map, "RX", "U1.3");
        &ROWS[2..]
    };
    for (net, used, pins) in [("S", rows, pins), ("C", columns, &COLUMNS[..])] {
        for (i, pin) in pins.iter().enumerate().filter(|(i, _)| used[*i]) {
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
pub fn check(doc: &Document, root: &Path, side: Side, got: &Nets, pro: bool) -> Result<usize> {
    let mut map = controller();
    let first = match side {
        Side::Right => 6,
        _ => 0,
    };
    let mut parts = Parts::read(doc);
    field(parts.take("SW1", "TS-1187A-B-A-B")?, "LCSC", "C318884")?;
    if side == Side::Whole {
        host(&mut map, &mut parts)?;
        ensure!(
            !got.keys().any(|pin| pin.starts_with("J2.")),
            "unexpected second port"
        );
    }
    let [nr, nc] = side.matrix();
    let family = if side == Side::Whole {
        "solid"
    } else {
        "split"
    };
    let model = if pro { "pro" } else { "air" };
    let keys =
        key_table::read(&root.join(format!("../{family}-keyboard-{model}/enclosure/keys.csv")))?;
    let (mut rows, mut columns) = ([false; 8], [false; 8]);
    for (n, key) in keys.iter().enumerate().filter(|(_, key)| side.holds(key)) {
        let (r, c): (usize, usize) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        ensure!(
            r < nr && (first..first + nc).contains(&c),
            "matrix position of {}",
            key.id
        );
        let c = c - first;
        (rows[r], columns[c]) = (true, true);
        let socket = parts.take(&format!("SW{}", 101 + n), &key.name)?;
        if pro {
            field(socket, "LCSC", "C41430893")?;
            field(socket, "MPN", "CPG151101S11-16")?;
        }
        let diode = parts.take(&format!("D{}", 101 + n), "BAT54W")?;
        field(diode, "LCSC", "C7502705")?;
        key_pins(&mut map, &key.id, n, r, c);
    }
    matrix(&mut map, side, rows, columns);
    compare(&map, got)?;
    Ok(got.len())
}

/// Two switches to ground in sockets soldered by hand, each at a pin of its own.
pub fn two(doc: &Document, got: &Nets) -> Result<usize> {
    let mut map = controller();
    let mut parts = Parts::read(doc);
    field(parts.take("SW1", "TS-1187A-B-A-B")?, "LCSC", "C318884")?;
    host(&mut map, &mut parts)?;
    for (id, name, pin) in [("SW2", "LEFT", "U1.2"), ("SW3", "RIGHT", "U1.3")] {
        field(parts.take(id, name)?, "MPN", "CPG151101S11-16")?;
        connect(&mut map, name, &format!("{pin} {id}.1"));
        connect(&mut map, "GND", &format!("{id}.2"));
    }
    compare(&map, got)?;
    Ok(got.len())
}
