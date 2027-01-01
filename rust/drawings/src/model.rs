//! The parts of a product, and what can be measured on them: sizes, cuts along an axis, and the arcs in their outlines.
use anyhow::{Context, Result, ensure};
use axiolid_core::Point3;
use axiolid_mesh::TriMesh;
use std::{collections::HashMap, path::Path, sync::Arc as Shared};

pub type P2 = [f64; 2];
pub type P3 = [f64; 3];

pub struct Part {
    pub name: String,
    pub points: Vec<P3>,
    corners: Vec<u32>,
    pub mesh: TriMesh,
}
impl Part {
    pub fn new(name: String, points: Vec<P3>, corners: Vec<u32>) -> Self {
        let mesh = TriMesh::new(
            points
                .iter()
                .map(|p| Point3::new(p[0], p[1], p[2]))
                .collect(),
            corners.clone(),
        );
        Self {
            name,
            points,
            corners,
            mesh,
        }
    }
}

/// The smallest box round some points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span<const N: usize> {
    pub low: [f64; N],
    pub high: [f64; N],
}

impl<const N: usize> Span<N> {
    pub fn of(points: impl IntoIterator<Item = [f64; N]>) -> Self {
        let none = Self {
            low: [f64::INFINITY; N],
            high: [f64::NEG_INFINITY; N],
        };
        points
            .into_iter()
            .fold(none, |b, p| b.with(&Self { low: p, high: p }))
    }
    pub fn with(&self, other: &Self) -> Self {
        let pick = |f: fn(f64, f64) -> f64, a: [f64; N], b: [f64; N]| {
            std::array::from_fn(|i| f(a[i], b[i]))
        };
        Self {
            low: pick(f64::min, self.low, other.low),
            high: pick(f64::max, self.high, other.high),
        }
    }
    pub fn size(&self) -> [f64; N] {
        std::array::from_fn(|i| self.high[i] - self.low[i])
    }
    pub fn middle(&self) -> [f64; N] {
        std::array::from_fn(|i| (self.high[i] + self.low[i]) / 2.)
    }
    pub fn grown(&self, by: f64) -> Self {
        Self {
            low: self.low.map(|v| v - by),
            high: self.high.map(|v| v + by),
        }
    }
    pub fn holds(&self, p: [f64; N]) -> bool {
        (0..N).all(|i| self.low[i] <= p[i] && p[i] <= self.high[i])
    }
    pub fn meets(&self, other: &Self) -> bool {
        (0..N).all(|i| self.low[i] <= other.high[i] && other.low[i] <= self.high[i])
    }
}

/// Whether a name is like a pattern: `*` stands for any text, and a leading `?` for one letter.
pub fn matches(pattern: &str, name: &str) -> bool {
    if let (Some(pattern), Some(rest)) = (pattern.strip_prefix('?'), name.get(1..)) {
        return matches(pattern, rest);
    }
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, tail)) => {
            name.starts_with(head)
                && (head.len()..=name.len())
                    .filter(|&i| name.is_char_boundary(i))
                    .any(|i| matches(tail, &name[i..]))
        }
    }
}

/// How far above the lowest place a point still belongs to that face.
const EVEN: f64 = 0.007;

pub struct Model {
    pub parts: Vec<Shared<Part>>,
}

/// The face on the desk is not quite even in the files, by some thousandths of a mm. Its edges would be lost.
fn even(points: Vec<P3>, corners: &[u32]) -> Vec<P3> {
    let low = Span::of(points.iter().copied()).low[2];
    let faces = || {
        corners
            .as_chunks::<3>()
            .0
            .iter()
            .map(|f| [0, 1, 2].map(|k| f[k] as usize))
    };
    let mut out = points.clone();
    for f in faces() {
        let size = Span::of(f.map(|k| points[k])).size();
        if size[0].max(size[1]) > 5. && f.iter().all(|&k| points[k][2] - low < EVEN) {
            f.iter().for_each(|&k| out[k][2] = low);
        }
    }
    let flat = |f: [usize; 3]| {
        let [a, b, c] = f.map(|k| out[k]);
        let (u, v) = (
            [0, 1, 2].map(|i| b[i] - a[i]),
            [0, 1, 2].map(|i| c[i] - a[i]),
        );
        (0..3).all(|i| {
            (u[(i + 1) % 3] * v[(i + 2) % 3] - u[(i + 2) % 3] * v[(i + 1) % 3]).abs() < 1e-8
        })
    };
    if faces().any(flat) { points } else { out }
}

