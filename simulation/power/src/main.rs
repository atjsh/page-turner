//! Coin cell and USB power supply simulation:
//! cell -> slider -> NID1101 -> chip, and USB -> cutoff -> reverse-blocking regulator -> chip.
//! One run is a whole visit: switch on, boot, first pairing with its cryptography, reconnect, 40 key taps,
//! the fastest radio interval, USB plugged in and pulled out.

mod circuit;
mod judge;
mod overvoltage;
mod protection;
mod solve;
mod view;

use anyhow::Result;
use circuit::{CAPS, CELLS, Case, PULL, base, deck};
use clap::{Parser, Subcommand};
use judge::{PART, Row, judge};
use rayon::prelude::*;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "power", about = "Coin cell and USB power supply simulation")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Sweep cell voltage, resistance and effective VDD capacitance.
    Parts,
    /// Test USB hot plug, invalid adapters, live steps and return to cell.
    Overvoltage {
        /// Substitute the MAX17613A for the MAX17615.
        #[arg(long)]
        alternate: bool,
        /// Negative control: short across the switch and output resistor.
        #[arg(long)]
        bypass: bool,
        /// Stress the ideal diode at ten times its typical reverse blocking time.
        #[arg(long)]
        slow_off: bool,
    },
    Uses {
        air: Vec<String>,
    },
    Life,
    View {
        #[arg(long, value_enum)]
        fault: Option<view::Fault>,
    },
}

