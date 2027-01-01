//! The stored copper and the Gerbers against fresh plots of the board.
use crate::kicad;
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, env, ffi::OsString, fs, path::Path};

// KiCad puts the time and its own version in both Gerber and Excellon headers.
fn artwork(path: &Path) -> Result<String> {
    let mut out = String::new();
    for line in fs::read_to_string(path)?.lines() {
        if line.starts_with("G04 Created by KiCad ")
            || line.starts_with("; DRILL file KiCad ")
            || line.contains("#@! TF.CreationDate,")
            || line.contains("#@! TF.GenerationSoftware,")
        {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

pub const LAYERS: &str = "F.Cu,B.Cu,F.Mask,B.Mask,F.Silkscreen,B.Silkscreen,Edge.Cuts";

pub fn check_fills(pcb: &Path, tmp: &Path, layers: &str) -> Result<()> {
    let stored = tmp.join("stored");
    let refilled = tmp.join("refilled");
    let mut plot = vec![
        "pcb",
        "export",
        "gerbers",
        "--no-x2",
        "--subtract-soldermask",
        "--layers",
        layers,
    ];
    kicad(&plot, pcb, &stored)?;
    plot.push("--check-zones");
    kicad(&plot, pcb, &refilled)?;
    let stem = pcb.file_stem().unwrap().to_string_lossy();
    let inner = [("In1.Cu", "In1_Cu.g1"), ("In2.Cu", "In2_Cu.g2")];
    let inner = inner.iter().filter(|(layer, _)| layers.contains(layer));
    for layer in ["F_Cu.gtl", "B_Cu.gbl"]
        .iter()
        .chain(inner.map(|(_, file)| file))
    {
        let file = format!("{stem}-{layer}");
        let copper = artwork(&stored.join(&file))?;
        ensure!(
            copper.contains("TF.FileFunction,Copper"),
            "No copper in {file}"
        );
        ensure!(
            copper == artwork(&refilled.join(&file))?,
            "Stored copper differs from a fresh fill on {layer}. Refill zones in KiCad and save the board."
        );
    }
    Ok(())
}

/// What a folder of fresh plots should hold, with the drill files added to it.
pub fn order_files(pcb: &Path, plots: &Path) -> Result<BTreeMap<OsString, String>> {
    kicad(
        &["pcb", "export", "drill", "--excellon-separate-th"],
        pcb,
        plots,
    )?;
    let mut files = BTreeMap::new();
    for file in fs::read_dir(plots)? {
        let file = file?;
        let path = file.path();
        if path.extension().is_some_and(|ext| ext == "gbrjob") {
            continue;
        }
        let data = artwork(&path)?;
        // KiCad emits an empty NPTH file on boards with only plated holes.
        if path.to_string_lossy().ends_with("-NPTH.drl") && !data.contains("\nX") {
            continue;
        }
        files.insert(file.file_name(), data);
    }
    Ok(files)
}

pub fn check_gerbers(pcb: &Path, plots: &Path) -> Result<()> {
    let mut expected = order_files(pcb, plots)?;
    let dir = pcb.with_file_name("gerber");
    let write = env::args().nth(1).as_deref() == Some("--write-gerbers");
    if write {
        fs::create_dir_all(&dir)?;
        ensure!(!dir.is_symlink(), "Refusing to empty {}", dir.display());
        for file in fs::read_dir(&dir)? {
            let file = file?;
            let kind = file.file_type()?;
            if kind.is_file() || kind.is_symlink() {
                fs::remove_file(file.path())?;
            }
        }
        for (name, data) in &expected {
            fs::write(dir.join(name), data)?;
        }
    }
    for file in fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
        let file = file?;
        ensure!(
            expected.remove(&file.file_name()).as_ref() == Some(&fs::read_to_string(file.path())?),
            "{} unexpected or stale. Run cargo run -p pcb-check -- --write-gerbers",
            file.path().display()
        );
    }
    ensure!(
        expected.is_empty(),
        "Missing Gerbers in {}: {:?}",
        dir.display(),
        expected.keys()
    );
    Ok(())
}
