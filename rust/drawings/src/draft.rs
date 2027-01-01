//! Puts the measures and words of a drawing on the page so that no figure touches a line. Lengths are in units of the page,
//! 96 of which are an inch on paper, from the place that is in line with other drawings.
mod place;

use crate::figure::{Crop, Dim, Figure, Mark, Side, hatch};
use crate::model::{P2, Span, matches};
use anyhow::{Context, Result, bail};
use rstar::{AABB, RTree, primitives::Line};
use std::f64::consts::FRAC_1_SQRT_2;
use std::fmt::Write;

pub const BLACK: &str = "#000";
/// Places closer together than this, in mm, are one in a row of figures from a zero line.
const APART: f64 = 0.06;

/// The width of words in letters of this size. The widths are those of common sans serif faces, rather more than less.
pub fn width(text: &str, size: f64) -> f64 {
    let wide = |c: char| match c {
        '가'..='힣' => 0.93,
        ' ' | '.' | ',' | 'i' | 'l' | '(' | ')' | '·' | ':' | '\'' => 0.32,
        'm' | 'w' => 0.88,
        'A'..='Z' | '×' | 'Ø' | '±' | '–' | '≤' => 0.72,
        _ => 0.6,
    };
    text.chars().map(wide).sum::<f64>() * size
}
pub fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
pub fn number(v: f64) -> String {
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// A path of lines that start anew where a move is shorter than going on.
pub fn path<'a>(lines: impl IntoIterator<Item = &'a [P2]>, closed: bool) -> String {
    let mut d = String::new();
    for line in lines {
        let mut from: [i64; 2] = [0; 2];
        for (i, p) in line.iter().enumerate() {
            let to = p.map(|v| (v * 100.).round() as i64);
            if i == 0 {
                write!(d, "M{} {}", number(p[0]), number(p[1])).unwrap();
            } else if to != from {
                let [x, y] = [0, 1].map(|k| number((to[k] - from[k]) as f64 / 100.));
                write!(d, "l{x}{}{y}", if y.starts_with('-') { "" } else { " " }).unwrap();
            }
            from = to;
        }
        if closed {
            d.push('z');
        }
    }
    d
}

fn through([a, b]: [P2; 2], r: &Span<2>) -> bool {
    r.holds(a) || Crop::Box(*r).clip([a, b]).is_some()
}
fn crosses([a, b]: [P2; 2], [c, d]: [P2; 2]) -> bool {
    let side = |p: P2, q: P2, r: P2| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0.
}
fn middle(a: P2, b: P2) -> P2 {
    [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.]
}
fn length(line: &[P2]) -> f64 {
    line.windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum()
}

/// Leaves out what runs along a longer line closer than `near`, as the two edges of a small rounding.
fn single(mut lines: Vec<Vec<P2>>, near: f64) -> Vec<Vec<P2>> {
    lines.sort_by(|a, b| length(b).total_cmp(&length(a)));
    let mut kept: RTree<Line<P2>> = RTree::new();
    let mut out = Vec::new();
    for line in lines {
        let twin = |a: P2, b: P2| {
            let way = [b[0] - a[0], b[1] - a[1]];
            let c = middle(a, b);
            kept.locate_within_distance(c, near * near).any(|l| {
                let other = [l.to[0] - l.from[0], l.to[1] - l.from[1]];
                let turn = (way[0] * other[1] - way[1] * other[0]).abs();
                // Beside it, not where it goes on.
                let along = (c[0] - l.from[0]) * other[0] + (c[1] - l.from[1]) * other[1];
                let long = other[0].hypot(other[1]);
                turn < 0.3 * way[0].hypot(way[1]) * long && (0. ..=long * long).contains(&along)
            })
        };
        let mut fine = vec![line[0]];
        for p in line.windows(2) {
            let parts = (length(p) / (2. * near)).ceil().max(1.);
            fine.extend(
                (1..=parts as usize)
                    .map(|i| [0, 1].map(|k| p[0][k] + (p[1][k] - p[0][k]) * i as f64 / parts)),
            );
        }
        let mut runs: Vec<Vec<P2>> = vec![Vec::new()];
        for p in fine.windows(2) {
            let run = runs.last_mut().unwrap();
            if twin(p[0], p[1]) {
                if !run.is_empty() {
                    runs.push(Vec::new());
                }
            } else {
                if run.is_empty() {
                    run.push(p[0]);
                }
                run.push(p[1]);
            }
        }
        for run in runs.into_iter().filter(|r| r.len() > 1) {
            run.windows(2)
                .for_each(|p| kept.insert(Line::new(p[0], p[1])));
            out.push(simple(&run, 0.04));
        }
    }
    out
}

