//! Draw the guide and check and pack its moving illustrations.
//! cargo run --release -p assembly-guide -- <product> [figure]
//!
//! The model is a GLB in millimetres with z up and one node for each part. Figures are listed in a TOML file.
//! Outlines are found on the triangles and tested against a depth buffer, then written as SVG paths.

use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde::{Deserialize, Serialize};

mod diagram;
mod holder;
mod lines;
mod projection;
mod steps;
use diagram::figure;
use lines::*;
use projection::*;
mod check;
mod motion;
mod volume;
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
/// The smallest bend in degrees that gets a line. Round parts have facets of 30 with some scatter. The player has the same limit,
/// but for parts whose facets bend more after packing.
const BEND: f64 = 34.;
/// Radius of the circle round a number.
const MARK: f64 = 8.5;
/// Free space round what matters in a square, as a share of its side.
const RIM: f64 = 0.034;
/// What the pictures for the lists of parts have in common.
const TABLE: &str = "view = [25, 35, 0]\nsize = [88, 56]\nthin = ['*']";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    #[serde(default)]
    wire: Vec<String>,
    #[serde(default)]
    joint: Vec<String>,
    /// Solder of earlier steps, which is there before a wire is laid to it. All other solder comes with its wire.
    #[serde(default)]
    made: Vec<String>,
    /// Figures that only lay wires, because the text solders both ends in other steps.
    #[serde(default)]
    elsewhere: Vec<String>,
    /// Parts whose rounded edges get a thin line, in all figures.
    #[serde(default)]
    round: Vec<String>,
    /// The cells, each with the spring under it and the leaf over its edge. Their movements are in `cell.json`.
    #[serde(default)]
    holder: Vec<[String; 3]>,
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
    #[serde(default)]
    // Paired part patterns and their maximum interference volume in cubic mm.
    contact: Vec<(String, String, f64)>,
    #[serde(default)]
    fit: BTreeMap<String, String>,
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
    /// The smallest bend in degrees that gets a line, by default `BEND`.
    bend: Option<f64>,
    /// Left, top, right and bottom edge of the page in units of the drawing. Pictures of one step with the same view, size and
    /// frame stay in place from one to the next. Without it the page is as large as what is drawn.
    page: Option<[f64; 4]>,
    /// Space around the frame in mm that is still drawn. A square goes on to its edges, everything beyond is cut off.
    crop: Option<f64>,
    /// Whether it fills a square, the frame of a step. By default a crop and a movement do.
    square: Option<bool>,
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
    /// Black areas: what is soldered or touched now, and letters.
    #[serde(default)]
    black: Vec<String>,
    /// The shadow of the part in hand on the place where it lands, or the opening that takes it.
    #[serde(default)]
    shade: Vec<Shade>,
    /// Playback time including all movements. A straight insertion takes 1.5 seconds.
    seconds: Option<f64>,
    /// Optional group of steps sharing a smaller download.
    #[serde(default)]
    file: String,
    /// The wires in the order they are laid, each with the names of its legs.
    #[serde(default)]
    lay: Vec<Vec<String>>,
    /// Solder of those wires that only the player lays.
    #[serde(default)]
    drops: Vec<String>,
    /// Solder of earlier steps, besides that of the whole book.
    #[serde(default)]
    made: Vec<String>,
    /// The drawing shows the end of the movement. The player still starts at its beginning.
    #[serde(default)]
    landed: bool,
    #[serde(default, rename = "move")]
    moves: Vec<Move>,
    #[serde(default)]
    arrow: Vec<Arrow>,
    #[serde(default)]
    label: Vec<Label>,
    #[serde(default)]
    mark: Vec<Mark>,
    #[serde(default)]
    measure: Vec<Measure>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Move {
    /// Product track and its two times, usually backwards from the explorer.
    play: Option<(String, f64, f64)>,
    /// Fraction of this step used by the movement.
    during: Option<[f64; 2]>,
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
#[derive(Deserialize, Serialize)]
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
}

