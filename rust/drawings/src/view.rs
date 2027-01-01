//! What is seen of a product from one side, or beyond a cut: the lines, from `axiolid-hidden-lines`, and the cut faces.
use crate::model::{Loop, P2, P3, Part, Span, matches};
use anyhow::{Result, anyhow};
use axiolid_contracts::ExecutionOptions;
use axiolid_core::{Aabb2, Frame3, Point2, Point3, Tolerance, Vec3};
use axiolid_hidden_lines::ScalarHiddenLines;
use axiolid_mesh_hidden_lines_contract::{
    CutLine, CutLineSelection, CutLineSource, EdgeSelection, HiddenLineLimits, HiddenLineMesh,
    HiddenLineRequest, MeshHiddenLines, MeshId, MeshRole, View,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Faces seen along their plane are not quite even in the files, and would be before and behind it by turns. A whole view turns by so
/// many degrees, which moves nothing by more than some thousandths of a mm.
const ASIDE: f64 = 0.0015;
/// Edges that bend more than this many degrees are drawn.
const BEND: f64 = 20.;
const MANY: usize = 1 << 30;

fn vec3(p: P3) -> Vec3 {
    Vec3::new(p[0], p[1], p[2])
}

/// Where the viewer stands, far away: the way to the right and the way up on the page.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub right: P3,
    pub up: P3,
}
pub const TOP: Look = Look {
    right: [1., 0., 0.],
    up: [0., 1., 0.],
};
pub const FRONT: Look = Look {
    right: [1., 0., 0.],
    up: [0., 0., 1.],
};
pub const REAR: Look = Look {
    right: [-1., 0., 0.],
    up: [0., 0., 1.],
};
pub const LEFT: Look = Look {
    right: [0., -1., 0.],
    up: [0., 0., 1.],
};
pub const RIGHT: Look = Look {
    right: [0., 1., 0.],
    up: [0., 0., 1.],
};
/// The front edge is at the top then, below the view from the front.
pub const BOTTOM: Look = Look {
    right: [1., 0., 0.],
    up: [0., -1., 0.],
};

impl Look {
    /// From a corner: so many degrees round to the left and up.
    pub fn corner(round: f64, high: f64) -> Self {
        let ((s, c), (t, u)) = (round.to_radians().sin_cos(), high.to_radians().sin_cos());
        Self {
            right: [c, -s, 0.],
            up: [s * t, c * t, u],
        }
    }

    /// A place on the page in mm, to the right and down.
    pub fn flat(&self, p: P3) -> P2 {
        let dot = |a: P3| a[0] * p[0] + a[1] * p[1] + a[2] * p[2];
        [dot(self.right), -dot(self.up)]
    }

    /// Turned a little round both axes of the page.
    fn aside(&self) -> Self {
        let t = ASIDE.to_radians();
        let n = self.near();
        let lean = |v: P3, t: f64| {
            let l = vec3(v) + n * t;
            let l = l * (1. / l.dot(l).sqrt());
            [l.x, l.y, l.z]
        };
        let right = lean(self.right, t);
        // From a little above, so that the underside stays hidden, and at right angles to the first.
        let up = vec3(lean(self.up, -t));
        let up = up - vec3(right) * up.dot(vec3(right));
        Self {
            right,
            up: [up.x, up.y, up.z],
        }
    }

    fn frame(&self) -> Frame3 {
        let (x, y) = (vec3(self.right), vec3(self.up));
        Frame3 {
            origin: Point3::ZERO,
            x,
            y,
            z: x.cross(y),
        }
    }

    /// The way to the viewer.
    fn near(&self) -> Vec3 {
        vec3(self.right).cross(vec3(self.up))
    }
}

/// Lines and cut faces in mm on the page.
#[derive(Clone, Default)]
pub struct Seen {
    pub lines: Vec<Vec<P2>>,
    /// The outlines of each cut part.
    pub faces: Vec<Loop>,
}

fn limits() -> HiddenLineLimits {
    HiddenLineLimits::new(MANY, MANY, MANY, 1 << 32, MANY)
}