/// Without the points that are closer to the line than this.
pub fn simple(line: &[P2], near: f64) -> Vec<P2> {
    let (a, b) = (line[0], line[line.len() - 1]);
    let way = [b[0] - a[0], b[1] - a[1]];
    let long = way[0].hypot(way[1]);
    let off = |p: &P2| {
        let d = [p[0] - a[0], p[1] - a[1]];
        // To the piece, not beyond its ends.
        let t = if long < 1e-9 {
            0.
        } else {
            ((d[0] * way[0] + d[1] * way[1]) / (long * long)).clamp(0., 1.)
        };
        (d[0] - t * way[0]).hypot(d[1] - t * way[1])
    };
    let far = (1..line.len().max(2) - 1).max_by(|&i, &j| off(&line[i]).total_cmp(&off(&line[j])));
    match far.filter(|&i| off(&line[i]) > near) {
        Some(i) => {
            let mut out = simple(&line[..=i], near);
            out.pop();
            out.extend(simple(&line[i..], near));
            out
        }
        None => vec![a, b],
    }
}

fn head(tip: P2, [x, y]: P2) -> [P2; 3] {
    let back = [tip[0] - 6. * x, tip[1] - 6. * y];
    [
        tip,
        [back[0] - 1.7 * y, back[1] + 1.7 * x],
        [back[0] + 1.7 * y, back[1] - 1.7 * x],
    ]
}

/// Moves places along a line apart until each has this much room, as little as possible.
fn spread(at: &[f64], room: f64) -> Vec<f64> {
    let mut groups: Vec<(f64, usize)> = Vec::new();
    for &v in at {
        groups.push((v, 1));
        while let [.., (a, n), (b, k)] = groups[..] {
            if b - a >= room * (n + k) as f64 / 2. - 1e-9 {
                break;
            }
            groups.truncate(groups.len() - 2);
            groups.push(((a * n as f64 + b * k as f64) / (n + k) as f64, n + k));
        }
    }
    groups
        .iter()
        .flat_map(|&(c, n)| (0..n).map(move |i| c + (i as f64 - (n as f64 - 1.) / 2.) * room))
        .collect()
}

#[derive(Clone)]
pub struct Draft {
    pub scale: f64,
    text: f64,
    frame: Span<2>,
    lines: Vec<Vec<P2>>,
    outlines: RTree<Line<P2>>,
    /// The outlines of cut faces.
    cut: Vec<Vec<P2>>,
    hatched: Vec<[P2; 2]>,
    thin: Vec<[P2; 2]>,
    dashed: Vec<Vec<P2>>,
    curves: Vec<Vec<P2>>,
    thick: Vec<[P2; 2]>,
    heads: Vec<[P2; 3]>,
    /// The places of all words, and of the lines between two arrow heads.
    words: Vec<Span<2>>,
    rails: Vec<Span<2>>,
    texts: String,
}

/// One way to put a measure on the page.
struct Put {
    rail: Span<2>,
    word: Span<2>,
    thin: Vec<[P2; 2]>,
    dashed: Vec<[P2; 2]>,
    heads: Vec<[P2; 3]>,
}

