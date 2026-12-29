//! Compares a website model and its parts list with the sizes and positions of the CAD parts.

use anyhow::{Context, Result, ensure};
use gltf::{Gltf, scene::Transform};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, path::Path};

pub type Dims = BTreeMap<String, [f64; 9]>;

#[derive(Deserialize)]
struct Part {
    id: String,
    name: String,
    size: [f64; 3],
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
    Ok(Gltf::from_slice(bytes)?)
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
    let key = |p: &Part| {
        if exp.contains_key(&p.name) {
            p.name.clone()
        } else {
            p.id.clone()
        }
    };
    let keys: Vec<_> = parts.iter().map(key).collect();
    let p_names: BTreeSet<_> = keys.iter().map(String::as_str).collect();
    let e_names: BTreeSet<_> = exp.keys().map(String::as_str).collect();
    ensure!(
        !parts.is_empty() && exp.len() == parts.len() && n_ids == p_ids && e_names == p_names,
        "part mismatch: ids {:?}, names {:?}",
        n_ids.symmetric_difference(&p_ids).collect::<Vec<_>>(),
        e_names.symmetric_difference(&p_names).collect::<Vec<_>>()
    );
    for (p, key) in parts.iter().zip(&keys) {
        let (n, id, d) = (&p.name, &p.id, exp[key]);
        ensure!(
            p.size.iter().zip(d).all(|(a, b)| (a - b).abs() < 0.001),
            "{n} ({id}) size mismatch"
        );
        let b = node_bounds(&nodes[id.as_str()], blob).with_context(|| format!("{n} ({id})"))?;
        for (i, (&e, a)) in d.iter().zip(b.into_iter().flatten()).enumerate() {
            ensure!((e - a).abs() < 0.001, "{n} ({id}) [{i}]: {a:.6} != {e:.6}");
        }
    }
    let n = nodes.len();
    Ok(format!(
        "{n} parts match CAD sizes and positions within 0.001 mm\n"
    ))
}

type Corners = [[f64; 3]; 2];

fn grow(corners: &mut Corners, point: [f64; 3]) {
    for (i, v) in point.into_iter().enumerate() {
        corners[0][i] = corners[0][i].min(v);
        corners[1][i] = corners[1][i].max(v);
    }
}

fn extent([lo, hi]: Corners) -> [f64; 3] {
    [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]
}

/// Size of a part along its own axes, then its corners as it stands in the model, all in CAD millimetres. glTF is Y-up, CAD is Z-up: (x, -z, y).
fn node_bounds(node: &gltf::Node<'_>, blob: &[u8]) -> Result<[[f64; 3]; 3]> {
    let (_, _, s) = node.transform().decomposed();
    let ok = matches!(node.transform(), Transform::Decomposed { .. })
        // A turned part comes out of Blender with rounding in its scale.
        && s[1..].iter().all(|v| (v / s[0] - 1.0).abs() < 1e-6)
        && node.children().next().is_none();
    ensure!(ok, "unsupported transform or children");
    let m = node.transform().matrix().map(|c| c.map(f64::from));
    let scale = 1000.0 * f64::from(s[0]);
    let empty = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    let (mut own, mut placed) = (empty, empty);
    for prim in node.mesh().context("missing mesh")?.primitives() {
        let pos = prim
            .reader(|_| Some(blob))
            .read_positions()
            .context("missing POSITION")?;
        for p in pos {
            let p = p.map(f64::from);
            ensure!(p.iter().all(|v| v.is_finite()), "non-finite vertex");
            let c = |i| 1000.0 * (m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + m[3][i]);
            grow(&mut own, [scale * p[0], -scale * p[2], scale * p[1]]);
            grow(&mut placed, [c(0), -c(2), c(1)]);
        }
    }
    ensure!(own[0][0].is_finite(), "no vertices");
    Ok([extent(own), placed[0], placed[1]])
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
        let mut json = serde_json::to_vec(&serde_json::json!({
            "asset": { "version": "2.0" },
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC3",
                "min": [0.0, 0.0, -0.002], "max": [0.010, 0.003, 0.0] }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "nodes": [{ "name": "part_000", "mesh": 0 }]
        }))
        .unwrap();
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        let total = (12 + 8 + json.len() + 8 + bin.len()) as u32;
        let mut glb = Vec::with_capacity(total as usize);
        glb.extend_from_slice(b"glTF");
        glb.extend_from_slice(&2u32.to_le_bytes());
        glb.extend_from_slice(&total.to_le_bytes());
        glb.extend_from_slice(&(json.len() as u32).to_le_bytes());
        glb.extend_from_slice(b"JSON");
        glb.extend_from_slice(&json);
        glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        glb.extend_from_slice(b"BIN\0");
        glb.extend_from_slice(&bin);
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
    fn rejects_truncated_glb() {
        assert!(
            load_glb(b"glTF\x02\x00\x00\x00\x04\x00\x00\x00")
                .unwrap_err()
                .to_string()
                .contains("length")
        );
    }
}
