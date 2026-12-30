//! cargo run --release -p page-turner-cad -- prints | check | guide | web
mod cap;
mod case;
mod check;
mod guide;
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
#[derive(Subcommand)]
enum Job {
    /// Regenerate the published STL files.
    Prints,
    /// Check printed parts and assembly motion on both boards.
    Check,
    /// Write the parts for the drawings of the assembly guides to var/manual.
    Guide,
    /// Prepare the board of the website model for enclosure/web_model.py.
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
        Job::Check => check::run()?,
        Job::Guide => guide::write()?,
        Job::Web => web::write()?,
        Job::Prints => {
            for (name, q) in case::parts() {
                cad::write(case::here().join("stl").join(format!("{name}.stl")), &q)?;
                let b = q.bounding_box().unwrap();
                let [x, y, z] = std::array::from_fn(|i| b.max()[i] - b.min()[i]);
                println!(
                    "{name:16} {x:.2} x {y:.2} x {z:.2} mm  {:.3} cm3",
                    q.volume() / 1000.
                );
            }
        }
    }
    Ok(())
}
