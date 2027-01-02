//! Run power restart prod2-th --part 1/48.
//! Starts of the XIAO on a cell. While 3V3 rises, the reverse comparator of its regulator U6 can trip, so that U6's
//! input is no longer fed. That input then empties within seconds, EN falls and the output discharge drains the cell
//! for good. The firmware prevents it: from 100 ms on it holds P0.31 high, which feeds the input through R16 (1 Mohm).
//!
//! The datasheet leaves U6's behaviour open here, so every combination that agrees with published readings of a XIAO
//! fed through 3V3 is tried: github.com/ms0216/hhkb-split, docs/hardware/task-c4-c5-power.md.
use crate::circuit::{Supply, closes, plug};
use crate::parts::{Blocker, Board, Discharge, TH_TYPICAL, U6, step};
use crate::solve::{Trace, solve};
use anyhow::Result;
use rayon::prelude::*;

const RULE_MS: f64 = 100.;
/// What an earlier visit left on 3V3 when the slider closes, or USB pulled with the slider on.
const WAYS: [&str; 4] = ["cold", "3V3 at 1.0 V", "3V3 at 2.0 V", "USB pulled"];

fn behaviours() -> Vec<U6> {
    let gate = |from_out, vth| Discharge::Gate { from_out, vth };
    let kinds = [
        Discharge::Never,
        Discharge::FromOut,
        Discharge::FromIn,
        gate(true, 0.5),
        gate(true, 0.7),
        gate(true, 0.9),
        gate(false, 0.5),
        gate(false, 0.9),
    ];
    let mut all = Vec::new();
    for discharge in kinds {
        for body_v in [0.4, 0.6, 0.7, 0.75] {
            for en_v in [0.4, 0.9, 1.4] {
                for dis_ohm in [40., 80.] {
                    for block_us in [1., 10.] {
                        for block_v in [0.7, 0.8, 0.9] {
                            // A drop above the comparator's voltage trips it at once and always.
                            // Without a discharge, its resistance and the enable voltage do not matter.
                            let same =
                                discharge == Discharge::Never && (dis_ohm, en_v) != (40., 0.9);
                            if body_v < block_v && !same {
                                all.push(U6 {
                                    discharge,
                                    dis_ohm,
                                    body_v,
                                    block_v,
                                    block_us,
                                    en_v,
                                    ..U6::default()
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    all
}

#[derive(Clone, Copy)]
struct Start<'a> {
    board: &'a Board,
    u6: U6,
    volt: f64,
    ohm: f64,
    way: usize,
    /// P0.31 high, with this much leakage at U6's input on top of its typical 0.75 uA.
    rule: Option<f64>,
}

/// Supply voltage and discharge in mA over the last 10 ms, and whether the comparator is tripped.
struct End {
    rail_v: f64,
    dis_ma: f64,
    tripped: bool,
}

impl End {
    fn bad(&self) -> bool {
        self.dis_ma > 0.05 || self.tripped
    }
}

/// The chip: 2 uA, and `runs_ma` once the firmware runs. nRF52840 PS v1.1 p. 80 to 83:
/// reset ends at 1.75 V and up to 10 ms later, brownout at 1.6 V.
pub fn chip(runs_ma: f64) -> String {
    format!(
        "Bh1 h1 0 V=min(1,max(0,(v(vdd)-(1.75-.15*v(h)))*200))
Rh h1 h 1k
Ch h 0 20n ic=0
Bpr 0 pr I=1m*{0}*(v(pr)<1.2?1:0)
Bpq pr 0 I=v(pr)*.1*(1-{0})
Cpr pr 0 10u ic=0
Bload vdd 0 I={runs_ma}m*{RUNS}*max(.7,3/max(v(vdd),1.5))+2u*{1}
",
        step("v(h)-.5", 20.),
        step("v(vdd)-.5", 2.),
        RUNS = runs(),
    )
}

/// 1 while the firmware runs.
pub fn runs() -> String {
    step("v(pr)-.99", 200.)
}

fn run(s: &Start) -> Result<End> {
    let usb = WAYS[s.way] == "USB pulled";
    let supply = Supply {
        board: s.board,
        u6: s.u6,
        volt: s.volt,
        ohm: s.ohm,
        slider: &closes(7.),
        contact: &[],
        usb: &if usb { plug(1., 30.) } else { vec![(0., 0.)] },
        rail_v: [0., 1., 2., 0.][s.way],
    };
    let mut o = supply.netlist();
    o += &chip(if s.rule.is_some() { 0.7 } else { 0. });
    if usb {
        // U6's own 1 uA needs seconds to empty its input once USB is gone. This is faster, but only down to where the
        // way back through U6 takes over, so the settled state is the same.
        o += &format!(
            "Bfast vin 0 I=60u*{}*{}\n",
            step(&format!("v(vin)-v(vdd)+{}", s.u6.body_v), 30.),
            step(".5-v(host)", 9.)
        );
    }
    let mut end = if usb { 95. } else { 42. };
    if let Some(leak_ua) = s.rule {
        o += &format!(
            "Vrule rule 0 pwl(0 0 {RULE_MS}m 0 {}m 1)
Brule vdd vbat I=v(rule)*max(0,v(vdd,vbat))/1meg
Bleak vin 0 I={leak_ua}u*{}
",
            RULE_MS + 1.,
            step("v(vin)", 2.)
        );
        end = 9000.;
    }
    let t = solve(&o, end, if end > 2000. { 1. } else { 0.1 })?;
    let last = t.at(end - 10.)..t.t_ms.len();
    let mean = |v: &[f64]| v[last.clone()].iter().sum::<f64>() / last.len() as f64;
    let gap = |t: &Trace| t.vdd_v.last().unwrap() - t.vin_v.last().unwrap();
    Ok(End {
        rail_v: mean(&t.vdd_v),
        dis_ma: mean(&t.discharge_ma),
        tripped: s.u6.discharge != Discharge::Never && gap(&t) > s.u6.block_v + 0.003,
    })
}

/// The behaviours that agree with the published sleep currents and start limits.
fn agreeing(part: sim_core::cli::Part) -> Result<Vec<U6>> {
    let jig = Board {
        name: "published",
        blocker: Blocker::Wire,
        cell_uf: 0.,
        in_uf: 0.001,
        rail_uf: 0.,
        rail_esr: 0.01,
        pull_ohm: 0.,
        slide_ohm: 0.1,
        ..TH_TYPICAL
    };
    let diode = Board {
        blocker: Blocker::Schottky,
        rail_uf: 100.,
        rail_esr: 0.5,
        ..jig
    };
    let trials = behaviours();
    let all = part.slice(&trials)?;
    let start = |board, u6, volt, ohm| {
        run(&Start {
            board,
            u6,
            volt,
            ohm,
            way: 0,
            rule: None,
        })
    };
    let fits: Vec<Result<bool>> = all
        .par_iter()
        .map(|&u| {
            // A CR2032 straight into 3V3 slept at 4.5 uA. Two AA cells with 10 ohm, a diode and 100 uF slept at 0.5 to
            // 1.5 uA, and started at 2.25 V through 10 ohm and at 2.65 V through 25 ohm.
            Ok(!start(&jig, u, 3.2, 15.)?.bad()
                && !start(&jig, u, 3., 20.)?.bad()
                && !start(&diode, u, 3., 13.)?.bad()
                && start(&diode, u, 2.25, 10.)?.rail_v >= 1.8
                && start(&diode, u, 2.65, 25.)?.rail_v >= 1.8)
        })
        .collect();
    let mut keep = Vec::new();
    for (u, fit) in all.iter().zip(fits) {
        if fit? {
            keep.push(*u);
        }
    }
    println!(
        "{} of {} behaviours of the regulator agree with the published readings",
        keep.len(),
        all.len()
    );
    Ok(keep)
}

/// True if a start stays wrong at U6's typical current, leaves too little for the firmware to put it right, or a run
/// fails.
pub fn restarts(
    boards: &[Board],
    volt: f64,
    ohm: f64,
    leaks: &[f64],
    part: sim_core::cli::Part,
) -> Result<bool> {
    let keep = agreeing(part)?;
    let mut failed = false;
    println!(
        "starts on a {volt} V, {ohm} ohm cell, by what 3V3 holds: {}",
        WAYS.join(" / ")
    );
    for board in boards {
        let starts: Vec<_> = keep
            .iter()
            .flat_map(|&u6| {
                (0..WAYS.len()).map(move |way| Start {
                    board,
                    u6,
                    volt,
                    ohm,
                    way,
                    rule: None,
                })
            })
            .collect();
        let ends: Vec<_> = starts.par_iter().map(run).collect();
        let lost = ends.iter().filter(|e| e.is_err()).count();
        let wrong: Vec<_> = starts
            .iter()
            .zip(&ends)
            .filter_map(|(s, e)| e.as_ref().ok().filter(|e| e.bad()).map(|e| (s, e.rail_v)))
            .collect();
        let count = |f: &dyn Fn(f64) -> bool| {
            (0..WAYS.len())
                .map(|w| {
                    wrong
                        .iter()
                        .filter(|(s, v)| s.way == w && f(*v))
                        .count()
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(" / ")
        };
        println!(
            "{}: {} starts, {lost} failed runs",
            board.name,
            starts.len()
        );
        println!("  go wrong without the P0.31 rule: {}", count(&|_| true));
        println!("  too weak to run the firmware: {}", count(&|v| v < 1.8));
        let cures: Vec<_> = wrong
            .iter()
            .filter(|(_, v)| *v >= 1.8)
            .flat_map(|(s, _)| {
                leaks.iter().map(|&l| Start {
                    rule: Some(l),
                    ..**s
                })
            })
            .collect();
        let after: Vec<_> = cures.par_iter().map(run).collect();
        for &leak in leaks {
            let of = |f: &dyn Fn(&Result<End>) -> bool| {
                cures
                    .iter()
                    .zip(&after)
                    .filter(|(c, a)| c.rule == Some(leak) && f(a))
                    .count()
            };
            let left = of(&|a| a.as_ref().is_ok_and(|e| e.dis_ma >= 0.05));
            let lost = of(&|a| a.is_err());
            println!("  left with the rule at {leak} uA more leakage: {left}, {lost} failed runs");
            failed |= lost > 0 || (leak == 0. && left > 0);
        }
        failed |= lost > 0 || wrong.iter().any(|(_, v)| *v < 1.8);
    }
    Ok(failed)
}
