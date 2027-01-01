//! Dimensional drawings of the products: sheets for paper and each of their drawings for a phone, measured on the model.
//! `var/manual/PRODUCT.glb` comes from `cargo run --release -p PRODUCT-cad -- guide`.
//! cargo run --release -p drawings -- PRODUCT
mod bought;
mod check;
mod draft;
mod figure;
mod keyboard;
mod keys;
mod model;
mod page_turner;
mod sheet;
mod view;
use anyhow::{Context, Result, bail};
use clap::Parser;
use std::{path::Path, process::Command};

#[derive(Parser)]
struct Args {
    product: String,
}

fn main() -> Result<()> {
    let Args { product } = Args::parse();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let model = model::Model::load(&root.join(format!("var/manual/{product}.glb")))?;
    let log = Command::new("git")
        .current_dir(&root)
        .args([
            "log",
            "-1",
            "--format=%cs",
            "--",
            &format!("hardware/{product}"),
        ])
        .output()?;
    let state = String::from_utf8(log.stdout)?.trim().to_string();
    let mut book = match &product[..] {
        "page-turner" => page_turner::book(&model, state)?,
        "split-keyboard-air" => keyboard::split_air(&model, state)?,
        _ => bail!("no drawings for {product}"),
    };
    book.figures = sheet::together(book.figures, figure::Figure::draw)?;
    let folder = root
        .join("apps/website/src/manual")
        .join(&product)
        .join("dimensions");
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    for (name, text) in book.files().context("drawing")? {
        println!("{name:28} {:4} kB", text.len() / 1000);
        std::fs::write(folder.join(name), text)?;
    }
    std::fs::write(folder.join("plan.json"), book.plan()?)?;
    Ok(())
}
