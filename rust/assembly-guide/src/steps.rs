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
    let routes: BTreeMap<String, serde_json::Value> =
        if book.figure.iter().any(|f| !f.lay.is_empty()) {
            serde_json::from_slice(
                &fs::read(model.with_extension("routes.json"))
                    .context("regenerate the wire routes with parts.py")?,
            )?
        } else {
            BTreeMap::new()
        };
    let mut steps = BTreeMap::new();
    let mut files = BTreeMap::new();

    for f in &book.figure {
        if f.lay.is_empty() && !f.moves.iter().any(|m| m.play.is_some()) {
            continue;
        }
        ensure!(
            f.file
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-'),
            "invalid file group"
        );
        files.insert(f.name.as_str(), f.file.as_str());
        let paths = f
            .moves
            .iter()
            .map(|m| motion::path(m, tracks))
            .collect::<Result<Vec<Track>>>()?;
        let mut shown = BTreeMap::new();
        for p in parts {
            let name = &p.name;
            if !f.shows(name) {
                continue;
            }
            let key = f.fit.get(name).unwrap_or(name);
            let movement = f.moves.iter().position(|m| listed(&m.parts, name));
            let grey = f.aside(name);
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
        shown.retain(|name, _| !listed(&f.names, name));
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
        let seconds = f.seconds.unwrap_or(1.5);
        ensure!(seconds > 0. && seconds <= 4., "invalid duration");
        let mut lay = vec![];
        for wire in &f.lay {
            for leg in wire {
                ensure!(
                    routes.keys().any(|name| matches(leg, name)),
                    "{}: no route for {leg}",
                    f.name
                );
            }
            let legs = routes.iter().filter(|(name, _)| listed(wire, name));
            lay.push(legs.map(|(_, route)| route).collect::<Vec<_>>());
            // The player draws these itself.
            shown.retain(|name, _| !listed(wire, name));
        }
        let round: Vec<_> = shown.keys().filter(|n| listed(&book.round, n)).collect();
        let mut figure = json!({"seconds":seconds,"frame":views.get(f.name.as_str()),"view":f.view,"parts":shown,"paths":paths,"round":round});
        if !lay.is_empty() {
            figure["lay"] = json!(lay);
        }
        ensure!(steps.insert(&f.name, figure).is_none(), "duplicate step");
    }

    // A single-figure check must not replace a complete model with a partial one.
    if steps.is_empty() || steps.keys().any(|k| !views.contains_key(k.as_str())) {
        return Ok(());
    }
    let mut groups = BTreeMap::<_, BTreeMap<_, _>>::new();
    for (name, step) in steps {
        groups
            .entry(files[name.as_str()])
            .or_default()
            .insert(name.as_str(), step);
    }
    let single = groups.len() == 1 && groups.contains_key("");
    for (group, steps) in groups {
        let mut out = file.to_owned();
        let mut input = model.to_owned();
        if !group.is_empty() {
            let stem = model.file_stem().unwrap().to_string_lossy();
            out = file.with_file_name(format!("{stem}.{group}.steps.glb.gz"));
            input = model.with_extension(format!("{group}.glb"));
            subset(model, &input, &steps)?;
        }
        let data = pack(root, &input, &serde_json::to_value(&steps)?)?;
        fs::write(&out, &data)?;
        println!(
            "{}: {} steps, {} compressed bytes",
            out.display(),
            steps.len(),
            data.len()
        );
    }
    let index = if single {
        json!(files.keys().collect::<Vec<_>>())
    } else {
        json!(files)
    };
    fs::write(folder.join("steps.json"), format!("{index}\n"))?;
    Ok(())
}

// The guide model is a flat list of named meshes. gltfpack drops unused buffers.
fn subset(source: &Path, out: &Path, steps: &BTreeMap<&str, serde_json::Value>) -> Result<()> {
    let data = fs::read(source)?;
    let mut model = gltf::binary::Glb::from_slice(&data)?;
    let mut doc: serde_json::Value = serde_json::from_slice(&model.json)?;
    let nodes = doc["nodes"].as_array_mut().context("expected nodes")?;
    nodes.retain(|node| {
        node["name"]
            .as_str()
            .is_some_and(|name| steps.values().any(|step| step["parts"].get(name).is_some()))
    });
    doc["scenes"][0]["nodes"] = json!((0..nodes.len()).collect::<Vec<_>>());
    model.json = serde_json::to_vec(&doc)?.into();
    model.to_writer(fs::File::create(out)?)?;
    Ok(())
}
