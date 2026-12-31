//! Named triangle meshes in a GLB, in millimetres with z up: the input of
//! `cargo run --release -p assembly-guide -- <product>` and what goes to and from Blender.
use crate::M;
use anyhow::{Context, Result, ensure};
use gltf::binary::{Glb, Header};
use indexmap::IndexMap;
use serde_json::json;
use std::{fs, path::Path};

#[derive(Clone, Default)]
pub struct Mesh {
    pub points: Vec<[f64; 3]>,
    pub faces: Vec<[u32; 3]>,
}
pub type Meshes = IndexMap<String, Mesh>;

impl From<&M> for Mesh {
    fn from(q: &M) -> Self {
        let (v, stride, t) = q.to_mesh_f32();
        let point = |p: &[f32]| [p[0], p[1], p[2]].map(f64::from);
        Self {
            points: v.chunks_exact(stride).map(point).collect(),
            faces: t.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect(),
        }
    }
}
impl Mesh {
    /// Several meshes as one.
    pub fn joined(meshes: impl IntoIterator<Item = Self>) -> Self {
        let mut all = Self::default();
        for q in meshes {
            let first = all.points.len() as u32;
            all.points.extend(q.points);
            all.faces
                .extend(q.faces.iter().map(|f| f.map(|i| i + first)));
        }
        all
    }
    pub fn bounds(&self) -> [[f64; 3]; 2] {
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &self.points {
            for k in 0..3 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
        [low, high]
    }
    /// In single precision like the points of a file. The last digit shows in the drawings.
    pub fn centre(&self) -> [f64; 3] {
        let [low, high] = self.bounds().map(|p| p.map(|v| v as f32));
        [0, 1, 2].map(|k| ((low[k] + high[k]) / 2.) as f64)
    }
    /// Joins equal corners, which STL and the artwork of KiCad repeat for each triangle.
    pub fn weld(&self) -> Self {
        let order = |a: &[f64; 3], b: &[f64; 3]| a.partial_cmp(b).unwrap();
        let mut points = self.points.clone();
        points.sort_by(order);
        points.dedup();
        let find = |i: u32| points.binary_search_by(|p| order(p, &self.points[i as usize]));
        let faces = self
            .faces
            .iter()
            .map(|f| f.map(|i| find(i).unwrap() as u32));
        Self {
            faces: faces.collect(),
            points,
        }
    }
    pub fn shift(&mut self, by: [f64; 3]) {
        for p in &mut self.points {
            for k in 0..3 {
                p[k] += by[k]
            }
        }
    }
}

pub fn write(path: &Path, parts: &Meshes) -> Result<()> {
    let mut bin: Vec<u8> = vec![];
    let (mut nodes, mut meshes, mut views, mut accessors) = (vec![], vec![], vec![], vec![]);
    for (i, (name, mesh)) in parts.iter().enumerate() {
        ensure!(!mesh.faces.is_empty(), "{name} is empty");
        let start = bin.len();
        for v in mesh.points.as_flattened() {
            bin.extend((*v as f32).to_le_bytes())
        }
        let middle = bin.len();
        for k in mesh.faces.as_flattened() {
            bin.extend(k.to_le_bytes())
        }
        let [min, max] = mesh.bounds().map(|p| p.map(|v| v as f32));
        views.push(json!({"buffer": 0, "byteOffset": start, "byteLength": middle - start}));
        views.push(json!({"buffer": 0, "byteOffset": middle, "byteLength": bin.len() - middle}));
        accessors.push(
            json!({"bufferView": 2 * i, "componentType": 5126, "type": "VEC3",
            "count": mesh.points.len(), "min": min, "max": max}),
        );
        accessors.push(
            json!({"bufferView": 2 * i + 1, "componentType": 5125, "type": "SCALAR",
            "count": 3 * mesh.faces.len()}),
        );
        nodes.push(json!({"name": name, "mesh": i}));
        meshes.push(
            json!({"primitives": [{"attributes": {"POSITION": 2 * i}, "indices": 2 * i + 1}]}),
        );
    }
    let text = json!({
        "asset": {"version": "2.0"}, "scene": 0,
        "scenes": [{"nodes": (0..nodes.len()).collect::<Vec<_>>()}],
        "nodes": nodes, "meshes": meshes, "accessors": accessors, "bufferViews": views,
        "buffers": [{"byteLength": bin.len()}],
    });
    let header = Header {
        magic: *b"glTF",
        version: 2,
        length: 0,
    }; // to_vec counts itself
    let json = serde_json::to_vec(&text)?.into();
    fs::create_dir_all(path.parent().context("No folder")?)?;
    fs::write(
        path,
        Glb {
            header,
            json,
            bin: Some(bin.into()),
        }
        .to_vec()?,
    )
    .with_context(|| path.display().to_string())
}

pub fn read(path: &Path) -> Result<Meshes> {
    let doc = gltf::Gltf::open(path).with_context(|| path.display().to_string())?;
    let blob = doc.blob.as_deref();
    let mut parts = Meshes::new();
    for node in doc.nodes() {
        let name = node.name().context("A part has no name")?;
        let mesh = node.mesh().with_context(|| format!("{name} has no mesh"))?;
        let primitive = mesh.primitives().next().context("Empty mesh")?;
        let reader = primitive.reader(|_| blob);
        let points = reader.read_positions().context("No points")?;
        let corners = reader.read_indices().context("No triangles")?;
        let corners: Vec<_> = corners.into_u32().collect();
        let mesh = Mesh {
            points: points.map(|p| p.map(f64::from)).collect(),
            faces: corners
                .chunks_exact(3)
                .map(|f| [f[0], f[1], f[2]])
                .collect(),
        };
        parts.insert(name.into(), mesh);
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_solid_through_a_file_and_joins_its_corners() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("new/part.glb");
        let cube = Mesh::from(&crate::block(0., 1., 0., 2., 0., 3.));
        write(&path, &[("Cube".to_string(), cube.clone())].into()).unwrap();
        let back = &read(&path).unwrap()["Cube"];
        assert_eq!((&back.points, &back.faces), (&cube.points, &cube.faces));

        let corners = cube.faces.as_flattened();
        let loose = Mesh {
            points: corners.iter().map(|&i| cube.points[i as usize]).collect(),
            faces: (0..12).map(|i| [3 * i, 3 * i + 1, 3 * i + 2]).collect(),
        };
        let joined = loose.weld();
        assert_eq!(joined.points.len(), 8);
        let volume = crate::solid(&joined.points, &joined.faces).volume();
        assert!((volume - 6.).abs() < 1e-9);
    }
}
