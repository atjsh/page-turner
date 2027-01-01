//! The commands of the products.
use crate::{
    Design,
    board::{self, Board, router},
    case, check, cut, prints, web,
};
use anyhow::{Context, Result, ensure};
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
    /// Regenerate the published STL files.
    Prints,
    /// Check the print files, the room of all parts and how they go together.
    Check,
    /// Regenerate the KiCad files with the part lists and positions for JLCPCB. The tracks stay. Without --only
    /// also the drawings for cutting the sheet and the foil.
    Boards {
        /// Take the tracks from the files <board>.ses of this folder.
        #[arg(long)]
        tracks: Option<PathBuf>,
        /// Write <board>.dsn for the router Freerouting into this folder.
        #[arg(long)]
        router: Option<PathBuf>,
    },
    /// Check that the board files are current, and the room on the boards.
    CheckBoards,
    /// Prepare the website model for hardware/keyboard/web_model.py.
    Web,
    /// Prepare the assembly and user guide drawings.
    Guide {
        /// Only the model, with nothing simplified, for the drawings with dimensions.
        #[arg(long)]
        exact: bool,
    },
}

fn boards(board: &Board, tracks: Option<PathBuf>, router: Option<PathBuf>) -> Result<()> {
    let name = board.design.name;
    if let Some(folder) = router {
        fs::write(folder.join(format!("{name}.dsn")), router::dsn(board)?)?;
        return Ok(());
    }
    let tracks = match tracks {
        Some(folder) => {
            let file = folder.join(format!("{name}.ses"));
            router::read(&fs::read_to_string(file)?)
        }
        None => board.tracks()?,
    };
    let write = || -> Result<()> {
        for (path, text) in board.files(&tracks)? {
            fs::create_dir_all(path.parent().context("a folder")?)?;
            fs::write(path, text)?;
        }
        Ok(())
    };
    write()?;
    if board.design.wired().is_some() {
        // KiCad fills the planes, then the file is written once more with them.
        let report = tempfile::NamedTempFile::new()?;
        let fill = ["pcb", "drc", "--refill-zones", "--save-board"];
        let file = board.design.file(&format!("{name}.kicad_pcb"));
        pcb_check::kicad(&fill, &file, report.path())?;
        write()?;
    }
    let (wires, vias) = (tracks.wires.len(), tracks.vias.len());
    println!(
        "{name}: {} parts, {wires} track pieces, {vias} vias",
        board.parts.len()
    );
    Ok(())
}

pub fn run(designs: &[Design]) -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    if matches!(args.job, Job::Web) {
        return web::write(designs);
    }
    if let Job::Guide { exact } = args.job {
        if exact {
            cad::keep_exact();
        }
        return crate::guide::write(designs);
    }
    // The drawings need all boards of a keyboard. A wired one is cut like the wireless one with the same keys.
    let whole = args.only.is_none();
    let wired = designs.iter().any(|d| d.wired().is_some());
    match args.job {
        Job::Boards { router: None, .. } if whole && !wired => cut::write(designs)?,
        Job::CheckBoards if whole && wired => drop(cut::drawings(designs)?),
        Job::CheckBoards if whole => cut::check(designs)?,
        _ => {}
    }
    let wanted = |d: &&Design| args.only.as_deref().is_none_or(|name| name == d.name);
    let designs: Vec<_> = designs.iter().filter(wanted).collect();
    ensure!(!designs.is_empty(), "no board of this name");
    for design in designs {
        match &args.job {
            Job::Prints => prints::write(&prints::all(design, &case::build(design)?))?,
            Job::Check => check::case(design)?,
            Job::Boards { tracks, router } => {
                boards(&Board::read(design)?, tracks.clone(), router.clone())?
            }
            Job::CheckBoards => board::check::board(&Board::read(design)?)?,
            Job::Web | Job::Guide { .. } => {}
        }
    }
    Ok(())
}