fn request<T>(
    parts: &[&Arc<Part>],
    view: View,
    region: Option<Span<2>>,
    work: impl Fn(&HiddenLineRequest, &ExecutionOptions) -> Result<T>,
) -> Result<T> {
    let all: Vec<_> = (parts.iter().enumerate())
        .map(|(i, p)| {
            HiddenLineMesh::new(MeshId(i as u64), MeshRole::Solid, &p.mesh).not_crossing_itself()
        })
        .collect();
    let edges = EdgeSelection::new(Some(BEND.to_radians().cos())).with_hidden(false);
    let mut request = HiddenLineRequest::new(&all, view, edges, limits());
    if let Some(r) = region {
        // Up is down on the page.
        request = request.with_region(Aabb2 {
            min: Point2::new(r.low[0], -r.high[1]),
            max: Point2::new(r.high[0], -r.low[1]),
        });
    }
    let options = ExecutionOptions::new(Tolerance::new(1e-9, 1e-9).map_err(|e| anyhow!("{e:?}"))?);
    work(&request, &options)
}

fn outlines(parts: &[&Arc<Part>], lines: &[CutLine]) -> Vec<Loop> {
    let mut each: Vec<Vec<[P2; 2]>> = vec![Vec::new(); parts.len()];
    for l in lines {
        if let CutLineSource::ClipCap { triangle } | CutLineSource::Cap { triangle } = l.source {
            each[triangle.mesh.0 as usize].push([[l.start.x, -l.start.y], [l.end.x, -l.end.y]]);
        }
    }
    let named = |(part, pieces): (&&Arc<Part>, Vec<[P2; 2]>)| {
        let name = part.name.clone();
        let closed = |l: &Vec<P2>| l.len() > 3 && near(l[0], l[l.len() - 1]);
        let points = move |mut l: Vec<P2>| {
            l.pop();
            Loop {
                part: name.clone(),
                points: straight(l),
            }
        };
        chains(pieces).into_iter().filter(closed).map(points)
    };
    parts
        .iter()
        .zip(each)
        .flat_map(named)
        .filter(|l| l.points.len() > 2)
        .collect()
}

/// The outlines of some parts in the plane that clips a view.
fn faces_of(parts: &[&Arc<Part>], view: View) -> Result<Vec<Loop>> {
    if parts.is_empty() {
        return Ok(Vec::new());
    }
    let lines = request(parts, view, None, |r, o| {
        let selection = CutLineSelection::all().with_intersections(false);
        Ok(ScalarHiddenLines::new()
            .cut_lines(r, selection, o)
            .map_err(|e| anyhow!("{e}"))?
            .lines)
    })?;
    Ok(outlines(parts, &lines))
}

/// A plane across an axis and the outlines of the parts in it.
pub fn cut(parts: &[&Arc<Part>], axis: usize, at: f64) -> Result<Vec<Loop>> {
    let look = [RIGHT, FRONT, TOP][axis];
    let mut p = [0.; 3];
    p[axis] = at;
    let view = View::new(look.frame()).with_clip(Point3::from(vec3(p)), look.near());
    let through = |p: &&&Arc<Part>| {
        p.points.iter().any(|q| q[axis] > at) && p.points.iter().any(|q| q[axis] < at)
    };
    let mut all = faces_of(
        &parts.iter().filter(through).copied().collect::<Vec<_>>(),
        view,
    )?;
    all.iter_mut()
        .flat_map(|l| &mut l.points)
        .for_each(|p| p[1] = -p[1]);
    Ok(all)
}

