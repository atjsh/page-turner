//! Checks of the firmware images and the website models, for all products.
//!
//! cargo run -p tools -- model            the models in apps/website/public against the CAD sizes and prints
//! cargo run -p tools -- images <folder>  the hex and uf2 files in a folder
//! cargo run -p tools -- se <zmk> <out>   keymaps and link test before firmware/keyboard-se/build.sh

mod images;
mod model;
mod prints;
mod se;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser)]
enum Cli {
    Images {
        folder: PathBuf,
    },
    Model,
    /// The pinned ZMK checkout without changes, and the output folder of build.sh.
    Se {
        zmk: PathBuf,
        out: PathBuf,
    },
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("root")?;
    match Cli::parse() {
        Cli::Images { folder } => images::check_folder(&folder),
        Cli::Se { zmk, out } => se::prepare(root, &zmk, &out),
        Cli::Model => {
            let public = root.join("apps/website/public");
            // The ends of the names of the parts of each case, and where its keycaps and its slider are.
            let (air, pro) = (["keycaps", "keyboard"], ["keyboard-pro"; 2]);
            let low = ["keyboard-120"; 2];
            for (slug, cases, [caps, slider]) in [
                ("page-turner-air", &[][..], air),
                ("page-turner-pro-se", &[][..], ["keyboard-pro", ""]),
                ("split-keyboard-120-se", &["L", "R"], ["keyboard-120", ""]),
                ("split-keyboard-120", &["L", "R"], low),
                ("solid-keyboard-120-se", &["S"], ["keyboard-120", ""]),
                ("solid-keyboard-120", &["S"], low),
                ("split-keyboard-air-se", &["L", "R"], ["keycaps", ""]),
                ("split-keyboard-air", &["L", "R"], air),
                ("solid-keyboard-air-se", &["S"], ["keycaps", ""]),
                ("solid-keyboard-air", &["S"], air),
                ("split-keyboard-pro-se", &["L", "R"], ["keyboard-pro", ""]),
                ("split-keyboard-pro", &["L", "R"], pro),
                ("solid-keyboard-pro-se", &["S"], ["keyboard-pro", ""]),
                ("solid-keyboard-pro", &["S"], pro),
            ] {
                let enclosure = root.join(format!("hardware/{slug}/enclosure"));
                let dims = model::check_files(
                    &public.join(format!("{slug}.glb")),
                    &public.join(format!("{slug}.json")),
                    &enclosure.join("dimensions.csv"),
                )?;
                if slug == "page-turner-pro-se" {
                    prints::check_named(&enclosure.join("stl"), &dims)?;
                }
                // Page Turner Air's web_model.py compares its prints itself.
                if !cases.is_empty() {
                    prints::check_files(&enclosure.join("stl"), &dims)?;
                    let wireless = slug.trim_end_matches("-se");
                    let table = root.join(format!("hardware/{wireless}/enclosure/keys.csv"));
                    // The blank blocks of the others are part of their deck.
                    let covers = match slider {
                        "keyboard" => key_table::shared_covers(&table)?,
                        _ => vec![],
                    };
                    if !slider.is_empty() {
                        prints::check_shared(
                            &root.join(format!("hardware/{slider}/stl")),
                            cases,
                            &covers,
                            &dims,
                        )?;
                    }
                    let caps = root.join(format!("hardware/{caps}/stl"));
                    if caps.ends_with("keyboard-120/stl") {
                        prints::check_alike([&caps, &enclosure.join("stl")], &dims)?;
                    } else {
                        prints::check_caps(&caps, &key_table::read(&table)?, &dims)?;
                    }
                }
            }
            Ok(())
        }
    }
}
