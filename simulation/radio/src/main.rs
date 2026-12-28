//! Analyse BabbleSim packets. Run radio judge <results> --split 1 for all three Split Keyboard stages.
//! For Page Turner use radio judge <results> stock-. Use radio air and radio view for one run.
mod judge;
mod parse;
mod split;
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
        /// Require all Split Keyboard stages for this random seed.
        #[arg(long, conflicts_with = "prefixes")]
        split: Option<u32>,
    },
    Air {
        run: PathBuf,
        part: AirPart,
        ms: f64,
        /// Read one of the three devices in a split run.
        #[arg(long)]
        device: Option<judge::Role>,
        /// Start of the window in an individual Split Keyboard run, in ms.
        #[arg(long, default_value_t = 0.)]
        offset: f64,
    },
    View {
        run: PathBuf,
        #[arg(long)]
        fault: Option<FaultKind>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn main() -> Result<ExitCode> {
    match Cli::parse().command {
        Command::Judge {
            results,
            split: Some(seed),
            ..
        } => Ok(sim_core::cli::finish(split::judge(&results, seed))),
        Command::Judge {
            results,
            prefixes,
            split: None,
        } => judge::run_judge(&results, &prefixes),
        Command::Air {
            run,
            part,
            ms,
            device,
            offset,
        } => {
            judge::run_air(&run, part, ms, device, offset)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::View { run, fault, out } => {
            view::run_view(&run, fault, out)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
