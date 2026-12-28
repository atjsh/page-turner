//! Run power usb prod2-th --part 1/12.
//! What USB does to the cell and to 3V3: plugged in, pulled, slow, sagging or stuck low.
use crate::circuit::{Case, Use, plug, visit};
use crate::judge::into_cell;
use crate::parts::{Blocker, Board, U6};
use crate::solve::{Trace, solve};
use anyhow::{Context, Result};
use rayon::prelude::*;

pub const AT: f64 = 200.;
const CELLS: [(f64, f64); 4] = [(3.35, 10.), (3., 20.), (2.9, 21.), (2.7, 36.)];
/// U6's output, 3.3 V +-2.5 %.
const OUT: [f64; 2] = [3.2175, 3.3825];

/// Charge and peak into the cell, the current that stays, and the lowest 3V3 from the event on.
struct Event {
    uc: f64,
    ua: f64,
    stay_ua: f64,
    low_v: f64,
}

/// Voltage at the plug as (ms, V).
fn shapes() -> Vec<(String, Vec<(f64, f64)>)> {
    let on = [(0., 0.), (50., 0.), (50.1, 5.), (AT, 5.)];
    let and = |more: &[(f64, f64)]| [&on[..], more].concat();
    let mut v = Vec::new();
    for ms in [0.1, 10., 500.] {
        v.push((
            format!("rises in {ms} ms"),
            vec![(0., 0.), (AT, 0.), (AT + ms, 5.)],
        ));
        v.push((format!("falls in {ms} ms"), and(&[(AT + ms, 0.)])));
    }
    for low in [4., 3., 2.5, 2., 1.] {
        for ms in [20., 200.] {
            v.push((
                format!("sags to {low} V for {ms} ms"),
                and(&[(AT + 0.1, low), (AT + 0.1 + ms, low), (AT + 0.2 + ms, 5.)]),
            ));
        }
        v.push((
            format!("stays at {low} V"),
            vec![(0., 0.), (AT, 0.), (AT + 1., low)],
        ));
    }
    v
}

/// Worst charge into the cell when USB comes at the end of a short load, for each gate speed of the XC8110.
/// Its datasheet gives no maximum for the opening delay: twice the typical one is our estimate.
fn plugged(board: &Board) -> Result<Vec<(String, f64)>> {
    let mut parts = vec![("", *board)];
    if let Blocker::Xc8110 { .. } = board.blocker {
        parts = vec![
            (", typical XC8110", xc8110(board, 1.)),
            (", slow XC8110", xc8110(board, 2.)),
        ];
    }
    let mut out = Vec::new();
    for (name, board) in parts {
        let worst = worst(&plug_cases(&board))?;
        out.push((
            format!("plugged in under load{name}"),
            into_cell(&worst.1).0,
        ));
    }
    Ok(out)
}

/// An XC8110 with a small drop, which blocks later, and slower gates.
pub fn xc8110(board: &Board, slow: f64) -> Board {
    let drop_v = 0.005;
    Board {
        blocker: Blocker::Xc8110 { slow, drop_v },
        ..*board
    }
}

/// The case with the most charge into the cell.
pub fn worst(cases: &[Case]) -> Result<(Case, Trace)> {
    let done: Result<Vec<Trace>> = cases
        .par_iter()
        .map(|c| solve(&c.netlist()?, c.end, 0.1))
        .collect();
    cases
        .iter()
        .cloned()
        .zip(done?)
        .max_by(|a, b| into_cell(&a.1).0.total_cmp(&into_cell(&b.1).0))
        .context("no cases")
}

/// USB comes at the end of a short load.
pub fn plug_cases(board: &Board) -> Vec<Case> {
    let mut cases = Vec::new();
    for ms in [0.005, 0.02, 0.05, 0.1, 0.2] {
        for (volt, ohm) in [(3.35, 10.), (3., 20.), (2.9, 45.), (2.7, 80.)] {
            for out_v in OUT {
                cases.push(Case {
                    board: *board,
                    volt,
                    ohm,
                    usb: plug(100., 1000.),
                    u6: U6 {
                        out_v,
                        ..visit().u6
                    },
                    doing: Use::Burst {
                        at: 100.,
                        ma: 25.,
                        ms,
                    },
                    end: 160.,
                });
            }
        }
    }
    cases
}

