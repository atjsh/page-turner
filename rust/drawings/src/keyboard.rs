//! A keyboard or one half of it, and its views from all sides. Everything is measured on the model. The keys are in `keys`.
mod details;
mod sections;
mod split_air;
mod whole;
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, Words, contour, mm, round, same, words};
use crate::model::{Loop, Model, P2, P3, Span, crossings};
use crate::sheet::{Area, Book, Sheet, grid, letter};
use crate::view::{BOTTOM, FRONT, Look, REAR, RIGHT, TOP};
use anyhow::{Context, Result, ensure};
pub use split_air::split_air;

/// One half, or a keyboard in one piece.
struct Half<'a> {
    m: &'a Model,
    /// Before the names of its parts and of its drawings.
    mark: &'static str,
    title: Words,
    /// Case and keys without the knob, and with it.
    body: Span<3>,
    end: f64,
    knob: Span<3>,
    /// The outer side and the inner one, and where they stand in the view from above.
    outer: f64,
    inner: f64,
    out: crate::figure::Side,
    into: crate::figure::Side,
    ports: Vec<Span<2>>,
    power: Span<2>,
    button: Span<2>,
}

/// What is seen from outside. "@" stands for the half.
const OUTSIDE: [&str; 12] = [
    "@/Deck",
    "@/Base",
    "@/Cap/*",
    "@/Cover/*",
    "@/Knob",
    "@/Door/*",
    "@/Door screw/*",
    "@/Screw/*",
    "@/XIAO/USB-C",
    "@/XIAO/fine/USB-C tongue",
    "@Outlet/Shell",
    "@Outlet/Tongue",
];
const CASE: [&str; 2] = ["@/Deck", "@/Base"];
const KEYS: [&str; 2] = ["@/Cap/*", "@/Cover/*"];
/// What the sections show besides.
const INSIDE: [&str; 15] = [
    "@/Switch/*/Base",
    "@/Switch/*/Cover",
    "@/Switch/*/Stem",
    "@/Stab/*",
    "@/Socket/*/Body",
    "@/Holder/*/Body",
    "@/Cell/*/positive case",
    "@/Cell/*/negative cap",
    "@/XIAO/Board",
    "@/XIAO/Shield",
    "@/Case nut/*",
    "@/Nut/*",
    "@Board/Board",
    "@Board/SW1/*",
    "@Outlet/Wings",
];
const PRINTED: [&str; 6] = [
    "?/Deck",
    "?/Base",
    "?/Cap/*",
    "?/Cover/*",
    "?/Knob",
    "?/Door/*",
];

