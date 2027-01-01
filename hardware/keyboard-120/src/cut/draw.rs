//! Simple drawings in millimetres, y up, written as SVG for the guide and as PDF for the printer.
use super::*;
use std::fmt::Write;

pub const BLACK: f64 = 0.;
/// The neutral greys of the guides.
pub const THIN: f64 = 0.71;
pub const WASTE: f64 = 0.894;
pub const WHITE: f64 = 1.;

/// Outline width and grey, and the grey of the inside.
#[derive(Clone, Copy)]
pub struct Ink {
    pub line: Option<(f64, f64)>,
    pub fill: Option<f64>,
}
pub const fn line(width: f64, grey: f64) -> Ink {
    Ink {
        line: Some((width, grey)),
        fill: None,
    }
}
pub const fn fill(grey: f64) -> Ink {
    Ink {
        line: None,
        fill: Some(grey),
    }
}
impl Ink {
    pub const fn on(self, grey: f64) -> Self {
        Self {
            fill: Some(grey),
            ..self
        }
    }
}
enum Shape {
    /// Several outlines together, holes included.
    Lines(Vec<Vec<P>>, bool, Ink),
    Circle(P, f64, Ink),
    /// Middle of the text, height of its letters.
    Text(P, f64, f64, bool, String),
}
#[derive(Default)]
pub struct Drawing {
    shapes: Vec<Shape>,
}

/// Strokes of the three names in Hangul, which the fonts of a PDF do not have: in a box of one by one, y up.
fn hangul(c: char) -> Option<Vec<Vec<P>>> {
    let ring = |x: f64, y: f64, r: f64| around([x, y], r).chain([[x + r, y]]).collect::<Vec<_>>();
    Some(match c {
        '한' => vec![
            vec![[0.20, 0.97], [0.42, 0.97]],
            vec![[0.05, 0.82], [0.57, 0.82]],
            ring(0.31, 0.57, 0.14),
            vec![[0.76, 1.0], [0.76, 0.32]],
            vec![[0.76, 0.66], [0.94, 0.66]],
            vec![[0.20, 0.28], [0.20, 0.03], [0.82, 0.03]],
        ],
        '자' => vec![
            vec![[0.05, 0.85], [0.60, 0.85]],
            vec![[0.33, 0.85], [0.28, 0.55], [0.04, 0.22]],
            vec![[0.31, 0.58], [0.60, 0.24]],
            vec![[0.76, 1.0], [0.76, 0.0]],
            vec![[0.76, 0.52], [0.95, 0.52]],
        ],
        '영' => vec![
            ring(0.28, 0.74, 0.20),
            vec![[0.80, 1.0], [0.80, 0.42]],
            vec![[0.50, 0.84], [0.80, 0.84]],
            vec![[0.50, 0.64], [0.80, 0.64]],
            ring(0.52, 0.17, 0.18),
        ],
        _ => return None,
    })
}
/// Widths of Helvetica in thousandths.
fn advance(c: char) -> f64 {
    let w = match c {
        'i' | 'j' | 'l' | '\'' => 222.,
        'I' | '.' | ',' | ':' | ';' | '/' | '\\' | '[' | ']' | 'f' | 't' | ' ' => 278.,
        'r' | '-' | '`' | '(' | ')' => 333.,
        'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' | 'J' => 500.,
        '=' | '+' | '−' => 584.,
        'w' | 'A' | 'B' | 'E' | 'K' | 'P' | 'S' | 'V' | 'X' | 'Y' => 690.,
        'C' | 'D' | 'H' | 'N' | 'R' | 'U' => 722.,
        'F' | 'T' | 'Z' | 'L' => 600.,
        'G' | 'O' | 'Q' => 778.,
        'm' | 'M' => 833.,
        'W' => 944.,
        c if hangul(c).is_some() => 1000.,
        _ => 556.,
    };
    w / 1000.
}
pub fn width(text: &str, size: f64) -> f64 {
    text.chars().map(advance).sum::<f64>() * size
}

/// Points on a circle, against the clock from the right.
fn around([x, y]: P, r: f64) -> impl Iterator<Item = P> {
    (0..48).map(move |i| {
        let t = f64::from(i) * std::f64::consts::TAU / 48.;
        [x + r * t.cos(), y + r * t.sin()]
    })
}

