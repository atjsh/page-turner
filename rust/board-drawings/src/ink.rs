//! What KiCad has plotted as SVG, in millimetres, and the same written again with far fewer letters.
use anyhow::Result;
use std::{collections::BTreeMap, fmt::Write, path::Path as File};
use usvg::{
    Node, Options, Paint, Tree,
    tiny_skia_path::{Path, PathSegment, Stroke},
};

pub type Point = [f64; 2];

/// One line, or one filled area if it has no width.
pub struct Ink {
    path: Path,
    width: Option<f32>,
    white: bool,
}

/// Everything in a file. Without lettering, KiCad's own designators on top of each other stay away.
pub fn read(file: &File, lettering: bool) -> Result<Vec<Ink>> {
    let mut source = std::fs::read_to_string(file)?;
    while let Some(from) = source
        .find(r#"<g class="stroked-text">"#)
        .filter(|_| !lettering)
    {
        let to = source[from..]
            .find("</g>")
            .map_or(source.len(), |n| from + n + 4);
        source.replace_range(from..to, "");
    }
    // One unit is a millimetre then.
    let options = Options {
        dpi: 25.4,
        ..Default::default()
    };
    let mut all = Vec::new();
    collect(Tree::from_str(&source, &options)?.root(), &mut all);
    Ok(all)
}

fn collect(group: &usvg::Group, all: &mut Vec<Ink>) {
    for node in group.children() {
        match node {
            Node::Group(group) => collect(group, all),
            Node::Path(shape) => {
                let Some(path) = shape.data().clone().transform(shape.abs_transform()) else {
                    continue;
                };
                let white = |paint: &Paint| matches!(paint, Paint::Color(c) if c.red > 127);
                if let Some(fill) = shape.fill() {
                    all.push(Ink {
                        path: path.clone(),
                        width: None,
                        white: white(fill.paint()),
                    });
                }
                if let Some(stroke) = shape.stroke() {
                    let width = Some(stroke.width().get() * shape.abs_transform().sx);
                    all.push(Ink {
                        path,
                        width,
                        white: white(stroke.paint()),
                    });
                }
            }
            _ => {}
        }
    }
}

/// The smallest and largest x and y, without the width of lines.
pub fn bounds<'a>(inks: impl IntoIterator<Item = &'a Ink>) -> Option<[Point; 2]> {
    inks.into_iter()
        .filter_map(|ink| ink.path.compute_tight_bounds())
        .map(|b| {
            [
                [b.left(), b.top()].map(f64::from),
                [b.right(), b.bottom()].map(f64::from),
            ]
        })
        .reduce(join)
}
pub fn join([a, b]: [Point; 2], [c, d]: [Point; 2]) -> [Point; 2] {
    [
        [a[0].min(c[0]), a[1].min(c[1])],
        [b[0].max(d[0]), b[1].max(d[1])],
    ]
}

/// The part of the plane that a drawing shows, in hundredths of a millimetre, for one from below with left and right exchanged.
#[derive(Clone, Copy)]
pub struct View {
    pub frame: [Point; 2],
    pub below: bool,
}

pub fn hundredths(mm: f64) -> i64 {
    (mm * 100.).round() as i64
}

impl View {
    pub fn at(&self, [x, y]: Point) -> [i64; 2] {
        let [[left, top], [right, _]] = self.frame;
        let x = if self.below { right - x } else { x - left };
        [hundredths(x), hundredths(y - top)]
    }

    pub fn size(&self) -> Point {
        let [a, b] = self.frame;
        [b[0] - a[0], b[1] - a[1]]
    }