impl Model {
    /// Some parts, turned by so many degrees round the x axis.
    pub fn turned(&self, names: &[&str], degrees: f64) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        let turn = |p: &P3| [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        let parts = self.pick(names).into_iter().map(|p| {
            Shared::new(Part::new(
                p.name.clone(),
                p.points.iter().map(turn).collect(),
                p.corners.clone(),
            ))
        });
        Self {
            parts: parts.collect(),
        }
    }

    /// All parts, with some of them higher by so much.
    pub fn raised(&self, names: &[&str], by: f64) -> Self {
        let up: Vec<&str> = self.pick(names).iter().map(|p| &p.name[..]).collect();
        let parts = self.parts.iter().map(|p| {
            if !up.contains(&&p.name[..]) {
                return p.clone();
            }
            Shared::new(Part::new(
                p.name.clone(),
                p.points.iter().map(|q| [q[0], q[1], q[2] + by]).collect(),
                p.corners.clone(),
            ))
        });
        Self {
            parts: parts.collect(),
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        let glb = gltf::Gltf::open(path).with_context(|| path.display().to_string())?;
        let blob = glb.blob.as_deref().context("The GLB has no data")?;
        let mut parts = Vec::new();
        for node in glb.nodes() {
            let Some(mesh) = node.mesh() else { continue };
            let name = node.name().context("A part has no name")?.to_string();
            let (mut points, mut corners, mut seen) =
                (Vec::<P3>::new(), Vec::new(), HashMap::new());
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|_| Some(blob));
                let index: Vec<u32> = (reader.read_positions().context("No points")?)
                    .map(|p| {
                        let p = p.map(f64::from);
                        *seen
                            .entry(p.map(|v| (v * 1e4).round() as i64))
                            .or_insert_with(|| {
                                points.push(p);
                                points.len() as u32 - 1
                            })
                    })
                    .collect();
                let all: Vec<u32> = reader
                    .read_indices()
                    .context("No triangles")?
                    .into_u32()
                    .map(|i| index[i as usize])
                    .collect();
                let solid = |f: &&[u32; 3]| f[0] != f[1] && f[1] != f[2] && f[2] != f[0];
                corners.extend(all.as_chunks::<3>().0.iter().filter(solid).flatten());
            }
            let points = even(points, &corners);
            parts.push(Shared::new(Part::new(name, points, corners)));
        }
        Ok(Self { parts })
    }

    /// The parts under other names. Those without one are left out.
    pub fn renamed(self, name: impl Fn(&str) -> Option<String>) -> Self {
        let parts = self.parts.into_iter().filter_map(|mut p| {
            let new = name(&p.name)?;
            Shared::get_mut(&mut p)?.name = new;
            Some(p)
        });
        Self {
            parts: parts.collect(),
        }
    }

    pub fn pick(&self, names: &[&str]) -> Vec<&Shared<Part>> {
        self.parts
            .iter()
            .filter(|p| names.iter().any(|n| matches(n, &p.name)))
            .collect()
    }

    pub fn span(&self, names: &[&str]) -> Result<Span<3>> {
        let list = self.pick(names);
        ensure!(!list.is_empty(), "nothing like {names:?}");
        Ok(Span::of(list.iter().flat_map(|p| p.points.iter().copied())))
    }

    /// The outline of an opening in a part, in a cut across an axis, round a place.
    pub fn opening(&self, name: &str, axis: usize, at: f64, place: P2) -> Result<Loop> {
        let all = self.cut(&[name], axis, at)?;
        crate::figure::around(&all, place)
            .cloned()
            .with_context(|| format!("no opening in {name} at {place:.2?}"))
    }

    /// The outlines of some parts where a plane across an axis cuts them. See [`crate::view::cut`].
    pub fn cut(&self, names: &[&str], axis: usize, at: f64) -> Result<Vec<Loop>> {
        let list = self.pick(names);
        ensure!(!list.is_empty(), "nothing like {names:?}");
        crate::view::cut(&list, axis, at)
    }
}