impl Drawing {
    pub fn path(&mut self, points: &[P], ink: Ink) {
        let open = vec![points.to_vec()];
        self.shapes.push(Shape::Lines(open, false, ink));
    }
    /// Where to cut, and only there: a dashed line.
    pub fn cut(&mut self, points: &[P], width: f64) {
        let all = dashes(points, width);
        self.shapes
            .push(Shape::Lines(all, false, line(width, BLACK)));
    }
    pub fn cut_round(&mut self, c: &C, width: f64) {
        for mut q in c.to_polygons() {
            // From a corner, if there is one.
            let n = q.len();
            let sharp = |i: &usize| {
                let (a, b, c) = (q[(i + n - 1) % n], q[*i], q[(i + 1) % n]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
                u[0] * v[0] + u[1] * v[1] < 0.5 * far(a, b) * far(b, c)
            };
            let first = (0..n).find(sharp).unwrap_or(0);
            q.rotate_left(first);
            q.push(q[0]);
            self.cut(&q, width);
        }
    }
    /// A pair of scissors that points along `d` and ends at a point.
    pub fn scissors(&mut self, [x, y]: P, [u, v]: P, size: f64) {
        let p = |a: f64, b: f64| [x + size * (u * a - v * b), y + size * (v * a + u * b)];
        for s in [-1., 1.] {
            self.path(
                &[p(0., 0.1 * s), p(-0.68, -0.13 * s)],
                line(0.07 * size, BLACK),
            );
            self.circle(p(-0.83, -0.2 * s), 0.15 * size, line(0.06 * size, BLACK));
        }
    }
    /// An arrow and the key that a single dome goes to, or with a name before the arrow.
    pub fn goes(&mut self, [x, y]: P, size: f64, room: f64, before: &str, to: &str) {
        let wide = |s: f64| {
            let gap = if before.is_empty() { 0. } else { 0.35 * s };
            (
                width(before, s),
                gap,
                1.1 * s,
                0.35 * s,
                1.06 * width(to, s),
            )
        };
        let sum = |s: f64| {
            let w = wide(s);
            w.0 + w.1 + w.2 + w.3 + w.4
        };
        let size = size.min(size * room / sum(size));
        let w = wide(size);
        let mut at = x - sum(size) / 2.;
        if !before.is_empty() {
            self.text([at + w.0 / 2., y], size, before);
        }
        at += w.0 + w.1;
        self.path(&[[at, y], [at + w.2 * 0.8, y]], line(0.11 * size, BLACK));
        self.arrow([at + w.2, y], [1., 0.], 0.55 * size);
        self.write([at + w.2 + w.3 + w.4 / 2., y], size, BLACK, true, to);
    }
    pub fn area(&mut self, c: &C, ink: Ink) {
        let all = c.to_polygons().into_iter();
        let all = all.map(|q| q.into_iter().collect());
        self.shapes.push(Shape::Lines(all.collect(), true, ink));
    }
    pub fn rect(&mut self, r: Rect, ink: Ink) {
        self.area(&rectangle(r), ink);
    }
    pub fn circle(&mut self, at: P, r: f64, ink: Ink) {
        self.shapes.push(Shape::Circle(at, r, ink));
    }
    pub fn text(&mut self, at: P, size: f64, text: &str) {
        self.write(at, size, BLACK, false, text);
    }
    pub fn write(&mut self, at: P, size: f64, grey: f64, bold: bool, text: &str) {
        if !text.chars().any(|c| hangul(c).is_some()) {
            let text = text.to_string();
            return self.shapes.push(Shape::Text(at, size, grey, bold, text));
        }
        // All in strokes, the slash too.
        let high = size * 0.82;
        let mut x = at[0] - width(text, size) * 0.5;
        for c in text.chars() {
            let strokes = hangul(c).unwrap_or(vec![vec![[0., 0.], [0.25, 1.]]]);
            for s in strokes {
                let s = s
                    .iter()
                    .map(|[u, v]| [x + u * size * 0.95, at[1] + (v - 0.5) * high]);
                let s: Vec<P> = s.collect();
                self.path(&s, line(size * 0.085, grey));
            }
            x += advance(c) * size;
        }
    }
    /// Lines of text under each other round one middle, as large as they fit into this width, at most `size`.
    pub fn label(&mut self, [x, y]: P, size: f64, room: f64, text: &str) {
        let lines: Vec<_> = text.split('|').collect();
        let wide = lines.iter().map(|l| width(l, 1.)).fold(0., f64::max);
        let size = size.min(room / wide).min(room / 1.25 / lines.len() as f64);
        for (i, l) in lines.iter().enumerate() {
            let down = (i as f64 - (lines.len() - 1) as f64 / 2.) * size * 1.05;
            self.text([x, y - down], size, l);
        }
    }
    /// A number or letter on a disc.
    pub fn disc(&mut self, at: P, r: f64, black: bool, text: &str) {
        let (ground, ink) = if black {
            (BLACK, WHITE)
        } else {
            (WHITE, BLACK)
        };
        self.circle(at, r, line(0.12 * r, BLACK).on(ground));
        let size = (1.35 * r).min(1.5 * r / width(text, 1.));
        self.write(at, size, ink, true, text);
    }
    fn arrow(&mut self, [x, y]: P, [u, v]: P, size: f64) {
        let p = |a: f64, b: f64| [x - u * a - v * b, y - v * a + u * b];
        let head = [[x, y], p(size, 0.32 * size), p(size, -0.32 * size)];
        self.shapes
            .push(Shape::Lines(vec![head.to_vec()], true, fill(BLACK)));
    }
    /// A measure along x or y from the middle of a dome to a cut. Its number stands outside the dome, before the cut if
    /// there is room, else behind it with this lean to the side.
    pub fn measure(&mut self, a: P, b: P, size: f64, room: f64, beyond: Option<f64>) {
        let long = far(a, b);
        let d = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        self.path(&[a, b], line(0.05 * size, BLACK));
        self.arrow(b, d, (0.5 * size).min(long * 0.6));
        let text = number(long);
        let (w, h) = (width(&text, size) / 2. + 0.12 * size, 0.42 * size);
        let half = if d[1].abs() < 0.5 { w } else { h };
        // Before the cut, else behind it, or beside the line where another measure comes from there.
        let (mut lean, mut side) = (0., 0.);
        let along = if long - room > 2. * half + 0.3 * size {
            (long + room) / 2. - 0.15 * size
        } else if let Some(by) = beyond {
            lean = by;
            long + half + 0.25 * size
        } else {
            side = 0.72 * size;
            long - half - 0.1 * size
        };
        let at = [
            a[0] + d[0] * along - d[1] * side + lean,
            a[1] + d[1] * along + d[0].abs() * side,
        ];
        self.rect([at[0] - w, at[0] + w, at[1] - h, at[1] + h], fill(WHITE));
        self.text(at, size, &text);
    }

    pub fn svg(&self, [a, b, c, d]: Rect, scale: f64) -> String {
        let (w, h) = ((b - a) * scale, (d - c) * scale);
        let grey = |g: f64| {
            let g = (g * 255.).round() as u8;
            format!("#{g:02x}{g:02x}{g:02x}")
        };
        let n = |v: f64| {
            let t = format!("{v:.2}");
            let t = t.trim_end_matches('0').trim_end_matches('.');
            if t == "-0" {
                "0".to_string()
            } else {
                t.to_string()
            }
        };
        let at = |[x, y]: P| format!("{} {}", n((x - a) * scale), n((d - y) * scale));
        let style = |ink: &Ink| {
            let fill = ink.fill.map_or("none".to_string(), grey);
            let line = ink
                .line
                .map(|(w, g)| format!(" stroke=\"{}\" stroke-width=\"{}\"", grey(g), n(w * scale)));
            format!("fill=\"{fill}\"{}", line.unwrap_or_default())
        };
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"0 0 {0} {1}\"><g stroke-linejoin=\"round\" stroke-linecap=\"round\" text-anchor=\"middle\" font-family=\"-apple-system,BlinkMacSystemFont,'Apple SD Gothic Neo','Noto Sans KR','Malgun Gothic',sans-serif\">",
            n(w),
            n(h)
        );
        for shape in &self.shapes {
            match shape {
                Shape::Lines(all, closed, ink) => {
                    let d = all.iter().map(|q| {
                        let q: Vec<_> = q.iter().map(|p| at(*p)).collect();
                        format!("M{}{}", q.join("L"), if *closed { "Z" } else { "" })
                    });
                    let d = d.collect::<String>();
                    write!(s, "<path d=\"{d}\" {}/>", style(ink))
                }
                Shape::Circle([x, y], r, ink) => write!(
                    s,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" {}/>",
                    n((x - a) * scale),
                    n((d - y) * scale),
                    n(r * scale),
                    style(ink)
                ),
                Shape::Text([x, y], size, g, bold, text) => {
                    let text = text.replace('&', "&amp;").replace('<', "&lt;");
                    let bold = if *bold { " font-weight=\"700\"" } else { "" };
                    write!(
                        s,
                        "<text x=\"{}\" y=\"{}\" font-size=\"{}\" fill=\"{}\"{bold}>{text}</text>",
                        n((x - a) * scale),
                        n((d - y + size * 0.36) * scale),
                        n(size * scale),
                        grey(*g)
                    )
                }
            }
            .expect("a string takes all");
        }
        s + "</g></svg>\n"
    }

