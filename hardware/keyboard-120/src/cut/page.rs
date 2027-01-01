//! The drawings: two pages of A4 for a printer at 100 %. The first shows the field, the second the single domes.
use super::*;
use crate::board::REAR;
use std::fmt::Write;

const SIZE: P = [297., 210.];
/// Ink that crosses this ring round a dot is scratched through. It lies just outside the hole of the spacer.
const SCRATCH: f64 = 3.0;

const CUT: &str = "stroke='#000' stroke-width='.4'";
const DOME: &str = "stroke='#999' stroke-width='.2'";
const RING: &str = "stroke='#000' stroke-width='.35' stroke-dasharray='1.2 .8'";
const WINDOW: &str = "fill='none' stroke='#000' stroke-width='.3' stroke-dasharray='2 1'";

/// The middle of some points.
fn middle(points: &[P]) -> P {
    [0, 1].map(|i| {
        let v = points.iter().map(|p| p[i]);
        (v.clone().fold(f64::MAX, f64::min) + v.fold(f64::MIN, f64::max)) / 2.
    })
}

struct Page {
    s: String,
    /// What lies in the middle of the page.
    mid: P,
}
fn polygon(outline: &C, at: impl Fn(P) -> P) -> String {
    outline
        .to_polygons()
        .into_iter()
        .flatten()
        .map(|p| {
            let [x, y] = at(p);
            format!("{x:.3},{y:.3} ")
        })
        .collect()
}

impl Page {
    fn new(title: &str, page: usize, mid: P) -> Self {
        let [w, h] = SIZE;
        let s = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='{w}mm' height='{h}mm' viewBox='0 0 {w} {h}' font-family='Helvetica, Arial, sans-serif'>\n<rect width='100%' height='100%' fill='#fff'/>\n"
        );
        let mut p = Self { s, mid };
        p.put([10., 14.], 5., "start", &format!("{title}, {page} of 2"));
        let how = "Seen from above, domes up. Print at 100 %.";
        p.put([10., 20.], 3.5, "start", how);
        // The mark for the scale.
        let small = (1..10).map(|i| (187 + 10 * i, i == 5));
        let small = small.map(|(x, half)| {
            if half {
                format!("M{x} 11.5v5")
            } else {
                format!("M{x} 12.5v3")
            }
        });
        let small = small.collect::<String>();
        p.add(format_args!(
            "<path d='M187 14h100M187 11v6M287 11v6{small}' stroke='#000' stroke-width='.25' fill='none'/>"
        ));
        p.put([237., 21.5], 3.5, "middle", "100 mm");
        p
    }
    fn add(&mut self, line: std::fmt::Arguments) {
        writeln!(self.s, "{line}").expect("a string takes all");
    }
    /// From the sheet to the page.
    fn at(&self, p: P) -> P {
        let [x, y] = self.mid;
        [p[0] - x + SIZE[0] / 2., y - p[1] + SIZE[1] / 2.]
    }
    fn shows(&self, p: P) -> bool {
        within([12., 285., 32., 176.], self.at(p))
    }
    fn put(&mut self, [x, y]: P, size: f64, anchor: &str, t: &str) {
        self.add(format_args!(
            "<text x='{x:.2}' y='{y:.2}' font-size='{size}' text-anchor='{anchor}'>{t}</text>"
        ));
    }
    fn text(&mut self, p: P, size: f64, t: &str) {
        let [x, y] = self.at(p);
        self.put([x, y + size * 0.36], size, "middle", t);
    }
    fn circle(&mut self, p: P, r: f64, style: &str) {
        let [x, y] = self.at(p);
        self.add(format_args!(
            "<circle cx='{x:.3}' cy='{y:.3}' r='{r}' fill='none' {style}/>"
        ));
    }
    fn rect(&mut self, [a, b, c, d]: Rect, style: &str) {
        let ([x, y], w, h) = (self.at([a, d]), b - a, d - c);
        self.add(format_args!(
            "<rect x='{x:.3}' y='{y:.3}' width='{w:.3}' height='{h:.3}' {style}/>"
        ));
    }
    fn cross(&mut self, p: P) {
        let [x, y] = self.at(p).map(|v| v - 3.5);
        self.add(format_args!(
            "<path d='M{x:.3} {y:.3}l7 7m0 -7l-7 7' stroke='#999' stroke-width='.3'/>"
        ));
    }
    fn line(&mut self, [a, b]: [P; 2]) {
        let ([a, b], [c, d]) = (self.at(a), self.at(b));
        self.add(format_args!(
            "<path d='M{a:.3} {b:.3}L{c:.3} {d:.3}' {CUT} stroke-linecap='square'/>"
        ));
    }
    /// What the signs mean, in columns of three.
    fn legend(&mut self, what: &[(&str, &str)]) {
        for (i, (sign, t)) in what.iter().enumerate() {
            let x = 14. + 100. * (i / 3) as f64;
            let y = 184. + 7. * (i % 3) as f64;
            match *sign {
                "cut" => self.add(format_args!("<path d='M{} {y}h8' {CUT}/>", x - 4.)),
                "cross" => self.add(format_args!(
                    "<path d='M{} {}l5 5m0 -5l-5 5' stroke='#999' stroke-width='.3'/>",
                    x - 2.5,
                    y - 2.5
                )),
                "ring" => self.add(format_args!(
                    "<circle cx='{x}' cy='{y}' r='{SCRATCH}' fill='none' {RING}/>"
                )),
                "window" => {
                    self.add(format_args!(
                        "<rect x='{}' y='{}' width='8' height='4.4' {WINDOW}/>",
                        x - 4.,
                        y - 2.2
                    ));
                    self.put([x, y + 1.1], 3., "middle", "W");
                }
                _ => self.put([x, y + 1.6], 4.5, "middle", "1"),
            }
            self.put([x + 7., y + 1.3], 3.5, "start", t);
        }
    }
    /// The boards, small, with the numbers of the single domes.
    fn map(&mut self, plan: &Plan) {
        const K: f64 = 0.3;
        let wide = |h: &Half| {
            let x = h.board.edge.iter().map(|p| p[0]);
            K * (x.fold(0., f64::max) + 8.)
        };
        let mut left = 287. - plan.halves.iter().map(wide).sum::<f64>();
        for (i, h) in plan.halves.iter().enumerate() {
            let at = |[x, y]: P| [left + K * x, 206. - K * y];
            let edge = h.board.edge.iter().map(|p| at(*p));
            let edge = edge.map(|[x, y]| format!("{x:.2},{y:.2} "));
            let edge = edge.collect::<String>();
            self.add(format_args!(
                "<polygon points='{edge}' fill='none' stroke='#000' stroke-width='.25'/>"
            ));
            let single = plan.single.iter().zip(1..).filter(|s| s.0.half == i);
            for (s, n) in single {
                let points = polygon(&plan.outline(s), |[x, y]| at([x - h.x, y]));
                self.add(format_args!(
                    "<polygon points='{points}' fill='none' stroke='#999' stroke-width='.15'/>"
                ));
                let [x, y] = at([s.at[0] - h.x, s.at[1]]);
                self.put([x, y + 1.1], 3., "middle", &i32::to_string(&n));
            }
            left += wide(h);
        }
    }
    fn end(self) -> String {
        self.s + "</svg>\n"
    }
}

