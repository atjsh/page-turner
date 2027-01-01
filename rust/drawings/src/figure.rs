//! One drawing: what it shows, and what is written on it. All places are in mm on the page, to the right and down.
use crate::model::{Loop, Model, P2, P3, Part, Span, crossings};
use crate::view::{self, Look, Seen};
use anyhow::{Result, ensure};
use std::sync::Arc;

/// English and Korean.
pub type Words = [String; 2];

pub fn words(en: &str, ko: &str) -> Words {
    [en.into(), ko.into()]
}
pub fn same(text: impl Into<String>) -> Words {
    let text = text.into();
    [text.clone(), text]
}
/// Two decimals everywhere.
pub fn mm(v: f64) -> String {
    format!("{:.2}", v.abs())
}

/// The side of a drawing that a measure stands on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Above,
    Below,
    Left,
    Right,
}
use Side::*;
impl Side {
    /// The axis on the page along which it measures, and the way out.
    pub fn axis(self) -> (usize, f64) {
        match self {
            Above => (0, -1.),
            Below => (0, 1.),
            Left => (1, -1.),
            Right => (1, 1.),
        }
    }
}

/// A distance along a side.
#[derive(Clone, Debug)]
pub struct Dim {
    pub ends: [P2; 2],
    pub side: Side,
    /// Whether an end is the middle of something, and how far its line goes on beyond that.
    pub middle: [bool; 2],
    pub over: f64,
    pub text: String,
}

#[derive(Clone, Debug)]
pub enum Mark {
    /// Distances from a zero line: the places, each with its figure.
    Steps { side: Side, zero: f64, at: Vec<P2> },
    /// Words with a line to a place, in the direction of `way`. The number of a note stands in a box before them.
    Note {
        at: P2,
        text: Words,
        way: P2,
        flag: Option<usize>,
    },
    /// Between two directions from a corner, in degrees from the right, clockwise.
    Angle { corner: P2, from: f64, to: f64 },
    /// What a detail shows.
    Ring {
        middle: P2,
        radius: f64,
        letter: char,
    },
    /// What a detail shows that is not round.
    Strip { span: Span<2>, letter: char },
    /// Where a section goes, and the way the viewer looks.
    Plane {
        ends: [P2; 2],
        letter: char,
        way: P2,
    },
    /// Something that is not there, or there at another time.
    Ghost(Vec<P2>),
    /// A place to keep free.
    Area(Vec<P2>),
    /// Words on the thing itself, with the room there is for them.
    Label(P2, Words, f64),
}

#[derive(Clone, Copy, Debug)]
pub enum Crop {
    Circle(P2, f64),
    Box(Span<2>),
}
impl Crop {
    pub fn span(&self) -> Span<2> {
        match *self {
            Self::Circle(m, r) => Span { low: m, high: m }.grown(r),
            Self::Box(b) => b,
        }
    }
    /// The part of a line inside.
    pub fn clip(&self, [a, b]: [P2; 2]) -> Option<[P2; 2]> {
        let d = [b[0] - a[0], b[1] - a[1]];
        let (mut from, mut to) = (0_f64, 1_f64);
        match *self {
            Self::Circle(m, r) => {
                let f = [a[0] - m[0], a[1] - m[1]];
                let (p, q) = (d[0] * d[0] + d[1] * d[1], f[0] * d[0] + f[1] * d[1]);
                let root = q * q - p * (f[0] * f[0] + f[1] * f[1] - r * r);
                if p < 1e-15 || root <= 0. {
                    return None;
                }
                (from, to) = (
                    from.max((-q - root.sqrt()) / p),
                    to.min((-q + root.sqrt()) / p),
                );
            }
            Self::Box(b) => {
                for i in 0..2 {
                    if d[i].abs() < 1e-12 {
                        if a[i] < b.low[i] || a[i] > b.high[i] {
                            return None;
                        }
                    } else {
                        let (p, q) = ((b.low[i] - a[i]) / d[i], (b.high[i] - a[i]) / d[i]);
                        (from, to) = (from.max(p.min(q)), to.min(p.max(q)));
                    }
                }
            }
        }
        let at = |t: f64| [a[0] + d[0] * t, a[1] + d[1] * t];
        (from < to).then(|| [at(from), at(to)])
    }
    pub fn lines(&self, all: &[Vec<P2>]) -> Vec<Vec<P2>> {
        let mut out: Vec<Vec<P2>> = Vec::new();
        for line in all {
            let mut run: Vec<P2> = Vec::new();
            for w in line.windows(2) {
                let Some([a, b]) = self.clip([w[0], w[1]]) else {
                    continue;
                };
                if run.last() != Some(&a) {
                    out.push(std::mem::replace(&mut run, vec![a]));
                }
                run.push(b);
            }
            out.push(run);
        }
        out.retain(|l| l.len() > 1);
        out
    }
}

