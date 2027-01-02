//! What a drawing needs from the board and schematic files beside KiCad's plots: designators, holes and the facts of the table.
use crate::ink::{Point, hundredths};
use anyhow::{Context, Result, ensure};
use lexpr::Value;
use pcb_check::{all, at, field, text};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

pub fn parse(file: &Path) -> Result<Value> {
    Ok(lexpr::from_str(&std::fs::read_to_string(file)?)?)
}

fn point(v: &Value, key: &'static str) -> Option<Point> {
    let p = all(v, key).next()?;
    Some([p.get(1)?.as_f64()?, p.get(2)?.as_f64()?])
}
fn on(v: &Value, layer: &str) -> bool {
    all(v, "layer").any(|l| text(l, 1).is_ok_and(|name| name == layer))
}

/// A designator in the middle of its part, as large as it can be there.
pub struct Label {
    pub name: String,
    pub at: Point,
    pub size: f64,
}
impl Label {
    fn width(&self) -> f64 {
        LETTER * self.size * self.name.len() as f64
    }
}
/// The width of a letter to its size.
const LETTER: f64 = 0.62;

/// The designators of one side that its silkscreen does not show. Parts with an outline on both sides have one on each.
/// On a dense board those of parts without an outline are on the part, not below it.
pub fn labels(board: &Value, side: char, dense: bool) -> Result<Vec<Label>> {
    let silk: Vec<_> = all(board, "gr_text")
        .filter(|t| on(t, &format!("{side}.SilkS")))
        .filter_map(|t| text(t, 1).ok()?.split_whitespace().next())
        .collect();
    let mut labels: Vec<Label> = Vec::new();
    for part in all(board, "footprint") {
        let property = |name| all(part, "property").find(|p| text(p, 1).is_ok_and(|n| n == name));
        let reference = property("Reference").context("Missing Reference")?;
        let name = text(reference, 2)?;
        // Holes for screws are no parts.
        let hole = all(part, "attr").any(|a| {
            a.list_iter()
                .unwrap()
                .any(|v| v.as_symbol() == Some("board_only"))
        });
        // KiCad hides the designator on a few of the silkscreens.
        let printed =
            on(reference, &format!("{side}.SilkS")) && all(reference, "hide").next().is_none();
        if hole || printed || silk.contains(&name) {
            continue;
        }
        let fab = |side: char| -> Vec<Point> {
            let layer = format!("{side}.Fab");
            ["fp_line", "fp_rect", "fp_circle", "fp_arc", "fp_poly"]
                .iter()
                .flat_map(|kind| all(part, kind))
                .filter(|shape| on(shape, &layer))
                .flat_map(|shape| {
                    if let (Some([x, y]), Some([a, b])) =
                        (point(shape, "center"), point(shape, "end"))
                    {
                        let r = (x - a).hypot(y - b);
                        return vec![[x - r, y - r], [x + r, y + r]];
                    }
                    let corners = all(shape, "pts").flat_map(|pts| all(pts, "xy"));
                    let corners =
                        corners.filter_map(|p| Some([p.get(1)?.as_f64()?, p.get(2)?.as_f64()?]));
                    let ends = ["start", "mid", "end"]
                        .into_iter()
                        .filter_map(|key| point(shape, key));
                    corners.chain(ends).collect()
                })
                .collect()
        };
        let mut points = fab(side);
        if points.is_empty() {
            let own = text(field(part, "layer")?, 1)?.starts_with(side);
            if !own || !fab(if side == 'F' { 'B' } else { 'F' }).is_empty() {
                continue;
            }
            points = all(part, "pad")
                .filter_map(|pad| point(pad, "at"))
                .collect();
        }
        let range = |i: usize| {
            let along = points.iter().map(|p| p[i]);
            [
                along.clone().fold(f64::MAX, f64::min),
                along.fold(f64::MIN, f64::max),
            ]
        };
        let [[left, right], [top, mut bottom]] = [range(0), range(1)];
        let [u, mut v] = [(left + right) / 2., (top + bottom) / 2.];
        // Nothing but a row of holes: below them.
        if bottom - top < 0.1 && !dense {
            v += 1.8;
            bottom = top + 1.2;
        }
        let [x, y, turn] = at(part)?;
        let (s, c) = turn.to_radians().sin_cos();
        let [wide, high] = if s.abs() > 0.7 {
            [bottom - top, right - left]
        } else {
            [right - left, bottom - top]
        };
        let mut label = Label {
            name: name.to_owned(),
            at: [x + u * c + v * s, y - u * s + v * c],
            size: (wide / (LETTER * name.len() as f64))
                .min(high)
                .clamp(0.8, 1.6),
        };
        // Below the designator that is already there.
        while labels.iter().any(|l| {
            (l.at[0] - label.at[0]).abs() < (l.width() + label.width()) / 2.
                && (l.at[1] - label.at[1]).abs() < l.size
        }) {
            label.at[1] += 2.;
        }
        labels.push(label);
    }
    Ok(labels)
}