impl Plan<'_> {
    pub fn pages(&self, title: &str) -> [String; 2] {
        [self.field(title), self.singles(title)]
    }
    fn field(&self, title: &str) -> String {
        let wide = 15. * U;
        let mut page = Page::new(title, 1, [wide / 2., REAR / 2. + 1.5]);
        for g in self.gone.iter().filter(|g| g[0] < wide && g[1] < 95.) {
            page.cross(*g);
        }
        for (c, _) in &self.kept {
            page.circle(*c, FOOT, DOME);
            page.circle(*c, SCRATCH, RING);
        }
        self.cuts.iter().for_each(|l| page.line(*l));
        for s in self.screws() {
            if around(s, SCREW).any(|p| self.cells.at(p) != 0) {
                page.circle(s, SCREW, CUT);
            }
        }
        for w in &self.windows {
            page.rect(*w, WINDOW);
            page.text([(w[0] + w[1]) / 2., (w[2] + w[3]) / 2.], 3., "W");
        }
        if let [left, right] = &self.halves[..] {
            for (h, name) in [(left, "L"), (right, "R")] {
                let x = middle(&h.board.edge)[0] + h.x;
                page.text([x, REAR + 5.], 6., name);
            }
        }
        page.legend(&[
            ("cut", "cut sheet, foil and spacer"),
            ("cross", "dome goes away"),
            ("ring", "scratch through ink that crosses this ring"),
            (
                "window",
                "cut foil and spacer only, and only if ink is in it",
            ),
        ]);
        page.end()
    }
    fn singles(&self, title: &str) -> String {
        let from: Vec<P> = self.single.iter().map(|s| s.from).collect();
        let mut page = Page::new(title, 2, middle(&from));
        for q in self.all.iter().filter(|q| !from.contains(q)) {
            if page.shows(*q) {
                page.circle(*q, FOOT, DOME);
            }
        }
        for (i, s) in self.single.iter().enumerate() {
            let [a, b, c, d] = self.square_of(s);
            let [x, y] = [s.from[0] - s.at[0], s.from[1] - s.at[1]];
            let points = polygon(&self.outline(s), |[u, v]| page.at([u + x, v + y]));
            page.add(format_args!(
                "<polygon points='{points}' fill='#fff' {CUT}/>"
            ));
            page.circle(s.from, FOOT, DOME);
            // Only the part of the hole within this square, the next one may be close.
            for q in self.screws_near(s) {
                let ([u, v], w, h) = (page.at([a + x, d + y]), b - a, d - c);
                page.add(format_args!(
                    "<clipPath id='c{i}'><rect x='{u:.3}' y='{v:.3}' width='{w:.3}' height='{h:.3}'/></clipPath>"
                ));
                let style = format!("{CUT} clip-path='url(#c{i})'");
                page.circle([q[0] + x, q[1] + y], SCREW, &style);
            }
            page.text(s.from, 5., &(i + 1).to_string());
        }
        page.legend(&[
            ("cut", "cut sheet, foil and spacer"),
            ("number", "its place on the board, see right"),
        ]);
        page.map(self);
        page.end()
    }
}
