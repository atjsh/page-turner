//! Shared power and radio simulation. Run cargo test -p sim-core.
pub mod cli;
pub mod draw;
pub mod event;
pub mod parts;
pub mod solve;
pub mod supply;

pub fn sample(t: &[f64], y: &[f64], q: f64) -> f64 {
    let i = t.partition_point(|&v| v < q).clamp(1, t.len() - 1);
    let f = ((q - t[i - 1]) / (t[i] - t[i - 1]).max(1e-12)).clamp(0., 1.);
    y[i - 1] + f * (y[i] - y[i - 1])
}

/// Charge into the cell in uC and its peak in uA.
pub fn charge(time_ms: &[f64], cell_ma: &[f64]) -> (f64, f64) {
    let (mut uc, mut ua) = (0., 0f64);
    for k in 1..time_ms.len() {
        let ma = (-cell_ma[k]).max(0.);
        uc += ma * (time_ms[k] - time_ms[k - 1]);
        ua = ua.max(1000. * ma);
    }
    (uc, ua)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entering_current_is_positive_charge_only() {
        assert_eq!(
            charge(&[0., 0.5, 1., 3.], &[0., 3., -2., -0.5]),
            (2., 2000.)
        );
    }

    #[test]
    fn overlapping_radio_pulses_preserve_charge() {
        let mut deck = String::new();
        let sum = supply::replay(&mut deck, &[(1., 9.7), (1.4, 10.1), (4., 7.3)]).unwrap();
        assert!(sum.contains("v(rf0)+v(rf1)"));
        assert_eq!(deck.lines().count(), 2);
        for uc in [9.7, 10.1, 7.3] {
            let integral = supply::event(1., uc)
                .windows(2)
                .map(|p| (p[1].0 - p[0].0) * (p[0].1 + p[1].1) / 3.)
                .sum::<f64>();
            assert!((integral - uc).abs() < 1e-10);
        }
    }
}
