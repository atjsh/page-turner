use crate::circuit::{AGAIN, FAST, PAIR, PLUG, PULL};
use crate::solve::Trace;

pub const PART: [&str; 6] = ["boot", "pairing", "keys", "7.5ms", "usb", "unplug"];
pub const PHASE_FROM: [f64; 6] = [79., PAIR, AGAIN, FAST, PLUG, PULL];
pub const POF: f64 = 1.9;
pub const PLUG_RAMP: std::ops::Range<f64> = PLUG + 17.5..PLUG + 25.;

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub rise: f64,
    pub min: [f64; 6],
    pub max: f64,
    pub peak: f64,
    pub inrush: f64,
    pub into_cell_ua: f64,
    pub into_cell_uc: f64,
    pub on_usb_ma: f64,
}

pub fn judge(trace: &Trace) -> Row {
    let t = &trace.t_ms;
    let v = &trace.vdd_v;
    let first = |x: f64| v.iter().position(|&y| y > x).map_or(f64::NAN, |k| t[k]);
    let mut r = Row {
        rise: first(POF) - first(0.01),
        min: [9.; 6],
        ..Row::default()
    };
    let mut q = 0.;
    for k in 1..t.len() {
        let ma = trace.cell_ma[k];
        r.max = r.max.max(v[k]);
        if t[k] > 60. {
            r.peak = r.peak.max(ma);
        } else {
            r.inrush = r.inrush.max(ma);
        }
        r.into_cell_ua = r.into_cell_ua.max(-1000. * ma);
        r.into_cell_uc += (-ma).max(0.) * (t[k] - t[k - 1]);
        if t[k] > PLUG + 300. && t[k] < PULL - 1. && trace.vbus_v[k] >= 4.35 {
            q += ma * (t[k] - t[k - 1]);
        }
        if let Some(p) = PHASE_FROM.iter().rposition(|&f| t[k] >= f) {
            r.min[p] = r.min[p].min(v[k]);
        }
    }
    r.on_usb_ma = q / (PULL - PLUG - 301.);
    r
}

/// Lowest supply voltage at or after `start_ms`, returning `(time_ms, vdd_v)`.
pub fn min_supply_from(trace: &Trace, start_ms: f64) -> (f64, f64) {
    min_supply(trace, start_ms, f64::INFINITY)
}

pub fn min_supply(trace: &Trace, start_ms: f64, end_ms: f64) -> (f64, f64) {
    let mut best = (start_ms, f64::INFINITY);
    for k in 1..trace.t_ms.len() {
        if (start_ms..end_ms).contains(&trace.t_ms[k]) && trace.vdd_v[k] < best.1 {
            best = (trace.t_ms[k], trace.vdd_v[k]);
        }
    }
    best
}
