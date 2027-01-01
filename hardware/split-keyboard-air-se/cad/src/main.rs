//! cargo run --release -p split-keyboard-air-se-cad -- prints | check | caps
mod board;
mod case;
mod check;
#[path = "../../../keyboard-se/pcb.rs"]
#[allow(dead_code)]
mod pcb;
mod places;
mod plan;
mod planes;
#[path = "../../../keyboard-se/core.rs"]
mod se;
#[path = "../../../keyboard-se/sheet.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod sheet;
mod web;
use anyhow::{Result, ensure};
use cad::{Parts, write};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
struct Args {
    /// Limit parallel CAD jobs (default: available cores).
    #[arg(long, global = true)]
    jobs: Option<std::num::NonZeroUsize>,
    #[command(subcommand)]
    job: Job,
}
#[derive(Subcommand)]
enum Job {
    /// Regenerate the published STL files of the case.
    Prints,
    /// Guide geometry and, with --exact, the dimensioned part geometry.
    Guide {
        #[arg(long)]
        exact: bool,
    },
    /// Website parts for keyboard/web_model.py.
    Web,
    /// Check the prints, the room of all parts and how they go together.
    Check {
        /// Only this half: 0 is the left one.
        half: Option<usize>,
    },
    /// Check the keycaps against the decks.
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

/// The parts of a half to print by file name, in the key frame.
pub fn printed(r: usize, half: &case::Half) -> Parts {
    let name = |kind| format!("{}-{kind}", places::side(r));
    [
        (name("base"), half.base.clone()),
        (name("deck"), half.deck.clone()),
    ]
    .into()
}

fn prints() -> Result<()> {
    let folder = places::root().join("enclosure/stl");
    for r in [0, 1] {
        let half = case::half(r);
        for (name, q) in printed(r, &half) {
            let q = half.case.frame.world(&q);
            let pieces = q.decompose();
            write(folder.join(format!("{name}.stl")), &q)?;
            println!(
                "{name:12} {:8.3} cm³, {} posts",
                q.volume() / 1000.,
                half.posts.len()
            );
            for p in pieces.iter().skip(1) {
                let b = p.bounding_box().expect("a solid");
                println!("  loose {:.3} {:.2?} {:.2?}", p.volume(), b.min(), b.max());
            }
            ensure!(q.status().is_ok(), "{name}");
        }
    }
    Ok(())
}

fn models(folder: &std::path::Path, cut: Option<f64>) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    for r in [0, 1] {
        let half = case::half(r);
        let mut parts = half.parts.clone();
        parts.extend(
            printed(r, &half)
                .into_iter()
                .map(|(name, q)| (name[places::side(r).len() + 1..].to_owned(), q)),
        );
        let mut caps = vec![];
        for k in places::real(r) {
            caps.push(keycaps::light(&k.cap, k.turned)?.translate(k.x, k.y, 0.));
        }
        parts.insert("caps".into(), cad::union(&caps));
        for (name, q) in parts {
            let q = cut.map_or(q.clone(), |x| q.trim_by_plane([1., 0., 0.], x));
            write(
                folder.join(format!("{}-{name}.stl", places::side(r))),
                &half.case.frame.world(&q),
            )?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    match args.job {
        Job::Prints => prints(),
        Job::Guide { exact } => {
            if exact {
                cad::keep_exact();
            }
            web::guide()
        }
        Job::Web => web::write(),
        Job::Check { half } => check::check(half.as_ref().map_or(&[0, 1], std::slice::from_ref)),
        Job::Caps => check::caps(),
        Job::Models { folder, cut } => models(&folder, cut),
        Job::CheckBoards => [0, 1].into_iter().try_for_each(board::check),
        Job::Boards { tracks, router } => [0, 1].into_iter().try_for_each(|r| {
            if let Some(folder) = &router {
                let b = board::Board::new(r)?;
                let file = folder.join(format!("{}.dsn", b.name()));
                return Ok(std::fs::write(file, b.dsn()?)?);
            }
            board::write(r, tracks.as_deref())
        }),
    }
}
