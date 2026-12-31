//! What the right half reads on the CC contacts of its inner outlet, and whether it gives 5 V. Run power port.
//! Limits and counts are those of the firmware, firmware/split-keyboard-air/port.h.
use anyhow::{Context, Result, ensure};

const HEADER: &str = include_str!("../../../firmware/split-keyboard-air/port.h");

/// A number from the enum of port.h.
fn firmware(name: &str) -> Result<f64> {
    HEADER
        .lines()
        .find_map(|l| l.trim().strip_prefix(name)?.strip_prefix(" = "))
        .and_then(|l| l.split(',').next())
        .with_context(|| format!("port.h has no {name}"))?
        .parse()
        .with_context(|| format!("{name} in port.h"))
}

/// The rule of port.h.
pub struct Rule {
    chip_max: f64,
    half_max: f64,
    pub look_ms: f64,
    close: usize,
    open: usize,
}
impl Rule {
    pub fn read() -> Result<Self> {
        Ok(Self {
            chip_max: firmware("CHIP_MAX")? / 4096.,
            half_max: firmware("HALF_MAX")? / 4096.,
            look_ms: firmware("LOOK_MS")?,
            close: firmware("CLOSE_LOOKS")? as usize,
            open: firmware("OPEN_LOOKS")? as usize,
        })
    }
    /// Between these shares of the supply it is the left half.
    pub fn limits(&self) -> [f64; 2] {
        [self.chip_max, self.half_max]
    }
    fn half(&self, share: f64) -> bool {
        share > self.chip_max && share < self.half_max
    }
    /// The look that changes the contact, from shares of the supply on both CC contacts at every look.
    pub fn change(&self, on: bool, looks: impl Iterator<Item = [f64; 2]>) -> Option<usize> {
        let need = if on { self.open } else { self.close };
        let mut against = 0;
        for (i, cc) in looks.enumerate() {
            let half = cc.iter().any(|&s| self.half(s));
            against = if half == on { 0 } else { against + 1 };
            if against == need {
                return Some(i);
            }
        }
        None
    }
}

/// On one contact: ohms from and to, and the volts behind them.
type Pull = (f64, f64, f64);
const NOTHING: Pull = (1e6, 1e9, 0.);
const CHIP: Pull = (800., 1200., 0.);
/// The 5.1 kohm of the left XIAO, taken with 10 %. Chip resistors have 1 or 5 %.
const HALF: Pull = (4590., 5610., 0.);
/// 56 kohm to the 5 V wire, which the port board holds at ground with 10 kohm.
const TYPE_A: Pull = (63.1e3, 68.9e3, 0.);
/// The 5 V of a computer or charger behind 56, 22 or 10 kohm.
const SOURCE: Pull = (9.5e3, 58.8e3, 5.);

/// Lowest and highest reading over the tolerance of every part, as a share of the supply: 11 to 16 kohm in the chip,
/// 0.10 to 0.30 V in the BAT85S at 0.1 to 0.3 mA and 45 to 5 C, the ground of the cable 10 mV lower to 35 mV higher, and an
/// ADC that is 3 % and 10 mV off. The diode lets no current in.
fn reading(pull: Pull) -> (f64, f64) {
    let mut span = (f64::INFINITY, 0_f64);
    for i in 0..128 {
        let pick = |bit: u32, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
        let vdd = pick(0, 3.2, 3.4);
        let up = pick(1, 11e3, 16e3);
        let ground = pick(2, -0.010, 0.035);
        let drop = pick(3, 0.10, 0.30);
        let amps = (vdd - drop - ground - pull.2).max(0.) / (up + pick(4, pull.0, pull.1));
        let pin = vdd - amps * up;
        let read = (pin * pick(5, 0.97, 1.03) + pick(6, -0.010, 0.010)) / vdd;
        span = (span.0.min(read), span.1.max(read));
    }
    span
}

const CASES: [(&str, [Pull; 2], bool); 9] = [
    ("nothing, or a cable with a free end", [NOTHING; 2], false),
    ("marked cable with a free end", [CHIP, NOTHING], false),
    ("cable to a USB-A plug, free end", [TYPE_A, NOTHING], false),
    ("left half on a cable", [HALF, NOTHING], true),
    ("left half, cable turned over", [NOTHING, HALF], true),
    ("left half on a marked cable", [HALF, CHIP], true),
    ("left half, marked cable turned over", [CHIP, HALF], true),
    ("computer or charger", [SOURCE, NOTHING], false),
    ("charger on a marked cable", [SOURCE, CHIP], false),
];

pub fn run() -> Result<bool> {
    let rule = Rule::read()?;
    println!(
        "left half between {:.1} and {:.1} % of 3V3 | 5 V after {} looks of {} ms, off after {}",
        100. * rule.chip_max,
        100. * rule.half_max,
        rule.close,
        rule.look_ms,
        rule.open
    );
    for (name, contacts, want) in CASES {
        let spans = contacts.map(reading);
        let text = spans.map(|(a, b)| format!("{:5.1} to {:5.1} %", 100. * a, 100. * b));
        // Every mix of the lowest and highest readings must give the same answer.
        let same = (0..4).all(|i| {
            let pick = |s: (f64, f64), bit: i32| if i >> bit & 1 == 0 { s.0 } else { s.1 };
            let cc = [pick(spans[0], 0), pick(spans[1], 1)];
            rule.change(false, std::iter::repeat_n(cc, 100)).is_some() == want
        });
        println!(
            "{name:36} | CC1 {} | CC2 {} | {}",
            text[0],
            text[1],
            if want { "5 V" } else { "off" }
        );
        ensure!(same, "{name}: wrong answer at a corner");
    }
    let gap = |a: f64, b: f64| 100. * (a - b) / b;
    println!(
        "room at the limits: chip {:.0} %, left half {:.0} % and {:.0} %",
        gap(rule.chip_max, reading(CHIP).1),
        gap(reading(HALF).0, rule.chip_max),
        gap(rule.half_max, reading(HALF).1),
    );
    // High-drive pin of the XIAO, light of the AQY211EH and R1. The light needs 3 mA at most.
    for (name, vdd, pin, light, ohm) in [
        ("least", 3.2, 0.40, 1.50, 346.5),
        ("typical", 3.3, 0.15, 1.25, 330.),
        ("most", 3.4, 0., 1.00, 313.5),
    ] {
        let ma = 1000. * (vdd - pin - light) / ohm;
        println!("light of K1, {name:7} {ma:.2} mA");
        ensure!((3.0..=10.).contains(&ma), "light of K1");
    }
    // Vishay 85513, figure 2: a typical BAT85S leaks 0.5 uA at 5 V and 50 C.
    println!("charger in the wrong socket: about 0.5 uA into a warm pin, also without 3V3");
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_cable_at_every_corner() -> Result<()> {
        assert!(!run()?);
        let rule = Rule::read()?;
        // A plug that bounces starts the count again.
        let bouncing = (0..200).map(|i| [if i % 5 == 4 { 1. } else { 0.32 }, 1.]);
        assert!(rule.change(false, bouncing).is_none());
        assert_eq!(rule.change(true, [[1., 1.]; 3].into_iter()), Some(1));
        Ok(())
    }
}
