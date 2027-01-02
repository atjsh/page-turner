//! Compares the sizes in the table of the model of a keyboard with the files released for printing.

use crate::model::Dims;
use anyhow::{Context, Result, ensure};
use key_table::Key;
use std::{fs, path::Path};

/// The model is simplified a little for the website.
const TOLERANCE: f64 = 0.05;

pub fn check_files(folder: &Path, dims: &Dims) -> Result<()> {
    let mut count = 0;
    for entry in fs::read_dir(folder).with_context(|| folder.display().to_string())? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "stl") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("file name")?;
        let part = part(stem).with_context(|| format!("no part for {stem}"))?;
        // Decks and covers lie level in the print and tilted in the table, so only their width compares.
        let axes = if ["deck", "cover"].iter().any(|p| part.starts_with(p)) {
            1
        } else {
            3
        };
        compare(&path, &part, axes, dims)?;
        if stem == "left-door-2-x2" {
            compare(&path, "door-R0", axes, dims)?;
        }
        count += 1;
    }
    ensure!(count > 0, "no STL files in {}", folder.display());
    println!("{count} print files match the model within {TOLERANCE} mm");
    Ok(())
}

/// Compares files that have the names of the parts, each fit with the same part.
pub fn check_named(folder: &Path, dims: &Dims) -> Result<()> {
    for entry in fs::read_dir(folder).with_context(|| folder.display().to_string())? {
        let path = entry?.path();
        let stem = path.file_stem().and_then(|s| s.to_str());
        let stem = stem.context("file name")?;
        let fit = stem.strip_suffix("-tight").or(stem.strip_suffix("-wide"));
        compare(&path, fit.unwrap_or(stem), 3, dims)?;
    }
    Ok(())
}

/// Compares the slider and the covers that keyboards share. `cases` are the ends of the names of the parts of each case.
pub fn check_shared(
    folder: &Path,
    cases: &[&str],
    covers: &[(String, String)],
    dims: &Dims,
) -> Result<()> {
    let slider = folder.join("power-slider.stl");
    for case in cases {
        compare(&slider, &format!("knob-{case}"), 3, dims)?;
    }
    for (id, name) in covers {
        // A cover lies level in the print and tilted in the table.
        let path = folder.join(format!("cover-{name}.stl"));
        compare(&path, &format!("cover-{id}"), 1, dims)?;
    }
    println!(
        "The shared slider and {} covers match the model within {TOLERANCE} mm",
        covers.len()
    );
    Ok(())
}

/// Compares the shared keycaps, in every slot, with each key of the table that takes them.
pub fn check_caps(folder: &Path, keys: &[Key], dims: &Dims) -> Result<()> {
    ensure!(!keys.is_empty(), "no keys");
    for key in keys {
        for fit in ["", "-tight", "-wide"] {
            let path = folder.join(format!("cap-{}{fit}.stl", key.cap));
            compare(&path, &format!("keycap-{}", key.id), 3, dims)?;
        }
    }
    println!(
        "{} keycaps match their prints within {TOLERANCE} mm",
        keys.len()
    );
    Ok(())
}

/// Each keycap and door of the model has the size of a print in one of the folders. The shared keycaps of the 120 line
/// are named by their place in a case, not by their key.
pub fn check_alike(folders: [&Path; 2], dims: &Dims) -> Result<()> {
    let mut prints = vec![];
    for folder in folders {
        for entry in fs::read_dir(folder).with_context(|| folder.display().to_string())? {
            let path = entry?.path();
            prints.push(size(&fs::read(&path)?).with_context(|| path.display().to_string())?);
        }
    }
    let door = |id: &str| id.starts_with("door-") && id.len() == "door-L0".len();
    let parts = dims
        .iter()
        .filter(|(id, _)| id.starts_with("keycap-") || door(id));
    let mut count = 0;
    for (id, model) in parts {
        let same = |p: &[f64; 3]| (0..3).all(|axis| (model[axis] - p[axis]).abs() < TOLERANCE);
        ensure!(prints.iter().any(same), "no print has the size of {id}");
        count += 1;
    }
    println!("{count} keycaps and doors match a print within {TOLERANCE} mm");
    Ok(())
}