impl Draft {
    /// Everything of a drawing at a scale in units for each mm, with letters of this size.
    pub fn new(f: &Figure, scale: f64, text: f64, language: usize) -> Result<Self> {
        let to = |p: P2| [(p[0] - f.anchor[0]) * scale, (p[1] - f.anchor[1]) * scale];
        let crop = |lines: &[Vec<P2>]| f.crop.map_or_else(|| lines.to_vec(), |c| c.lines(lines));
        let large = |lines: Vec<Vec<P2>>| {
            lines
                .iter()
                .map(|l| l.iter().map(|&p| to(p)).collect())
                .collect::<Vec<Vec<P2>>>()
        };
        let lines = single(large(crop(&f.seen.lines)).into_iter().collect(), f.near);
        let lines: Vec<Vec<P2>> = lines.into_iter().filter(|l| length(l) > f.short).collect();
        let closed: Vec<Vec<P2>> = f
            .seen
            .faces
            .iter()
            .map(|l| [&l.points[..], &l.points[..1]].concat())
            .collect();
        let cut = large(crop(&closed));
        let pieces = lines
            .iter()
            .chain(&cut)
            .flat_map(|l| l.windows(2).map(|p| Line::new(p[0], p[1])))
            .collect();
        let mut d = Self {
            scale,
            text,
            frame: Span {
                low: to(f.frame.low),
                high: to(f.frame.high),
            },
            outlines: RTree::bulk_load(pieces),
            lines,
            cut,
            hatched: Vec::new(),
            thin: Vec::new(),
            dashed: Vec::new(),
            curves: Vec::new(),
            thick: Vec::new(),
            heads: Vec::new(),
            words: Vec::new(),
            rails: Vec::new(),
            texts: String::new(),
        };
        d.hatch(f, to);
        d.shapes(f, to);
        d.place(f, to, language).with_context(|| f.name.clone())
    }

    fn hatch(&mut self, f: &Figure, to: impl Fn(P2) -> P2) {
        let mut names: Vec<&str> = f
            .seen
            .faces
            .iter()
            .map(|l| &l.part[..])
            .filter(|n| f.hatched.iter().any(|h| matches(h, n)))
            .collect();
        names.dedup();
        for (i, name) in names.iter().enumerate() {
            let all: Vec<Vec<P2>> = f
                .seen
                .faces
                .iter()
                .filter(|l| l.part == **name)
                .map(|l| l.points.iter().map(|&p| to(p)).collect())
                .collect();
            let all: Vec<&[P2]> = all.iter().map(|l| &l[..]).collect();
            self.hatched
                .extend(hatch(&all, if i % 2 == 0 { 45. } else { -45. }, 5.));
        }
        for m in &f.marks {
            if let Mark::Area(outline) = m {
                let all: Vec<P2> = outline.iter().map(|&p| to(p)).collect();
                self.hatched.extend(hatch(&[&all], 45., 6.5));
                self.dashed.push([&all[..], &all[..1]].concat());
            }
        }
        if let Some(c) = f.crop {
            let (m, scale) = (to(c.span().middle()), self.scale);
            let c = match c {
                Crop::Circle(_, r) => Crop::Circle(m, r * scale),
                Crop::Box(b) => Crop::Box(Span {
                    low: to(b.low),
                    high: to(b.high),
                }),
            };
            self.hatched = self.hatched.iter().filter_map(|&l| c.clip(l)).collect();
        }
    }

    fn shapes(&mut self, f: &Figure, to: impl Fn(P2) -> P2) {
        if let Some(Crop::Circle(m, r)) = f.crop {
            self.curves.push(circle(to(m), r * self.scale));
        }
        for m in &f.marks {
            match m {
                Mark::Ghost(line) => self.dashed.push(line.iter().map(|&p| to(p)).collect()),
                Mark::Strip { span, .. } => {
                    let b = Span {
                        low: to(span.low),
                        high: to(span.high),
                    };
                    let line = crate::figure::round(b.grown(2.), 4.);
                    self.dashed.push([&line[..], &line[..1]].concat());
                }
                &Mark::Ring { middle, radius, .. } => {
                    self.dashed.push(circle(to(middle), radius * self.scale))
                }
                _ => {}
            }
        }
    }

