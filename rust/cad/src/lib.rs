//! Shapes, files and KiCad artwork shared by all products. The first build of manifold3d fetches and
//! compiles the C++ library Manifold, which needs Git, CMake and a C++ compiler. The website does not use it.
pub mod bought;
pub mod cell;
pub mod glb;
pub mod knob;
pub mod leaded;
pub mod stabiliser;
pub mod sweep;
pub mod switch;
pub mod tools;
pub mod walls;
use anyhow::{Context, Result};
pub use manifold3d::{
    CrossSection as C, JoinType, Manifold as M, triangulation::triangulate_polygons,
};
pub use pcb_check::{Board, PAGE_ORIGIN, Pad, Part, SPLIT_ORIGIN};
use std::{fs::File, path::Path};
use stl_io::{Normal, Triangle, Vertex};
pub type Parts = indexmap::IndexMap<String, M>;

pub fn linspace(a: f64, b: f64, n: usize) -> impl DoubleEndedIterator<Item = f64> + Clone {
    let step = (b - a) / (n - 1) as f64;
    (0..n).map(move |i| if i == n - 1 { b } else { a + i as f64 * step })
}
pub fn union(parts: &[M]) -> M {
    M::batch_union(parts)
}
/// Grows an outline with round corners, or shrinks it. `sides` make a full circle, 0 by its size.
pub fn offset(a: &C, by: f64, sides: i32) -> C {
    a.offset(by, JoinType::Round, 2., sides)
}
pub fn rect(w: f64, d: f64, x: f64, y: f64, r: f64) -> C {
    let a = C::square(w - 2. * r, d - 2. * r, true);
    let a = if r > 0. { offset(&a, r, 48) } else { a };
    a.translate(x, y)
}
/// The points of a rounded rectangle, nine to a corner. Radii: right rear, left rear, left front, right front.
pub fn rr(x0: f64, x1: f64, y0: f64, y1: f64, r: [f64; 4]) -> Vec<[f64; 2]> {
    let corners = [
        (r[0], x1 - r[0], y1 - r[0], 0.),
        (r[1], x0 + r[1], y1 - r[1], 90.),
        (r[2], x0 + r[2], y0 + r[2], 180.),
        (r[3], x1 - r[3], y0 + r[3], 270.),
    ];
    let points = corners.into_iter().flat_map(|(r, cx, cy, t)| {
        (0..9).map(move |i| {
            let a = f64::to_radians(t + 90. * i as f64 / 8.);
            [cx + r * a.cos(), cy + r * a.sin()]
        })
    });
    points.collect()
}
/// Hulls each successive pair of (outline, z) rings.
pub fn loft<P: AsRef<[[f64; 2]]>>(rings: &[(P, f64)]) -> M {
    let hulls: Vec<_> = rings
        .windows(2)
        .map(|pair| {
            let points: Vec<_> = pair
                .iter()
                .flat_map(|(p, z)| p.as_ref().iter().map(|&[x, y]| [x, y, *z]))
                .collect();
            M::hull_pts(&points)
        })
        .collect();
    union(&hulls)
}
static EXACT: std::sync::OnceLock<()> = std::sync::OnceLock::new();
/// From now on [`Shape::light`] changes nothing, so that sizes can be measured.
pub fn keep_exact() {
    EXACT.get_or_init(|| ());
}
pub fn exact() -> bool {
    EXACT.get().is_some()
}
/// Working on a solid step by step.
pub trait Shape {
    fn add(&mut self, q: &M);
    fn cut(&mut self, q: &M);
    /// With fewer faces, off by at most so many mm, for pictures.
    fn light(&self, off: f64) -> M;
}
impl Shape for M {
    fn add(&mut self, q: &M) {
        *self = &*self + q
    }
    fn cut(&mut self, q: &M) {
        *self = &*self - q
    }
    fn light(&self, off: f64) -> M {
        if exact() {
            self.clone()
        } else {
            self.simplify(off)
        }
    }
}
pub fn prism(section: &C, from: f64, to: f64) -> M {
    M::extrude(section, to - from).translate(0., 0., from)
}
pub fn block(x: f64, end: f64, y: f64, rear: f64, z: f64, top: f64) -> M {
    M::cube(end - x, rear - y, top - z, false).translate(x, y, z)
}
pub fn rod(x: f64, y: f64, d: f64, z: f64, top: f64) -> M {
    M::cylinder(top - z, d / 2., d / 2., 72, false).translate(x, y, z)
}
/// An outline in x and z, from y to `end`.
pub fn along_y(p: &[[f64; 2]], y: f64, end: f64) -> M {
    prism(&C::from_simple_polygon(p), -end, -y).rotate(90., 0., 0.)
}
/// A `w` by `h` opening with corners of radius r round x and z, from y to `end`.
pub fn port(x: f64, z: f64, w: f64, h: f64, y: f64, end: f64, r: f64) -> M {
    prism(&rect(w, h, x, z, r), -end, -y).rotate(90., 0., 0.)
}
pub fn solid(vertices: &[[f64; 3]], faces: &[[u32; 3]]) -> M {
    let v: Vec<_> = vertices.iter().flatten().map(|&x| x as f32).collect();
    M::from_mesh_f32(&v, 3, faces.as_flattened()).expect("Invalid solid")
}
/// The side faces between `rings` closed rings of `n` points that follow each other.
pub fn sides(n: usize, rings: usize) -> impl Iterator<Item = [u32; 3]> {
    (0..rings - 1).flat_map(move |j| {
        (0..n).flat_map(move |i| {
            let (a, b) = (j * n + i, j * n + (i + 1) % n);
            [[a, b, b + n], [a, b + n, a + n]].map(|f| f.map(|k| k as u32))
        })
    })
}
pub const TOUCH: f64 = 1e-4; // mm³
pub fn overlap(a: &M, b: &M) -> f64 {
    match (a.bounding_box(), b.bounding_box()) {
        (Some(x), Some(y)) if x.overlaps_box(&y) => (a ^ b).volume(),
        _ => 0.,
    }
}