impl Half<'_> {
    /// The names of its parts.
    fn parts(&self, names: &[&str]) -> Vec<String> {
        let board = if self.mark == "L" { "Power" } else { "Port" };
        let own = |n: &&str| match n.strip_prefix("@Outlet") {
            Some(rest) => (self.mark == "R").then(|| format!("Outlet{rest}")),
            None => Some(n.replace("@Board", board).replace('@', self.mark)),
        };
        names.iter().filter_map(own).collect()
    }
    fn span(&self, names: &[&str]) -> Result<Span<3>> {
        let parts = self.parts(names);
        self.m
            .span(&parts.iter().map(|s| &s[..]).collect::<Vec<_>>())
    }
    fn cut(&self, names: &[&str], axis: usize, at: f64) -> Result<Vec<Loop>> {
        let parts = self.parts(names);
        self.m
            .cut(&parts.iter().map(|s| &s[..]).collect::<Vec<_>>(), axis, at)
    }
    fn named(&self, name: &str) -> String {
        format!("{}-{name}", self.mark.to_lowercase())
    }
    fn view(
        &self,
        name: &str,
        en: &str,
        ko: &str,
        scale: f64,
        look: Look,
        parts: &[&str],
    ) -> Result<Figure> {
        let parts = self.parts(parts);
        Figure::view(
            self.m,
            &self.named(name),
            words(en, ko),
            scale,
            look,
            &parts.iter().map(|s| &s[..]).collect::<Vec<_>>(),
        )
    }
    fn detail(
        &self,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        parts: &[&str],
        crop: Crop,
    ) -> Result<Figure> {
        let parts = self.parts(parts);
        Figure::detail(
            self.m,
            &self.named(name),
            title,
            scale,
            look,
            &parts.iter().map(|s| &s[..]).collect::<Vec<_>>(),
            crop,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn section(
        &self,
        name: &str,
        title: Words,
        scale: f64,
        look: Look,
        at: P3,
        crop: Option<Crop>,
    ) -> Result<Figure> {
        let parts = self.parts(&[&OUTSIDE[..], &INSIDE].concat());
        let mut f = Figure::section(
            self.m,
            &self.named(name),
            title,
            scale,
            look,
            &parts.iter().map(|s| &s[..]).collect::<Vec<_>>(),
            at,
            crop,
        )?;
        f.hatched = PRINTED.to_vec();
        f.faint = self.parts(&INSIDE);
        Ok(f)
    }
}

fn half<'a>(m: &'a Model, mark: &'static str, title: Words) -> Result<Half<'a>> {
    let none = Span {
        low: [0.; 2],
        high: [0.; 2],
    };
    let right = mark == "R";
    let (out, into) = if right { (Right, Left) } else { (Left, Right) };
    let zero = Span {
        low: [0.; 3],
        high: [0.; 3],
    };
    let mut h = Half {
        m,
        mark,
        title,
        body: zero,
        end: 0.,
        knob: zero,
        outer: 0.,
        inner: 0.,
        out,
        into,
        ports: Vec::new(),
        power: none,
        button: none,
    };
    h.body = h.span(&[&CASE[..], &KEYS].concat())?;
    h.knob = h.span(&["@/Knob"])?;
    h.end = h.knob.high[1];
    (h.outer, h.inner) = if right {
        (h.body.high[0], h.body.low[0])
    } else {
        (h.body.low[0], h.body.high[0])
    };
    // The openings in the rear wall, where their edges are straight.
    let wall = h.span(&["@/Base"])?.high[1] - 0.35;
    let base = h.parts(&["@/Base"]).remove(0);
    let mut ports = vec![h.span(&["@/XIAO/USB-C"])?];
    if right {
        ports.push(h.span(&["@Outlet/Shell"])?);
    }
    h.ports = ports
        .iter()
        .map(|p| {
            Ok(m.opening(&base, 1, wall, [p.middle()[0], p.middle()[2]])?
                .span())
        })
        .collect::<Result<_>>()?;
    h.power = m
        .opening(&base, 1, wall, [h.knob.middle()[0], h.ports[0].middle()[1]])?
        .span();
    h.button = h
        .cut(&["@/Knob"], 1, h.end - 0.5)?
        .first()
        .context("no knob")?
        .span();
    Ok(h)
}

/// The round place for a magnet: its middle, its width and the height of its face.
struct Place {
    at: P2,
    wide: f64,
    face: f64,
}
fn place(h: &Half) -> Result<Place> {
    let low = h.body.low[2] + 0.25;
    let all = h.cut(&["@/Base"], 2, low)?;
    let even = |s: &Span<2>| s.size()[0] > 50. && (s.size()[0] - s.size()[1]).abs() < 0.05;
    let ring = all
        .iter()
        .map(Loop::span)
        .find(even)
        .context("no round place")?;
    let at = ring.middle();
    let up = h.cut(&["@/Base"], 0, at[0])?;
    Ok(Place {
        at,
        wide: ring.size()[0],
        face: *crossings(&up, 1, at[1]).first().context("no floor")?,
    })
}

/// Lines closer together than this on paper are one where a whole keyboard is small.
const FAR: f64 = 1.8;

/// The views of one half from its sides.
fn views(h: &Half) -> Result<Vec<Figure>> {
    let ([x0, y0, desk], [x1, y1, top]) = (h.body.low, h.body.high);
    let mid = h.body.middle();
    let left = h.mark != "R";
    let mut figures = Vec::new();

    let above = [&KEYS[..], &["@/Knob"]].concat();
    let mut f = h.view("top", "Top", "윗면", 1., TOP, &above)?;
    f.near = FAR;
    f.short = 4.;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    f.dim(Below, [x0, y0, 0.], [x1, y0, 0.]);
    f.dim(h.out, [h.outer, y0, 0.], [h.knob.middle()[0], h.end, 0.]);
    if left {
        let port = h.ports[0].middle()[0];
        f.plane([[port, y0, 0.], [port, y1, 0.]], 'B', [-1., 0.]);
        let row = h.span(&["@/Cap/D"])?.middle();
        f.plane([[x0, row[1], 0.], [x1, row[1], 0.]], 'N', [0., -1.]);
        f.plane([[row[0], y0, 0.], [row[0], y1, 0.]], 'M', [-1., 0.]);
    } else {
        f.ring([x1 - 2.5, y0 + 2.5, 0.], 4., 'C');
    }
    figures.push(f);

    // Only the keys of the first and the last row, as all of them cover each other.
    let rows = |low: f64, high: f64| -> Vec<String> {
        let pick = |p: &&std::sync::Arc<crate::model::Part>| {
            ["Cap", "Cover"]
                .iter()
                .any(|k| p.name.starts_with(&format!("{}/{k}/", h.mark)))
        };
        let middle = |p: &crate::model::Part| Span::of(p.points.iter().copied()).middle()[1];
        h.m.parts
            .iter()
            .filter(pick)
            .filter(|p| (low..high).contains(&middle(p)))
            .map(|p| p.name.clone())
            .collect()
    };
    let ends = [rows(y0, y0 + 19.), rows(y1 - 19., y1)].concat();
    let parts = [
        &["@/Base", "@/Deck"][..],
        &ends.iter().map(|s| &s[..]).collect::<Vec<_>>(),
    ]
    .concat();
    let mut f = h.view("front", "Front", "앞면", 1., FRONT, &parts)?;
    f.short = 4.;
    f.near = FAR;
    f.anchor = f.at([mid[0], 0., desk]);
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.dim(h.out, [h.outer, 0., desk], [h.outer, 0., top]);
    figures.push(f);

    let mut f = h.view("rear", "Rear", "뒷면", 1., REAR, &OUTSIDE)?;
    f.near = 1.2;
    f.short = 3.;
    f.anchor = f.at([mid[0], 0., desk]);
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    let rear = |q: P2| [q[0], y1, q[1]];
    let near = |x: f64| if x - x0 < x1 - x { x0 } else { x1 };
    for p in h.ports.iter().chain([&h.power]) {
        f.middle(Below, [near(p.middle()[0]), y1, desk], rear(p.middle()), 2.);
    }
    // Seen from behind, the left side stands on the right.
    let first = h.ports[0].middle();
    let side = if near(first[0]) == x0 { Right } else { Left };
    f.middle(side, [near(first[0]), y1, desk], rear(first), 5.2);
    if left {
        f.ring(rear(first), 7., 'E');
        f.ring(rear(h.power.middle()), 5., 'F');
    }
    figures.push(f);

    let mut f = h.view(
        "bottom",
        "Underside",
        "밑면",
        1.,
        BOTTOM,
        &[&CASE[..], &KEYS, &["@/Knob", "@/Door/*", "@/Door screw/*"]].concat(),
    )?;
    f.near = FAR;
    f.short = 4.;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    let p = place(h)?;
    f.middle(
        Below,
        [h.outer, y1, 0.],
        [p.at[0], p.at[1], 0.],
        p.wide / 2.,
    );
    f.middle(
        h.into,
        [h.inner, y0, 0.],
        [p.at[0], p.at[1], 0.],
        p.wide / 2.,
    );
    let turn = (2_f64).sqrt() * p.wide / 4. * if left { -1. } else { 1. };
    f.note(
        [p.at[0] + turn, p.at[1] + turn.abs(), 0.],
        same(format!("Ø{}", mm(p.wide))),
        [turn.signum(), 1.],
    );
    for n in ["1", "2"] {
        let d = h.span(&[&format!("@/Door/{n}")])?;
        let (a, b) = if near(d.middle()[0]) == x0 {
            (d.low[0], x0)
        } else {
            (d.high[0], x1)
        };
        f.dim(Above, [b, y0, 0.], [a, d.low[1], 0.]);
    }
    if left {
        let d = h.span(&["@/Door/1"])?;
        f.strip(
            [d.low[0] - 1., d.low[1], 0.],
            [d.high[0] + 1., d.high[1] + 1., 0.],
            'G',
        );
        let q = [p.at[0], p.at[1] + p.wide / 2., 0.];
        f.ring(q, 3.5, 'H');
    }
    figures.push(f);
    Ok(figures)
}

/// The side that both halves have, with the slope of the keys.
fn side(h: &Half, slope: f64) -> Result<Figure> {
    let ([_, y0, desk], [x1, y1, top]) = (h.body.low, h.body.high);
    let mut f = h.view("side", "Side", "옆면", 1., RIGHT, &OUTSIDE)?;
    f.anchor = f.at([0., h.body.middle()[1], desk]);
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    f.dim(Left, [x1, y0, desk], [x1, y1, top]);
    f.dim(Below, [x1, y0, desk], [x1, h.end, desk]);
    // The upper edge of the case leans as the keys do. The angle stands behind its rear end.
    let rim = contour(
        &h.cut(&["@/Base"], 0, h.outer - 1.)?,
        (1, 1.),
        0.05,
        1.,
        |p| p[0] > y1 - 3.,
    );
    let end = rim
        .iter()
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .context("no edge")?;
    let (s, c) = slope.to_radians().sin_cos();
    f.angle(
        [x1, end[0], end[1]],
        [x1, end[0] + 10. * c, end[1] + 10. * s],
        [x1, end[0] + 10., end[1]],
    );
    Ok(f)
}
