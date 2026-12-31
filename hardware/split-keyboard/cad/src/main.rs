//! cargo run --release -p split-keyboard-cad -- caps
mod keys;
use anyhow::Result;
use cad::{M, switch};
use clap::{Parser, Subcommand};
use keycaps::fit::{self, Cover, Item, Keyboard, Neck};
use keys::enclosure;

/// The switch plane slopes three degrees. It is 6.22 above the floor frame at y = -1.2.
const DEPTH: f64 = 6.22;
/// The bottom is this much thicker, for the magnet ring.
const POCKET: f64 = 0.50;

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
    /// Check the keycaps against the published decks and covers.
    Caps,
}

/// A print file of the case, from the desk frame into the frame of the keys.
fn local(name: &str) -> Result<M> {
    let floor = |y: f64| -DEPTH - (y + 1.2) * (std::f64::consts::PI / 60.).tan();
    let height = -floor(0.) * (std::f64::consts::PI / 60.).cos();
    let q = cad::read(enclosure().join("stl").join(format!("{name}.stl")))?;
    Ok(q.translate(0., 0., -POCKET)
        .translate(0., 0., -height)
        .rotate(-3., 0., 0.))
}

fn caps() -> Result<()> {
    let rows = keys::read()?;
    let items = rows
        .iter()
        .map(|row| {
            Ok(match row.cap {
                Some(_) => Item::Key(row.key()?),
                None => Item::Cover(Cover {
                    id: row.id.clone(),
                    deck: row.deck(),
                    solid: local(&format!("cover-{}", row.id))?,
                }),
            })
        })
        .collect::<Result<_>>()?;
    fit::check(&Keyboard {
        items,
        decks: vec![local("left-deck")?, local("right-deck")?],
        plate: switch::SEAT,
        // The wall round the openings, as case.py draws it.
        neck: Neck {
            foot: 0.42,
            top: 4.50,
        },
    })
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Some(n) = args.jobs {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?;
    }
    match args.job {
        Job::Caps => caps(),
    }
}
