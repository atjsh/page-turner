//! Checks of the firmware images and the website models, for both products.
//!
//! cargo run -p tools -- model            the models in apps/website/public against the CAD sizes and prints
//! cargo run -p tools -- images <folder>  the hex and uf2 files in a folder
//! cargo run -p tools -- draw <model.glb> <figures.toml> <folder> [name]  the line drawings of an assembly guide

mod draw;
mod images;
mod model;
mod prints;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser)]
enum Cli {
    Images {
        folder: PathBuf,
    },
    Model,
    Draw {
        model: PathBuf,
        figures: PathBuf,
        folder: PathBuf,
        /// Draw only the figures whose name begins with this
        #[arg(default_value = "")]
        only: String,
    },
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("root")?;
    match Cli::parse() {
        Cli::Images { folder } => images::check_folder(&folder),
        Cli::Draw {
            model,
            figures,
            folder,
            only,
        } => draw::draw(&model, &figures, &folder, &only),
        Cli::Model => ["page-turner", "split-keyboard"]
            .iter()
            .try_for_each(|slug| {
                let public = root.join("apps/website/public");
                let enclosure = root.join(format!("hardware/{slug}/enclosure"));
                let dims = model::check_files(
                    &public.join(format!("{slug}.glb")),
                    &public.join(format!("{slug}.json")),
                    &enclosure.join("dimensions.csv"),
                )?;
                // Page Turner's web_model.py compares its prints itself.
                if *slug == "split-keyboard" {
                    prints::check_files(&enclosure.join("stl"), &dims)?;
                }
                Ok(())
            }),
    }
}
