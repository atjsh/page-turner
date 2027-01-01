//! KiCad data shared by the electrical and mechanical checks.
pub mod gerber;

use anyhow::{Context, Result, ensure};
use indexmap::IndexMap;
use lexpr::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn kicad(args: &[&str], input: &Path, output: &Path) -> Result<()> {
    let cli = env::var_os("KICAD_CLI")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mac = Path::new("/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli");
            if cfg!(target_os = "macos") && mac.is_file() {
                mac.to_owned()
            } else {
                "kicad-cli".into()
            }
        });
    let run = Command::new(&cli)
        .args(args)
        .arg("--output")
        .arg(output)
        .arg(input)
        .output()
        .with_context(|| {
            format!(
                "Cannot run {}. Set KICAD_CLI to the KiCad 10 executable",
                cli.display()
            )
        })?;
    ensure!(
        run.status.success(),
        "KiCad {} failed\n{}{}{}",
        args.join(" "),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr),
        fs::read_to_string(output).unwrap_or_default()
    );
    Ok(())
}

// IPC-2581 omits footprint-local Fab rectangles and replaces corner arcs by
// chords. Read the source drawing for mechanical dimensions in both checks.
#[derive(Debug, PartialEq)]
pub struct Pad {
    pub number: String,
    pub kind: String,
    pub shape: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub d: f64,
    pub turn: f64,
    pub drill: Vec<f64>,
    /// Soldered at the factory: the stencil has an opening here.
    pub paste: bool,
    pub u: f64,
    pub v: f64,
}
pub struct Part {
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub side: String,
    pub pads: Vec<Pad>,
    pub fab: Vec<[f64; 4]>,
    pub props: IndexMap<String, String>,
}
pub struct Board {
    pub name: String,
    pub path: PathBuf,
    pub thickness: f64,
    pub origin: [f64; 2],
    pub parts: IndexMap<String, Part>,
    pub edge: Vec<[f64; 2]>,
    pub cutouts: Vec<Vec<[f64; 2]>>,
}
pub const PAGE_ORIGIN: [f64; 2] = [120., 90.];
pub const SPLIT_ORIGIN: [f64; 2] = [39., 172.9];

pub fn all<'a>(v: &'a Value, name: &'a str) -> impl Iterator<Item = &'a Value> {
    v.list_iter()
        .into_iter()
        .flatten()
        .filter(move |x| x.get(0).and_then(Value::as_symbol) == Some(name))
}
pub fn field<'a>(v: &'a Value, key: &'static str) -> Result<&'a Value> {
    all(v, key).next().with_context(|| format!("Missing {key}"))
}
pub fn text(v: &Value, i: usize) -> Result<&str> {
    v.get(i)
        .and_then(|v| v.as_str().or_else(|| v.as_symbol()))
        .context("Expected text")
}
fn num(v: &Value, i: usize) -> Result<f64> {
    v.get(i)
        .and_then(Value::as_f64)
        .context("Expected coordinate")
}
fn xy(v: &Value, key: &'static str) -> Result<[f64; 2]> {
    let p = field(v, key)?;
    Ok([num(p, 1)?, num(p, 2)?])
}
pub fn at(v: &Value) -> Result<[f64; 3]> {
    let t = field(v, "at")?;
    Ok([
        num(t, 1)?,
        num(t, 2)?,
        t.get(3).and_then(Value::as_f64).unwrap_or(0.),
    ])
}

// Preserve KiCad's integer nanometres through origin shifts and quarter turns.
// Even a residual at zero can change a circular hole's triangulation.
fn mm(a: f64) -> f64 {
    (a * 1e6).round() / 1e6
}