/// The ends of the longer edges of the outline. The steps of its curves are shorter.
pub fn corners(board: &Value) -> Vec<Point> {
    let edges = all(board, "gr_line").filter(|line| on(line, "Edge.Cuts"));
    let ends = edges.filter_map(|line| Some([point(line, "start")?, point(line, "end")?]));
    ends.filter(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1]) > 2.5)
        .flatten()
        .collect()
}
/// The middles of the holes for screws and for the machine that puts the parts on.
pub fn screws(board: &Value) -> Result<Vec<Point>> {
    let mut places = Vec::new();
    for part in all(board, "footprint") {
        let name = all(part, "property").find(|p| text(p, 1).is_ok_and(|n| n == "Reference"));
        let name = text(name.context("Missing Reference")?, 2)?.trim_end_matches(char::is_numeric);
        if ["H", "TH"].contains(&name) {
            let [x, y, _] = at(part)?;
            places.push([x, y]);
        }
    }
    Ok(places)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bare,
    Plated,
    /// Joins the two sides and takes no part.
    Via,
}
/// From one point to the other, which are the same for a round one.
pub struct Hole {
    pub kind: Kind,
    pub wide: f64,
    pub ends: [Point; 2],
}
impl Hole {
    /// Its kind, width and length, in hundredths of a millimetre.
    pub fn size(&self) -> (Kind, i64, i64) {
        let [[a, b], [c, d]] = self.ends;
        (
            self.kind,
            hundredths(self.wide),
            hundredths(self.wide + (c - a).hypot(d - b)),
        )
    }
}

/// The holes as in the drill files for the board maker.
pub fn holes(files: &BTreeMap<std::ffi::OsString, String>) -> Result<Vec<Hole>> {
    let mut holes = Vec::new();
    for (name, text) in files
        .iter()
        .filter(|(name, _)| name.to_string_lossy().ends_with(".drl"))
    {
        let bare = name.to_string_lossy().ends_with("-NPTH.drl");
        ensure!(text.contains("\nMETRIC\n"), "Drill file not in mm");
        let (mut tools, mut via, mut tool) = (BTreeMap::new(), false, None);
        for line in text.lines() {
            if let Some(what) = line.strip_prefix("; #@! TA.AperFunction,") {
                via = what.contains("ViaDrill");
            } else if let Some((number, wide)) =
                line.strip_prefix('T').and_then(|rest| rest.split_once('C'))
            {
                let wide: f64 = wide.parse()?;
                // The pads of the contact fields have vias of their own, which KiCad counts as holes for parts.
                let kind = if bare {
                    Kind::Bare
                } else if via || wide < 0.45 {
                    Kind::Via
                } else {
                    Kind::Plated
                };
                tools.insert(number.to_owned(), (kind, wide));
            } else if let Some(number) = line.strip_prefix('T') {
                tool = tools.get(number).copied();
            } else if line.starts_with('X') {
                let place = |text: &str| -> Result<Point> {
                    let (x, y) = text
                        .trim_start_matches('X')
                        .split_once('Y')
                        .context("Place of a hole")?;
                    Ok([x.parse()?, -y.parse::<f64>()?])
                };
                let (from, to) = line.split_once("G85").unwrap_or((line, line));
                let (kind, wide) = tool.context("Hole without a tool")?;
                holes.push(Hole {
                    kind,
                    wide,
                    ends: [place(from)?, place(to)?],
                });
            }
        }
    }
    Ok(holes)
}

#[derive(Serialize)]
pub struct Facts {
    pub layers: usize,
    pub thickness: f64,
    /// Nothing if the board file leaves it open.
    pub colour: Option<String>,
    pub finish: Option<String>,
    pub parts: usize,
}

pub fn facts(board: &Value, schematic: &Value) -> Result<Facts> {
    let layers = field(board, "layers")?.list_iter().unwrap();
    let setup = field(board, "setup")?;
    let stack = all(setup, "stackup").next();
    let word = |v: &Value, key: &'static str| Some(text(all(v, key).next()?, 1).ok()?.to_owned());
    let mask =
        stack.and_then(|s| all(s, "layer").find(|l| text(l, 1).is_ok_and(|name| name == "F.Mask")));
    let is = |symbol: &Value, key: &'static str| word(symbol, key).as_deref() == Some("yes");
    let parts = all(schematic, "symbol").filter(|s| is(s, "in_bom") && !is(s, "dnp"));
    let names = parts
        .flat_map(|s| all(s, "property"))
        .filter(|p| text(p, 1).is_ok_and(|n| n == "Reference"));
    Ok(Facts {
        layers: layers
            .filter(|l| {
                l.get(1)
                    .and_then(Value::as_str)
                    .is_some_and(|name| name.ends_with(".Cu"))
            })
            .count(),
        thickness: field(field(board, "general")?, "thickness")?
            .get(1)
            .and_then(Value::as_f64)
            .context("Thickness")?,
        colour: mask.and_then(|mask| word(mask, "color")),
        finish: stack.and_then(|stack| word(stack, "copper_finish")),
        parts: names
            .filter(|p| {
                !text(p, 2).is_ok_and(|name| name.starts_with('#') || name.starts_with("TP"))
            })
            .count(),
    })
}
