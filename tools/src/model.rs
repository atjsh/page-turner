//! Compares a website model and its parts list with the sizes and positions of the CAD parts.

use anyhow::{Context, Result, ensure};
use gltf::{Gltf, scene::Transform};
use rstar::{AABB, Envelope};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

pub type Dims = BTreeMap<String, [f64; 9]>;

#[derive(Deserialize)]
struct Part {
    id: String,
    name: String,
    size: [f64; 3],
    bare: Option<[f64; 3]>,
}

/// Returns the table, for further checks.
pub fn check_files(glb: &Path, parts: &Path, dims: &Path) -> Result<Dims> {
    let gltf = (|| load_glb(&fs::read(glb)?))().with_context(|| glb.display().to_string())?;
    let p_txt = fs::read_to_string(parts).with_context(|| parts.display().to_string())?;
    let parts: Vec<Part> =
        serde_json::from_str(&p_txt).with_context(|| parts.display().to_string())?;
    let mut exp = Dims::new();
    let mut rdr = csv::Reader::from_path(dims).with_context(|| dims.display().to_string())?;
    for r in rdr.deserialize::<(String, [f64; 9])>() {
        let (k, v) = r.with_context(|| dims.display().to_string())?;
        ensure!(exp.insert(k.clone(), v).is_none(), "duplicate part '{k}'");
    }
    let out = verify(&gltf, &parts, &exp).with_context(|| glb.display().to_string())?;
    print!("{out}");
    Ok(exp)
}

fn load_glb(bytes: &[u8]) -> Result<Gltf> {
    // gltf::Glb::from_slice panics on header length < 12 and ignores trailing bytes.
    let len = bytes.len();
    let ok = len >= 12
        && bytes.starts_with(b"glTF")
        && u32::from_le_bytes(bytes[8..12].try_into()?) as usize == len;
    ensure!(ok, "invalid GLB header or length ({len} bytes)");
    let gltf = Gltf::from_slice(bytes)?;
    let inside = |i: gltf::Image| matches!(i.source(), gltf::image::Source::View { .. });
    ensure!(gltf.images().all(inside), "an image lies outside the file");
    Ok(gltf)
}

fn verify(gltf: &Gltf, parts: &[Part], exp: &Dims) -> Result<String> {
    let blob = gltf.blob.as_deref().context("missing GLB BIN chunk")?;
    let mut nodes = BTreeMap::new();
    for n in gltf.nodes() {
        let id = n.name().context("unnamed node")?;
        ensure!(nodes.insert(id, n).is_none(), "duplicate node '{id}'");
    }
    let n_ids: BTreeSet<_> = nodes.keys().copied().collect();
    let p_ids: BTreeSet<_> = parts.iter().map(|p| p.id.as_str()).collect();
    // The table lists single parts by name. Where several share a name, it lists them by id.
    let keys: Vec<&str> = parts
        .iter()
        .map(|p| {
            if exp.contains_key(&p.name) {
                p.name.as_str()
            } else {
                p.id.as_str()
            }
        })
        .collect();
    let p_names: BTreeSet<_> = keys.iter().copied().collect();
    let e_names: BTreeSet<_> = exp.keys().map(String::as_str).collect();
    ensure!(
        !parts.is_empty() && exp.len() == parts.len() && n_ids == p_ids && e_names == p_names,
        "part mismatch: ids {:?}, names {:?}",
        n_ids.symmetric_difference(&p_ids).collect::<Vec<_>>(),
        e_names.symmetric_difference(&p_names).collect::<Vec<_>>()
    );
    for (p, key) in parts.iter().zip(keys) {
        let (n, id, d) = (&p.name, &p.id, exp[key]);
        ensure!(
            p.size.iter().zip(d).all(|(a, b)| (a - b).abs() < 0.001),
            "{n} ({id}) size mismatch"
        );
        let b = node_bounds(&nodes[id.as_str()], blob, p).with_context(|| format!("{n} ({id})"))?;
        for (i, (&e, a)) in d.iter().zip(b.into_iter().flatten()).enumerate() {
            ensure!((e - a).abs() < 0.001, "{n} ({id}) [{i}]: {a:.6} != {e:.6}");
        }
    }
    let n = nodes.len();
    Ok(format!(
        "{n} parts match CAD sizes and positions within 0.001 mm\n"
    ))
}

