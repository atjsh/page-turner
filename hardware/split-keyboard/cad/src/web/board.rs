//! The shared board of the website model with its parts.
use super::{Pieces, Scene, to_solid};
use crate::case::shift;
use cad::{glb::Mesh, leaded::between, *};
use glam::{DVec3, dvec3};
use indexmap::{IndexMap, IndexSet};
use keyboard::board;

/// A round body along x in place of a finer one.
fn bar(points: &[[f64; 3]]) -> Mesh {
    let [low, high] = (Mesh {
        points: points.to_vec(),
        faces: vec![],
    })
    .bounds()
    .map(DVec3::from);
    let (mid, half) = ((low + high) / 2., dvec3((high.x - low.x) * 0.5, 0., 0.));
    (&between(mid - half, mid + half, high.y - low.y, 16)).into()
}
/// Keeps strokes and holes of the artwork and drops what is smaller than a pixel on KiCad's facets.
fn flat(mesh: &Mesh, faces: &[[u32; 3]], front: bool, tolerance: f64) -> Mesh {
    let xy = |i: u32| {
        let [x, y, _] = mesh.points[i as usize];
        [x, y]
    };
    let turned = |[a, b, c]: [u32; 3]| if front { [a, b, c] } else { [c, b, a] };
    let triangles: Vec<_> = faces.iter().map(|&f| turned(f).map(xy).to_vec()).collect();
    let loops = C::from_polygons(&triangles)
        .simplify(tolerance)
        .to_polygons();
    let faces_out = triangulate_polygons(&loops, -1.).expect("artwork");
    let z = mesh.points[faces[0][0] as usize][2];
    Mesh {
        points: loops.concat().iter().map(|&[x, y]| [x, y, z]).collect(),
        faces: faces_out.into_iter().map(turned).collect(),
    }
}

impl Scene {
    /// The board of a half with its parts. The leads are cut as in the soldering step.
    pub fn board(&self, group: &str) -> Pieces {
        let mut out: IndexMap<&str, Vec<Mesh>> = IndexMap::new();
        let mut seen = IndexSet::new();
        for name in self.names(&[&format!("{group}/")]) {
            let mut words = name.split('/').skip(1);
            let (part, tag) = (words.next().unwrap(), words.next().unwrap_or(""));
            if ["Wire", "Stub", "End", "SW1"].contains(&part) {
                continue;
            }
            let mut mesh = self.source(&name);
            let [low, high] = mesh.bounds();
            let mut put = |mat, mesh| out.entry(mat).or_default().push(mesh);
            match (part, tag) {
                ("Board", _) => put("Green resist", mesh),
                ("fine", tag) if tag.starts_with("Letters") => put(
                    "Silkscreen",
                    flat(&mesh, &mesh.faces, tag.ends_with("front"), 0.026),
                ),
                ("fine", _) => {
                    // Only the two outer lands show. Keep the square at pin 1.
                    for (front, z) in [(false, low[2]), (true, high[2])] {
                        let on = |f: &&[u32; 3]| f.iter().all(|&i| mesh.points[i as usize][2] == z);
                        let skin: Vec<_> = mesh.faces.iter().filter(on).copied().collect();
                        put("Solder finish", flat(&mesh, &skin, front, 0.05));
                    }
                }
                ("R1" | "R2" | "R3", "Ring") => {
                    let mut faces = mesh.faces.clone();
                    let x =
                        |f: &[u32; 3]| f.map(|i| mesh.points[i as usize][0]).iter().sum::<f64>();
                    faces.sort_by(|a, b| x(a).total_cmp(&x(b)));
                    let bands = match part {
                        "R1" => [
                            "Red band",
                            "Violet band",
                            "Package",
                            "Package",
                            "Brown band",
                        ],
                        "R2" => ["Brown band", "Package", "Package", "Red band", "Brown band"],
                        _ => ["Orange", "Orange", "Package", "Package", "Gold flash"],
                    };
                    for (mat, ring) in bands.into_iter().zip(faces.chunks(faces.len() / 5)) {
                        let points: Vec<_> = ring
                            .iter()
                            .flatten()
                            .map(|&i| mesh.points[i as usize])
                            .collect();
                        put(mat, bar(&points));
                    }
                }
                _ => {
                    let (joint, leads, diode) =
                        (part == "Joint", tag == "Leads", part.starts_with('D'));
                    if leads {
                        for p in &mut mesh.points {
                            p[2] = p[2].max(board::BOTTOM - 0.25)
                        }
                    }
                    let mat = match (part, tag) {
                        _ if joint || leads => "Solder finish",
                        (_, "Ring") if diode => "Package",
                        (_, "Ring") => "Silkscreen",
                        _ => {
                            assert_eq!(tag, "Body", "{name}");
                            seen.insert(part.to_owned());
                            match part {
                                "Q1" | "K1" => "Package",
                                "C1" => "Capacitor sleeve",
                                "C2" | "R3" => "Ceramic",
                                "F1" => "Fuse",
                                "R1" | "R2" => "Metal film",
                                _ if diode => "Glass",
                                _ => panic!("No colour for {name}"),
                            }
                        }
                    };
                    let mesh = if (diode || part.starts_with('R')) && !leads {
                        bar(&mesh.points)
                    } else if part == "F1" || joint || leads {
                        let [low, high] = mesh.bounds();
                        let mut light = Mesh::from(&to_solid(&mesh).simplify(0.06));
                        for p in &mut light.points {
                            *p = [0, 1, 2].map(|k| p[k].clamp(low[k], high[k]))
                        }
                        light
                    } else {
                        mesh
                    };
                    put(mat, mesh);
                }
            }
        }
        let fitted = board::carrier(&self.case(), self.r == 1, shift(self.r)).1;
        assert!(seen.len() == fitted.len() && fitted.keys().all(|k| seen.contains(k)));
        out.into_iter()
            .map(|(mat, q)| (mat, Mesh::joined(q)))
            .collect()
    }
}
