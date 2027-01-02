//! cargo run --release -p split-keyboard-pro-se-cad -- [--solid] prints | check | caps
mod board;
#[path = "../../../keyboard-se/button.rs"]
mod button;
mod case;
#[path = "../../../keyboard-se/fitted.rs"]
mod fitted;

#[path = "../../../keyboard-se/pcb.rs"]
#[allow(dead_code)]
mod pcb;
mod places;
mod plan;
#[path = "../../../keyboard-se/planes.rs"]
mod planes;
#[path = "../../../keyboard-se/core.rs"]
mod se;
#[path = "../../../keyboard-se/sheet.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod sheet;
#[path = "../../../keyboard-se/support.rs"]
mod support;
mod web;

#[path = "../../../split-keyboard-pro/cad/src/left.rs"]
mod left;
#[path = "../../../split-keyboard-pro/cad/src/right.rs"]
mod right;
#[path = "../../../solid-keyboard-pro/cad/src/design.rs"]
mod solid;
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../split-keyboard-pro");
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
struct Args {
    /// Limit parallel CAD jobs (default: available cores).
    #[arg(long, global = true)]
    jobs: Option<std::num::NonZeroUsize>,
    /// Build the one-piece Solid Keyboard Pro SE.
    #[arg(long)]
    solid: bool,
    #[command(subcommand)]
    job: Job,
}
#[derive(Subcommand)]
enum Job {
    Prints,
    /// Guide geometry and, with --exact, the dimensioned part geometry.
    Guide {
        #[arg(long)]
        exact: bool,
    },
    /// Website parts for keyboard/web_model.py.
    Web,
    Check,
    Caps,
    /// Regenerate the KiCad files, part lists and positions. The tracks stay.
    Boards {
        /// Take the tracks from the files <side>.ses of this folder.
        #[arg(long)]
        tracks: Option<PathBuf>,
        /// Write <side>.dsn for the router Freerouting into this folder.
        #[arg(long)]
        router: Option<PathBuf>,
    },
    /// Write all parts of both halves as they stand on the desk into a folder, for pictures.
    Models {
        folder: PathBuf,
        /// Only what lies beyond this x: a section.
        #[arg(long)]
        cut: Option<f64>,
    },
    /// Check that the board files are current, and their rules, parity and net list with KiCad.
    CheckBoards,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    let sides: &[usize] = if args.solid {
        &[places::SOLID]
    } else {
        &[0, 1]
    };
    match args.job {
        Job::Prints | Job::Check | Job::Caps | Job::Models { .. } => {
            sides.iter().try_for_each(|&r| case::run(r, &args.job))
        }
        Job::Guide { exact } => {
            if exact {
                cad::keep_exact();
            }
            web::guide(sides)
        }
        Job::Web => web::write(sides),
        Job::CheckBoards => sides.iter().copied().try_for_each(board::check),
        Job::Boards { tracks, router } => sides.iter().copied().try_for_each(|r| {
            if let Some(folder) = &router {
                let b = board::Board::new(r)?;
                let file = folder.join(format!("{}.dsn", b.name()));
                return Ok(std::fs::write(file, b.dsn()?)?);
            }
            board::write(r, tracks.as_deref())
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_components_are_placed() -> Result<()> {
        for (r, count) in [104, 132, 154].into_iter().enumerate() {
            let b = board::Board::new(r)?;
            let fitted = b.parts.iter().filter(|p| !p.lcsc.is_empty()).count();
            assert_eq!(fitted, count);
            for p in &b.parts {
                if p.id.starts_with("SW") && p.id != se::BUTTON {
                    assert_eq!(p.lcsc, "C41430893");
                }
                if p.pads.iter().any(|q| !q.n.is_empty()) && !p.id.starts_with("TP") {
                    assert!(!p.lcsc.is_empty(), "{} needs assembly", p.id);
                }
            }
        }
        Ok(())
    }
}
