//! Mesh interference test for illustrated paths. Each edge is tested against
//! a spatial index of the other mesh, in its own coordinates.
use super::motion::Track;
use super::*;
use rstar::{
    AABB, RTree,
    primitives::{GeomWithData, Rectangle},
};
pub(super) type Tri = [V3; 3];
pub(super) type Tree = RTree<GeomWithData<Rectangle<V3>, Tri>>;

pub(super) fn extent(tri: Tri) -> AABB<V3> {
    let (low, high) = bounds(&tri);
    AABB::from_corners(low, high)
}

// Möller–Trumbore. Tangent faces, shared edges and end contacts are allowed.
fn cuts([a, b, c]: Tri, [u, v, w]: Tri) -> bool {
    // A triangle that just ends on the other plane touches it. Reject
    // only a crossing, using a micron to absorb GLB float rounding.
    for ([x, y, z], tri) in [([u, v, w], [a, b, c]), ([a, b, c], [u, v, w])] {
        let n = cross(sub(y, x), sub(z, x));
        let tolerance = 0.001 * dot(n, n).sqrt();
        let d = tri.map(|q| dot(n, sub(q, x)));
        if d.iter().all(|&v| v >= -tolerance) || d.iter().all(|&v| v <= tolerance) {
            return false;
        }
    }
    let e = sub(v, u);
    let f = sub(w, u);
    for (p, q) in [(a, b), (b, c), (c, a)] {
        let dir = sub(q, p);
        let h = cross(dir, f);
        let det = dot(e, h);
        if det.abs() < 1e-12 {
            continue;
        }
        let s = sub(p, u);
        let x = dot(s, h) / det;
        if !(0.0..1.).contains(&x) {
            continue;
        }
        let k = cross(s, e);
        let y = dot(dir, k) / det;
        if y < 0. || x + y > 1. {
            continue;
        }
        let t = dot(f, k) / det;
        if t > 1e-6 && t < 1. - 1e-6 {
            return true;
        }
    }
    false
}

pub(super) fn index(p: &Part) -> Tree {
    Tree::bulk_load(
        p.faces
            .iter()
            .map(|f| {
                let tri = f.map(|i| p.points[i]);
                GeomWithData::new(Rectangle::from_aabb(extent(tri)), tri)
            })
            .collect(),
    )
}

fn relative(p: V3, moving: Option<&Track>, still: Option<&Track>, t: f64) -> V3 {
    let p = moving.map_or(p, |m| m.point(p, t));
    let Some(f) = still else {
        return p;
    };
    let [_, angle, x, y, z] = f.at(t);
    turned(sub(p, [x, y, z]), (f.pivot, f.axis, -angle))
}

fn interference(
    p: &Part,
    other: &Part,
    path: Option<&Track>,
    fixed: Option<&Track>,
    tree: &Tree,
    t: f64,
) -> f64 {
    let origin = relative([0.; 3], path, fixed, t);
    let [x, y, z] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
        .map(|v| sub(relative(v, path, fixed, t), origin));
    let vertices: Vec<_> = p
        .points
        .iter()
        .map(|&[a, b, c]| add(origin, add(mul(x, a), add(mul(y, b), mul(z, c)))))
        .collect();
    let (lo, hi) = bounds(&vertices);
    let (a, b) = bounds(&other.points);
    if (0..3).any(|i| hi[i] < a[i] + 1e-6 || lo[i] > b[i] - 1e-6) {
        return 0.;
    }
    if p.faces.iter().any(|face| {
        let tri = face.map(|i| vertices[i]);
        tree.locate_in_envelope_intersecting(&extent(tri))
            .any(|o| cuts(tri, o.data) || cuts(o.data, tri))
    }) {
        super::volume::volume(&vertices, &p.faces, tree)
    } else {
        0.
    }
}

pub fn validate(f: &Figure, actors: &[(&Part, Option<&Track>)]) -> Result<()> {
    let mut indices = HashMap::new();
    let mut issues = vec![];
    for (i, &(p, a)) in actors.iter().enumerate() {
        for &(q, b) in &actors[..i] {
            if a.map(|m| m.keys.len()).unwrap_or(1) == 1
                && b.map(|m| m.keys.len()).unwrap_or(1) == 1
            {
                continue;
            }
            if matches!((a,b),(Some(x),Some(y)) if std::ptr::eq(x,y)) {
                continue;
            }
            let mut times = vec![0., 1.];
            for m in [a, b].into_iter().flatten() {
                times.extend(m.keys.iter().map(|k| k[0]));
            }
            times.sort_by(f64::total_cmp);
            times.dedup();
            let (small, large, s, l) = if p.points.len() < q.points.len() {
                (p, q, a, b)
            } else {
                (q, p, b, a)
            };
            let tree = indices.entry(&large.name).or_insert_with(|| index(large));
            let limit = f
                .contact
                .iter()
                .find(|(x, y, _)| {
                    (matches(x, &p.name) && matches(y, &q.name))
                        || (matches(y, &p.name) && matches(x, &q.name))
                })
                .map_or(0., |v| v.2);
            let mut worst = 0.0_f64;
            let mut where_ = 0.;
            for seg in times.windows(2) {
                let span = |m: Option<&Track>, shape: &Part| {
                    let Some(m) = m else {
                        return 0.;
                    };
                    let k = m.at(seg[0]);
                    let j = m.at(seg[1]);
                    let r = shape
                        .points
                        .iter()
                        .map(|&p| {
                            let d = cross(sub(p, m.pivot), m.axis);
                            dot(d, d)
                        })
                        .fold(0., f64::max)
                        .sqrt();
                    r * (k[1] - j[1]).to_radians().abs()
                        + (2..5).map(|i| (j[i] - k[i]).abs()).sum::<f64>()
                };
                let n = ((span(a, p) + span(b, q)) / 0.2).ceil() as usize;
                if n == 0 {
                    continue;
                }
                for j in 0..=n {
                    let t = seg[0] + (seg[1] - seg[0]) * j as f64 / n as f64;
                    let v = interference(small, large, s, l, tree, t);
                    if v > worst {
                        worst = v;
                        where_ = t;
                    }
                }
            }
            // Single-precision GLB can leave sub-micron overlap at a common plane.
            if worst > 1e-6 {
                let msg = format!(
                    "{} / {} at {:.3}: {:.6} mm³ (limit {:.4})",
                    p.name, q.name, where_, worst, limit
                );
                if worst > limit {
                    issues.push(msg)
                } else {
                    println!("{}: {msg}", f.name);
                }
            }
        }
    }
    ensure!(issues.is_empty(), "{}: {}", f.name, issues.join(", "));
    Ok(())
}
