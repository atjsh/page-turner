//! Rest current, link charge and runtime. Run power life.
/// Constant draw besides the blocker and its capacitors, typical and at the datasheet limit, uA.
pub const REST: [(&str, f64, f64); 6] = [
    ("U6 supply through 3V3, SGM2040 p. 5", 1.0, 1.5),
    (
        "U6 reverse leakage, SGM2040 p. 5, limit is our estimate",
        0.4,
        0.8,
    ),
    ("QSPI flash in deep power-down, P25Q16H p. 9", 0.6, 3.0),
    ("BQ25101 into BAT, SLUSBV8C p. 5", 0.075, 0.075),
    ("D1 backwards, DS30393 p. 2", 0.08, 1.0),
    ("U6 enable pin, SGM2040 p. 5", 0.025, 0.5),
];
/// Chip asleep with its clock and memory on, uA: nRF52840 PS v1.1 p. 57. No limit is published: 35 is our estimate.
pub const ASLEEP: [f64; 2] = [3.16, 35.];
/// Chip switched off until a key is pressed, same page. 5 is our estimate.
pub const SWITCHED_OFF: [f64; 2] = [0.4, 5.];
/// Charge per radio event: 6.4 mA at 0 dBm (PS v1.1 p. 58). User measurements on Nordic DevZone 78918 give 5.5 for an
/// empty event and 9.7 with 20 bytes. ZMK's 490 uA on Zephyr's radio code are 3.7 at 3.3 V, see event.rs, so the lowest
/// column is the likely one and the others are reserve.
pub const EVENT_UC: [f64; 6] = [5.5, 9.7, 10.1, 13.1, 16.2, 20.2];

/// Interval is in ms, current in mA. A peripheral may skip idle events.
pub fn radio_ma(charge_uc: f64, interval_ms: f64, skipped: u32) -> f64 {
    charge_uc / (interval_ms * (1. + f64::from(skipped)))
}

pub fn days(mah: f64, cells: u32, daily_mah: f64) -> f64 {
    mah * f64::from(cells) / daily_mah
}