/// A distance along the page in mm, beside what it measures.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Measure {
    from: Place,
    to: Place,
    /// Where its line stands on the page, in pixels from the left (`x`) or from the top (`y`) of the frame.
    x: Option<f64>,
    y: Option<f64>,
    /// The distance in space, for a line that the view shortens.
    #[serde(default)]
    real: bool,
    /// Digits behind the point.
    #[serde(default)]
    digits: usize,
}

/// Points in mm and triangles.
struct Part {
    name: String,
    points: Vec<V3>,
    faces: Vec<[usize; 3]>,
}

/// A part after the movements for this figure, with its rounded edges.
struct Shown<'a> {
    name: &'a str,
    points: Vec<V3>,
    faces: &'a [[usize; 3]],
    rounds: Vec<[V3; 2]>,
}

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
fn normal([a, b, c]: [V3; 3]) -> V3 {
    cross(sub(b, a), sub(c, a))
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

#[derive(Parser)]
struct Args {
    product: String,
    #[arg(default_value = "")]
    figure: String,
}

fn main() -> Result<()> {
    let Args {
        product,
        figure: only,
    } = Args::parse();
    ensure!(
        !product.is_empty()
            && product
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "invalid product name"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let model = root.join("var/manual").join(format!("{product}.glb"));
    let manual = root.join("hardware").join(&product).join("manual");
    let book = manual.join("figures.toml");
    let site = root.join("apps/website");
    let folder = site.join("src/manual").join(&product);
    let only = only.as_str();
    let parts = load(&model)?;
    let text = std::fs::read_to_string(&book).with_context(|| book.display().to_string())?;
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
        list.figure
            .iter()
            .any(|f| only.is_empty() || f.name == only),
        "no figure named {only}"
    );
    for word in list.korean.keys() {
        ensure!(
            list.figure.iter().any(|f| f.texts().any(|t| t == word)),
            "korean: no drawing says {word}"
        );
    }
    std::fs::create_dir_all(&folder)?;
    let tracks = manual.join("tracks.json");
    let mut tracks = if tracks.exists() {
        serde_json::from_slice(&std::fs::read(tracks)?)?
    } else {
        motion::Tracks::default()
    };
    if !list.holder.is_empty() {
        let own = std::fs::read(root.join("hardware/common/cell.json"))?;
        holder::fill(
            &mut list,
            &parts,
            &serde_json::from_slice(&own)?,
            &mut tracks,
        )?;
    }
    let file = site.join("public").join(format!("{product}.steps.glb.gz"));
    let mut views = BTreeMap::new();
    let english = Words::new();
    let jobs: Vec<_> = list
        .figure
        .iter()
        .filter(|f| only.is_empty() || f.name == only)
        .flat_map(|f| {
            if f.texts().any(|t| list.korean.contains_key(t)) {
                vec![
                    (format!("{}.en.svg", f.name), f, &english),
                    (format!("{}.ko.svg", f.name), f, &list.korean),
                ]
            } else {
                vec![(format!("{}.svg", f.name), f, &english)]
            }
        })
        .collect();
    // A few at a time, for each takes up to 100 MB.
    for some in jobs.chunks(4) {
        std::thread::scope(|scope| -> Result<()> {
            let (parts, book, tracks) = (&parts, &list, &tracks);
            let running: Vec<_> = (some.iter())
                .map(|(file, f, words)| {
                    (
                        file,
                        f,
                        scope.spawn(move || figure(parts, f, book, words, tracks)),
                    )
                })
                .collect();
            for (file, f, job) in running {
                let (svg, viewport) = job.join().expect("drawing")?;
                views.insert(f.name.as_str(), viewport);
                println!("{file:36} {:4} kB", svg.len() / 1000);
                std::fs::write(folder.join(file), svg)?;
            }
            Ok(())
        })?;
    }
    steps::build(
        root,
        &model,
        &parts,
        &list,
        &tracks,
        (&file, &folder),
        &views,
    )
}

#[cfg(test)]
mod tests;
