//! Line drawings for the assembly guides, in the manner of a printed manual: thin outlines, grey for the part in hand,
//! heavy arrows for movement, short leader lines to the names.
//!
//! The model is a GLB in millimetres with z up and one node for each part. Figures are listed in a TOML file.
//! Outlines are found on the triangles and tested against a depth buffer, then written as SVG paths.

use anyhow::{Context, Result, bail, ensure};
use geo::{LineString, Simplify};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashMap},
    f64::consts::PI,
    fmt::Write,
    path::Path,
};

type V3 = [f64; 3];
type P2 = [f64; 2];

/// Depth samples for each unit of the drawing.
const FINE: f64 = 5.;
/// Widths of lines: round the part in hand, those of wires and grey ones, other black ones, and those of small detail.
const THICK: &str = "1.8";
const FULL: &str = "0.9";
const LINE: &str = "0.6";
const THIN: &str = "0.5";
/// Greys without any colour, which a printer makes from black ink alone.
const PALE: &str = "#b5b5b5";
/// Full black, for a clear black and white print.
const BLACK: &str = "#000";
/// Leader lines, and letters on parts that do not matter in the figure.
const GREY: &str = "#878787";
/// Shadows, light enough for pale lines to be read on them.
const SHADE: &str = "#e4e4e4";
const TEXT: f64 = 13.;
/// Radius of the circle round a number.
const MARK: f64 = 8.5;
/// What the pictures for the lists of parts have in common.
const TABLE: &str = "view = [25, 35, 0]\nsize = [88, 56]\nthin = ['*']";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    /// Parts whose rounded edges get a thin line, in all figures.
    #[serde(default)]
    round: Vec<String>,
    /// The words on the drawings in Korean. A figure with any of them is drawn once for each language.
    #[serde(default)]
    korean: Words,
    #[serde(default)]
    figure: Vec<Figure>,
    /// Small pictures for the lists of parts: a name and what differs from the usual figure of this kind.
    #[serde(default)]
    table: BTreeMap<String, toml::Table>,
}

type Words = BTreeMap<String, String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Figure {
    name: String,
    /// Where the viewer stands: degrees to the right of the front, degrees above the desk, and the turn of the picture.
    view: V3,
    /// The point looked at and how far away the viewer stands from it, in mm. Without it there is no perspective.
    eye: Option<(V3, f64)>,
    /// Largest width and height of the drawing without its labels.
    size: P2,
    /// Names of parts. A star stands for any text. Later rules win.
    show: Vec<String>,
    #[serde(default)]
    hide: Vec<String>,
    /// Parts that give the scale, by default all shown ones. Those of another figure give both the same view.
    #[serde(default)]
    frame: Vec<String>,
    /// The smallest bend in degrees that gets a line, by default 32.
    bend: Option<f64>,
    /// Space around the frame in mm that is still drawn. Everything beyond is cut off.
    crop: Option<f64>,
    /// The parts that matter, by default all. The others get light lines, and grey areas instead of black ones.
    #[serde(default)]
    focus: Vec<String>,
    /// Parts drawn in thin lines, for small detail.
    #[serde(default)]
    thin: Vec<String>,
    /// Parts that only mark a place. What the star stands for is written there, for key names.
    #[serde(default)]
    names: Vec<String>,
    /// The part in hand, with a thick line round it.
    #[serde(default)]
    hand: Vec<String>,
    /// Parts to look through. What lies behind them gets light lines.
    #[serde(default)]
    clear: Vec<String>,
    /// Black areas: what is soldered or touched now, and letters.
    #[serde(default)]
    black: Vec<String>,
    /// The shadow of the part in hand on the place where it lands, or the opening that takes it.
    #[serde(default)]
    shade: Vec<Shade>,
    #[serde(default, rename = "move")]
    moves: Vec<Move>,
    #[serde(default)]
    arrow: Vec<Arrow>,
    #[serde(default)]
    label: Vec<Label>,
    #[serde(default)]
    mark: Vec<Mark>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    parts: Vec<String>,
    #[serde(default)]
    by: V3,
    /// Point, axis and degrees. Comes before `by`.
    turn: Option<(V3, V3, f64)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arrow {
    from: V3,
    /// The end of a straight arrow.
    to: Option<V3>,
    /// Centre, axis and degrees of a round one.
    around: Option<(V3, V3, f64)>,
}

/// The outline of some parts, straight down on a plane, without holes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shade {
    parts: Vec<String>,
    /// Height of the plane at y = 0, and by how many degrees it rises toward the rear.
    at: f64,
    #[serde(default)]
    slope: f64,
}

/// A place: a point, or the middle of a part, or a corner of its box as shares from 0 to 1.
#[derive(Deserialize)]
#[serde(untagged)]
enum Place {
    Point(V3),
    Part(String),
    In(String, V3),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Label {
    text: String,
    at: Vec<Place>,
    /// From the first place to the text, right and down.
    to: P2,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    text: String,
    /// On a joint the number is the joint itself, in black like all places to solder. Elsewhere its circle is white.
    at: Place,
    /// How far the circle lies from the place, in pixels to the right and down. A line joins them.
    #[serde(default)]
    to: [f64; 2],
    /// A word beside the circle, on the side to which the circle moved.
    #[serde(default)]
    name: String,
}

/// Points in mm and triangles.
struct Part {
    name: String,
    points: Vec<V3>,
    faces: Vec<[usize; 3]>,
}

/// Name, points in their place, and triangles.
type Shown<'a> = (&'a str, Vec<V3>, &'a [[usize; 3]]);

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: V3) -> V3 {
    mul(a, 1. / dot(a, a).sqrt().max(1e-12))
}
fn turned(p: V3, (centre, axis, degrees): (V3, V3, f64)) -> V3 {
    let (s, c) = degrees.to_radians().sin_cos();
    let (k, v) = (unit(axis), sub(p, centre));
    let across = add(mul(v, c), mul(cross(k, v), s));
    add(centre, add(across, mul(k, dot(k, v) * (1. - c))))
}

