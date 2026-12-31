//! A standard glTF scene with the movements in scene.extras. Run after pnpm install.
use super::motion::{self, Track, Tracks};
use super::*;
use flate2::{Compression, write::GzEncoder};
use rstar::AABB;
use serde_json::json;
use std::{fs, process::Command};

fn pack(root: &Path, input: &Path, extras: &serde_json::Value) -> Result<Vec<u8>> {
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
    doc["scenes"][0]["extras"] = extras.clone();
    model.json = serde_json::to_vec(&doc)?.into();
    // Hosting need not apply HTTP compression to binary assets.
    let mut gzip = GzEncoder::new(Vec::new(), Compression::best());
    model.to_writer(&mut gzip)?;
    Ok(gzip.finish()?)
}

// Use the electrical net, not the translated legend or the position in a step.
fn wire_info(route: &str, laid: bool) -> serde_json::Value {
    // R/Wire/G2/1, R/Base wire/board D12 and Under/Wire/4396 V/1
    let net = (route
        .split('/')
        .skip_while(|p| !p.to_lowercase().ends_with("wire")))
    .nth(1)
    .and_then(|tail| tail.rsplit(' ').next())
    .unwrap_or(route);
    let colour = match net {
        "G" | "GND" | "G2" | "G3" => 0,
        "V" | "5V" => 1,
        "3V3" => 2,
        _ => 3,
    };
    json!({"name":net,"colour":colour,"laid":laid})
}

// Allocate the busiest groups first. A reused signal keeps its slot.
fn signals(steps: &mut BTreeMap<&String, serde_json::Value>) -> Result<()> {
    let mut groups: Vec<_> = steps
        .values_mut()
        .filter_map(|step| step.get_mut("wires")?.as_array_mut())
        .collect();
    groups.sort_by_key(|group| std::cmp::Reverse(group.len()));
    let mut assigned = BTreeMap::new();
    for group in groups {
        let mut used: Vec<usize> = group
            .iter()
            .filter_map(|w| assigned.get(w["name"].as_str()?).copied())
            .collect();
        for w in group.iter_mut().filter(|w| w["colour"] == 3) {
            let name = w["name"].as_str().unwrap();
            let index = if let Some(&slot) = assigned.get(name) {
                slot
            } else {
                let slot = (3..6)
                    .find(|i| !used.contains(i))
                    .context("too many signal colours")?;
                used.push(slot);
                assigned.insert(name.to_owned(), slot);
                slot
            };
            w["colour"] = json!(index);
        }
        for (i, w) in group.iter().enumerate() {
            // Two cells have two ground wires.
            ensure!(
                w["colour"] == 0 || group[..i].iter().all(|p| p["colour"] != w["colour"]),
                "wire colours collide for {}",
                w["name"]
            );
        }
    }
    Ok(())
}

/// How far a place is from a triangle.
fn distance(p: V3, t: [V3; 3]) -> f64 {
    let n = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
    let sides = [0, 1, 2].map(|i| (t[i], sub(t[(i + 1) % 3], t[i])));
    if (sides.iter()).all(|&(a, side)| dot(cross(side, sub(p, a)), n) >= 0.) {
        return dot(sub(p, t[0]), n).abs();
    }
    let nearest = sides.map(|(a, side)| {
        let along = dot(sub(p, a), side) / dot(side, side).max(1e-12);
        let way = sub(p, add(a, mul(side, along.clamp(0., 1.))));
        dot(way, way).sqrt()
    });
    nearest.into_iter().fold(f64::INFINITY, f64::min)
}

/// How far the end of a wire may be from what it belongs to.
const NEAR: f64 = 1.5;

/// Both ends of every piece of a wire.
fn ends(legs: &[&serde_json::Value]) -> Result<Vec<[V3; 2]>> {
    let ends = |leg: &&serde_json::Value| {
        let line: Vec<V3> = serde_json::from_value(leg["points"].clone())?;
        Ok([line[0], line[line.len() - 1]])
    };
    legs.iter().map(ends).collect()
}