fn footprint(f: &Value, [ox, oy]: [f64; 2]) -> Result<Part> {
    let kind = text(f, 1)?.rsplit(':').next().unwrap().to_owned();
    let [x, y, turn] = at(f)?;
    let (x, y) = (mm(x - ox), mm(oy - y));
    let side = text(field(f, "layer")?, 1)?.to_owned();
    let mut props = IndexMap::new();
    for p in all(f, "property") {
        props.insert(text(p, 1)?.to_owned(), text(p, 2)?.to_owned());
    }
    let mut pads = Vec::new();
    for p in all(f, "pad") {
        let [u, b, angle] = at(p)?;
        let v = -b;
        let [w, d] = xy(p, "size")?;
        let drill = all(p, "drill")
            .flat_map(|q| q.list_iter().unwrap())
            .filter_map(Value::as_f64)
            .collect();
        let layers = field(p, "layers")?.list_iter().into_iter().flatten();
        let paste = layers
            .filter_map(Value::as_str)
            .any(|l| l.ends_with(".Paste"));
        let (s, c) = turn.to_radians().sin_cos();
        let (px, py) = (x + u * c - v * s, y + u * s + v * c);
        let (px, py) = if turn % 90. == 0. {
            (mm(px), mm(py))
        } else {
            (px, py)
        };
        pads.push(Pad {
            number: text(p, 1)?.into(),
            kind: text(p, 2)?.into(),
            shape: text(p, 3)?.into(),
            x: px,
            y: py,
            w,
            d,
            turn: angle,
            drill,
            paste,
            u,
            v,
        });
    }
    pads.sort_by(|a, b| {
        a.number
            .cmp(&b.number)
            .then(a.x.total_cmp(&b.x))
            .then(a.y.total_cmp(&b.y))
    });
    let mut fab = Vec::new();
    for g in all(f, "fp_rect") {
        if text(field(g, "layer")?, 1)? == format!("{}.Fab", &side[..1]) {
            let [a, b] = xy(g, "start")?;
            let [c, d] = xy(g, "end")?;
            fab.push([a.min(c), a.max(c), -b.max(d), -b.min(d)]);
        }
    }
    fab.sort_by(|a, b| (a[0] - a[1]).total_cmp(&(b[0] - b[1])));
    Ok(Part {
        kind,
        x,
        y,
        turn,
        side,
        pads,
        fab,
        props,
    })
}

type Point = [f64; 2];
fn dist(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn contours(doc: &Value, [ox, oy]: Point) -> Result<Vec<Vec<Point>>> {
    let mut lines = Vec::new();
    for g in all(doc, "gr_line").chain(all(doc, "gr_arc")) {
        if text(field(g, "layer")?, 1)? != "Edge.Cuts" {
            continue;
        }
        let point = |key| -> Result<_> {
            let [x, y] = xy(g, key)?;
            Ok([mm(x - ox), mm(oy - y)])
        };
        let mut line = vec![point("start")?];
        // shortcut: one chord on either side of the midpoint for these small corner arcs.
        if all(g, "mid").next().is_some() {
            line.push(point("mid")?)
        }
        line.push(point("end")?);
        lines.push(line);
    }
    let mut loops = Vec::new();
    while let Some(mut path) = lines.pop() {
        let mut end = *path.last().unwrap();
        while dist(path[0], end) >= 0.01 {
            let gap = |q: &Vec<Point>| dist(end, q[0]).min(dist(end, *q.last().unwrap()));
            let (i, q) = lines
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| gap(a).total_cmp(&gap(b)))
                .context("Open Edge.Cuts")?;
            ensure!(gap(q) < 0.01, "Disconnected Edge.Cuts");
            let mut q = lines.remove(i);
            if dist(end, *q.last().unwrap()) < dist(end, q[0]) {
                q.reverse()
            }
            path.extend_from_slice(&q[1..]);
            end = *q.last().unwrap();
        }
        loops.push(path)
    }
    let area = |p: &Vec<Point>| {
        p.windows(2)
            .map(|p| p[0][0] * p[1][1] - p[0][1] * p[1][0])
            .sum::<f64>()
            .abs()
    };
    loops.sort_by(|a, b| area(b).total_cmp(&area(a)));
    ensure!(!loops.is_empty(), "Missing Edge.Cuts");
    Ok(loops)
}

impl Board {
    pub fn read(path: &Path, origin: Point) -> Result<Self> {
        let name = path
            .file_stem()
            .context("Missing board name")?
            .to_string_lossy()
            .into_owned();
        let doc = lexpr::from_str(
            &fs::read_to_string(path).with_context(|| path.display().to_string())?,
        )?;
        let thickness = num(field(field(&doc, "general")?, "thickness")?, 1)?;
        let mut cutouts = contours(&doc, origin)?;
        let edge = cutouts.remove(0);
        let mut parts = IndexMap::new();
        for f in all(&doc, "footprint") {
            let part = footprint(f, origin)?;
            let key = part
                .props
                .get("Reference")
                .context("Missing Reference")?
                .clone();
            ensure!(
                parts.insert(key.clone(), part).is_none(),
                "Duplicate footprint {key}"
            );
        }
        Ok(Self {
            name,
            path: path.to_owned(),
            thickness,
            origin,
            parts,
            edge,
            cutouts,
        })
    }
}