/// Lowest and highest corner of the box round some points.
fn bounds(points: &[V3]) -> (V3, V3) {
    points
        .iter()
        .fold(([f64::MAX; 3], [f64::MIN; 3]), |(low, high), p| {
            (
                [0, 1, 2].map(|i| low[i].min(p[i])),
                [0, 1, 2].map(|i| high[i].max(p[i])),
            )
        })
}

fn matches(pattern: &str, name: &str) -> bool {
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
fn listed(patterns: &[String], name: &str) -> bool {
    patterns.iter().any(|p| matches(p, name))
}

fn load(path: &Path) -> Result<Vec<Part>> {
    let glb = gltf::Gltf::open(path).with_context(|| path.display().to_string())?;
    let blob = glb.blob.as_deref().context("The GLB has no data")?;
    let mut parts = Vec::new();
    for node in glb.nodes() {
        let Some(mesh) = node.mesh() else { continue };
        let mut part = Part {
            name: node.name().context("A part has no name")?.into(),
            points: Vec::new(),
            faces: Vec::new(),
        };
        let mut seen = HashMap::new();
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|_| Some(blob));
            let index: Vec<usize> = reader
                .read_positions()
                .context("No points")?
                .map(|p| {
                    let p = p.map(f64::from);
                    *seen
                        .entry(p.map(|v| (v * 2e3).round() as i64))
                        .or_insert_with(|| {
                            part.points.push(p);
                            part.points.len() - 1
                        })
                })
                .collect();
            let corners: Vec<_> = reader
                .read_indices()
                .context("No triangles")?
                .into_u32()
                .map(|i| index[i as usize])
                .collect();
            part.faces.extend(
                corners
                    .chunks_exact(3)
                    .map(|c| [c[0], c[1], c[2]])
                    .filter(|f| f[0] != f[1] && f[1] != f[2] && f[2] != f[0]),
            );
        }
        parts.push(part);
    }
    Ok(parts)
}

/// From mm to the drawing: right, down, and toward the viewer.
struct Camera {
    axes: [V3; 3],
    target: V3,
    /// One divided by the distance of the viewer.
    near: f64,
    scale: f64,
    origin: P2,
}
impl Camera {
    fn new([a, e, roll]: V3) -> Self {
        let ((sa, ca), (se, ce)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos());
        let near = [ce * sa, -ce * ca, se];
        let right = [ca, sa, 0.];
        let up = cross(near, right);
        let (s, c) = roll.to_radians().sin_cos();
        let x = add(mul(right, c), mul(up, s));
        let y = sub(mul(right, s), mul(up, c));
        Self {
            axes: [x, y, near],
            target: [0.; 3],
            near: 0.,
            scale: 1.,
            origin: [0.; 2],
        }
    }
    /// Straight lines stay straight and flat faces flat, also in depth, so the buffer needs no other rules.
    fn see(&self, p: V3) -> V3 {
        let place = self.axes.map(|a| dot(a, sub(p, self.target)));
        let larger = 1. / (1. - place[2] * self.near);
        let [x, y, z] = place.map(|v| v * self.scale * larger);
        [x - self.origin[0], y - self.origin[1], z]
    }
    /// Back from the drawing to mm.
    fn back(&self, [x, y, z]: V3) -> V3 {
        let larger = self.scale + z * self.near;
        let place = [x + self.origin[0], y + self.origin[1], z].map(|v| v / larger);
        (self.axes.iter().zip(place)).fold(self.target, |p, (a, v)| add(p, mul(*a, v)))
    }
    fn flat(&self, p: V3) -> P2 {
        let [x, y, _] = self.see(p);
        [x, y]
    }
}

/// Samples of what is in front, with one row more on every side than the figure shows.
#[derive(Clone)]
struct Buffer {
    w: usize,
    h: usize,
    depth: Vec<f32>,
    part: Vec<u16>,
}
impl Buffer {
    fn triangle(&mut self, part: u16, corners: [V3; 3]) {
        let [a, b, c] = corners.map(|[x, y, z]| [x * FINE + 0.5, y * FINE + 0.5, z]);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return;
        }
        let range = |i: usize, size: usize| {
            let low = a[i].min(b[i]).min(c[i]).ceil().max(0.);
            let high = a[i].max(b[i]).max(c[i]).floor().min(size as f64 - 1.);
            (low as i64, high as i64)
        };
        let ((x0, x1), (y0, y1)) = (range(0, self.w), range(1, self.h));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f64, y as f64);
                let side = |p: V3, q: V3| (q[0] - p[0]) * (py - p[1]) - (q[1] - p[1]) * (px - p[0]);
                let (u, v, w) = (side(b, c) / area, side(c, a) / area, side(a, b) / area);
                if u < -1e-9 || v < -1e-9 || w < -1e-9 {
                    continue;
                }
                let z = (u * a[2] + v * b[2] + w * c[2]) as f32;
                let i = y as usize * self.w + x as usize;
                if z > self.depth[i] {
                    self.depth[i] = z;
                    self.part[i] = part;
                }
            }
        }
    }
    /// Nothing lies in front of the point, or it lies on the rim of what does.
    fn sees(&self, [x, y, z]: V3, slack: f64) -> bool {
        let (x, y) = ((x * FINE) as usize, (y * FINE) as usize);
        let mut open = 0;
        for y in y..y + 3 {
            for x in x..x + 3 {
                if f64::from(self.depth[y * self.w + x]) <= z + slack {
                    open += 1;
                }
            }
        }
        open >= 2
    }
    fn new(w: f64, h: f64) -> Self {
        let (w, h) = (
            (w * FINE).ceil() as usize + 3,
            (h * FINE).ceil() as usize + 3,
        );
        Self {
            w,
            h,
            depth: vec![f32::MIN; w * h],
            part: vec![u16::MAX; w * h],
        }
    }
    /// Outlines of the area where a part is in front, as closed rings.
    fn rings(&self, wanted: &dyn Fn(u16) -> bool) -> Vec<Vec<P2>> {
        let inside = |x: i64, y: i64| {
            x > 0
                && y > 0
                && x < self.w as i64 - 1
                && y < self.h as i64 - 1
                && wanted(self.part[y as usize * self.w + x as usize])
        };
        // Every border between two samples is one step, with the area on its right.
        let mut steps: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                if !inside(x, y) {
                    continue;
                }
                for (dx, dy, from, to) in [
                    (0, -1, (x, y), (x + 1, y)),
                    (1, 0, (x + 1, y), (x + 1, y + 1)),
                    (0, 1, (x + 1, y + 1), (x, y + 1)),
                    (-1, 0, (x, y + 1), (x, y)),
                ] {
                    if !inside(x + dx, y + dy) {
                        steps.entry(from).or_default().push(to);
                    }
                }
            }
        }
        let mut rings = Vec::new();
        while let Some(&start) = steps.keys().next() {
            let (mut ring, mut at) = (vec![start], start);
            while let Some(next) = steps.get_mut(&at).and_then(Vec::pop) {
                if steps[&at].is_empty() {
                    steps.remove(&at);
                }
                at = next;
                ring.push(at);
                if at == start {
                    break;
                }
            }
            if ring.len() > 12 {
                rings.push(simple(
                    &ring
                        .iter()
                        .map(|&(x, y)| [(x - 1) as f64 / FINE, (y - 1) as f64 / FINE])
                        .collect::<Vec<_>>(),
                    0.22,
                ));
            }
        }
        rings
    }
}