fn at_part(part: &Part, reach: &AABB<V3>, p: V3) -> bool {
    let (low, high, corners) = (reach.lower(), reach.upper(), &part.points);
    (0..3).all(|k| low[k] - NEAR < p[k] && p[k] < high[k] + NEAR)
        && (part.faces.iter()).any(|f| distance(p, f.map(|c| corners[c])) < NEAR)
}

/// Solder round an end of a wire. That of the next hole is not meant.
pub(super) fn soldered<'a>(
    legs: &[&serde_json::Value],
    solder: impl IntoIterator<Item = &'a Part>,
) -> Result<Option<&'a str>> {
    let ends = ends(legs)?;
    let mut at = solder.into_iter().filter(|part| {
        let reach = AABB::from_points(&part.points);
        let (low, high) = (reach.lower(), reach.upper());
        let inside = |p: V3| (0..3).all(|k| low[k] - 0.3 < p[k] && p[k] < high[k] + 0.3);
        ends.iter().flatten().any(|&p| inside(p))
    });
    Ok(at.next().map(|part| part.name.as_str()))
}

/// An end of a wire that is neither at the next piece of it nor at a part.
pub(super) fn loose(legs: &[&serde_json::Value], parts: &[&Part]) -> Result<Option<V3>> {
    let ends = ends(legs)?;
    let boxes: Vec<_> = (parts.iter())
        .map(|p| AABB::from_points(&p.points))
        .collect();
    let close = |a: V3, b: V3| dot(sub(a, b), sub(a, b)) < NEAR * NEAR;
    let held = |i: usize, p: V3| {
        let next = (ends.iter().enumerate()).any(|(j, e)| i != j && e.iter().any(|&q| close(p, q)));
        next || (parts.iter().zip(&boxes)).any(|(part, reach)| at_part(part, reach, p))
    };
    let mut all = ends.iter().enumerate().flat_map(|(i, e)| e.map(|p| (i, p)));
    Ok(all.find(|&(i, p)| !held(i, p)).map(|(_, p)| p))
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
                    .context("regenerate the wire routes with split-keyboard-cad guide")?,
            )?
        } else {
            BTreeMap::new()
        };
    let mut steps = BTreeMap::new();
    let mut files = BTreeMap::new();

    for f in &book.figure {
        if !f.plays() {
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
        let all: Vec<_> = (parts.iter().map(|p| p.name.as_str()))
            .filter(|n| f.shows(n))
            .collect();
        // Solder forms where it is made. Only joints of an earlier step move, with their parts.
        let mut solder: Vec<_> = (all.iter().copied())
            .filter(|n| listed(&book.joint, n) && listed(&f.black, n) && !f.aside(n))
            .collect();
        for name in &solder {
            ensure!(
                !f.moves.iter().any(|m| listed(&m.parts, name)),
                "{}: the solder {name} moves",
                f.name
            );
        }
        // Where parts move, only `lay` keeps both ends of a wire where they belong.
        for m in f.moves.iter().filter(|m| m.play.is_some()) {
            let wire = (all.iter()).find(|n| listed(&book.wire, n) && listed(&m.parts, n));
            ensure!(wire.is_none(), "{}: the wire {wire:?} moves", f.name);
        }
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
                    f.held(name, &all),
                    listed(&f.black, name),
                    spot,
                ),
            );
        }
        for pattern in &f.drops {
            let more = (parts.iter()).filter(|p| matches(pattern, &p.name));
            let more: Vec<_> = more.map(|p| &p.name).collect();
            ensure!(!more.is_empty(), "{}: no solder {pattern}", f.name);
            for name in more {
                shown.insert(name, (None, false, 0.6, false, true, None));
                solder.push(name);
            }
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
        let mut wires = vec![];
        if !f.lay.is_empty() {
            // Some steps still show the wires attached on the other face.
            for (name, route) in &routes {
                if shown.contains_key(name) && !f.lay.iter().any(|w| listed(w, name)) {
                    shown.remove(name);
                    lay.push(vec![route]);
                    wires.push(wire_info(name, true));
                }
            }
        }
        for wire in &f.lay {
            wires.push(wire_info(wire.first().context("empty wire")?, false));
            for leg in wire {
                ensure!(
                    routes.keys().any(|name| matches(leg, name)),
                    "{}: no route for {leg}",
                    f.name
                );
            }
            let legs = routes.iter().filter(|(name, _)| listed(wire, name));
            let legs: Vec<_> = legs.map(|(_, route)| route).collect();
            let still = (parts.iter())
                .filter(|p| all.contains(&p.name.as_str()) && !listed(&book.wire, &p.name));
            if let Some(end) = loose(&legs, &still.collect::<Vec<_>>())? {
                bail!("{}: {} ends in the air at {end:?}", f.name, wire[0]);
            }
            let early = parts.iter().filter(|p| {
                let name = p.name.as_str();
                let joint = all.contains(&name) && listed(&book.joint, name);
                let made = listed(&book.made, name) || listed(&f.made, name);
                joint && !made && !solder.contains(&name)
            });
            if let Some(name) = soldered(&legs, early)? {
                bail!("{}: {name} is there before {}", f.name, wire[0]);
            }
            lay.push(legs);
            // The player draws these itself.
            shown.retain(|name, _| !listed(wire, name));
        }
        let round: Vec<_> = shown.keys().filter(|n| listed(&book.round, n)).collect();
        let mut figure = json!({"seconds":seconds,"frame":views.get(f.name.as_str()),"view":f.view,"parts":shown,"paths":paths,"round":round});
        if !lay.is_empty() {
            figure["lay"] = json!(lay);
            figure["wires"] = json!(wires);
            // Each appears when its wire arrives.
            figure["joints"] = json!(solder);
        }
        ensure!(steps.insert(&f.name, figure).is_none(), "duplicate step");
    }

    // A single-figure check must not replace a complete model with a partial one.
    if steps.is_empty() || steps.keys().any(|k| !views.contains_key(k.as_str())) {
        return Ok(());
    }

    signals(&mut steps)?;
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
        let used = |p: &&Part| (steps.values()).any(|s| s["parts"].get(&p.name).is_some());
        let limits: BTreeMap<_, _> = (parts.iter().filter(used))
            .map(|p| (&p.name, limit(&p.points, &p.faces).round()))
            .filter(|(_, bend)| (bend - BEND).abs() >= 2.)
            .collect();
        let data = pack(root, &input, &json!({"steps":steps,"bends":limits}))?;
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

#[test]
fn supplies_keep_their_colours_and_signals_do_not_collide() {
    let colour = |net: &str| wire_info(&format!("Port/Wire/{net}/1"), false);
    for (i, net) in ["GND", "5V", "3V3"].iter().enumerate() {
        assert_eq!(colour(net)["colour"], i);
    }
    assert_eq!(colour("4396 G")["colour"], colour("GND")["colour"]);
    assert_eq!(colour("4396 V")["colour"], colour("5V")["colour"]);
    assert_eq!(wire_info("R/Base wire/board D12", false)["name"], "D12");
    let a = String::from("a");
    let b = String::from("b");
    let mut steps = BTreeMap::from([
        (
            &a,
            json!({"wires":[colour("S0"), colour("S1"), colour("S2")]}),
        ),
        (
            &b,
            json!({"wires":[colour("S2"), colour("G2"), colour("G3")]}),
        ),
    ]);
    signals(&mut steps).unwrap();
    assert_eq!(steps[&a]["wires"][2], steps[&b]["wires"][0]);
    assert_eq!(steps[&b]["wires"][0]["colour"], 5);
}
