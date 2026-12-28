//! What the two CR2032 of a half give before it stops. Run cargo test -p power cells.

/// mAh taken, volts under 0.29 mA and ohms for pulses of 6.8 mA for 2 s: Energizer's CR2032 datasheet. Its two charts
/// differ while the cell is new, 2.93 and 3.00 V: means of both.
const POINTS: [(f64, f64, f64); 12] = [
    (0., 2.965, 13.),
    (50., 2.95, 15.),
    (100., 2.93, 19.),
    (125., 2.915, 24.),
    (150., 2.90, 32.),
    (165., 2.885, 38.),
    (175., 2.86, 55.),
    (180., 2.83, 90.),
    (183., 2.81, 120.),
    (193., 2.70, 200.),
    (200., 2.60, 300.),
    (215., 2.00, 500.),
];
/// The processor at a start, without the DC/DC converter, mA.
pub const BOOT_MA: f64 = 6.3;
/// The bootloader's wait of 0.5 s, mC. A key that ends the firmware's own switch-off skips it.
pub const WAIT_MC: f64 = BOOT_MA / 2.;
/// Search and connect after a start: about a second of radio, mC. Estimate.
pub const START_MC: f64 = 1.85;

/// Volts under a small load and ohms of a cell after `mah`.
pub fn at(mah: f64) -> (f64, f64) {
    let next = POINTS
        .partition_point(|p| p.0 < mah)
        .clamp(1, POINTS.len() - 1);
    let (a, b) = (POINTS[next - 1], POINTS[next]);
    let share = (mah - a.0) / (b.0 - a.0);
    (a.1 + share * (b.1 - a.1), a.2 + share * (b.2 - a.2))
}
/// Volts lost in the typical BAT85S of supply::Pair.
fn diode(ma: f64) -> f64 {
    0.0262 * (1. + ma / 210e-6).ln() + 0.0024 * ma
}
/// mAh until a pulse of `ma` pulls the cell itself down to `volt`.
fn until(ma: f64, volt: f64) -> f64 {
    let (mut low, mut high) = (0., 215.);
    for _ in 0..30 {
        let mid = f64::midpoint(low, high);
        let (v, ohm) = at(mid);
        if v - ohm * ma / 1e3 > volt {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}
/// mAh of each cell until a start pulls the board down to `lowest` volts.
pub fn usable(lowest: f64) -> f64 {
    until(BOOT_MA / 2., lowest + diode(BOOT_MA / 2.))
}
/// Mean volts at the board while each cell gives `mah` at a small current.
pub fn mean_volt(mah: f64) -> f64 {
    (0..100)
        .map(|i| at(mah * (f64::from(i) + 0.5) / 100.).0)
        .sum::<f64>()
        / 100.
        - diode(0.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Nordic and Energizer white paper: 190 to 200 mAh to 2.0 V with 10 mA pulses of 1 ms, 175 to 185 with 30 mA.
    /// The pulses of our table last 2 s and strain the cell more.
    #[test]
    fn a_cell_gives_what_nordic_and_energizer_measured() {
        assert!(
            (175. ..200.).contains(&until(10., 2.)),
            "{}",
            until(10., 2.)
        );
        assert!(
            (120. ..185.).contains(&until(30., 2.)),
            "{}",
            until(30., 2.)
        );
    }
    #[test]
    fn lower_limits_give_more() {
        let mah = usable(1.9);
        assert!((180. ..200.).contains(&mah), "{mah}");
        assert!(usable(2.1) < mah && usable(1.75) > mah);
        assert!((2.65..2.80).contains(&mean_volt(mah)));
        assert_eq!(at(50.), (2.95, 15.));
    }
}