/// Closes the holes in an area.
fn fill(mask: &mut [bool], w: usize) {
    let mut out = vec![false; mask.len()];
    let rim = |i: usize| i < w || i + w >= out.len() || i % w < 1 || i % w == w - 1;
    let mut next: Vec<usize> = (0..mask.len()).filter(|&i| rim(i)).collect();
    while let Some(i) = next.pop() {
        if !mask[i] && !std::mem::replace(&mut out[i], true) {
            let near = [i.wrapping_sub(1), i + 1, i.wrapping_sub(w), i + w];
            next.extend(near.into_iter().filter(|&n| n < out.len()));
        }
    }
    (mask.iter_mut().zip(out)).for_each(|(m, out)| *m = !out);
}

/// The area of a shadow. What rises over its plane hides it.
fn shadow(s: &Shade, shown: &[Shown], camera: &Camera, front: &Buffer) -> Vec<Vec<P2>> {
    let up = camera.axes[2][2].signum();
    let plane = |p: V3| s.at + p[1] * s.slope.to_radians().tan();
    let mut area = front.clone();
    area.depth.fill(f32::MIN);
    area.part.fill(0);
    for (_, points, faces) in shown.iter().filter(|p| listed(&s.parts, p.0)) {
        let down = |&p: &V3| {
            let p = camera.back(p);
            camera.see([p[0], p[1], plane(p)])
        };
        let points: Vec<V3> = points.iter().map(down).collect();
        (faces.iter()).for_each(|t| area.triangle(1, t.map(|c| points[c])));
    }
    let mut dark: Vec<bool> = area.part.iter().map(|&p| p == 1).collect();
    fill(&mut dark, front.w);
    for (i, part) in area.part.iter_mut().enumerate() {
        let [x, y] = [i % front.w, i / front.w].map(|v| (v as f64 - 0.5) / FINE);
        let p = camera.back([x, y, front.depth[i].into()]);
        let over = front.part[i] != u16::MAX && (p[2] - plane(p)) * up > 0.3;
        *part = (dark[i] && !over).into();
    }
    let mut rings = area.rings(&|part| part == 1);
    // Without specks, and without streaks where a wall just reaches the plane.
    rings.retain(|r| {
        let twice = |p: &[P2]| p[0][0] * p[1][1] - p[1][0] * p[0][1];
        let step = |p: &[P2]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let round: f64 = r.windows(2).map(step).sum();
        r.windows(2).map(twice).sum::<f64>().abs() / 2. > (1.5 * round).max(25.)
    });
    rings.iter().map(|r| simple(r, 0.35)).collect()
}

fn is_wire(name: &str) -> bool {
    ["/Wire/", "/Under/", "/Stub/", "/End/", "Pattern/"]
        .iter()
        .any(|w| name.contains(w))
}

/// The lines round areas, without those round holes. They stay open where the frame cuts through parts that reach further.
fn outlines(rings: Vec<Vec<P2>>, reach: [f64; 4], [w, h]: P2) -> Vec<Vec<P2>> {
    let cut = |a: P2, b: P2| {
        let on = |i: usize, at: f64| (a[i] - at).abs() < 0.5 && (b[i] - at).abs() < 0.5;
        (reach[0] < -0.5 && on(0, 0.))
            || (reach[1] < -0.5 && on(1, 0.))
            || (reach[2] > w + 0.5 && on(0, w))
            || (reach[3] > h + 0.5 && on(1, h))
    };
    let mut lines = Vec::new();
    for ring in rings {
        let area = |p: &[P2]| p[0][0] * p[1][1] - p[1][0] * p[0][1];
        if ring.windows(2).map(area).sum::<f64>() < 0. {
            continue;
        }
        let mut line = vec![ring[0]];
        for p in ring.windows(2) {
            if cut(p[0], p[1]) {
                lines.push(std::mem::take(&mut line));
            }
            line.push(p[1]);
        }
        lines.push(line);
    }
    lines.retain(|l| l.len() > 1);
    lines
}

/// Leaves out points that lie closer than `slack` to the line between their neighbours.
fn simple(line: &[P2], slack: f64) -> Vec<P2> {
    let line: LineString = line.to_vec().into();
    line.simplify(&slack).0.iter().map(|p| [p.x, p.y]).collect()
}