/// USB pulled while the keyboard sleeps.
pub fn pull_cases(board: &Board) -> Vec<Case> {
    let mut cases = Vec::new();
    for (volt, ohm) in CELLS {
        for out_v in OUT {
            cases.push(Case {
                board: *board,
                volt,
                ohm,
                usb: plug(50., AT),
                u6: U6 {
                    out_v,
                    ..visit().u6
                },
                doing: Use::Asleep,
                end: 1500.,
            });
        }
    }
    cases
}

/// True if more goes into the cell than accepted, or a run fails.
pub fn run(boards: &[Board], part: sim_core::cli::Part) -> Result<bool> {
    let shapes = shapes();
    let selected = part.range(boards.len() * shapes.len())?;
    let mut over = false;
    for (n, board) in boards.iter().enumerate() {
        let offset = n * shapes.len();
        let start = selected.start.saturating_sub(offset);
        let stop = selected.end.saturating_sub(offset).min(shapes.len());
        if start >= stop {
            continue;
        }
        let shapes = &shapes[start..stop];
        println!(
            "{}, accepted into the cell per event: {} uC",
            board.name, board.accepted_uc
        );
        if start == 0 {
            for (name, uc) in plugged(board)? {
                over |= uc > board.accepted_uc;
                println!("  {name:40} {uc:6.2} uC");
            }
        }
        let mut cases = Vec::new();
        for (k, (_, usb)) in shapes.iter().enumerate() {
            for (volt, ohm) in CELLS {
                for out_v in OUT {
                    cases.push((
                        k,
                        Case {
                            board: *board,
                            volt,
                            ohm,
                            usb: usb.clone(),
                            u6: U6 {
                                out_v,
                                ..visit().u6
                            },
                            doing: Use::Asleep,
                            end: 1500.,
                        },
                    ));
                }
            }
        }
        let done: Result<Vec<_>> = cases
            .par_iter()
            .map(|(_, c)| {
                let t = solve(&c.netlist()?, c.end, 0.1)?;
                let low_v = t.vdd_v[t.at(AT)..].iter().fold(9f64, |a, &b| a.min(b));
                let stay_ua = t.cell_ma[t.at(c.end - 50.)..]
                    .iter()
                    .fold(0f64, |a, &b| a.max(-1000. * b));
                let (uc, ua) = into_cell(&t);
                Ok(Event {
                    uc,
                    ua,
                    stay_ua,
                    low_v,
                })
            })
            .collect();
        let done = done?;
        println!(
            "  {:26}   into the cell, worst      stays    lowest 3V3 at a cell of {} V",
            "USB asleep",
            CELLS.map(|c| c.0.to_string()).join(", ")
        );
        for (k, (name, _)) in shapes.iter().enumerate() {
            let of: Vec<_> = cases.iter().zip(&done).filter(|(c, _)| c.0 == k).collect();
            let worst = |f: &dyn Fn(&Event) -> f64| of.iter().map(|(_, d)| f(d)).fold(0., f64::max);
            let low = CELLS.map(|(v, _)| {
                let v = of
                    .iter()
                    .filter(|(c, _)| c.1.volt == v)
                    .map(|(_, d)| d.low_v);
                format!("{:.2}", v.fold(9., f64::min))
            });
            let uc = worst(&|d| d.uc);
            over |= uc > board.accepted_uc;
            println!(
                "  {name:26} {uc:6.2} uC {:7.1} uA {:6.2} uA   {}",
                worst(&|d| d.ua),
                worst(&|d| d.stay_ua),
                low.join("  ")
            );
        }
    }
    Ok(over)
}