    /// A whole file around these elements.
    pub fn file(&self, content: &str) -> String {
        let [w, h] = self.size().map(hundredths);
        let [width, height] = [w, h].map(|n| n as f64 / 100.);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}mm" height="{height}mm" viewBox="0 0 {w} {h}" font-family="-apple-system,BlinkMacSystemFont,Arial,sans-serif">{content}</svg>"#
        )
    }

    fn outline(&self, path: &Path, pen: &mut Pen) {
        let point = |p: usvg::tiny_skia_path::Point| self.at([p.x.into(), p.y.into()]);
        let segments: Vec<_> = path.segments().collect();
        // Nothing but curves, as wide as high: KiCad's circles.
        let curved = segments[1..].iter().all(|s| {
            matches!(
                s,
                PathSegment::QuadTo(..) | PathSegment::CubicTo(..) | PathSegment::Close
            )
        });
        let b = path.bounds();
        if curved && segments.len() > 3 && (b.width() - b.height()).abs() < 1e-3 {
            let centre = [b.left() + b.width() / 2., b.top() + b.height() / 2.].map(f64::from);
            return pen.circle(self.at(centre), hundredths(f64::from(b.width()) / 2.));
        }
        for segment in segments {
            match segment {
                PathSegment::MoveTo(p) => pen.start(point(p)),
                PathSegment::LineTo(p) => pen.line(point(p)),
                PathSegment::QuadTo(a, p) => pen.curve('q', &[point(a), point(p)]),
                PathSegment::CubicTo(a, b, p) => pen.curve('c', &[point(a), point(b), point(p)]),
                PathSegment::Close => pen.close(),
            }
        }
    }

    /// Lines of the same width together, and every area on its own. White ones lie below the others.
    pub fn draw(&self, inks: &[Ink], colour: &str) -> String {
        let mut out = String::new();
        for (white, colour) in [(true, "#fff"), (false, colour)] {
            let mut lines = BTreeMap::<i64, Pen>::new();
            let mut areas = String::new();
            for ink in inks.iter().filter(|ink| ink.white == white) {
                if let Some(width) = ink.width {
                    let pen = lines.entry(hundredths(width.into()).max(1)).or_default();
                    self.outline(&ink.path, pen);
                } else {
                    let mut pen = Pen::default();
                    self.outline(&ink.path, &mut pen);
                    areas += &format!(r#"<path d="{}"/>"#, pen.text);
                }
            }
            if !areas.is_empty() {
                out += &format!(r#"<g fill="{colour}">{areas}</g>"#);
            }
            if !lines.is_empty() {
                out += &format!(
                    r#"<g fill="none" stroke="{colour}" stroke-linecap="round" stroke-linejoin="round">"#
                );
                for (width, pen) in lines {
                    out += &format!(r#"<path stroke-width="{width}" d="{}"/>"#, pen.text);
                }
                out += "</g>";
            }
        }
        out
    }

    /// The same as the path of an opening, in which lines count with their width.
    pub fn opening(&self, inks: &[Ink]) -> String {
        inks.iter()
            .filter(|ink| !ink.white)
            .fold(String::new(), |out, ink| {
                let area = match ink.width {
                    None => Some(ink.path.clone()),
                    // A finer step than a hundredth of a millimetre would not be seen.
                    Some(width) => ink.path.stroke(&Stroke { width, ..round() }, 10.),
                };
                area.map_or(out.clone(), |area| {
                    let mut pen = Pen::default();
                    self.outline(&area, &mut pen);
                    format!(r#"{out}<path d="{}"/>"#, pen.text)
                })
            })
    }
}

fn round() -> Stroke {
    use usvg::tiny_skia_path::{LineCap, LineJoin};
    Stroke {
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }
}

/// Writes the data of a path with steps from point to point.
#[derive(Default)]
pub struct Pen {
    pub text: String,
    first: [i64; 2],
    at: [i64; 2],
}

impl Pen {
    fn write(&mut self, letter: char, numbers: &[i64]) {
        self.text.push(letter);
        for (i, n) in numbers.iter().enumerate() {
            if i > 0 && *n >= 0 {
                self.text.push(' ');
            }
            write!(self.text, "{n}").unwrap();
        }
    }
    pub fn start(&mut self, p: [i64; 2]) {
        // Where the line before has ended it goes on.
        if self.text.is_empty() || p != self.at {
            self.write('M', &p);
        }
        (self.first, self.at) = (p, p);
    }
    pub fn line(&mut self, p: [i64; 2]) {
        match [p[0] - self.at[0], p[1] - self.at[1]] {
            [0, 0] => self.write('h', &[0]),
            [x, 0] => self.write('h', &[x]),
            [0, y] => self.write('v', &[y]),
            step => self.write('l', &step),
        }
        self.at = p;
    }
    fn curve(&mut self, letter: char, points: &[[i64; 2]]) {
        let steps: Vec<_> = points
            .iter()
            .flat_map(|p| [p[0] - self.at[0], p[1] - self.at[1]])
            .collect();
        self.write(letter, &steps);
        self.at = points[points.len() - 1];
    }
    fn close(&mut self) {
        self.text.push('z');
        self.at = self.first;
    }
    pub fn circle(&mut self, [x, y]: [i64; 2], r: i64) {
        self.slot([x, y], [x, y], r);
    }
    /// A round hole that was pulled from one point to the other. Its quarters are curves, as a PDF has no arcs and takes
    /// several curves for each.
    pub fn slot(&mut self, a: [i64; 2], b: [i64; 2], r: i64) {
        let [dx, dy] = [(b[0] - a[0]) as f64, (b[1] - a[1]) as f64];
        let long = dx.hypot(dy);
        // Along the way and to its side.
        let along = if long > 0. {
            [dx / long, dy / long]
        } else {
            [1., 0.]
        };
        let r = r as f64;
        let point = |end: [i64; 2], u: f64, v: f64| {
            [
                end[0] + (r * (u * along[0] - v * along[1])).round() as i64,
                end[1] + (r * (u * along[1] + v * along[0])).round() as i64,
            ]
        };
        const K: f64 = 0.5523;
        self.start(point(a, 0., -1.));
        for (end, s) in [(b, 1.), (a, -1.)] {
            if long > 0. {
                self.line(point(end, 0., -s));
            }
            self.curve(
                'c',
                &[
                    point(end, s * K, -s),
                    point(end, s, -s * K),
                    point(end, s, 0.),
                ],
            );
            self.curve(
                'c',
                &[
                    point(end, s, s * K),
                    point(end, s * K, s),
                    point(end, 0., s),
                ],
            );
        }
        self.close();
    }
}
