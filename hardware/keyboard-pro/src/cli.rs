//! The commands of the products.
use crate::{
    Design,
    board::{Board, router},
    case, check, prints, web,
};
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf};

#[derive(Parser)]
struct Args {
    /// Limit parallel CAD jobs (default: available cores).
    #[arg(long, global = true)]
    jobs: Option<std::num::NonZeroUsize>,
    /// Only this board and its case.
    #[arg(long, global = true)]
    only: Option<String>,
    #[command(subcommand)]
    job: Job,
}
#[derive(Subcommand)]
enum Job {
    /// Regenerate the published STL files of the case.
    Prints,
    /// Check the print files, the room of all parts and how they go together.
    Check,
    /// Regenerate the KiCad files with the part lists and positions for JLCPCB. The tracks stay.
    Boards {
        /// Take the tracks from the files <board>.ses of this folder.
        #[arg(long)]
        tracks: Option<PathBuf>,
        /// Write <board>.dsn for the router Freerouting into this folder.
        #[arg(long)]
        router: Option<PathBuf>,
    },
    /// Check that the board files are current, the room under the boards and the positions for JLCPCB.
    CheckBoards,
    /// Prepare the website model for hardware/keyboard/web_model.py.
    Web,
    /// Parts of the guide for assembly-guide.
    Guide {
        /// Only the model, with nothing simplified, for the drawings with dimensions.
        #[arg(long)]
        exact: bool,
    },
}

pub fn run(designs: &[Design]) -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    match args.job {
        Job::Web => return web::write(designs, false),
        Job::Guide { exact } => {
            if exact {
                cad::keep_exact();
            }
            return web::write(designs, true);
        }
        _ => {}
    }
    let wanted = |d: &&Design| args.only.as_deref().is_none_or(|name| name == d.name);
    let designs: Vec<_> = designs.iter().filter(wanted).collect();
    ensure!(!designs.is_empty(), "no board of this name");
    for design in designs {
        let board = || Board::read(design);
        match &args.job {
            Job::Prints => prints::write(&prints::case(design, &case::build(design)?))?,
            Job::Check => check::case(design)?,
            Job::Boards { tracks, router } => {
                let board = board()?;
                let name = design.name;
                if let Some(folder) = router {
                    let file = folder.join(format!("{name}.dsn"));
                    fs::write(file, router::dsn(&board)?)?;
                    continue;
                }
                let tracks = match tracks {
                    Some(folder) => {
                        let file = folder.join(format!("{name}.ses"));
                        router::session(&fs::read_to_string(file)?)
                    }
                    None => board.tracks()?,
                };
                for (path, text) in board.files(&tracks)? {
                    fs::write(path, text)?;
                }
                let (wires, vias) = (tracks.wires.len(), tracks.vias.len());
                println!(
                    "{name}: {} parts, {wires} track pieces, {vias} vias",
                    board.parts.len()
                );
            }
            Job::CheckBoards => check::board(&board()?)?,
            Job::Web | Job::Guide { .. } => {}
        }
    }
    Ok(())
}