fn compare(path: &Path, id: &str, axes: usize, dims: &Dims) -> Result<()> {
    let file = path.display();
    let bytes = fs::read(path).with_context(|| file.to_string())?;
    let print = size(&bytes).with_context(|| file.to_string())?;
    let model = dims
        .get(id)
        .with_context(|| format!("{id} is not in the model"))?;
    for axis in 0..axes {
        let (m, p) = (model[axis], print[axis]);
        ensure!(
            (m - p).abs() < TOLERANCE,
            "{id} is {m:.3} mm in the model and {p:.3} mm in {file} (axis {axis}). Run web_model.py again."
        );
    }
    Ok(())
}

/// "left-door-1" is door-L0, "door-1" of a keyboard in one piece is door-S0, "left-cap-L30" is keycap-L30 and "cover-L07"
/// is itself.
fn part(stem: &str) -> Option<String> {
    let (side, rest) = match stem.split_once('-') {
        Some(("left", rest)) => ('L', rest),
        Some(("right", rest)) => ('R', rest),
        Some(("cover", _)) => return Some(stem.into()),
        _ => ('S', stem),
    };
    if let Some(key) = rest.strip_prefix("cap-") {
        return Some(format!("keycap-{key}"));
    }
    // The viewer shows one deck and one base for every way of printing.
    let rest = match rest {
        "base-flat" => "base",
        "deck-flex" => "deck",
        rest => rest.strip_suffix("-x2").unwrap_or(rest),
    };
    Some(match rest.split_once('-') {
        Some((name, number)) => {
            format!(
                "{name}-{side}{}",
                number.parse::<u8>().ok()?.checked_sub(1)?
            )
        }
        None => format!("{rest}-{side}"),
    })
}

/// Outer size of a binary STL file: 80 bytes of header, a count, then 50 bytes for each triangle.
fn size(bytes: &[u8]) -> Result<[f64; 3]> {
    let count = bytes.get(80..84).context("too short")?;
    let count = u32::from_le_bytes(count.try_into()?) as usize;
    ensure!(
        count > 0 && bytes.len() == 84 + 50 * count,
        "not a binary STL file"
    );
    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for facet in bytes[84..].chunks_exact(50) {
        for (i, v) in facet[12..48].chunks_exact(4).enumerate() {
            let v = f64::from(f32::from_le_bytes(v.try_into()?));
            low[i % 3] = low[i % 3].min(v);
            high[i % 3] = high[i % 3].max(v);
        }
    }
    Ok([0, 1, 2].map(|i| high[i] - low[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_part_of_a_file() {
        for (stem, name) in [
            ("left-base", "base-L"),
            ("right-base-flat", "base-R"),
            ("left-deck-flex", "deck-L"),
            ("right-deck-flex", "deck-R"),
            ("left-door-2-x2", "door-L1"),
            ("right-door-2", "door-R1"),
            ("cover-R20", "cover-R20"),
            ("base", "base-S"),
            ("deck-flex", "deck-S"),
            ("door-2", "door-S1"),
            ("left-cap-L30", "keycap-L30"),
        ] {
            assert_eq!(part(stem).as_deref(), Some(name));
        }
    }

    #[test]
    fn notices_another_size() {
        let folder = std::env::temp_dir().join(format!("prints-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let mut stl = vec![0; 80];
        stl.extend(1u32.to_le_bytes());
        stl.extend([0; 12]);
        for v in [0f32, 0.0, 0.0, 10.0, 0.0, 1.0, 10.0, 5.0, 0.0] {
            stl.extend(v.to_le_bytes());
        }
        stl.extend([0; 2]);
        fs::write(folder.join("left-base.stl"), &stl).unwrap();
        let mut dims = Dims::from([(
            "base-L".into(),
            [10.0, 5.0, 1.0, 0.0, 0.0, 0.0, 10.0, 5.0, 1.0],
        )]);
        let same = check_files(&folder, &dims);
        dims.get_mut("base-L").unwrap()[1] = 5.1;
        let changed = check_files(&folder, &dims);
        fs::remove_dir_all(&folder).unwrap();
        assert!(same.is_ok());
        assert!(changed.unwrap_err().to_string().contains("base-L"));
    }
}