    /// Short measures are next to the drawing. One that finds no place goes first in the next attempt.
    fn place(self, f: &Figure, to: impl Fn(P2) -> P2, language: usize) -> Result<Self> {
        let mut dims: Vec<(&Dim, [P2; 2])> = f.dims.iter().map(|m| (m, m.ends.map(&to))).collect();
        let long = |(m, [a, b]): &(&Dim, [P2; 2])| (a[m.side.axis().0] - b[m.side.axis().0]).abs();
        dims.sort_by(|a, b| long(a).total_cmp(&long(b)));
        'again: for _ in 0..40 {
            let mut d = self.clone();
            for m in &f.marks {
                match m {
                    Mark::Steps { side, zero, at } => d.steps(
                        *side,
                        zero * d.scale - f.anchor[side.axis().0] * d.scale,
                        &at.iter().map(|&p| to(p)).collect::<Vec<_>>(),
                    ),
                    &Mark::Angle {
                        corner,
                        from,
                        to: end,
                    } => d.angle(to(corner), from, end),
                    _ => {}
                }
            }
            for m in &f.marks {
                if let Mark::Label(at, text, room) = m {
                    let size = d.text * (room * d.scale / width(&text[language], d.text)).min(1.);
                    let (c, half) = (to(*at), [width(&text[language], size) / 2., size * 0.42]);
                    d.write(&[&text[language]], c, size);
                    d.words.push(Span {
                        low: [c[0] - half[0], c[1] - half[1]],
                        high: [c[0] + half[0], c[1] + half[1]],
                    });
                }
            }
            for m in &f.marks {
                if let Mark::Plane { ends, letter, way } = m {
                    d.plane(ends.map(&to), *letter, *way);
                }
            }
            for i in 0..dims.len() {
                if !d.measure(dims[i].0, dims[i].1) {
                    dims[..=i].rotate_right(1);
                    continue 'again;
                }
            }
            for m in &f.marks {
                match m {
                    Mark::Note {
                        at,
                        text,
                        way,
                        flag,
                    } => d.note(to(*at), &text[language], *way, *flag, 1.)?,
                    Mark::Strip { span, letter } => {
                        let b = Span {
                            low: to(span.low),
                            high: to(span.high),
                        };
                        // A low one has its letter below, where no other lines are.
                        let (m, wide) = (b.middle(), b.size()[0] > b.size()[1]);
                        let right = if m[0] > d.frame.middle()[0] { 1. } else { -1. };
                        let (tip, way) = if wide {
                            ([m[0], b.high[1] + 2.], [0., 1.])
                        } else {
                            ([m[0] + right * (b.size()[0] / 2. + 2.), m[1]], [right, 0.])
                        };
                        d.note(tip, &letter.to_string(), way, None, 1.5)?;
                    }
                    &Mark::Ring {
                        middle,
                        radius,
                        letter,
                    } => {
                        // From the circle outwards, the way that is nearest to the outside.
                        let (c, r) = (to(middle), radius * d.scale);
                        let m = d.frame.middle();
                        let way = [
                            if c[0] < m[0] { -1. } else { 1. },
                            if c[1] < m[1] { -1. } else { 1. },
                        ];
                        let tip = [
                            c[0] + way[0] * r * FRAC_1_SQRT_2,
                            c[1] + way[1] * r * FRAC_1_SQRT_2,
                        ];
                        d.note(tip, &letter.to_string(), way, None, 1.5)?;
                    }
                    _ => {}
                }
            }
            return Ok(d);
        }
        bail!("no room for {}", dims[0].0.text)
    }

    /// No line and no other word is there.
    fn free(&self, word: &Span<2>, apart: f64) -> bool {
        let room = word.grown(2.);
        let near = AABB::from_corners(room.low, room.high);
        let drawn = self
            .outlines
            .locate_in_envelope_intersecting(&near)
            .any(|l| through([l.from, l.to], &room));
        let own = self
            .thin
            .iter()
            .chain(&self.thick)
            .any(|&l| through(l, &room));
        let bent = self
            .curves
            .iter()
            .chain(&self.dashed)
            .flat_map(|c| c.windows(2))
            .any(|p| through([p[0], p[1]], &room));
        let hatch = || self.hatched.iter().any(|&l| through(l, &word.grown(1.)));
        let head = || self.heads.iter().flatten().any(|&p| room.holds(p));
        !drawn
            && !own
            && !bent
            && !self.words.iter().any(|w| w.meets(&word.grown(apart)))
            && !hatch()
            && !head()
    }

    fn write(&mut self, rows: &[&str], [x, y]: P2, size: f64) {
        let tall = size * 1.2;
        for (i, row) in rows.iter().enumerate() {
            let y = y + (i as f64 - (rows.len() as f64 - 1.) / 2.) * tall + size * 0.355;
            let own = if size == self.text {
                String::new()
            } else {
                format!(r#" font-size="{}""#, number(size))
            };
            write!(
                self.texts,
                r#"<text x="{}" y="{}"{own}>{}</text>"#,
                number(x),
                number(y),
                escaped(row)
            )
            .unwrap();
        }
    }

    /// All that is drawn or written.
    pub fn bounds(&self) -> Span<2> {
        let lines = self
            .lines
            .iter()
            .chain(&self.cut)
            .chain(&self.dashed)
            .chain(&self.curves)
            .flatten();
        let thin = self.thin.iter().chain(&self.thick).flatten();
        let mut b = Span::of(lines.chain(thin).copied());
        self.words.iter().for_each(|w| b = b.with(w));
        b.grown(1.5)
    }

    /// Without the element round it. `line` is the width of the outlines.
    pub fn svg(&self, line: f64) -> String {
        let drawn = |d: String, more: &str| {
            if d.is_empty() {
                d
            } else {
                format!(r#"<path{more} d="{d}"/>"#)
            }
        };
        let all = |l: &[Vec<P2>]| path(l.iter().map(|l| &l[..]), false);
        let pairs = |l: &[[P2; 2]]| path(l.iter().map(|l| &l[..]), false);
        let (w, cut) = (number(line), number(line * 1.7));
        format!(
            concat!(
                r#"<g fill="none" stroke="{}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round">{}{}{}"#,
                r#"<g stroke-width=".5" stroke-linecap="butt">{}{}{}</g></g>{}<g font-size="{}" text-anchor="middle">{}</g>"#,
            ),
            BLACK,
            drawn(all(&self.lines), ""),
            drawn(all(&self.cut), &format!(r#" stroke-width="{cut}""#)),
            drawn(pairs(&self.thick), r#" stroke-width="1.8""#),
            drawn(pairs(&self.thin) + &all(&self.curves), ""),
            drawn(pairs(&self.hatched), r#" stroke-width=".35""#),
            drawn(all(&self.dashed), r#" stroke-dasharray="9 2 2 2""#),
            drawn(path(self.heads.iter().map(|h| &h[..]), true), ""),
            number(self.text),
            self.texts,
            w = w,
        )
    }
}

fn circle(m: P2, r: f64) -> Vec<P2> {
    (0..=72)
        .map(|i| {
            let (s, c) = (f64::from(i) * 5.).to_radians().sin_cos();
            [m[0] + r * c, m[1] + r * s]
        })
        .collect()
}

trait Lines {
    fn map_lines(self) -> impl Iterator<Item = Vec<P2>>;
}
impl Lines for Vec<[P2; 2]> {
    fn map_lines(self) -> impl Iterator<Item = Vec<P2>> {
        self.into_iter().map(|l| l.to_vec())
    }
}
