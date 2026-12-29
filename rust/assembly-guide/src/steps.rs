//! A standard glTF scene with the movements in scene.extras. Run after pnpm install.
use super::motion::{self, Track, Tracks};
use super::*;
use flate2::{Compression, write::GzEncoder};
use serde_json::json;
use std::{fs, process::Command};

fn pack(root: &Path, input: &Path, steps: &serde_json::Value) -> Result<Vec<u8>> {
    let output = input.with_extension("packed.glb");
    let result = Command::new("node")
        .arg(root.join("packages/assembly-guide/typescript/node_modules/gltfpack/cli.js"))
        .arg("-i")
        .arg(input)
        .arg("-o")
        .arg(&output)
        .args(["-cc", "-kn", "-km", "-vp", "16"])
        .output()
        .context("gltfpack needs Node and pnpm install at the root")?;
    ensure!(
        result.status.success(),
        "gltfpack: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let data = fs::read(&output)?;
    let mut model = gltf::binary::Glb::from_slice(&data)?;
    let mut doc: serde_json::Value = serde_json::from_slice(&model.json)?;
    doc["scenes"][0]["extras"] = json!({"steps":steps});
    model.json = serde_json::to_vec(&doc)?.into();
    // Hosting need not apply HTTP compression to binary assets.
    let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
    model.to_writer(&mut gzip)?;
    Ok(gzip.finish()?)
}

pub(super) fn build(
    root: &Path,
    model: &Path,
    parts: &[Part],
    book: &Book,
    tracks: &Tracks,
    (file, folder): (&Path, &Path),
    views: &BTreeMap<&str, [f64; 5]>,
) -> Result<()> {
    let mut steps = BTreeMap::new();

    for f in &book.figure {
        if !f.moves.iter().any(|m| m.play.is_some()) {
            continue;
        }
        let paths = f
            .moves
            .iter()
            .map(|m| motion::path(m, tracks))
            .collect::<Result<Vec<Track>>>()?;
        let mut shown = BTreeMap::new();
        for p in parts {
            let name = &p.name;
            if !listed(&f.show, name) || listed(&f.hide, name) {
                continue;
            }
            let key = f.fit.get(name).unwrap_or(name);
            let movement = f.moves.iter().position(|m| listed(&m.parts, name));
            let grey = !f.focus.is_empty() && !listed(&f.focus, name);
            let width = if listed(&f.thin, name) {
                0.5
            } else if grey {
                0.9
            } else {
                0.6
            };
            let spot = f
                .shade
                .iter()
                .find(|s| listed(&s.parts, name))
                .map(|s| s.at);
            shown.insert(
                key,
                (
                    movement,
                    grey,
                    width,
                    listed(&f.hand, name),
                    listed(&f.black, name),
                    spot,
                ),
            );
        }
        for i in 0..paths.len() {
            ensure!(
                shown.values().any(|s| s.0 == Some(i)),
                "{}: empty movement",
                f.name
            );
        }
        if views.contains_key(f.name.as_str()) {
            let actors = shown
                .iter()
                .map(|(name, data)| {
                    let part = parts
                        .iter()
                        .find(|p| p.name == **name)
                        .context("missing fitted mesh")?;
                    Ok((part, data.0.map(|i| &paths[i])))
                })
                .collect::<Result<Vec<_>>>()?;
            super::check::validate(f, &actors)?;
        }
        let round: Vec<_> = shown.keys().filter(|n| listed(&book.round, n)).collect();
        let seconds = f.seconds.unwrap_or(1.5);
        ensure!(seconds > 0. && seconds <= 4., "invalid duration");
        let figure = json!({"seconds":seconds,"frame":views.get(f.name.as_str()),"view":f.view,"parts":shown,"paths":paths,"round":round});
        ensure!(steps.insert(&f.name, figure).is_none(), "duplicate step");
    }

    // A single-figure check must not replace a complete model with a partial one.
    if steps.is_empty() || steps.keys().any(|k| !views.contains_key(k.as_str())) {
        return Ok(());
    }
    let data = pack(root, model, &serde_json::to_value(&steps)?)?;
    fs::write(file, &data)?;
    fs::write(
        folder.join("steps.json"),
        serde_json::to_string(&steps.keys().collect::<Vec<_>>())? + "\n",
    )?;
    println!("{} steps, {} compressed bytes", steps.len(), data.len());
    Ok(())
}
