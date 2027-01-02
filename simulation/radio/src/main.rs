//! Analyse BabbleSim packets. Run radio judge <results> --split 1 or --solid 1 for the pair, wake and forget stages.
//! For Page Turner Air use radio judge <results> stock-. Use radio air and radio view for one run.
mod judge;
mod parse;
mod pause;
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
        /// Require all Split Keyboard Air stages for this random seed.
        #[arg(long, conflicts_with = "prefixes")]
        split: Option<u32>,
        /// Require all Solid Keyboard Air stages for this random seed.
        #[arg(long, conflicts_with_all = ["prefixes", "split"])]
        solid: Option<u32>,
    },
    Air {
        run: PathBuf,
        part: AirPart,
        ms: f64,
        /// Read one of the three devices in a split run.
        #[arg(long)]
        device: Option<judge::Role>,
        /// Start of the window in an individual Split Keyboard Air run, in ms.
        #[arg(long, default_value_t = 0.)]
        offset: f64,
    },
    /// Judge split-pause or split-order runs, all of one kind: keys, delays and radio events.
    Pause {
        runs: Vec<PathBuf>,
        /// Runs of Solid Keyboard Air: one keyboard, no left half.
        #[arg(long)]
        solid: bool,
    },
    /// Time to reconnect when the left half wakes later than the right one, in split-late runs.
    Search { runs: Vec<PathBuf> },
    /// Battery levels that the computer sees in split-level and solid-level runs.
    Level { runs: Vec<PathBuf> },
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
        } => Ok(sim_core::cli::finish(split::judge(&results, seed, false))),
        Command::Judge {
            results,
            solid: Some(seed),
            ..
        } => Ok(sim_core::cli::finish(split::judge(&results, seed, true))),
        Command::Judge {
            results, prefixes, ..
        } => judge::run_judge(&results, &prefixes),
        Command::Level { runs } => Ok(sim_core::cli::finish(pause::level(&runs))),
        Command::Search { runs } => Ok(sim_core::cli::finish(pause::search(&runs))),
        Command::Pause { runs, solid } => Ok(sim_core::cli::finish(pause::run(&runs, solid))),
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
