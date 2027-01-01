//! cargo run --release -p split-keyboard-air-cad -- prints | check | caps | guide | web
mod caps;
mod case;
mod check;
mod guide;
mod outlet;
mod places;
mod postures;
mod web;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    /// Limit parallel CAD jobs (default: available cores).
    #[arg(long, global = true)]
    jobs: Option<std::num::NonZeroUsize>,
    #[command(subcommand)]
    job: Job,
}
#[derive(Clone, Copy, clap::ValueEnum)]
enum Side {
    Left,
    Right,
}
#[derive(Subcommand)]
enum Job {
    /// Regenerate the published STL files of the case.
    Prints,
    /// Check the printed parts, their gaps and the assembly of both halves.
    Check {
        /// Only this half.
        half: Option<Side>,
    },
    /// Check the keycaps against the published decks and covers.
    Caps,
    /// Prepare the drawings and 3D steps of the guides. Needs kicad-cli.
    Guide {
        /// Only the model, with nothing simplified, for the drawings with dimensions.
        #[arg(long)]
        exact: bool,
    },
    /// Draw the postures of the user guide.
    Postures,
    /// Prepare the website model for hardware/keyboard/web_model.py. Run after guide.
    Web,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    match args.job {
        Job::Prints => case::prints(&case::enclosure().join("stl")),
        Job::Check { half } => check::check(&half.map_or(vec![0, 1], |side| vec![side as usize])),
        Job::Caps => caps::check(),
        Job::Guide { exact } => {
            if exact {
                cad::keep_exact();
            }
            guide::write()
        }
        Job::Postures => postures::write(),
        Job::Web => web::write(),
    }
}