/// The visible edges of some parts, and the faces where a plane through `cut` across the way of the viewer ends them.
/// `faint` parts hide others, but their own edges only count where the plane cuts them.
pub fn look(
    parts: &[&Arc<Part>],
    look: &Look,
    cut: Option<P3>,
    region: Option<Span<2>>,
    faint: &[String],
) -> Result<Seen> {
    // Only what is inside the region and not before the plane.
    let near = look.near();
    let high = |p: P3| near.dot(vec3(p));
    let plane = cut.map(high);
    let shown = |p: &&&Arc<Part>| {
        let inside =
            region.is_none_or(|r| Span::of(p.points.iter().map(|&q| look.flat(q))).meets(&r));
        inside && plane.is_none_or(|h| p.points.iter().any(|&q| high(q) < h))
    };
    let parts: Vec<&Arc<Part>> = parts.iter().filter(shown).copied().collect();
    let parts = &parts[..];
    let turned = if cut.is_none() && region.is_none() {
        look.aside()
    } else {
        *look
    };
    let mut view = View::new(turned.frame());
    // It turns round the middle of the parts.
    let middle = Span::of(parts.iter().flat_map(|p| p.points.iter().copied())).middle();
    let (from, to) = (turned.flat(middle), look.flat(middle));
    let back = |x: f64, y: f64| [x - from[0] + to[0], -y - from[1] + to[1]];
    if let Some(p) = cut {
        view = view.with_clip(Point3::from(vec3(p)), look.near());
    }
    request(parts, view, region, |r, o| {
        let all = ScalarHiddenLines::new()
            .hidden_lines(r, o)
            .map_err(|e| anyhow!("{e}"))?;
        let drawn = |p: &Part| {
            !faint.iter().any(|f| matches(f, &p.name))
                || plane.is_some_and(|h| p.points.iter().any(|&q| high(q) > h))
        };
        let drawn: Vec<bool> = parts.iter().map(|p| drawn(p)).collect();
        let pieces = all
            .segments
            .iter()
            .filter(|s| drawn[s.source.mesh.0 as usize])
            .map(|s| [back(s.start.x, s.start.y), back(s.end.x, s.end.y)])
            .collect();
        let lines = chains(pieces).into_iter().map(straight).collect();
        let mut faces = Vec::new();
        if cut.is_some() {
            // Without the region, as the faces must be closed.
            let through =
                |p: &&&Arc<Part>| plane.is_none_or(|h| p.points.iter().any(|&q| high(q) > h));
            faces = faces_of(
                &parts.iter().filter(through).copied().collect::<Vec<_>>(),
                view,
            )?;
        }
        Ok(Seen { lines, faces })
    })
}

fn near(a: P2, b: P2) -> bool {
    (a[0] - b[0]).abs() < 2e-4 && (a[1] - b[1]).abs() < 2e-4
}

/// Joins pieces at their ends, where it turns least.
fn chains(pieces: Vec<[P2; 2]>) -> Vec<Vec<P2>> {
    let key = |p: P2| p.map(|v| (v * 5e3).round() as i64);
    let mut ends: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    for (i, p) in pieces.iter().enumerate() {
        p.iter()
            .for_each(|&q| ends.entry(key(q)).or_default().push(i));
    }
    let mut used = vec![false; pieces.len()];
    let way = |a: P2, b: P2| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]).max(1e-12);
        [d[0] / l, d[1] / l]
    };
    let mut out = Vec::new();
    for i in 0..pieces.len() {
        if std::mem::replace(&mut used[i], true) || near(pieces[i][0], pieces[i][1]) {
            continue;
        }
        let mut line = pieces[i].to_vec();
        for _ in 0..2 {
            loop {
                let [a, b] = [line[line.len() - 2], line[line.len() - 1]];
                if line.len() > 3 && near(line[0], b) {
                    break;
                }
                let u = way(a, b);
                // The rounding of a key may part two equal ends.
                let k = key(b);
                let around = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [k[0] + i, k[1] + j]));
                let next = around
                    .filter_map(|k| ends.get(&k))
                    .flatten()
                    .filter(|&&n| !used[n])
                    .filter_map(|&n| {
                        let [p, q] = pieces[n];
                        let to = if near(p, b) {
                            q
                        } else if near(q, b) {
                            p
                        } else {
                            return None;
                        };
                        let v = way(b, to);
                        Some((n, to, u[0] * v[0] + u[1] * v[1]))
                    });
                // Never back along itself.
                let Some((n, to, _)) = next
                    .filter(|n| n.2 > -0.9)
                    .max_by(|x, y| x.2.total_cmp(&y.2))
                else {
                    break;
                };
                used[n] = true;
                line.push(to);
            }
            line.reverse();
        }
        out.push(line);
    }
    out
}

/// Without the points on a straight piece.
fn straight(line: Vec<P2>) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::with_capacity(line.len());
    for p in line {
        while let [.., a, b] = out[..] {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let far = v[0].hypot(v[1]).max(1e-9);
            let on = (u[0] * v[1] - u[1] * v[0]).abs() / far < 5e-4
                && u[0] * v[0] + u[1] * v[1] > 0.
                && u[0].hypot(u[1]) < far;
            if !on {
                break;
            }
            out.pop();
        }
        if out.last().is_none_or(|&q| !near(p, q)) {
            out.push(p);
        }
    }
    out
}
