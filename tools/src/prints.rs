//! Compares the sizes in the table of the Split Keyboard model with the files released for printing.

use crate::model::Dims;
use anyhow::{Context, Result, ensure};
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
        let print = size(&fs::read(&path)?).with_context(|| stem.to_string())?;
        // Decks, covers and knobs lie level in the print and tilted in the table, so only their width compares.
        let axes = if ["deck", "cover", "knob"]
            .iter()
            .any(|p| part.starts_with(p))
        {
            1
        } else {
            3
        };
        let other = (stem == "left-door-2-x2").then_some("door-R0");
        for id in std::iter::once(part.as_str()).chain(other) {
            let model = dims
                .get(id)
                .with_context(|| format!("{id} is not in the model"))?;
            for axis in 0..axes {
                let (m, p) = (model[axis], print[axis]);
                ensure!(
                    (m - p).abs() < TOLERANCE,
                    "{id} is {m:.3} mm in the model and {p:.3} mm in {stem}.stl (axis {axis}). Run web_model.py again."
                );
            }
        }
        count += 1;
    }
    ensure!(count > 0, "no STL files in {}", folder.display());
    println!("{count} print files match the model within {TOLERANCE} mm");
    Ok(())
}

/// "left-door-1" is door-L0, a cap file uses the first key ID, and "cover-L07" is itself.
fn part(stem: &str) -> Option<String> {
    let (first, rest) = stem.split_once('-')?;
    let side = match first {
        "left" => 'L',
        "right" => 'R',
        "cap" => return Some(format!("keycap-{}", rest.split('-').next()?.to_uppercase())),
        _ => return Some(stem.into()),
    };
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
            ("cap-l01-x45-tight", "keycap-L01"),
            ("cap-r40-x1-wide", "keycap-R40"),
            ("left-door-2-x2", "door-L1"),
            ("right-door-2", "door-R1"),
            ("cap-l01-x45", "keycap-L01"),
            ("cover-R44", "cover-R44"),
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