#[derive(Clone)]
pub struct Figure {
    pub name: String,
    pub title: Words,
    /// On paper.
    pub scale: f64,
    pub look: Look,
    parts: Vec<Arc<Part>>,
    /// A place in the plane that cuts them.
    cut: Option<P3>,
    /// Empty until `draw`.
    pub seen: Seen,
    /// Parts that only hide others, and are drawn where the plane cuts them.
    pub faint: Vec<String>,
    /// The parts whose cut faces are hatched. The others are outlines.
    pub hatched: Vec<&'static str>,
    /// What the measures stand around.
    pub frame: Span<2>,
    pub crop: Option<Crop>,
    /// The place that is in line with those of the drawings above, below and beside it.
    pub anchor: P2,
    pub dims: Vec<Dim>,
    pub marks: Vec<Mark>,
    /// Lines closer together than this on paper, in units of 1/96 inch, are one.
    pub near: f64,
    /// Lines shorter than this, in the same units, are left out.
    pub short: f64,
    /// All that a phone shows, if the whole is too fine for it.
    pub narrow: Option<Span<2>>,
    /// What a phone shows one below the other in place of the whole, if that is too wide for it. Their lines are those of the whole.
    pub rows: Vec<Figure>,
}

impl Figure {
    /// All of some parts from one side.
    pub fn view(
        m: &Model,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        parts: &[&str],
    ) -> Result<Self> {
        Self::make(m, name, title, scale, look, parts, None, None)
    }

    /// What lies beyond a plane through a place, across the way of the viewer.
    #[allow(clippy::too_many_arguments)]
    pub fn section(
        m: &Model,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        parts: &[&str],
        at: P3,
        crop: Option<Crop>,
    ) -> Result<Self> {
        Self::make(m, name, title, scale, look, parts, Some(at), crop)
    }

    pub fn detail(
        m: &Model,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        parts: &[&str],
        crop: Crop,
    ) -> Result<Self> {
        Self::make(m, name, title, scale, look, parts, None, Some(crop))
    }

    #[allow(clippy::too_many_arguments)]
    fn make(
        m: &Model,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        parts: &[&str],
        cut: Option<P3>,
        crop: Option<Crop>,
    ) -> Result<Self> {
        let parts: Vec<Arc<Part>> = m.pick(parts).into_iter().cloned().collect();
        ensure!(!parts.is_empty(), "{name}: no parts");
        let frame = crop.map_or_else(
            || {
                Span::of(
                    parts
                        .iter()
                        .flat_map(|p| p.points.iter().map(|&q| look.flat(q))),
                )
            },
            |c| c.span(),
        );
        Ok(Self {
            name: name.into(),
            title,
            scale,
            look,
            hatched: Vec::new(),
            faint: Vec::new(),
            frame,
            crop,
            anchor: frame.middle(),
            dims: Vec::new(),
            marks: Vec::new(),
            near: 0.9,
            short: 1.,
            narrow: None,
            rows: Vec::new(),
            parts,
            cut,
            seen: Seen::default(),
        })
    }

    /// Finds the lines and faces, which takes up to some seconds.
    pub fn draw(mut self) -> Result<Self> {
        let parts: Vec<&Arc<Part>> = self.parts.iter().collect();
        self.seen = view::look(
            &parts,
            &self.look,
            self.cut,
            self.crop.map(|c| c.span().grown(0.01)),
            &self.faint,
        )?;
        for r in &mut self.rows {
            r.seen = self.seen.clone();
        }
        Ok(self)
    }

    pub fn at(&self, p: P3) -> P2 {
        self.look.flat(p)
    }
    pub fn flat(&self, all: &[P3]) -> Vec<P2> {
        all.iter().map(|&p| self.at(p)).collect()
    }

    pub fn dim(&mut self, side: Side, a: P3, b: P3) -> &mut Dim {
        self.measure(side, self.at(a), self.at(b))
    }
    /// From an edge to a middle.
    pub fn middle(&mut self, side: Side, a: P3, b: P3, over: f64) -> &mut Dim {
        let d = self.dim(side, a, b);
        (d.middle, d.over) = ([false, true], over);
        d
    }
    /// From one middle to another.
    pub fn between(&mut self, side: Side, a: P3, b: P3, over: f64) -> &mut Dim {
        let d = self.dim(side, a, b);
        (d.middle, d.over) = ([true; 2], over);
        d
    }
    pub fn measure(&mut self, side: Side, a: P2, b: P2) -> &mut Dim {
        let i = side.axis().0;
        self.dims.push(Dim {
            ends: [a, b],
            side,
            middle: [false; 2],
            over: 0.,
            text: mm(a[i] - b[i]),
        });
        self.dims.last_mut().unwrap()
    }
    pub fn steps(&mut self, side: Side, zero: P3, at: &[P3]) {
        let (zero, at) = (self.at(zero)[side.axis().0], self.flat(at));
        self.marks.push(Mark::Steps { side, zero, at });
    }
    pub fn note(&mut self, at: P3, text: Words, way: P2) {
        let at = self.at(at);
        self.marks.push(Mark::Note {
            at,
            text,
            way,
            flag: None,
        });
    }
    pub fn flag(&mut self, at: P3, flag: usize, text: Words, way: P2) {
        let at = self.at(at);
        self.marks.push(Mark::Note {
            at,
            text,
            way,
            flag: Some(flag),
        });
    }
    pub fn ring(&mut self, middle: P3, radius: f64, letter: char) {
        let middle = self.at(middle);
        self.marks.push(Mark::Ring {
            middle,
            radius,
            letter,
        });
    }
    pub fn strip(&mut self, a: P3, b: P3, letter: char) {
        let span = Span::of([self.at(a), self.at(b)]);
        self.marks.push(Mark::Strip { span, letter });
    }
    pub fn plane(&mut self, ends: [P3; 2], letter: char, way: P2) {
        let ends = ends.map(|p| self.at(p));
        self.marks.push(Mark::Plane { ends, letter, way });
    }
    pub fn ghost(&mut self, outline: &[P3]) {
        let line = self.flat(outline);
        self.marks.push(Mark::Ghost(line));
    }
    pub fn label(&mut self, at: P3, text: Words, room: f64) {
        let at = self.at(at);
        self.marks.push(Mark::Label(at, text, room));
    }
    /// An angle at a corner between two places.
    pub fn angle(&mut self, corner: P3, from: P3, to: P3) {
        let [corner, from, to] = [corner, from, to].map(|p| self.at(p));
        let way = |p: P2| (p[1] - corner[1]).atan2(p[0] - corner[0]).to_degrees();
        self.marks.push(Mark::Angle {
            corner,
            from: way(from),
            to: way(to),
        });
    }
    pub fn area(&mut self, outline: &[P3]) {
        let line = self.flat(outline);
        self.marks.push(Mark::Area(line));
    }
}

