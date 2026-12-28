//! Checks of the firmware images and the website models, for both products.
//!
//! cargo run -p tools -- model            the models in apps/website/public against the CAD sizes
//! cargo run -p tools -- images <folder>  the hex and uf2 files in a folder

mod images;
mod model;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser)]
enum Cli {
    Images { folder: PathBuf },
    Model,
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("root")?;
    match Cli::parse() {
        Cli::Images { folder } => images::check_folder(&folder),
        Cli::Model => ["page-turner", "split-keyboard"]
            .iter()
            .try_for_each(|slug| {
                let public = root.join("apps/website/public");
                model::check_files(
                    &public.join(format!("{slug}.glb")),
                    &public.join(format!("{slug}.json")),
                    &root.join(format!("hardware/{slug}/enclosure/dimensions.csv")),
                )
            }),
    }
}