    /// The content of a PDF page in points: one part of the drawing in full size in the middle of the paper, with
    /// what else stands on the page, drawn from its lower left corner.
    pub fn page(&self, part: Rect, paper: P, more: impl Fn(&mut Drawing, P)) -> String {
        const K: f64 = 72. / 25.4;
        let [a, b, c, e] = part;
        let corner = [(a + b - paper[0]) / 2. - 3., (c + e - paper[1]) / 2. - 6.];
        let mut rest = Drawing::default();
        more(&mut rest, corner);
        let at = [(a - corner[0]) * K, (c - corner[1]) * K];
        format!(
            "1 J 1 j q {:.3} {:.3} {:.3} {:.3} re W n\n{}Q\n{}",
            at[0],
            at[1],
            (b - a) * K,
            (e - c) * K,
            self.points(corner),
            rest.points(corner)
        )
    }
    fn points(&self, [left, low]: P) -> String {
        const K: f64 = 72. / 25.4;
        let at = |[x, y]: P| format!("{:.3} {:.3}", (x - left) * K, (y - low) * K);
        let mut s = String::new();
        for shape in &self.shapes {
            let ink = match shape {
                Shape::Lines(_, _, ink) | Shape::Circle(_, _, ink) => *ink,
                Shape::Text(_, _, g, _, _) => fill(*g),
            };
            if let Some((w, g)) = ink.line {
                write!(s, "{g:.3} G {:.3} w ", w * K).expect("a string takes all");
            }
            if let Some(g) = ink.fill {
                write!(s, "{g:.3} g ").expect("a string takes all");
            }
            let paint = match (ink.line.is_some(), ink.fill.is_some()) {
                (true, true) => "B*",
                (true, false) => "S",
                _ => "f*",
            };
            match shape {
                Shape::Lines(all, closed, _) => {
                    for q in all {
                        for (i, p) in q.iter().enumerate() {
                            write!(s, "{} {} ", at(*p), if i == 0 { "m" } else { "l" })
                                .expect("a string takes all");
                        }
                        s += if *closed { "h " } else { "" };
                    }
                    s += paint;
                }
                Shape::Circle([x, y], r, _) => {
                    let k = 0.5523 * r;
                    write!(s, "{} m ", at([x + r, *y])).expect("a string takes all");
                    for [a, b, c] in [
                        [[x + r, y + k], [x + k, y + r], [*x, y + r]],
                        [[x - k, y + r], [x - r, y + k], [x - r, *y]],
                        [[x - r, y - k], [x - k, y - r], [*x, y - r]],
                        [[x + k, y - r], [x + r, y - k], [x + r, *y]],
                    ] {
                        write!(s, "{} {} {} c ", at(a), at(b), at(c)).expect("a string takes all");
                    }
                    s += "h ";
                    s += paint;
                }
                Shape::Text([x, y], size, _, bold, text) => {
                    let x = x - width(text, *size) / 2.;
                    let font = if *bold { "B" } else { "F" };
                    let text = text
                        .replace('\\', "\\\\")
                        .replace('(', "\\(")
                        .replace(')', "\\)")
                        .replace('−', "\\226")
                        .replace('×', "\\327")
                        .replace('Ø', "\\330");
                    write!(
                        s,
                        "BT /{font} {:.3} Tf {} Td ({text}) Tj ET",
                        size * K,
                        at([x, y - size * 0.36])
                    )
                    .expect("a string takes all");
                }
            }
            s.push('\n');
        }
        s
    }
}

