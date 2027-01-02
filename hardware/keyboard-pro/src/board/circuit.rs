//! The circuit of the Air keyboards with surface-mounted parts, which all boards with everything on them have.
use anyhow::{Context, Result};

/// Pins of a part and their nets.
pub type Nets = &'static [(&'static str, &'static str)];

/// Nets of the pins of the XIAO, besides its supply: left half, right half, a keyboard in one piece.
#[rustfmt::skip]
pub const LEFT: Nets = &[
    ("1", "S0"), ("2", "S1"), ("3", "S2"), ("4", "S3"), ("5", "S4"),
    ("6", "C0"), ("7", "C1"), ("8", "C2"), ("9", "C3"), ("10", "C4"), ("11", "C5"),
];
#[rustfmt::skip]
pub const RIGHT: Nets = &[
    ("1", "S0"), ("2", "S1"), ("3", "S2"), ("4", "S3"), ("D13", "S4"), ("D17", "S5"),
    ("7", "C0"), ("8", "C1"), ("9", "C2"), ("10", "C3"), ("11", "C4"), ("D11", "C5"),
    ("5", "D4"), ("6", "D5"), ("D12", "D12"),
];
#[rustfmt::skip]
pub const SOLID: Nets = &[
    ("1", "S0"), ("D11", "S1"), ("2", "S2"), ("D12", "S3"), ("3", "S4"), ("4", "S5"), ("5", "S6"), ("6", "S7"),
    ("7", "C0"), ("8", "C1"), ("D17", "C2"), ("9", "C3"), ("D18", "C4"), ("10", "C5"), ("D19", "C6"), ("11", "C7"),
];

/// Value and number at Seeed of the XIAO, the same in every keyboard.
pub const XIAO: (&str, &str) = ("XIAO nRF52840 Plus", "102010672");
/// All nets of a XIAO with these pins.
pub fn xiao(pins: Nets) -> Vec<(&'static str, &'static str)> {
    let mut nets = pins.to_vec();
    nets.extend([("12", "3V3"), ("13", "GND"), ("14", "5V")]);
    nets
}

/// Supply, then the USB outlet for the left half. A USB socket has its nets by the names of its contacts.
/// Without R4 the ceramics lift 3V3 so fast through Q1 that the regulator of the XIAO locks and drains the cells.
#[rustfmt::skip]
const PARTS: [(&str, &str, Nets); 18] = [
    ("SW1", "SSSS811101", &[("1", "VSW"), ("2", "CELL+")]),
    ("D1", "BAT54W", &[("1", "CELL+"), ("2", "B1")]),
    ("D2", "BAT54W", &[("1", "CELL+"), ("2", "B2")]),
    ("R4", "10R", &[("1", "CELL+"), ("2", "BUF")]),
    ("C1", "100u 6.3V", &[("1", "BUF"), ("2", "GND")]),
    ("C3", "100u 6.3V", &[("1", "BUF"), ("2", "GND")]),
    ("Q1", "SI2301CDS", &[("1", "5V"), ("2", "3V3"), ("3", "VSW")]),
    ("R1", "270R", &[("1", "5V"), ("2", "GND")]),
    ("C2", "4.7u 25V", &[("1", "3V3"), ("2", "GND")]),
    ("BT1", "CR2032", &[("1", "B1"), ("2", "GND")]),
    ("BT2", "CR2032", &[("1", "B2"), ("2", "GND")]),
    ("F1", "0.16A 30V", &[("1", "5V"), ("2", "FUSED")]),
    ("K1", "AQY211EHAX", &[("1", "A"), ("2", "GND"), ("3", "OUT"), ("4", "FUSED")]),
    ("R3", "330R", &[("1", "A"), ("2", "D12")]),
    ("R2", "10k", &[("1", "GND"), ("2", "OUT")]),
    ("D21", "BAT54W", &[("1", "CC1"), ("2", "D4")]),
    ("D22", "BAT54W", &[("1", "CC2"), ("2", "D5")]),
    ("USB", "", &[
        ("A4", "OUT"), ("A9", "OUT"), ("A5", "CC1"), ("B5", "CC2"), ("A1", "GND"), ("A12", "GND"), ("SH", "GND"),
    ]),
];
/// Value and nets of a part of the circuit.
pub fn part(id: &str) -> Result<(&'static str, Nets)> {
    let found = PARTS.iter().find(|p| p.0 == id);
    let found = found.with_context(|| format!("no part {id} in the circuit"))?;
    Ok((found.1, found.2))
}

/// What JLCPCB places: our value, part, number at LCSC.
const PLACED: [(&str, &str, &str); 12] = [
    ("BAT54W", "BAT54W", "C7502705"),
    ("SI2301CDS", "SI2301CDS-T1-GE3", "C10487"),
    ("270R", "0805W8F2700T5E", "C17590"),
    ("10R", "0805W8F100JT5E", "C17415"),
    ("330R", "0805W8F3300T5E", "C17630"),
    ("10k", "0805W8F1002T5E", "C17414"),
    ("100u 6.3V", "CL31A107MQHNNNE", "C15008"),
    ("4.7u 25V", "CL21A475KAQNNNE", "C1779"),
    ("0.16A 30V", "JK-nSMD016-30", "C369156"),
    ("AQY211EHAX", "AQY211EHAX", "C129282"),
    ("SSSS811101", "SSSS811101", "C109335"),
    ("TYPE-C-31-M-12", "TYPE-C-31-M-12", "C165948"),
];
/// Part and number at LCSC of a value that JLCPCB places.
pub fn placed(value: &str) -> Option<(&'static str, &'static str)> {
    PLACED.iter().find(|p| p.0 == value).map(|p| (p.1, p.2))
}
