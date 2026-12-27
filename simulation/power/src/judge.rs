use crate::circuit::{AGAIN, FAST, PAIR, PLUG, PULL};
use crate::solve::Trace;

pub const PART: [&str; 6] = ["boot", "pairing", "keys", "7.5ms", "usb", "unplug"];
pub const PHASE_FROM: [f64; 6] = [79., PAIR, AGAIN, FAST, PLUG, PULL];
/// The firmware switches off below this.
pub const POF: f64 = 1.9;

/// Lowest 3V3 of each phase of a visit.
pub fn phases(t: &Trace) -> [f64; 6] {
    let mut low = [9.; 6];
    for (ms, v) in t.t_ms.iter().zip(&t.vdd_v) {
        if let Some(p) = PHASE_FROM.iter().rposition(|f| ms >= f) {
            low[p] = v.min(low[p]);
        }
    }
    low
}

/// Charge into the cell in uC and its peak in uA.
pub fn into_cell(t: &Trace) -> (f64, f64) {
    let (mut uc, mut ua) = (0., 0f64);
    for k in 1..t.t_ms.len() {
        let ma = (-t.cell_ma[k]).max(0.);
        uc += ma * (t.t_ms[k] - t.t_ms[k - 1]);
        ua = ua.max(1000. * ma);
    }
    (uc, ua)
}

/// Lowest supply voltage from `from` to `to`, as (ms, V).
pub fn min_supply(t: &Trace, from: f64, to: f64) -> (f64, f64) {
    let mut best = (from, f64::INFINITY);
    for (&ms, &v) in t.t_ms.iter().zip(&t.vdd_v) {
        if (from..to).contains(&ms) && v < best.1 {
            best = (ms, v);
        }
    }
    best
}