/// A closed outline in a cut: its points along the two other axes, in the order x, y, z.
#[derive(Clone, Debug)]
pub struct Loop {
    pub part: String,
    pub points: Vec<P2>,
}

#[derive(Clone, Copy, Debug)]
pub struct Arc {
    pub radius: f64,
    /// Half way along it.
    pub on: P2,
}

fn circle([a, b, c]: [P2; 3]) -> Option<(P2, f64)> {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
    let d = 2. * (u[0] * v[1] - u[1] * v[0]);
    if d.abs() < 1e-9 {
        return None;
    }
    let (p, q) = (u[0].hypot(u[1]).powi(2), v[0].hypot(v[1]).powi(2));
    let m = [(v[1] * p - u[1] * q) / d, (u[0] * q - v[0] * p) / d];
    Some(([a[0] + m[0], a[1] + m[1]], m[0].hypot(m[1])))
}

impl Loop {
    pub fn span(&self) -> Span<2> {
        Span::of(self.points.iter().copied())
    }

    pub fn holds(&self, [x, y]: P2) -> bool {
        let n = self.points.len();
        let over = |i: usize| {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        };
        (0..n).filter(|&i| over(i)).count() % 2 == 1
    }

    /// The round pieces: at least four points in a row at the same distance from one middle.
    pub fn arcs(&self) -> Vec<Arc> {
        let n = self.points.len();
        let at = |i: usize| self.points[i % n];
        // A corner is no arc.
        let bend = |i: usize| {
            let way = |i: usize| (at(i + 1)[1] - at(i)[1]).atan2(at(i + 1)[0] - at(i)[0]);
            let d = (way(i + 1) - way(i)).abs();
            d.min(std::f64::consts::TAU - d) < 0.7
        };
        let fit =
            |i: usize| circle([at(i), at(i + 1), at(i + 2)]).filter(|(_, r)| *r < 200. && bend(i));
        let same = |i: usize, j: usize| match (fit(i), fit(j)) {
            (Some((a, r)), Some((b, s))) => {
                let near = 0.012 + 0.012 * r;
                (r - s).abs() < near && (a[0] - b[0]).hypot(a[1] - b[1]) < 1.5 * near
            }
            _ => false,
        };
        if n < 5 {
            return Vec::new();
        }
        // Start where one ends.
        let start = (0..n).find(|&i| !same(i + n - 1, i)).unwrap_or(0);
        let (mut out, mut i) = (Vec::new(), start);
        while i < start + n {
            let mut end = i;
            while end + 1 < start + n && same(i, end + 1) {
                end += 1;
            }
            if end > i {
                let (from, to, on) = (at(i), at(end + 2), at((i + end + 2) / 2));
                let (_, radius) = circle([from, on, to])
                    .filter(|_| from != to)
                    .or_else(|| fit(i))
                    .unwrap();
                out.push(Arc { radius, on });
                i = end + 1;
            }
            i += 1;
        }
        out
    }
}

/// Where the outlines cross a line along `axis` that stands at a place on the other axis.
pub fn crossings<'a>(all: impl IntoIterator<Item = &'a Loop>, axis: usize, at: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for l in all {
        for (i, a) in l.points.iter().enumerate() {
            let b = l.points[(i + 1) % l.points.len()];
            if (a[1 - axis] > at) != (b[1 - axis] > at) {
                out.push(
                    a[axis]
                        + (at - a[1 - axis]) / (b[1 - axis] - a[1 - axis]) * (b[axis] - a[axis]),
                );
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}