/// The lines of a hatching in even-odd fashion: the turn in degrees and the distance, in the units of the outlines.
pub fn hatch(outlines: &[&[P2]], turn: f64, gap: f64) -> Vec<[P2; 2]> {
    let (s, c) = turn.to_radians().sin_cos();
    // Turned so that the lines are level.
    let to = |p: P2| [c * p[0] + s * p[1], c * p[1] - s * p[0]];
    let back = |p: P2| [c * p[0] - s * p[1], s * p[0] + c * p[1]];
    let all: Vec<Vec<P2>> = outlines
        .iter()
        .map(|o| o.iter().map(|&p| to(p)).collect())
        .collect();
    let b = Span::of(all.iter().flatten().copied());
    let mut out = Vec::new();
    let mut y = ((b.low[1] / gap).floor() + 0.5) * gap;
    while y < b.high[1] {
        let mut at: Vec<f64> = Vec::new();
        for o in &all {
            for (i, a) in o.iter().enumerate() {
                let e = o[(i + 1) % o.len()];
                if (a[1] > y) != (e[1] > y) {
                    at.push(a[0] + (y - a[1]) / (e[1] - a[1]) * (e[0] - a[0]));
                }
            }
        }
        at.sort_by(f64::total_cmp);
        out.extend(
            at.as_chunks::<2>()
                .0
                .iter()
                .map(|x| [back([x[0], y]), back([x[1], y])]),
        );
        y += gap;
    }
    out
}

/// A rectangle with round corners, as points.
pub fn round(b: Span<2>, r: f64) -> Vec<P2> {
    let ([x0, y0], [x1, y1]) = (b.low, b.high);
    let corners = [
        ([x1 - r, y1 - r], 0.),
        ([x0 + r, y1 - r], 90.),
        ([x0 + r, y0 + r], 180.),
        ([x1 - r, y0 + r], 270.),
    ];
    let arc = |(m, from): (P2, f64)| {
        (0..=8).map(move |i| {
            let (s, c) = (from + 11.25 * f64::from(i)).to_radians().sin_cos();
            [m[0] + r * c, m[1] + r * s]
        })
    };
    corners.into_iter().flat_map(arc).collect()
}

/// The outline of a part in a cut that goes round a place, the smallest one.
pub fn around(all: &[Loop], at: P2) -> Option<&Loop> {
    let area = |l: &Loop| l.span().size()[0] * l.span().size()[1];
    all.iter()
        .filter(|l| l.holds(at))
        .min_by(|a, b| area(a).total_cmp(&area(b)))
}

/// The points where the outer contour on one side bends, at least `near` off a straight line and `apart` from each other. The side
/// is an axis, and -1 for its lower end.
pub fn contour(
    all: &[Loop],
    (axis, way): (usize, f64),
    near: f64,
    apart: f64,
    keep: impl Fn(&P2) -> bool,
) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::new();
    for l in all {
        // Starts at a corner.
        let first = (0..l.points.len())
            .max_by(|&i, &j| {
                (way * l.points[i][0] + l.points[i][1])
                    .total_cmp(&(way * l.points[j][0] + l.points[j][1]))
            })
            .unwrap_or(0);
        let mut line = l.points.clone();
        line.rotate_left(first);
        line.push(line[0]);
        for p in crate::draft::simple(&line, near) {
            let outside = [-0.03, 0.03].iter().any(|d| {
                crossings(all, axis, p[1 - axis] + d)
                    .iter()
                    .all(|&c| c * way < p[axis] * way + 0.04)
            });
            if outside && keep(&p) && !out.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < apart)
            {
                out.push(p);
            }
        }
    }
    out
}