pub fn write(path: impl AsRef<Path>, s: &M) -> Result<()> {
    s.status().map_err(|e| anyhow::anyhow!("{e:?}"))?;

    let (v, stride, t) = s.to_mesh_f32();
    let triangles = t.chunks_exact(3).map(|f| {
        let [a, b, c] = std::array::from_fn(|i| {
            glam::Vec3::from_slice(&v[f[i] as usize * stride..]).as_dvec3()
        });
        let normal = (b - a).cross(c - b).normalize();
        Triangle {
            normal: Normal::new(normal.as_vec3().to_array()),
            vertices: [a, b, c].map(|p| Vertex::new(p.as_vec3().to_array())),
        }
    });
    let mut out = std::io::BufWriter::new(File::create(path)?);
    stl_io::write_stl(&mut out, triangles)?;
    Ok(std::io::Write::flush(&mut out)?)
}
pub fn read(path: impl AsRef<Path>) -> Result<M> {
    let path = path.as_ref();
    let m = stl_io::read_stl(&mut std::io::BufReader::new(
        File::open(path).with_context(|| path.display().to_string())?,
    ))?;
    let points = m.vertices.iter().map(|p| p.0.map(f64::from)).collect();
    let faces = m
        .faces
        .iter()
        .map(|f| f.vertices.map(|i| i as u32))
        .collect();
    let m = glb::Mesh { points, faces }.weld();
    let v: Vec<_> = m.points.as_flattened().iter().map(|&x| x as f32).collect();
    M::from_mesh_f32(&v, 3, m.faces.as_flattened())
        .map_err(|e| anyhow::anyhow!("{}: {e:?}", path.display()))
}

pub trait Place {
    fn place(&self, q: M) -> M;
}
impl Place for Part {
    fn place(&self, q: M) -> M {
        q.rotate(0., 0., self.turn).translate(self.x, self.y, 0.)
    }
}

pub trait BoardSolid {
    fn solid(&self, z: f64) -> M {
        self.drilled(z, 72)
    }
    /// The same with `sides` to each hole.
    fn drilled(&self, z: f64, sides: i32) -> M;
}
impl BoardSolid for Board {
    fn drilled(&self, z: f64, sides: i32) -> M {
        let outline = |edge: &[[f64; 2]]| {
            let plan = C::from_simple_polygon(edge);
            if plan.is_empty() {
                C::from_simple_polygon(&edge.iter().copied().rev().collect::<Vec<_>>())
            } else {
                plan
            }
        };
        let mut plan = outline(&self.edge);
        for opening in &self.cutouts {
            plan = &plan - &outline(opening);
        }
        for pad in self.parts.values().flat_map(|p| &p.pads) {
            let Some(&w) = pad.drill.first() else {
                continue;
            };
            let d = pad.drill.get(1).copied().unwrap_or(w);
            let r = w.min(d) / 2.;
            let end = C::circle(r, sides).translate(r - w / 2., r - d / 2.);
            let hole = if w == d {
                end
            } else {
                (&end + &end.rotate(180.)).hull()
            };
            plan = &plan - &hole.rotate(pad.turn).translate(pad.x, pad.y);
        }
        prism(&plan, z, z + self.thickness)
    }
}

/// Outward faces of a KiCad layer ("silkscreen" or "tracks") just off a board whose lower side
/// is at z, front first and then back.
pub fn artwork(board: &Board, z: f64, layer: &str) -> Result<[glb::Mesh; 2]> {
    let include = format!("--include-{layer}");
    let command = [
        "pcb",
        "export",
        "stl",
        "--no-components",
        "--no-board-body",
        &include,
        "-f",
    ];
    let folder = tempfile::tempdir()?;
    let file = folder.path().join("artwork.stl");
    pcb_check::kicad(&command, &board.path, &file)?;
    let text = std::fs::read_to_string(&file)?;
    let mut points: Vec<[f64; 3]> = vec![];
    for line in text.lines() {
        if let Some(line) = line.trim().strip_prefix("vertex ") {
            let mut v = line.split_whitespace().map(str::parse);
            let mut next = || v.next().context("Short vertex");
            points.push([next()??, next()??, next()??]);
        }
    }
    let mut facets: Vec<[[f64; 3]; 3]> =
        points.chunks_exact(3).map(|f| [f[0], f[1], f[2]]).collect();
    let tracks = layer == "tracks";
    if tracks {
        // KiCad exports the tracks as solids. Leave out the walls and inner faces of the copper.
        let height = points.iter().map(|p| p[2]);
        let (low, high) = (
            height.clone().fold(f64::MAX, f64::min),
            height.fold(f64::MIN, f64::max),
        );
        facets.retain(|f| f.iter().all(|p| p[2] == low) || f.iter().all(|p| p[2] == high));
    }
    let relief = if tracks { 0.01 } else { 0.02 };
    let [ox, oy] = board.origin;
    let face = |front: bool, z: f64| {
        let some = facets
            .iter()
            .filter(|f| (f[0][2] > board.thickness / 2.) == front);
        let points: Vec<_> = some.flatten().map(|p| [p[0] - ox, p[1] + oy, z]).collect();
        let faces = (0..points.len() as u32 / 3)
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect();
        glb::Mesh { points, faces }
    };
    Ok([
        face(true, z + board.thickness + relief),
        face(false, z - relief),
    ])
}