/// Dashes along a line, each straight part or arc with a dash at both ends. Their length follows the width of the line.
fn dashes(line: &[P], width: f64) -> Vec<Vec<P>> {
    let turn = |w: &[P]| {
        let of = |a: P, b: P| (b[1] - a[1]).atan2(b[0] - a[0]);
        let t = (of(w[1], w[2]) - of(w[0], w[1])).abs();
        t.min(std::f64::consts::TAU - t) > 0.3
    };
    let corners = line.windows(3).enumerate().filter(|(_, w)| turn(w));
    let mut ends = vec![0];
    ends.extend(corners.map(|(i, _)| i + 1));
    ends.push(line.len() - 1);
    let mut out = vec![];
    for e in ends.windows(2) {
        let run = &line[e[0]..=e[1]];
        let mut at = vec![0.];
        for w in run.windows(2) {
            at.push(at[at.len() - 1] + far(w[0], w[1]));
        }
        let long = at[at.len() - 1];
        let point = |s: f64| {
            let i = at.partition_point(|a| *a < s).clamp(1, run.len() - 1);
            let t = (s - at[i - 1]) / (at[i] - at[i - 1]).max(1e-9);
            let (p, q) = (run[i - 1], run[i]);
            [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]
        };
        // A dash of 4 and a gap of 4 widths. The round ends make them 5 and 3.
        let n = ((long / width + 4.) / 8.).round().max(1.);
        let unit = long / (2. * n - 1.);
        for k in 0..n as usize {
            let (a, b) = (2. * k as f64 * unit, (2. * k as f64 + 1.) * unit);
            let mut dash = vec![point(a)];
            dash.extend(
                (0..run.len())
                    .filter(|i| a < at[*i] && at[*i] < b)
                    .map(|i| run[i]),
            );
            dash.push(point(b));
            out.push(dash);
        }
    }
    out
}