/// Edges worth a line: sharp ones, open ones, and those between a face that is seen and one that is not.
fn edges(points: &[V3], faces: &[[usize; 3]], bend: f64) -> Vec<[V3; 2]> {
    let mut sides: HashMap<(usize, usize), Vec<V3>> = HashMap::new();
    for f in faces {
        let normal = cross(
            sub(points[f[1]], points[f[0]]),
            sub(points[f[2]], points[f[0]]),
        );
        if dot(normal, normal) < 1e-16 {
            continue;
        }
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            sides
                .entry((a.min(b), a.max(b)))
                .or_default()
                .push(unit(normal));
        }
    }
    let sharp = bend.to_radians().cos();
    let mut list: Vec<_> = sides
        .into_iter()
        .filter(|(_, n)| match n[..] {
            [a, b] => dot(a, b) < sharp || (a[2] > 1e-6) != (b[2] > 1e-6),
            _ => true,
        })
        .map(|(e, _)| e)
        .collect();
    list.sort_unstable();
    list.into_iter()
        .map(|(a, b)| [points[a], points[b]])
        .collect()
}

/// The middle of every rounded edge between a face that looks up and an upright one: where the smooth surface leans by half.
fn round_edges(points: &[V3], faces: &[[usize; 3]]) -> Vec<[V3; 2]> {
    let flat: Vec<V3> = (faces.iter())
        .map(|f| {
            cross(
                sub(points[f[1]], points[f[0]]),
                sub(points[f[2]], points[f[0]]),
            )
        })
        .collect();
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for (i, f) in faces.iter().enumerate() {
        f.iter().for_each(|&c| at[c].push(i));
    }
    let sharp = 32f64.to_radians().cos();
    let mut list = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        let lean = f.map(|c| {
            let near = |&&n: &&usize| dot(unit(flat[n]), unit(flat[i])) > sharp;
            unit(
                at[c]
                    .iter()
                    .filter(near)
                    .fold([0.; 3], |s, &n| add(s, flat[n])),
            )[2] - 0.7
        });
        let ends: Vec<V3> = [(0, 1), (1, 2), (2, 0)]
            .into_iter()
            .filter(|&(a, b)| (lean[a] > 0.) != (lean[b] > 0.))
            .map(|(a, b)| {
                let (p, q) = (points[f[a]], points[f[b]]);
                add(p, mul(sub(q, p), lean[a] / (lean[a] - lean[b])))
            })
            .collect();
        if let [a, b] = ends[..] {
            list.push([a, b]);
        }
    }
    list
}

/// Joins pieces that share an end into long lines.
fn chains(pieces: Vec<[P2; 2]>) -> Vec<Vec<P2>> {
    let key = |p: P2| ((p[0] * 25.).round() as i64, (p[1] * 25.).round() as i64);
    let mut seen = std::collections::HashSet::new();
    let pieces: Vec<_> = pieces
        .into_iter()
        .filter(|[a, b]| {
            let (a, b) = (key(*a), key(*b));
            a != b && seen.insert((a.min(b), a.max(b)))
        })
        .collect();
    let mut at: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, [a, b]) in pieces.iter().enumerate() {
        at.entry(key(*a)).or_default().push(i);
        at.entry(key(*b)).or_default().push(i);
    }
    let mut used = vec![false; pieces.len()];
    let mut lines = Vec::new();
    for i in 0..pieces.len() {
        if std::mem::replace(&mut used[i], true) {
            continue;
        }
        let mut line = pieces[i].to_vec();
        for _ in 0..2 {
            loop {
                let end = line[line.len() - 1];
                let before = line[line.len() - 2];
                let ahead = [end[0] - before[0], end[1] - before[1]];
                // At a crossing the straightest way on.
                let next = at[&key(end)]
                    .iter()
                    .filter(|&&n| !used[n])
                    .map(|&n| {
                        let [a, b] = pieces[n];
                        let to = if key(a) == key(end) { b } else { a };
                        let way = [to[0] - end[0], to[1] - end[1]];
                        let bend = (ahead[0] * way[0] + ahead[1] * way[1])
                            / (ahead[0].hypot(ahead[1]) * way[0].hypot(way[1])).max(1e-12);
                        (n, to, bend)
                    })
                    .max_by(|a, b| a.2.total_cmp(&b.2));
                let Some((n, to, _)) = next else { break };
                used[n] = true;
                line.push(to);
            }
            line.reverse();
        }
        lines.push(line);
    }
    lines
}

fn number(v: f64) -> String {
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "-0" | "" => "0".into(),
        _ => text.replacen(
            "0.",
            ".",
            usize::from(text.starts_with("0.") || text.starts_with("-0.")),
        ),
    }
}
/// Path data with short relative steps.
fn path(lines: &[Vec<P2>], closed: bool) -> String {
    let mut out = String::new();
    for line in lines {
        let mut at = line[0].map(|v| (v * 100.).round() / 100.);
        write!(out, "M{} {}l", number(at[0]), number(at[1])).unwrap();
        for (i, p) in line[1..].iter().enumerate() {
            let p = p.map(|v| (v * 100.).round() / 100.);
            let (dx, dy) = (number(p[0] - at[0]), number(p[1] - at[1]));
            let gap = |t: &str| if t.starts_with('-') { "" } else { " " };
            write!(
                out,
                "{}{dx}{}{dy}",
                if i == 0 { "" } else { gap(&dx) },
                gap(&dy)
            )
            .unwrap();
            at = p;
        }
        if closed {
            out.push('z');
        }
    }
    out
}

#[derive(Default)]
struct Bounds(Option<[f64; 4]>);
impl Bounds {
    fn add(&mut self, [x, y]: P2) {
        let b = self.0.unwrap_or([x, y, x, y]);
        self.0 = Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]);
    }
}

