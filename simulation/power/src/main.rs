//! Supply of a Seeed XIAO nRF52840 on our boards: cell -> slider -> ideal diode or MOSFET -> 3V3, and USB.

mod check;
mod circuit;
mod judge;
mod life;
mod parts;
mod restart;
mod scenes;
mod solve;
mod usb;
mod view;

use anyhow::Result;
use circuit::{CELLS, Case, HARD, Use, visit};
use clap::{Parser, ValueEnum};
use judge::{PART, POF, into_cell, phases};
use parts::{Board, PROD2, TH_HIGH, TH_HOT, TH_LOW, TH_TYPICAL};
use rayon::prelude::*;
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Product {
    /// XC8110. Prod2-SM is the same board with its small parts soldered by JLCPCB.
    Prod2,
    /// LP0701 MOSFET at the high, typical and low end of its threshold.
    Prod2Th,
}

#[derive(Parser)]
#[command(name = "power", about = "Coin cell and USB supply of the keyboard")]
enum Cli {
    /// Put every modelled part through its datasheet test circuit.
    Check,
    /// Boot, pairing, keys, the fastest radio interval and USB on cells from fresh to nearly empty.
    Visit {
        product: Option<Product>,
        /// Cells with the resistance of a cold or worn one, for information.
        #[arg(long)]
        hard: bool,
        /// Another radio recording of simulation/power/air, such as loss20.1.
        #[arg(long)]
        air: Option<String>,
    },
    /// USB plugged in, pulled, sagging and stuck low: charge into the cell and lowest 3V3.
    Usb { product: Option<Product> },
    /// Starts that leave the XIAO's regulator draining the cell, without and with the firmware's P0.31 rule.
    Restart {
        product: Option<Product>,
        #[arg(long, default_value_t = 3.)]
        volt: f64,
        #[arg(long, default_value_t = 20.)]
        ohm: f64,
        /// Leakage at the regulator's input on top of its typical 0.75 uA. Its own maximum is 0.55 more.
        #[arg(long, value_delimiter = ',', default_value = "0,0.55")]
        leak: Vec<f64>,
    },
    /// Days of cell life.
    Life,
    /// Pictures and videos in var/view/power.
    View {
        #[arg(default_value = "prod2")]
        product: Product,
        /// Draws a made-up fault, to see that the pictures would show one.
        #[arg(long, value_enum)]
        fault: Option<view::Fault>,
    },
}

fn boards(product: Option<Product>) -> Vec<Board> {
    match product {
        Some(Product::Prod2) => vec![PROD2],
        Some(Product::Prod2Th) => vec![TH_HIGH, TH_TYPICAL, TH_LOW],
        None => vec![PROD2, TH_HIGH, TH_TYPICAL, TH_LOW],
    }
}

/// True if 3V3 falls below the firmware's stop on an ordinary cell, or a run fails.
fn visits(boards: &[Board], hard: bool, air: Option<&str>) -> Result<bool> {
    let mut doing = visit().doing;
    if let (Some(name), Use::Visit { first, again }) = (air, &mut doing) {
        *again = format!("again_stock-{name}");
        let recorded = format!("first_stock-{name}");
        if std::fs::exists(format!("{}{recorded}.txt", circuit::AIR))? {
            *first = recorded;
        }
    }
    let cells = if hard { &HARD[..] } else { &CELLS };
    let cases: Vec<_> = boards
        .iter()
        .flat_map(|&board| {
            cells.iter().map(move |&(volt, ohm)| Case {
                board,
                volt,
                ohm,
                ..visit()
            })
        })
        .map(|c| Case {
            doing: doing.clone(),
            ..c
        })
        .collect();
    let rows: Vec<_> = cases
        .par_iter()
        .map(|c| c.netlist().and_then(|n| solve::solve(&n, c.end, 0.1)))
        .collect();
    let mut bad = false;
    println!("lowest 3V3 in V. The firmware switches off below {POF} V");
    for (c, r) in cases.iter().zip(rows) {
        let head = format!("{:26} {:.1} V {:3} ohm", c.board.name, c.volt, c.ohm);
        match r {
            Ok(t) => {
                let low = phases(&t);
                bad |= !hard && low.iter().any(|v| *v < POF);
                let low: Vec<_> = PART
                    .iter()
                    .zip(low)
                    .filter(|(p, _)| **p != "pairing" || c.pairs())
                    .map(|(p, v)| format!("{p} {v:.2}"))
                    .collect();
                let uc = into_cell(&t).0;
                println!("{head} | {} | into the cell {uc:.1} uC", low.join("  "));
            }
            Err(e) => {
                bad = true;
                println!("{head} | ERROR {e:#}");
            }
        }
    }
    Ok(bad)
}

fn main() -> ExitCode {
    let res = match Cli::parse() {
        Cli::Check => check::run(),
        Cli::Visit { product, hard, air } => visits(&boards(product), hard, air.as_deref()),
        Cli::Usb { product } => {
            let mut list = boards(product);
            if product != Some(Product::Prod2) {
                list.push(TH_HOT);
            }
            usb::run(&list)
        }
        Cli::Restart {
            product,
            volt,
            ohm,
            leak,
        } => restart::restarts(&boards(product), volt, ohm, &leak),
        Cli::Life => {
            life::run();
            Ok(false)
        }
        Cli::View { product, fault } => view::run(boards(Some(product))[0], fault).map(|()| false),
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