/// Size of a part along its own axes, then its corners as it stands in the model, all in CAD millimetres. glTF is Y-up, CAD is Z-up: (x, -z, y).
fn node_bounds(node: &gltf::Node<'_>, blob: &[u8], part: &Part) -> Result<[[f64; 3]; 3]> {
    let (_, _, s) = node.transform().decomposed();
    let ok = matches!(node.transform(), Transform::Decomposed { .. })
        // A turned part comes out of Blender with rounding in its scale.
        && s[1..].iter().all(|v| (v / s[0] - 1.0).abs() < 1e-6)
        && node.children().next().is_none();
    ensure!(ok, "unsupported transform or children");
    let m = node.transform().matrix().map(|c| c.map(f64::from));
    let scale = 1000.0 * f64::from(s[0]);
    let (mut own, mut placed) = (AABB::new_empty(), AABB::new_empty());
    let mut bare = AABB::new_empty();
    for prim in node.mesh().context("missing mesh")?.primitives() {
        // The viewer lists loose parts. Solder, the socket diode and the Plus edge
        // contacts only contribute to the dimensions of the fitted assembly.
        let material = prim.material().name().unwrap_or_default();
        let attached = match part.name.as_str() {
            "Socket" => matches!(material, "Glass" | "Package" | "Solder finish"),
            "Controller" => matches!(material, "Gold flash" | "Solder finish"),
            "Power switch" | "Battery holder" => material == "Solder finish",
            _ => false,
        };
        let pos = prim
            .reader(|_| Some(blob))
            .read_positions()
            .context("missing POSITION")?;
        for p in pos {
            let p = p.map(f64::from);
            ensure!(p.iter().all(|v| v.is_finite()), "non-finite vertex");
            let c = |i| 1000.0 * (m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i]);
            let point = AABB::from_point([scale * p[0], -scale * p[2], scale * p[1]]);
            own.merge(&point);
            if !attached {
                bare.merge(&point);
            }
            placed.merge(&AABB::from_point([c(0), -c(2), c(1)]));
        }
    }
    ensure!(own != AABB::new_empty(), "no vertices");
    ensure!(bare != AABB::new_empty(), "missing bare part");
    let size = |a: AABB<[f64; 3]>| [0, 1, 2].map(|i| a.upper()[i] - a.lower()[i]);
    let same = |a: [f64; 3], b: [f64; 3]| a.into_iter().zip(b).all(|(x, y)| (x - y).abs() < 0.001);
    ensure!(
        match part.bare {
            Some(b) => same(b, size(bare)) && !same(b, part.size),
            None => same(size(bare), size(own)),
        },
        "bare size mismatch"
    );
    Ok([size(own), placed.lower(), placed.upper()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_fixture() -> (Gltf, Vec<Part>, Dims) {
        let bin: Vec<u8> = [[0.0f32, 0.0, -0.002], [0.010, 0.003, 0.0]]
            .into_iter()
            .flatten()
            .flat_map(f32::to_le_bytes)
            .collect();
        let json = serde_json::to_vec(&serde_json::json!({
            "asset": { "version": "2.0" },
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC3",
                "min": [0.0, 0.0, -0.002], "max": [0.010, 0.003, 0.0] }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "nodes": [{ "name": "part_000", "mesh": 0 }]
        }))
        .unwrap();
        let glb = gltf::binary::Glb {
            // to_vec computes the padded file length.
            header: gltf::binary::Header {
                magic: *b"glTF",
                version: 2,
                length: 0,
            },
            json: json.into(),
            bin: Some(bin.into()),
        }
        .to_vec()
        .unwrap();
        let parts =
            serde_json::from_str(r#"[{"id":"part_000","name":"BoxA","size":[10.0,2.0,3.0]}]"#)
                .unwrap();
        let dims = Dims::from([(
            "BoxA".into(),
            [10.0, 2.0, 3.0, 0.0, 0.0, 0.0, 10.0, 2.0, 3.0],
        )]);
        (load_glb(&glb).unwrap(), parts, dims)
    }

    #[test]
    fn rejects_changed_dimension() {
        let (gltf, parts, mut dims) = sample_fixture();
        assert!(verify(&gltf, &parts, &dims).is_ok());
        dims.get_mut("BoxA").unwrap()[6] = 10.05;
        assert!(
            verify(&gltf, &parts, &dims)
                .unwrap_err()
                .to_string()
                .contains("[6]")
        );
    }

    #[test]
    fn rejects_unmeasured_or_redundant_bare_size() {
        let (gltf, mut parts, dims) = sample_fixture();
        for bare in [[9.0, 2.0, 3.0], parts[0].size] {
            parts[0].bare = Some(bare);
            assert!(verify(&gltf, &parts, &dims).is_err());
        }
    }

    #[test]
    fn finds_parts_of_one_name_by_id() {
        let (gltf, parts, mut dims) = sample_fixture();
        let row = dims.remove("BoxA").unwrap();
        dims.insert("part_000".into(), row);
        assert!(verify(&gltf, &parts, &dims).is_ok());
    }

    #[test]
    fn rejects_missing_part() {
        let (gltf, _, dims) = sample_fixture();
        assert!(
            verify(&gltf, &[], &dims)
                .unwrap_err()
                .to_string()
                .contains("part_000")
        );
    }

    #[test]
    fn rejects_an_image_outside_the_file() {
        let json = br#"{"asset":{"version":"2.0"},"images":[{"uri":"shadow.png"}]} "#;
        let mut glb = b"glTF\x02\x00\x00\x00".to_vec();
        glb.extend((20 + json.len() as u32).to_le_bytes());
        glb.extend((json.len() as u32).to_le_bytes());
        glb.extend(b"JSON");
        glb.extend(json);
        let error = load_glb(&glb).unwrap_err().to_string();
        assert!(error.contains("outside"), "{error}");
    }

    #[test]
    fn rejects_truncated_glb() {
        assert!(
            load_glb(b"glTF\x02\x00\x00\x00\x04\x00\x00\x00")
                .unwrap_err()
                .to_string()
                .contains("length")
        );
    }
}