/// With one decimal, if it has any.
pub fn number(v: f64) -> String {
    let t = format!("{v:.1}");
    t.strip_suffix(".0").map_or(t.clone(), str::to_string)
}

/// A PDF with these pages of this size in millimetres.
pub fn pdf(title: &str, [w, h]: P, pages: &[String]) -> Vec<u8> {
    let k = 72. / 25.4;
    let n = pages.len();
    let kids = (0..n)
        .map(|i| format!("{} 0 R", 6 + 2 * i))
        .collect::<Vec<_>>();
    let font = |name| {
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding /WinAnsiEncoding >>")
    };
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None >> >>"
            .to_string(),
        format!("<< /Type /Pages /Count {n} /Kids [{}] >>", kids.join(" ")),
        font("Helvetica"),
        font("Helvetica-Bold"),
        format!("<< /Title ({title}) >>"),
    ];
    for (i, page) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Resources << /Font << /F 3 0 R /B 4 0 R >> >> /Contents {} 0 R >>",
            w * k, h * k, 7 + 2 * i
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{page}endstream",
            page.len()
        ));
    }
    let mut out = "%PDF-1.4\n".to_string();
    let mut places = vec![];
    for (i, o) in objects.iter().enumerate() {
        places.push(out.len());
        write!(out, "{} 0 obj\n{o}\nendobj\n", i + 1).expect("a string takes all");
    }
    let table = out.len();
    write!(out, "xref\n0 {}\n0000000000 65535 f \n", places.len() + 1).expect("a string takes all");
    for p in &places {
        writeln!(out, "{p:010} 00000 n ").expect("a string takes all");
    }
    write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{table}\n%%EOF\n",
        places.len() + 1
    )
    .expect("a string takes all");
    out.into_bytes()
}
