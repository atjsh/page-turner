//! Checks of the firmware images and the website models, for all products.
//!
//! cargo run -p tools -- model            the models in apps/website/public against the CAD sizes and prints
//! cargo run -p tools -- images <folder>  the hex and uf2 files in a folder

mod images;
mod model;
mod prints;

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
        Cli::Model => {
            let public = root.join("apps/website/public");
            for (slug, cases) in [
                ("page-turner", &[][..]),
                ("split-keyboard-air", &["L", "R"]),
                ("solid-keyboard-air", &["S"]),
            ] {
                let enclosure = root.join(format!("hardware/{slug}/enclosure"));
                let dims = model::check_files(
                    &public.join(format!("{slug}.glb")),
                    &public.join(format!("{slug}.json")),
                    &enclosure.join("dimensions.csv"),
                )?;
                // Page Turner's web_model.py compares its prints itself.
                if !cases.is_empty() {
                    prints::check_files(&enclosure.join("stl"), &dims)?;
                    let table = enclosure.join("keys.csv");
                    let covers = key_table::shared_covers(&table)?;
                    prints::check_shared(
                        &root.join("hardware/keyboard/stl"),
                        cases,
                        &covers,
                        &dims,
                    )?;
                    let keys = key_table::read(&table)?;
                    prints::check_caps(&root.join("hardware/keycaps/stl"), &keys, &dims)?;
                }
            }
            Ok(())
        }
    }
}
