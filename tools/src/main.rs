mod images;
mod model;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

#[derive(Parser)]
enum Cli {
    Images {
        folder: PathBuf,
    },
    Model {
        #[arg(long)]
        glb: Option<PathBuf>,
        #[arg(long)]
        parts: Option<PathBuf>,
        #[arg(long)]
        dimensions: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .context("root")?;
    let or = |p: Option<PathBuf>, rel| p.unwrap_or_else(|| root.join(rel));
    match Cli::parse() {
        Cli::Images { folder } => images::check_folder(&folder),
        Cli::Model {
            glb,
            parts,
            dimensions,
        } => model::check_files(
            &or(glb, "apps/website/public/page-turner.glb"),
            &or(parts, "apps/website/public/parts.json"),
            &or(dimensions, "hardware/page-turner/enclosure/dimensions.csv"),
        ),
    }
}