fn plain(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

fn text_width(text: &str) -> f64 {
    let wide = |c: char| match c {
        '가'..='힣' | '①'..='⑳' => 0.93,
        ' ' | '.' | ',' | 'i' | 'l' | '(' | ')' | '·' => 0.32,
        'm' | 'w' => 0.88,
        'A'..='Z' | '×' | 'Ω' | 'µ' => 0.72,
        _ => 0.58,
    };
    text.chars().map(wide).sum::<f64>() * TEXT
}

impl Figure {
    /// What is written on it, apart from numbers.
    fn texts(&self) -> impl Iterator<Item = &String> {
        (self.label.iter().map(|l| &l.text)).chain(self.mark.iter().map(|m| &m.name))
    }
}

fn figure(parts: &[Part], f: &Figure, round: &[String], words: &Words) -> Result<String> {
    let say = |text| words.get(text).unwrap_or(text);
    let mut shown: Vec<Shown> = Vec::new();
    let mut rounds: Vec<Vec<[V3; 2]>> = Vec::new();
    let mut names: Vec<(&str, V3)> = Vec::new();
    for part in parts {
        if !listed(&f.show, &part.name) || listed(&f.hide, &part.name) {
            continue;
        }
        let moved = |p: V3| {
            (f.moves.iter())
                .filter(|m| listed(&m.parts, &part.name))
                .fold(p, |p, m| add(m.turn.map_or(p, |t| turned(p, t)), m.by))
        };
        let points: Vec<V3> = part.points.iter().map(|&p| moved(p)).collect();
        if let Some(name) = f.names.iter().find(|n| matches(n, &part.name)) {
            let (low, high) = bounds(&points);
            let head = name.find('*').unwrap_or(0);
            names.push((&part.name[head..], mul(add(low, high), 0.5)));
            continue;
        }
        rounds.push(if listed(round, &part.name) {
            let lines = round_edges(&part.points, &part.faces);
            lines.into_iter().map(|l| l.map(moved)).collect()
        } else {
            Vec::new()
        });
        shown.push((&part.name, points, &part.faces));
    }
    // A name that means nothing here is a mistake in the file.
    for pattern in f.show.iter().chain(&f.hide) {
        ensure!(
            parts.iter().any(|p| matches(pattern, &p.name)),
            "{}: no part is called {pattern}",
            f.name
        );
    }
    let used = [&f.focus, &f.thin, &f.hand, &f.clear, &f.black].into_iter();
    let used = used.chain(f.moves.iter().map(|m| &m.parts));
    let used = used.chain(f.shade.iter().map(|s| &s.parts)).flatten();
    for pattern in used {
        ensure!(
            shown.iter().any(|s| matches(pattern, s.0)),
            "{}: {pattern} is not shown",
            f.name
        );
    }
    ensure!(
        f.crop.is_none() || !f.frame.is_empty(),
        "{}: crop needs a frame",
        f.name
    );
    let boxes: Vec<(&str, V3, V3)> = (shown.iter())
        .map(|(name, points, _)| {
            let (low, high) = bounds(points);
            (*name, low, high)
        })
        .collect();
    let place = |p: &Place| -> Result<V3> {
        let (name, share) = match p {
            Place::Point(p) => return Ok(*p),
            Place::Part(name) => (name, [0.5; 3]),
            Place::In(name, share) => (name, *share),
        };
        let (low, high) = (boxes.iter())
            .filter(|b| matches(name, b.0))
            .map(|b| (b.1, b.2))
            .reduce(|a, b| {
                (
                    [0, 1, 2].map(|i| a.0[i].min(b.0[i])),
                    [0, 1, 2].map(|i| a.1[i].max(b.1[i])),
                )
            })
            .with_context(|| format!("{}: {name} is not shown", f.name))?;
        Ok([0, 1, 2].map(|i| low[i] + (high[i] - low[i]) * share[i]))
    };

    // Scale and place.
    let mut camera = Camera::new(f.view);
    if let Some((target, distance)) = f.eye {
        (camera.target, camera.near) = (target, 1. / distance);
    }
    let mut box2 = Bounds::default();
    for pattern in &f.frame {
        let hidden = !shown.iter().any(|s| matches(pattern, s.0));
        for part in parts.iter().filter(|p| hidden && matches(pattern, &p.name)) {
            (part.points.iter()).for_each(|&p| box2.add(camera.flat(p)));
        }
    }
    for (_, points, _) in (shown.iter()).filter(|s| f.frame.is_empty() || listed(&f.frame, s.0)) {
        points.iter().for_each(|&p| box2.add(camera.flat(p)));
    }
    let Some([x0, y0, x1, y1]) = box2.0 else {
        bail!("{}: nothing to show", f.name)
    };
    let rim = if f.frame.is_empty() {
        0.
    } else {
        f.crop.unwrap_or(0.)
    };
    let (x0, y0, x1, y1) = (x0 - rim, y0 - rim, x1 + rim, y1 + rim);
    camera.scale = (f.size[0] / (x1 - x0)).min(f.size[1] / (y1 - y0));
    camera.origin = [x0 * camera.scale, y0 * camera.scale];
    let (w, h) = ((x1 - x0) * camera.scale, (y1 - y0) * camera.scale);
    for (_, points, _) in &mut shown {
        points.iter_mut().for_each(|p| *p = camera.see(*p));
    }
    for line in rounds.iter_mut().flatten() {
        *line = line.map(|p| camera.see(p));
    }

    let mut buffer = Buffer::new(w, h);
    let clear = |name: &str| listed(&f.clear, name);
    let add_parts = |buffer: &mut Buffer, through: bool| {
        for (i, (name, points, faces)) in shown.iter().enumerate() {
            if clear(name) == through {
                (faces.iter()).for_each(|t| buffer.triangle(i as u16, t.map(|c| points[c])));
            }
        }
    };
    add_parts(&mut buffer, false);
    // The same with the clear parts, which hide nothing in the first one.
    let mut front = buffer.clone();
    add_parts(&mut front, true);

    let aside = |name: &str| !f.focus.is_empty() && !listed(&f.focus, name);

    // Lines by colour.
    let mut lines: BTreeMap<(&str, &str), Vec<[P2; 2]>> = BTreeMap::new();
    // At least the depth that a slope of 45 degrees has from one sample to the next, or lines in corners fall apart.
    let slack = (0.04 * camera.scale).max(1.2 / FINE);
    for ((name, points, faces), round) in shown.iter().zip(rounds) {
        let colour = if aside(name) { PALE } else { BLACK };
        let width = if listed(&f.thin, name) {
            THIN
        } else if colour == PALE || is_wire(name) {
            FULL
        } else {
            LINE
        };
        let all = (edges(points, faces, f.bend.unwrap_or(32.))
            .into_iter()
            .map(|e| (width, e)))
        .chain(round.into_iter().map(|e| (THIN, e)));
        for (width, [a, b]) in all {
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let count = (length * FINE).ceil().max(1.) as usize;
            let along = |t: f64| add(a, mul(sub(b, a), t));
            // The colour of a piece, or none where something hides it.
            let shade = |i: usize| {
                let p = along((i as f64 + 0.5) / count as f64);
                let inside =
                    (-1e-6..=w + 1e-6).contains(&p[0]) && (-1e-6..=h + 1e-6).contains(&p[1]);
                let through = || !clear(name) && !front.sees(p, slack);
                (inside && buffer.sees(p, slack)).then(|| if through() { PALE } else { colour })
            };
            let mut start = None;
            for i in 0..=count {
                let now = if i < count { shade(i) } else { None };
                if now == start.map(|(_, colour)| colour) {
                    continue;
                }
                if let Some((s, colour)) = start {
                    let [p, q] = [s, i].map(|k| along(k as f64 / count as f64));
                    let out = lines.entry((colour, width)).or_default();
                    out.push([[p[0], p[1]], [q[0], q[1]]]);
                }
                start = now.map(|colour| (i, colour));
            }
        }
    }

    let mut out = String::new();
    let mut whole = Bounds::default();
    // Where a crop shows nothing, no space stays empty.
    (lines.values().flatten().flatten()).for_each(|p| whole.add(*p));
    if f.crop.is_none() || whole.0.is_none() {
        whole.add([0., 0.]);
        whole.add([w, h]);
    }
    for s in &f.shade {
        let rings = shadow(s, &shown, &camera, &front);
        ensure!(!rings.is_empty(), "{}: a shadow is not seen", f.name);
        let d = path(&rings, true);
        write!(out, r#"<path fill="{SHADE}" stroke="none" d="{d}"/>"#)?;
    }
    // Areas, the grey ones of the surroundings first.
    let area = |buffer: &Buffer, list: &[String], apart: Option<bool>| {
        buffer.rings(&|i| {
            (shown.get(i as usize))
                .is_some_and(|s| listed(list, s.0) && apart.is_none_or(|a| aside(s.0) == a))
        })
    };
    let filled = |colour: &str, apart: bool| {
        let rings = area(&buffer, &f.black, Some(apart));
        if rings.is_empty() {
            return String::new();
        }
        let d = path(&rings, true);
        format!(r#"<path fill="{colour}" stroke="none" d="{d}"/>"#)
    };
    out += &filled(GREY, true);
    // Pale lines first, so that black areas and dark lines lie on top.
    let mut order: Vec<_> = lines.into_iter().collect();
    order.sort_by_key(|((colour, _), _)| *colour != PALE);
    let pale = order.partition_point(|((colour, _), _)| *colour == PALE);
    for (i, ((colour, width), pieces)) in order.into_iter().enumerate() {
        if i == pale {
            out += &filled(BLACK, false);
        }
        let long: Vec<_> = chains(pieces)
            .into_iter()
            .filter(|l| {
                l.windows(2)
                    .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
                    .sum::<f64>()
                    > 1.
            })
            .map(|l| simple(&l, 0.06))
            .collect();
        if !long.is_empty() {
            let d = path(&long, false);
            write!(
                out,
                r#"<path stroke="{colour}" stroke-width="{width}" d="{d}"/>"#
            )?;
        }
    }
    let mut hand = Bounds::default();
    for (_, points, _) in shown.iter().filter(|s| listed(&f.hand, s.0)) {
        points.iter().for_each(|p| hand.add([p[0], p[1]]));
    }
    if let Some(reach) = hand.0 {
        let d = path(&outlines(area(&front, &f.hand, None), reach, [w, h]), false);
        write!(
            out,
            r#"<path stroke="{BLACK}" stroke-width="{THICK}" d="{d}"/>"#
        )?;
    }

    for a in &f.arrow {
        let line: Vec<P2> = match (a.to, a.around) {
            (Some(to), None) => vec![camera.flat(a.from), camera.flat(to)],
            (None, Some((centre, axis, degrees))) => (0..=24)
                .map(|i| camera.flat(turned(a.from, (centre, axis, degrees * i as f64 / 24.))))
                .collect(),
            _ => bail!("{}: an arrow needs either `to` or `around`", f.name),
        };
        let [end, before] = [line[line.len() - 1], line[line.len() - 2]];
        let angle = (end[1] - before[1]).atan2(end[0] - before[0]);
        let wing = |turn: f64| {
            let a = angle + PI + turn;
            [end[0] + 9. * a.cos(), end[1] + 9. * a.sin()]
        };
        let head = vec![wing(0.75), end, wing(-0.75)];
        line.iter().chain(&head).for_each(|p| whole.add(*p));
        let d = path(&[line, head], false);
        write!(
            out,
            r##"<path stroke="#fff" stroke-width="7" d="{d}"/><path stroke="{BLACK}" stroke-width="3.5" d="{d}"/>"##
        )?;
    }

    let mut texts = String::new();
    let marks = (f.mark.iter())
        .map(|m| Ok(camera.flat(place(&m.at)?)))
        .collect::<Result<Vec<P2>>>()?;
    let marks: Vec<_> = (f.mark.iter().zip(marks))
        .map(|(m, p)| (p, [p[0] + m.to[0], p[1] + m.to[1]]))
        .collect();
    for (name, at) in names {
        let [x, y] = camera.flat(at);
        if x < 0. || y < 0. || x > w || y > h {
            continue;
        }
        // The nearest place that is clear of numbers and wires.
        let half = text_width(name) * 11. / TEXT / 2.;
        let clear = |&[dx, dy]: &P2| {
            let (x, y) = (x + dx, y + dy);
            let free = |&[mx, my]: &P2| {
                let out = [(x - mx).abs() - half, (y - my).abs() - 6.5];
                out[0].max(0.).hypot(out[1].max(0.)) > MARK + 1.
            };
            let wire = |u: f64, v: f64| {
                let (i, j) = ((u * FINE) as usize + 1, (v * FINE) as usize + 1);
                let part = (u > 0. && v > 0. && i < buffer.w && j < buffer.h)
                    .then(|| shown.get(buffer.part[j * buffer.w + i] as usize));
                part.flatten().is_some_and(|s| is_wire(s.0))
            };
            marks.iter().all(|m| free(&m.1))
                && (-13..=13).all(|v| {
                    let steps = (half / 0.5) as i32;
                    let v = y + f64::from(v) * 0.5;
                    (-steps..=steps).all(|u| !wire(x + f64::from(u) * 0.5, v))
                })
        };
        let mut ways: Vec<P2> = (-15..=15)
            .flat_map(|i| (-12..=12).map(move |j| [f64::from(i) * 2., f64::from(j) * 2.]))
            .collect();
        ways.sort_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
        let [dx, dy] = ways.into_iter().find(clear).unwrap_or_default();
        let (x, y) = (x + dx, y + dy);
        write!(
            texts,
            r##"<text x="{}" y="{}" text-anchor="middle" font-size="11" fill="#6f6f6f" stroke="#fff" stroke-width="3" paint-order="stroke">{}</text>"##,
            number(x),
            number(y + 3.9),
            plain(name)
        )?;
    }
    for l in &f.label {
        let points = l.at.iter().map(place).collect::<Result<Vec<_>>>()?;
        let flat: Vec<P2> = points.into_iter().map(|p| camera.flat(p)).collect();
        let first = *flat.first().context("A label needs a place")?;
        let [x, y] = [first[0] + l.to[0], first[1] + l.to[1]];
        // From each place straight up or down to the height of the text, then along to it.
        // From places above one another first along, then up or down.
        let stacked = flat.len() > 1 && flat.iter().all(|p| (p[0] - first[0]).abs() < 0.5);
        let mut leaders: Vec<Vec<P2>> = Vec::new();
        for p in &flat {
            leaders.push(if (p[1] - y).abs() < 0.5 || (p[0] - x).abs() < 0.5 {
                vec![*p, [x, y]]
            } else if stacked {
                vec![*p, [x, p[1]], [x, y]]
            } else {
                vec![*p, [p[0], y], [x, y]]
            });
        }
        let d = path(&leaders, false);
        write!(
            out,
            r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{GREY}" d="{d}"/>"##
        )?;
        let rows: Vec<&str> = say(&l.text).split('\n').collect();
        let wide = rows.iter().map(|r| text_width(r)).fold(0., f64::max);
        let (anchor, tx, left) = if l.to[0].abs() < 0.5 {
            ("middle", x, x - wide / 2.)
        } else if l.to[0] > 0. {
            ("start", x + 5., x + 5.)
        } else {
            ("end", x - 5., x - 5. - wide)
        };
        let high = TEXT * 1.25;
        let tall = high * rows.len() as f64;
        let top = match (anchor, l.to[1] < 0.) {
            ("middle", true) => y - 4. - tall,
            ("middle", false) => y + 4.,
            _ => y - tall / 2.,
        };
        whole.add([left, top]);
        whole.add([left + wide, top + tall]);
        for (i, row) in rows.iter().enumerate() {
            let ty = top + high * (i as f64 + 0.78);
            let row = plain(row);
            write!(
                texts,
                r#"<text x="{}" y="{}" text-anchor="{anchor}">{row}</text>"#,
                number(tx),
                number(ty)
            )?;
        }
    }
    for (m, (from, [x, y])) in f.mark.iter().zip(marks) {
        let r = MARK;
        let joint = matches!(&m.at, Place::Part(name) if name.contains("Joint"));
        if m.to != [0., 0.] {
            let d = path(&[vec![from, [x, y]]], false);
            write!(
                out,
                r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{BLACK}" stroke-width="1.2" d="{d}"/>"##
            )?;
        }
        let (back, ink) = if joint {
            (BLACK, "#fff")
        } else {
            ("#fff", BLACK)
        };
        whole.add([x - r, y - r]);
        whole.add([x + r, y + r]);
        write!(
            texts,
            r##"<circle cx="{0}" cy="{1}" r="{2}" fill="#fff"/><circle cx="{0}" cy="{1}" r="{r}" fill="{back}" stroke="{BLACK}" stroke-width="1.2"/><text x="{0}" y="{3}" text-anchor="middle" font-size="11" font-weight="700" fill="{ink}">{4}</text>"##,
            number(x),
            number(y),
            r + 2.,
            number(y + 3.9),
            plain(&m.text)
        )?;
        let name = say(&m.name);
        if !name.is_empty() {
            let (side, anchor) = if m.to[0] < 0. {
                (-1., "end")
            } else {
                (1., "start")
            };
            let x = x + side * (r + 5.);
            whole.add([x + side * text_width(name), y]);
            write!(
                texts,
                r##"<text x="{}" y="{}" text-anchor="{anchor}" stroke="#fff" stroke-width="4" paint-order="stroke">{}</text>"##,
                number(x),
                number(y + 4.6),
                plain(name)
            )?;
        }
    }
    let [x0, y0, x1, y1] = whole.0.unwrap();
    let (x0, y0) = (x0 - 3., y0 - 3.);
    let (w, h) = ((x1 - x0 + 3.).ceil(), (y1 - y0 + 3.).ceil());
    Ok(format!(
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}">"##,
            r##"<g fill="none" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round">{}</g>"##,
            r##"<g font-family="-apple-system,BlinkMacSystemFont,'Apple SD Gothic Neo','Noto Sans KR','Malgun Gothic',sans-serif" "##,
            r##"font-size="{}">{}</g></svg>"##,
            "\n"
        ),
        w,
        h,
        number(x0),
        number(y0),
        w,
        h,
        FULL,
        out,
        TEXT,
        texts
    ))
}

/// Draws all figures, or those whose name begins with `only`.
pub fn draw(model: &Path, book: &Path, folder: &Path, only: &str) -> Result<()> {
    let parts = load(model)?;
    let text = std::fs::read_to_string(book).with_context(|| book.display().to_string())?;
    let mut list: Book = toml::from_str(&text).with_context(|| book.display().to_string())?;
    for (name, own) in std::mem::take(&mut list.table) {
        let mut all: toml::Table = toml::from_str(TABLE)?;
        all.extend(own);
        all.insert("name".into(), name.as_str().into());
        list.figure.push(all.try_into().context(name)?);
    }
    for pattern in &list.round {
        ensure!(
            parts.iter().any(|p| matches(pattern, &p.name)),
            "round: no part is called {pattern}"
        );
    }
    ensure!(
        list.figure.iter().any(|f| f.name.starts_with(only)),
        "no figure begins with {only}"
    );
    for word in list.korean.keys() {
        ensure!(
            list.figure.iter().any(|f| f.texts().any(|t| t == word)),
            "korean: no drawing says {word}"
        );
    }
    std::fs::create_dir_all(folder)?;
    let english = Words::new();
    let jobs: Vec<_> = (list.figure.iter())
        .filter(|f| f.name.starts_with(only))
        .flat_map(|f| {
            let both = f.texts().any(|t| list.korean.contains_key(t));
            let one = [("", &english)];
            let two = [(".en", &english), (".ko", &list.korean)];
            let languages = if both { &two[..] } else { &one[..] };
            (languages.iter())
                .map(|&(end, words)| (format!("{}{end}.svg", f.name), f, words))
                .collect::<Vec<_>>()
        })
        .collect();
    // A few at a time, for each takes up to 100 MB.
    for some in jobs.chunks(12) {
        std::thread::scope(|scope| -> Result<()> {
            let (parts, round) = (&parts, &list.round);
            let running: Vec<_> = (some.iter())
                .map(|(file, f, words)| (file, scope.spawn(move || figure(parts, f, round, words))))
                .collect();
            for (file, job) in running {
                let svg = job.join().expect("drawing")?;
                println!("{file:36} {:4} kB", svg.len() / 1000);
                std::fs::write(folder.join(file), svg)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What hides behind a cube adds no line, also not where the drawing is cut off.
    #[test]
    fn hidden_edges_have_no_line() {
        let cube = |x: f64| Part {
            name: format!("cube {x}"),
            points: (0..8)
                .map(|i| [x + (i & 1) as f64, (i >> 1 & 1) as f64, (i >> 2) as f64])
                .collect(),
            faces: [
                [0, 2, 3, 1],
                [4, 5, 7, 6],
                [0, 1, 5, 4],
                [2, 6, 7, 3],
                [0, 4, 6, 2],
                [1, 3, 7, 5],
            ]
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect(),
        };
        let faces = &cube(0.).faces;
        let camera = Camera {
            scale: 100.,
            ..Camera::new([30., 30., 0.])
        };
        let points: Vec<_> = cube(0.).points.iter().map(|&p| camera.see(p)).collect();
        // Seen from a corner all twelve edges are sharp, and three of them lie behind.
        assert_eq!(edges(&points, faces, 32.).len(), 12);
        let draw = |parts: &[Part]| {
            let book: Book = toml::from_str(
                "[[figure]]\nname='a'\nview=[30,30,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=9",
            )
            .unwrap();
            figure(parts, &book.figure[0], &[], &Words::new()).unwrap()
        };
        // A cube right behind the first one adds nothing: the viewer stands in the front, 30 degrees to the right.
        let near = camera.axes[2];
        let mut hidden = cube(0.);
        hidden.name = "hidden".into();
        hidden
            .points
            .iter_mut()
            .for_each(|p| *p = add(mul(sub(*p, [0.5; 3]), 0.5), sub([0.5; 3], mul(near, 3.))));
        let alone = draw(&[cube(0.)]);
        assert_eq!(alone, draw(&[cube(0.), hidden]));
        assert!(alone.contains("<path"));
        // Cut through a cube that hides another one: no line along the cut.
        let cut = |parts: &[Part]| {
            let book: Book = toml::from_str(
                "[[figure]]\nname='a'\nview=[0,0,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=-0.2",
            )
            .unwrap();
            figure(parts, &book.figure[0], &[], &Words::new()).unwrap()
        };
        let mut behind = cube(0.);
        behind.name = "behind".into();
        (behind.points.iter_mut())
            .for_each(|p| *p = [p[0] * 0.5 + 0.2, p[1] + 3., p[2] * 0.6 + 0.2]);
        assert!(!cut(&[cube(0.), behind]).contains("<path"));
    }

    /// The part in hand darkens the plane straight below, also over a gap, in one shape without holes.
    #[test]
    fn a_shade_lies_under_the_part() {
        let block = |[x, y, z]: V3, [u, v, w]: V3| -> Vec<V3> {
            (0..8)
                .map(|i| [[x, u][i & 1], [y, v][i >> 1 & 1], [z, w][i >> 2]])
                .collect()
        };
        let faces: Vec<[usize; 3]> = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3]]
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect();
        let mut camera = Camera::new([0., 45., 0.]);
        (camera.scale, camera.origin) = (5., [-100., -100.]);
        let see = |points: Vec<V3>| points.into_iter().map(|p| camera.see(p)).collect();
        // Two plates with a gap between them, and a box over it.
        let shown: Vec<Shown> = vec![
            ("left", see(block([-9., -9., -1.], [-1., 9., 0.])), &faces),
            ("right", see(block([1., -9., -1.], [9., 9., 0.])), &faces),
            ("box", see(block([-3., -3., 12.], [3., 3., 16.])), &faces),
        ];
        let mut front = Buffer::new(200., 200.);
        for (i, (_, points, faces)) in shown.iter().enumerate() {
            (faces.iter()).for_each(|t| front.triangle(i as u16, t.map(|c| points[c])));
        }
        let s: Shade = toml::from_str("parts = ['box']\nat = 0").unwrap();
        let rings = shadow(&s, &shown, &camera, &front);
        assert_eq!(rings.len(), 1);
        let mut reach = Bounds::default();
        rings[0].iter().for_each(|&p| reach.add(p));
        let [x0, y0, x1, y1] = reach.0.unwrap();
        let half = 15. * 0.5f64.sqrt();
        for (a, b) in [(x0, 85.), (x1, 115.), (y0, 100. - half), (y1, 100. + half)] {
            assert!((a - b).abs() < 0.5, "{a} {b}");
        }
    }
}
