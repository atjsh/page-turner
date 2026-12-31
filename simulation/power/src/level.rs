//! What the firmware reads at each charge of the cells, for the curve in pair.h. Run power level.
//! Charge is counted until a start pulls 3V3 to 1.9 V. The cell's resistance ends its life, not its voltage at rest.
use crate::{
    cells::{self, BOOT_MA},
    parts::{U6, half, step},
    solve::solve,
};
use anyhow::Result;
use rayon::prelude::*;
use sim_core::{
    event::{self, COMPUTER_KEY, Event, HALF_KEY, UNANSWERED, answer},
    sample,
    supply::{Supply, replay},
};

const POINTS: [f64; 10] = [0., 2., 5., 10., 15., 20., 35., 50., 80., 100.];
/// Shown as 0 %. A start still leaves 2.26 V there and the search for the left half 2.14 V: some reserve for
/// the cold and for diodes with a high forward voltage.
const ZERO: f64 = 5.;
/// As in pair.h: the first reading, 10 ms after the load of the start, less the one at rest.
const NO_RADIO_MV: f64 = -80.;
/// ms: a start without the DC/DC converter, typing, the last key, the link rests, and the reading.
/// The wait of the plain XIAO after new cells, 500 ms, lowers it by at most 6 mV more.
const BOOT: f64 = 60.;
const TYPING: f64 = 600.;
const LAST: f64 = 1_600.;
const REST: f64 = LAST + 1_500.;
const READ: [f64; 4] = [LAST + 2_000., LAST + 3_000., LAST + 5_000., LAST + 10_000.];

fn cell(percent: f64) -> (f64, f64) {
    let (volt, ohm) = cells::at(cells::usable(1.9) * (1. - percent / 100.));
    // The datasheet's voltage is under 0.29 mA.
    (volt + 0.29e-3 * ohm, ohm)
}

