//! Analyse and visualise BabbleSim BLE runs of a two-key keyboard from on-air packets and device
//! logs (`d_2G4_00.Rx.csv`, `d_2G4_00.Tx.csv`, `log0`, `log2`).
//!
//! - `radio judge <results> [prefix]...`: judge runs and print a summary table.
//! - `radio air <run> <first|again> <ms>`: print radio events and charge for the power model.
//! - `radio view <run> [--fault <lost|late>]`: write `presses.mp4`, `slowest.mp4`, `taps.png` and
//!   `zoom.png` into `var/view/radio/<run>`.

mod judge;
mod parse;
mod view;

use std::{path::PathBuf, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::{judge::AirPart, parse::FaultKind};

#[derive(Parser)]
#[command(name = "radio", about = "Judge and visualise BabbleSim BLE runs")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Judge {
        results: PathBuf,
        prefixes: Vec<String>,
    },
    Air {
        run: PathBuf,
        part: AirPart,
        ms: f64,
    },
    View {
        run: PathBuf,
        #[arg(long)]
        fault: Option<FaultKind>,
    },
}

fn main() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Judge { results, prefixes } => judge::run_judge(&results, &prefixes),
        Command::Air { run, part, ms } => {
            judge::run_air(&run, part, ms)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::View { run, fault } => {
            view::run_view(&run, fault)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
