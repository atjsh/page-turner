//! Dimensional drawings of the products: sheets for paper and each of their drawings for a phone, measured on the model.
//! The models come from `cargo run --release -p PRODUCT-cad -- guide`, those of the keyboards with `--exact`.
//! cargo run --release -p drawings -- PRODUCT
mod bought;
mod check;
mod draft;
mod figure;
mod keyboard;
mod keys;
mod model;
mod page_turner_air;
mod page_turner_pro_se;
mod sheet;
mod two_keys;
mod view;
use anyhow::{Context, Result, bail};
use bought::{BUBBLE, DOME, ISLET};
use clap::Parser;
use figure::words;
use std::{path::Path, process::Command};

const SPLIT_AIR: &str = include_str!("../../../hardware/split-keyboard-air/enclosure/keys.csv");
const SOLID_AIR: &str = include_str!("../../../hardware/solid-keyboard-air/enclosure/keys.csv");
const SPLIT_PRO: &str = include_str!("../../../hardware/split-keyboard-pro/enclosure/keys.csv");
const SOLID_PRO: &str = include_str!("../../../hardware/solid-keyboard-pro/enclosure/keys.csv");

#[derive(Parser)]
struct Args {
    product: String,
}

fn main() -> Result<()> {
    let Args { product } = Args::parse();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = match &product[..] {
        "page-turner-air" | "page-turner-pro-se" => format!("{product}.glb"),
        _ => format!("{product}.exact.glb"),
    };
    let model = model::Model::load(&root.join("var/manual").join(file))?;
    let log = Command::new("git")
        .current_dir(&root)
        .args(["log", "-1", "--format=%cs", "--"])
        .arg(format!("hardware/{product}"))
        // The case of the 120 line is drawn in a crate of its own.
        .args(product.contains("-120").then_some("hardware/keyboard-120"))
        .output()?;
    let state = String::from_utf8(log.stdout)?.trim().to_string();
    let mut book = match &product[..] {
        "page-turner-air" => page_turner_air::book(&model, state)?,
        "page-turner-pro-se" => page_turner_pro_se::book(&page_turner_pro_se::named(model), state)?,
        "split-keyboard-air-se" => keyboard::split(
            &model,
            words("Split Keyboard Air SE", "스플릿 키보드 에어 SE"),
            ISLET,
            state,
        )?,
        "split-keyboard-air" => keyboard::split(
            &model,
            words("Split Keyboard Air", "스플릿 키보드 에어"),
            ISLET,
            state,
        )?,
        "split-keyboard-pro-se" => keyboard::split(
            &keyboard::named(model, SPLIT_PRO)?,
            words("Split Keyboard Pro SE", "스플릿 키보드 프로 SE"),
            BUBBLE,
            state,
        )?,
        "split-keyboard-pro" => keyboard::split(
            &keyboard::named(model, SPLIT_PRO)?,
            words("Split Keyboard Pro", "스플릿 키보드 프로"),
            BUBBLE,
            state,
        )?,
        "solid-keyboard-air-se" => keyboard::solid(
            &model,
            words("Solid Keyboard Air SE", "솔리드 키보드 에어 SE"),
            ISLET,
            state,
        )?,
        "solid-keyboard-air" => keyboard::solid(
            &model,
            words("Solid Keyboard Air", "솔리드 키보드 에어"),
            ISLET,
            state,
        )?,
        "solid-keyboard-pro-se" => keyboard::solid(
            &keyboard::named(model, SOLID_PRO)?,
            words("Solid Keyboard Pro SE", "솔리드 키보드 프로 SE"),
            BUBBLE,
            state,
        )?,
        "solid-keyboard-pro" => keyboard::solid(
            &keyboard::named(model, SOLID_PRO)?,
            words("Solid Keyboard Pro", "솔리드 키보드 프로"),
            BUBBLE,
            state,
        )?,
        "split-keyboard-120-se" => keyboard::split(
            &keyboard::line120(model, SPLIT_AIR)?,
            words("Split Keyboard 120 SE", "스플릿 키보드 120 SE"),
            DOME,
            state,
        )?,
        "split-keyboard-120" => keyboard::split(
            &keyboard::line120(model, SPLIT_AIR)?,
            words("Split Keyboard 120", "스플릿 키보드 120"),
            DOME,
            state,
        )?,
        "solid-keyboard-120-se" => keyboard::solid(
            &keyboard::line120(model, SOLID_AIR)?,
            words("Solid Keyboard 120 SE", "솔리드 키보드 120 SE"),
            DOME,
            state,
        )?,
        "solid-keyboard-120" => keyboard::solid(
            &keyboard::line120(model, SOLID_AIR)?,
            words("Solid Keyboard 120", "솔리드 키보드 120"),
            DOME,
            state,
        )?,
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