/// Radio of one half: ms and uC. Five keys a second until LAST, half of them on each side.
fn radio(load: Load, more: f64) -> Vec<(f64, f64)> {
    let uc = |e: Event| e.charge() * event::at(2.7) * more;
    let end = READ[READ.len() - 1] + 300.;
    let mut out = Vec::new();
    let mut every = |from: f64, to: f64, ms: f64, uc: f64| {
        let n = ((to - from) / ms) as u32;
        out.extend((0..n).map(|i| (from + f64::from(i) * ms, uc)));
    };
    if load == Load::Alone {
        every(TYPING, LAST, 45., (uc(COMPUTER_KEY) + uc(answer(15.))) / 2.);
        every(LAST + 67.5, end, 465., uc(answer(465.)));
    } else if load != Load::Left {
        every(TYPING, REST, 15., uc(UNANSWERED));
        every(REST, end, 120., uc(UNANSWERED));
        every(
            TYPING + 7.5,
            LAST,
            45.,
            (uc(COMPUTER_KEY) + uc(answer(15.))) / 2.,
        );
        every(LAST + 67.5, end, 465., uc(answer(465.)));
    } else {
        every(TYPING, LAST, 75., (uc(HALF_KEY) + uc(answer(15.))) / 2.);
        every(LAST, end, 480., uc(answer(480.)));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

struct Reading {
    /// At the end of its load at a start, and 10 ms later without radio.
    start: f64,
    first: f64,
    /// Median over all phases of the highest of five readings, while typing and at READ.
    typing: f64,
    rest: [f64; 4],
}

#[derive(Clone, Copy, PartialEq)]
enum Load {
    Left,
    Right,
    /// Solid Keyboard Air: only the link to the computer.
    Alone,
    /// High forward drop on both battery diodes. Keep the MOSFET and capacitors typical.
    RightHighVf,
    /// Charge per radio event at 1.5 times the datasheet sum.
    RightExtraCharge,
}

fn reading(load: Load, percent: f64) -> Result<Reading> {
    let right = !matches!(load, Load::Left | Load::Alone);
    let (volt, ohm) = cell(percent);
    let mut board = half(false, 3e6, 0.1);
    board.pair.as_mut().unwrap().weak = load == Load::RightHighVf;
    let supply = Supply {
        board: &board,
        u6: U6::default(),
        volt,
        ohm,
        slider: &[(0., 1.)],
        contact: &[],
        usb: &[(0., 0.)],
        rail_v: volt - 0.22,
    };
    let mut deck = supply.netlist();
    if right {
        deck += &crate::link::idle_outlet();
    }
    let factor = if load == Load::RightExtraCharge {
        1.5
    } else {
        1.
    };
    let events = radio(load, factor);
    let radio = replay(&mut deck, &events)?;
    // Scanning takes 0.365 mA while a key is held, 116 ms of every 400.
    let cycles = ((LAST - TYPING) / 400.).round();
    deck += &format!(
        "Vcpu cpu 0 PULSE(0 {BOOT_MA}m 1m 1u 1u {}m 1 1)\nVkeys keys 0 PULSE(0 .365m {TYPING}m 1u 1u 116m 400m {cycles})
Bload vdd 0 I=((6u+v(keys)+{radio})*max(.50,1+.32*(2.7-v(vdd)))+v(cpu))*{}\n",
        BOOT - 1.,
        step("v(vdd)-1.6", 10.)
    );
    let wave = solve(&deck, READ[3] + 300., 0.1)?;
    let mv = |t| 1000. * sample(&wave.t_ms, &wave.vdd_v, t);
    // Five readings 51 ms apart from every phase. Those during a radio event do not count.
    let highest = |from: f64| {
        let mut all: Vec<f64> = (0..120)
            .map(|i| {
                (0..5)
                    .map(|k| from + 0.5 * f64::from(i) + 51. * f64::from(k))
                    .filter(|t| {
                        let i = events.partition_point(|e| e.0 <= *t);
                        i == 0 || t - events[i - 1].0 > 1.501
                    })
                    .map(mv)
                    .fold(0., f64::max)
            })
            .collect();
        all.sort_by(f64::total_cmp);
        all[all.len() / 2]
    };
    Ok(Reading {
        start: mv(BOOT - 1.),
        first: mv(BOOT + 10.),
        typing: highest(LAST - 300.),
        rest: READ.map(highest),
    })
}

/// The percentage that a curve gives, as on_curve in cell.h.
fn shown(curve: &[(f64, f64)], mv: f64) -> f64 {
    let next = curve.partition_point(|p| p.0 < mv);
    if next == 0 || next == curve.len() {
        return curve[next.min(curve.len() - 1)].1;
    }
    let (a, b) = (curve[next - 1], curve[next]);
    (a.1 + (mv - a.0) * (b.1 - a.1) / (b.0 - a.0)).round()
}

pub fn run() -> Result<bool> {
    let solve = |load| -> Result<Vec<Reading>> {
        POINTS
            .par_iter()
            .map(|&percent| reading(load, percent))
            .collect()
    };
    let (right, left) = (solve(Load::Right)?, solve(Load::Left)?);
    let (weak, more) = (solve(Load::RightHighVf)?, solve(Load::RightExtraCharge)?);
    let alone = solve(Load::Alone)?;
    println!("Solid Keyboard Air less right half, mV at rest and at a start");
    for (k, percent) in POINTS.iter().enumerate() {
        println!(
            "{percent:3} % {:5.0} {:5.0}",
            alone[k].rest[3] - right[k].rest[3],
            alone[k].start - right[k].start
        );
    }
    println!("3V3 in mV by charge left until a start fails");
    println!(
        "       cell at rest        start  +10 ms | right typing, 2, 3, 5 and 10 s after a key | left"
    );
    for (k, percent) in POINTS.iter().enumerate() {
        let ((volt, ohm), r, l) = (cell(*percent), &right[k], &left[k]);
        print!(
            "{percent:3} %  {:4.0} mV {ohm:3.0} ohm {:10.0}  {:6.0}",
            1000. * volt,
            r.start,
            r.first
        );
        for half in [r, l] {
            print!(" | {:4.0}", half.typing);
            half.rest.iter().for_each(|mv| print!(" {mv:4.0}"));
        }
        println!();
    }
    let reported = |k: usize| (100. * (POINTS[k] - ZERO) / (100. - ZERO)).round();
    let points = |most: f64, mv: &dyn Fn(usize) -> f64| -> Vec<(f64, f64)> {
        (0..POINTS.len())
            .filter(|&k| (ZERO..=most).contains(&POINTS[k]))
            .map(|k| (mv(k).round(), reported(k)))
            .collect()
    };
    let rested = points(100., &|k| right[k].rest[3]);
    let loaded = points(15., &|k| right[k].start);
    for (name, curve) in [("at rest", &rested), ("at a start, at most", &loaded)] {
        let text: Vec<_> = curve
            .iter()
            .map(|(mv, p)| format!("{{{mv}, {p}}}"))
            .collect();
        println!("\n{name}: {}", text.join(", "));
    }
    let list = [0, 1, 2, 3, 5, 7, 8];
    let title = list.map(|k| format!("{:5}", POINTS[k]));
    println!("\nshown when it is       {}", title.concat());
    let row = |name: &str, curve: &[(f64, f64)], mv: &dyn Fn(usize) -> f64| {
        let at = list.map(|k| format!("{:5}", shown(curve, mv(k))));
        println!("{name:22} {}", at.concat());
    };
    let rest = |k: usize| right[k].rest[3];
    let start = |k: usize| right[k].start;
    row("right", &rested, &rest);
    row("left", &rested, &|k| left[k].rest[3]);
    row("just started", &rested, &|k| right[k].first - NO_RADIO_MV);
    row("high VF", &rested, &|k| weak[k].rest[3]);
    row("events x 1.5", &rested, &|k| more[k].rest[3]);
    row("cell -40 mV", &rested, &|k| rest(k) - 40.);
    row("cell +40 mV", &rested, &|k| rest(k) + 40.);
    row("converter -1 %", &rested, &|k| 0.99 * rest(k));
    row("converter +1 %", &rested, &|k| 1.01 * rest(k));
    row("converter -3 %", &rested, &|k| 0.97 * rest(k));
    row("converter +3 %", &rested, &|k| 1.03 * rest(k));
    row("start", &loaded, &start);
    row("start, high VF", &loaded, &|k| weak[k].start);
    row("start, converter -3 %", &loaded, &|k| 0.97 * start(k));
    row("start, converter +3 %", &loaded, &|k| 1.03 * start(k));
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// pair.h has {2775, 5} for the 10 % that are left here, takes 25 mV off the left half's reading, 20 mV off that
    /// of Solid Keyboard Air, and adds 80 mV to the first one after a start with good cells.
    #[test]
    fn keyboards_read_what_pair_h_expects() {
        let right = reading(Load::Right, 10.).unwrap();
        let left = reading(Load::Left, 10.).unwrap();
        let alone = reading(Load::Alone, 10.).unwrap();
        let good = reading(Load::Right, 50.).unwrap();
        assert!((right.rest[3] - 2775.).abs() < 3., "{}", right.rest[3]);
        assert!((left.rest[3] - 25. - 2775.).abs() < 3., "{}", left.rest[3]);
        assert!(
            (alone.rest[3] - 20. - 2775.).abs() < 3.,
            "{}",
            alone.rest[3]
        );
        assert!((good.first - NO_RADIO_MV - good.rest[3]).abs() < 10.);
        // The capacitors have settled long before, and typing would read far lower.
        assert!((right.rest[3] - right.rest[0]).abs() < 5. && right.typing < right.rest[0] - 50.);
    }
}
