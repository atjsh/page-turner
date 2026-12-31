//! cargo run --release -p keycaps -- prints | check
use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use keycaps::{SHAPES, SLOTS};
use rayon::prelude::*;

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
    /// Regenerate the published STL files.
    Prints,
    /// Check the print files of the caps alone.
    Check,
}

fn prints() -> Result<()> {
    std::fs::create_dir_all(keycaps::stl_dir())?;
    let parts: Vec<_> = SHAPES
        .iter()
        .flat_map(|k| SLOTS.map(|slot| (k, slot)))
        .collect();
    let written = parts.par_iter().map(|(k, (suffix, slot))| {
        let q = keycaps::build(k, *slot);
        let name = format!("cap-{}{suffix}", k.name);
        ensure!(
            q.status().is_ok() && q.decompose().len() == 1,
            "{name} is not one closed solid"
        );
        cad::write(keycaps::stl(k.name, suffix), &q)?;
        Ok(format!("{name:28} {:8.2} mm³", q.volume()))
    });
    for line in written.collect::<Vec<_>>() {
        println!("{}", line?);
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
        Job::Check => keycaps::check::run(),
    }
}