fn columns(c: &Case, r: &Row) -> [(&'static str, String); 20] {
    let pairs = c.pairs();
    let pairing = |value: String| if pairs { value } else { String::new() };
    [
        ("case", c.name.clone()),
        ("cell_v", c.volt.to_string()),
        ("cell_ohm", c.ohm.to_string()),
        ("cap_uf", c.uf.to_string()),
        ("first", pairing(c.first.clone())),
        ("again", c.again.clone()),
        ("crypto_ms", pairing(c.crypto_ms.to_string())),
        ("rise_ms", format!("{:.2}", r.rise)),
        ("min_boot", format!("{:.3}", r.min[0])),
        ("min_pairing", pairing(format!("{:.3}", r.min[1]))),
        ("min_keys", format!("{:.3}", r.min[2])),
        ("min_7.5ms", format!("{:.3}", r.min[3])),
        ("min_usb", format!("{:.3}", r.min[4])),
        ("min_unplug", format!("{:.3}", r.min[5])),
        ("max_v", format!("{:.3}", r.max)),
        ("switch_on_ma", format!("{:.0}", r.inrush)),
        ("cell_peak_ma", format!("{:.1}", r.peak)),
        ("into_cell_ua", format!("{:.2}", r.into_cell_ua)),
        ("into_cell_uc", format!("{:.2}", r.into_cell_uc)),
        ("cell_on_usb_ma", format!("{:.3}", r.on_usb_ma)),
    ]
}

fn run_and_report(cases: Vec<Case>) -> Result<bool> {
    let rows: Vec<_> = cases
        .into_par_iter()
        .map(|c| {
            let r = deck(&c, false)
                .and_then(|b| solve::solve(&b))
                .map(|t| judge(&t));
            (c, r)
        })
        .collect();
    let stdout = io::stdout();
    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_writer(stdout.lock());
    let mut err = io::stderr().lock();
    let hdr: Vec<_> = columns(&base(), &Row::default()).map(|(k, _)| k).into();
    wtr.serialize(&hdr)?;
    let mut failed = false;
    for (c, r) in &rows {
        match r {
            Ok(r) => {
                let vals: Vec<_> = columns(c, r).map(|(_, v)| v).into();
                wtr.serialize(&vals)?;
                let mins = PART
                    .iter()
                    .zip(r.min)
                    .map(|(p, v)| {
                        if *p == "pairing" && !c.pairs() {
                            "pairing skipped".into()
                        } else {
                            format!("{p} {v:.2}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let name = &c.name;
                let (v, o, u, ri, mx, ir) = (c.volt, c.ohm, c.uf, r.rise, r.max, r.inrush);
                let (pk, ua, uc, ou) = (r.peak, r.into_cell_ua, r.into_cell_uc, r.on_usb_ma);
                if ua > 1. {
                    failed = true;
                    writeln!(err, "{name} reverse current above 1 uA")?;
                }
                writeln!(
                    err,
                    "{name:16} {v:.1}V {o:3}ohm {u:3}uF rise {ri:5.1}ms | {mins} | max {mx:.2} switch-on {ir:.0}mA peak {pk:.1}mA into cell {ua:.2}uA {uc:.1}uC, cell on usb {ou:.2}mA"
                )?;
            }
            Err(e) => {
                failed = true;
                let msg = format!("ERROR {}", format!("{e:#}").replace([',', '\n'], ";"));
                let mut vals: Vec<_> = columns(c, &Row::default())[..7]
                    .iter()
                    .map(|(_, v)| v.clone())
                    .collect();
                vals.push(msg);
                wtr.serialize(&vals)?;
                writeln!(err, "{} ERROR {e:#}", c.name)?;
            }
        }
    }
    wtr.flush()?;
    Ok(failed)
}

fn print_life() {
    // Round up 1.10 uA (NID1101) + 0.05 uA (EN) + 10 uA (LT3060 OUT).
    let supply_ua = 11.2;
    println!("Includes {supply_ua} uA supply overhead throughout the day.");
    println!(
        "{:>9} | typical 180 mAh, 3 uA asleep | careful 110 mAh, 35 uA asleep",
        "interval"
    );
    for ms in [7.5, 15., 30., 45., 90.] {
        let day = |s: f64| {
            2.5 * (9.7 / ms + 0.022)
                + 21.5 * s / 1000.
                + 400. * (100. * 0.23 + 9.7) / 3.6e6
                + 4. * 5. / 3600.
                + 24. * supply_ua / 1000.
        };
        let (a, b) = (day(3.), day(35.));
        let (da, db) = (180. / a, 110. / b);
        println!("{ms:6} ms | {a:.2} mAh a day, {da:.0} days | {b:.2} mAh a day, {db:.0} days");
    }
}

fn with(mut c: Case, name: &str, f: impl FnOnce(&mut Case)) -> Case {
    c.name = name.into();
    f(&mut c);
    c
}

fn uses_cases(air: &[String]) -> Vec<Case> {
    let mut v = Vec::new();
    for (volt, ohm) in [(3., 20.), (2.9, 45.)] {
        let b = Case {
            volt,
            ohm,
            ..base()
        };
        for a in ["linux30.1", "linux30.2"] {
            v.push(with(b.clone(), a, |c| {
                c.first = format!("first_stock-{a}");
                c.again = format!("again_stock-{a}");
            }));
        }
        for a in air {
            v.push(with(b.clone(), &a.replace("again_stock-", ""), |c| {
                c.again = a.clone();
            }));
        }
        v.push(with(b.clone(), "slow_crypto", |c| c.crypto_ms = 550.));
        v.push(with(b.clone(), "usb_from_start", |c| {
            c.usb = vec![(0., 5.), (PULL, 0.)];
        }));
        v.push(with(b, "never_usb", |c| c.usb = vec![(0., 0.)]));
    }
    v.push(with(base(), "usb_only", |c| {
        (c.slider, c.usb) = (false, vec![(0., 5.)]);
    }));
    v
}

fn main() -> ExitCode {
    let res = match Cli::parse().command {
        Cmd::Life => {
            print_life();
            Ok(false)
        }
        Cmd::Parts => {
            let mut v = Vec::new();
            for uf in CAPS {
                for (volt, ohm) in CELLS {
                    v.push(Case {
                        volt,
                        ohm,
                        uf,
                        ..base()
                    });
                }
            }
            run_and_report(v)
        }
        Cmd::Uses { air } => run_and_report(uses_cases(&air)),
        Cmd::Overvoltage {
            alternate,
            bypass,
            slow_off,
        } => overvoltage::run(alternate, bypass, slow_off),
        Cmd::View { fault } => view::run(fault).map(|()| false),
    };
    match res {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
