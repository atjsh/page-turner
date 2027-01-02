//! A keyboard or one half of it, and its views from all sides. Everything is measured on the model. The keys are in `keys`.
mod details;
mod line120;
mod pro;
mod sections;
mod solid;
mod split;
mod whole;
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, Words, contour, mm, round, same, words};
use crate::model::{Loop, Model, P2, P3, Span, crossings};
use crate::sheet::{Area, Book, Sheet, grid, letter};
use crate::view::{BOTTOM, FRONT, Look, REAR, RIGHT, TOP};
use anyhow::{Context, Result, ensure};
pub use line120::named as line120;
pub use pro::named;
pub use solid::solid;
pub use split::split;

/// One half, or a keyboard in one piece.
struct Half<'a> {
    m: &'a Model,
    /// Before the names of its parts and of its drawings.
    mark: &'static str,
    title: Words,
    /// Case and keys without the knob, and with it.
    body: Span<3>,
    end: f64,
    /// Without cells, and with a jack for the cable to the other half.
    wired: bool,
    jack: bool,
    /// Its case screws go in from below.
    screws: bool,
    knob: Span<3>,
    /// The outer side and the inner one, and where they stand in the view from above.
    outer: f64,
    inner: f64,
    out: crate::figure::Side,
    into: crate::figure::Side,
    ports: Vec<Span<2>>,
    power: Span<2>,
    button: Span<2>,
    /// Where a plane across the rear wall cuts its openings.
    wall: f64,
    /// The places for a magnet.
    magnet: Option<Place>,
}

/// What is seen from outside. "@" stands for the half.
const OUTSIDE: [&str; 15] = [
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
    "@/PCB/Jack",
    "@/PCB/USB",
    "@/PCB/Tongue",
    "@Outlet/Shell",
    "@Outlet/Tongue",
];
const CASE: [&str; 2] = ["@/Deck", "@/Base"];
const KEYS: [&str; 2] = ["@/Cap/*", "@/Cover/*"];
/// What the sections show besides.
const INSIDE: [&str; 21] = [
    "@/Domes/*",
    "@/Sheet/*",
    "@/Foil/*",
    "@/Bar/*",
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
    "@/PCB/Board",
    "@/PCB/Components",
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
        let own = format!("{}/PCB", self.mark);
        let board = match self.mark {
            _ if self.wired => &own[..],
            "R" => "Port",
            _ => "Power",
        };
        let own = |n: &&str| match n.strip_prefix("@Outlet") {
            Some(rest) => (self.mark == "R").then(|| format!("Outlet{rest}")),
            None => Some(n.replace("@Board", board).replace('@', self.mark)),
        };
        names.iter().filter_map(own).collect()
    }
    /// What is seen from above. Covers that are no parts of their own belong to the deck.
    fn surface(&self) -> Vec<&'static str> {
        let covers = self.parts(&["@/Cover/*"]);
        let deck = self.m.pick(&[&covers[0]]).is_empty();
        let more: &[&str] = if deck { &["@/Deck"] } else { &[] };
        // The rear wall where nothing reaches further.
        let rear = self.span(&["@/Base"]).is_ok_and(|b| b.high[1] >= self.end);
        let wall: &[&str] = if rear { &["@/Base"] } else { &[] };
        [&KEYS[..], &["@/Knob", "@/PCB/Jack"], more, wall].concat()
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
    /// The antenna, seen from above.
    fn antenna(&self) -> Result<Span<2>> {
        // Where the model has it, as on a module that lies on its face.
        if let Ok(s) = self.span(&["@/XIAO/Antenna"]) {
            return Ok(Span {
                low: [s.low[0], s.low[1]],
                high: [s.high[0], s.high[1]],
            });
        }
        let [x, y, _] = self.span(&["@/XIAO/Board"])?.low;
        let [low, high] = ANTENNA.map(|p| [x + p[0], y + p[1]]);
        Ok(Span { low, high })
    }
    /// The opening for USB-C, which comes after that for the other half.
    fn usb(&self) -> Span<2> {
        self.ports[self.ports.len() - 1]
    }
    /// With the knob, in two decimals.
    fn size(&self) -> P3 {
        let [x, _, z] = self.body.size();
        [x, self.end - self.body.low[1], z].map(|v| (v * 100.).round() / 100.)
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
        wired: !m.pick(&[&format!("{mark}/PCB/Board")]).is_empty(),
        jack: !m.pick(&[&format!("{mark}/PCB/Jack")]).is_empty(),
        screws: false,
        knob: zero,
        outer: 0.,
        inner: 0.,
        out,
        into,
        ports: Vec::new(),
        power: none,
        button: none,
        wall: 0.,
        magnet: None,
    };
    h.body = h.span(&[&CASE[..], &KEYS].concat())?;
    (h.outer, h.inner) = if right {
        (h.body.high[0], h.body.low[0])
    } else {
        (h.body.low[0], h.body.high[0])
    };
    // The openings in the rear wall, where their edges are straight.
    let base = h.parts(&["@/Base"]).remove(0);
    h.magnet = place(&h)?;
    let (first, second) = if h.jack {
        ("@/PCB/Jack", "@/PCB/USB")
    } else if h.wired {
        ("@/PCB/USB", "")
    } else {
        ("@/XIAO/USB-C", "@Outlet/Shell")
    };
    let port = h.span(&[first])?;
    // The wall leans. Follow its face from below a port on the board or above one on the floor.
    let z0 = if h.wired {
        h.body.low[2] + 1.5
    } else {
        port.high[2] + 1.
    };
    // How far back it is at `z0`, how much it leans, and where a plane cuts the opening at the height `z`.
    let face = |x: f64, z: f64| -> Result<P3> {
        let up = h.cut(&["@/Base"], 0, x)?;
        let at = |z: f64| crossings(&up, 0, z).last().copied().context("no rear wall");
        let (low, lean) = (at(z0)?, at(z0 + 1.)? - at(z0)?);
        Ok([low, lean, low + lean * (z - z0) - 0.35])
    };
    let whole = face(port.middle()[0], port.middle()[2])?;
    // A socket may have more behind its mouth, so the place of each is that of its rear end.
    let mouth = |name: &str, whole: &Span<3>| {
        let parts = h.parts(&[name]);
        let points = m.pick(&[&parts[0]]).into_iter().flat_map(|p| &p.points);
        Span::of(points.filter(|p| p[1] > whole.high[1] - 0.5).copied()).middle()
    };
    let mut mouths = vec![mouth(first, &port)];
    if right {
        mouths.push(mouth(second, &h.span(&[second])?));
    }
    // An opening that leans with the keys is measured where it leaves the wall: followed from two planes to the face.
    let open = |at: P2, [low, lean, wall]: P3| -> Result<Span<2>> {
        let mut a = m.opening(&base, 1, wall, at)?.span();
        let b = m.opening(&base, 1, wall - 0.2, at)?.span();
        let out = |z: f64, before: f64| {
            let rise = (z - before) / 0.2;
            let face = low - lean * z0;
            (z + rise * (face - wall)) / (1. - rise * lean)
        };
        if (a.low[1] - b.low[1]).abs() > 1e-3 {
            (a.low[1], a.high[1]) = (out(a.low[1], b.low[1]), out(a.high[1], b.high[1]));
        }
        Ok(a)
    };
    // The ports of a wired keyboard may lie in hollows of their own.
    let faces: Vec<P3> = (mouths.iter())
        .map(|p| if h.wired { face(p[0], p[2]) } else { Ok(whole) })
        .collect::<Result<_>>()?;
    let ports = (mouths.iter().zip(&faces))
        .map(|(p, &face)| open([p[0], p[2]], face))
        .collect::<Result<_>>()?;
    let wall = faces.last().context("no port")?[2];
    (h.ports, h.wall) = (ports, wall);
    if h.wired {
        h.end = port.high[1].max(h.body.high[1]);
        // No floor is under a screw that goes in from below.
        let screws = h.parts(&["@/Screw/*"]);
        let one = m
            .pick(&[&screws[0]])
            .into_iter()
            .next()
            .context("no screw")?;
        let [x, y, z] = Span::of(one.points.iter().copied()).middle();
        let floor = crossings(&h.cut(&["@/Base"], 0, x)?, 1, y);
        h.screws = !floor.iter().any(|&f| f < z);
        return Ok(h);
    }
    h.knob = h.span(&["@/Knob"])?;
    h.end = h.knob.high[1];
    h.power = open([h.knob.middle()[0], h.ports[0].middle()[1]], whole)?;
    h.button = h
        .cut(&["@/Knob"], 1, h.end - 0.5)?
        .first()
        .context("no knob")?
        .span();
    Ok(h)
}

/// The slope of the keys in degrees, from two keys of the same shape in two rows.
fn slope(h: &Half) -> Result<f64> {
    let (a, b) = (h.span(&["@/Cap/Q"])?, h.span(&["@/Cap/A"])?);
    Ok((a.high[2] - b.high[2])
        .atan2(a.high[1] - b.high[1])
        .to_degrees())
}

/// The round place for a magnet: its middle, its width and the height of its face.
struct Place {
    at: P2,
    wide: f64,
    face: f64,
}
fn place(h: &Half) -> Result<Option<Place>> {
    let low = h.body.low[2] + 0.25;
    let all = h.cut(&["@/Base"], 2, low)?;
    let even = |s: &Span<2>| s.size()[0] > 50. && (s.size()[0] - s.size()[1]).abs() < 0.05;
    let Some(ring) = all.iter().map(Loop::span).find(even) else {
        return Ok(None);
    };
    let at = ring.middle();
    let up = h.cut(&["@/Base"], 0, at[0])?;
    Ok(Some(Place {
        at,
        wide: ring.size()[0],
        face: *crossings(&up, 1, at[1]).first().context("no floor")?,
    }))
}

/// A piece of a section ends so far below the desk, so that the line on it is inside.
const FLOOR: f64 = 0.05;
/// Lines closer together than this on paper are one where a whole keyboard is small.
const FAR: f64 = 1.8;

/// The views of one half from its sides.
fn views(h: &Half) -> Result<Vec<Figure>> {
    let ([x0, y0, desk], [x1, y1, top]) = (h.body.low, h.body.high);
    let mid = h.body.middle();
    let left = h.mark != "R";
    let mut figures = Vec::new();

    let mut f = h.view("top", "Top", "윗면", 1., TOP, &h.surface())?;
    f.near = FAR;
    f.short = 4.;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    f.dim(Below, [x0, y0, 0.], [x1, y0, 0.]);
    let end = if h.jack {
        h.ports[0].middle()[0]
    } else if h.wired {
        // The case itself reaches furthest.
        let names = h.parts(&h.surface());
        let parts = (h.m).pick(&names.iter().map(|s| &s[..]).collect::<Vec<_>>());
        let points = parts.into_iter().flat_map(|p| &p.points);
        let last = points.max_by(|a, b| a[1].total_cmp(&b[1]));
        last.context("no case")?[0]
    } else {
        h.knob.middle()[0]
    };
    f.dim(h.out, [h.outer, y0, 0.], [end, h.end, 0.]);
    if left {
        let port = h.ports[0].middle()[0];
        f.plane([[port, y0, 0.], [port, y1, 0.]], 'B', [-1., 0.]);
        let row = h.span(&["@/Cap/D"])?.middle();
        f.plane([[x0, row[1], 0.], [x1, row[1], 0.]], 'N', [0., -1.]);
        f.plane([[row[0], y0, 0.], [row[0], y1, 0.]], 'M', [-1., 0.]);
    }
    if h.jack && !left {
        let port = h.ports[1].middle()[0];
        f.plane([[port, y0, 0.], [port, y1, 0.]], 'A', [-1., 0.]);
    }
    if h.mark != "L" {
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
    for p in h.ports.iter().chain((!h.wired).then_some(&h.power)) {
        f.middle(Below, [near(p.middle()[0]), y1, desk], rear(p.middle()), 2.);
    }
    // Seen from behind, the left side stands on the right.
    let all = || {
        h.ports
            .iter()
            .chain((!h.wired).then_some(&h.power))
            .map(Span::middle)
    };
    let far = |p: &P2| (p[0] - near(p[0])).abs();
    let first = all()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .context("no port")?;
    let side = |x: f64| if near(x) == x0 { Right } else { Left };
    f.middle(side(first[0]), [near(first[0]), y1, desk], rear(first), 5.2);
    // A socket on the board lies higher than a port on the floor: that height stands at the other end.
    let other = all().filter(|p| (p[1] - first[1]).abs() > 0.05 && near(p[0]) != near(first[0]));
    if let Some(p) = other.min_by(|a, b| far(a).total_cmp(&far(b))) {
        f.middle(side(p[0]), [near(p[0]), y1, desk], rear(p), 5.2);
    }
    if h.jack && left {
        f.ring(rear(h.ports[0].middle()), 5., 'F');
    } else if h.jack || left {
        f.ring(rear(h.usb().middle()), 7., 'E');
    }
    if !h.wired && left {
        f.ring(rear(h.power.middle()), 5., 'F');
    }
    figures.push(f);

    let bottom = [&CASE[..], &KEYS, &["@/Knob", "@/Door/*", "@/Door screw/*"]].concat();
    let mut f = h.view(
        "bottom",
        "Underside",
        "밑면",
        1.,
        BOTTOM,
        if h.wired { &OUTSIDE } else { &bottom },
    )?;
    f.near = FAR;
    f.short = 4.;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    if let Some(p) = &h.magnet {
        let at = [p.at[0], p.at[1], 0.];
        f.middle(Below, [h.outer, y1, 0.], at, p.wide / 2.);
        f.middle(h.into, [h.inner, y0, 0.], at, p.wide / 2.);
        let turn = (2_f64).sqrt() * p.wide / 4. * if left { -1. } else { 1. };
        f.note(
            [at[0] + turn, at[1] + turn.abs(), 0.],
            same(format!("Ø{}", mm(p.wide))),
            [turn.signum(), 1.],
        );
        if left {
            f.ring([at[0], at[1] + p.wide / 2., 0.], 3.5, 'H');
        }
    } else {
        // Without it the size stands here too.
        f.dim(Below, [x0, y1, 0.], [x1, y1, 0.]);
        f.dim(Left, [x1, y0, 0.], [x1, y1, 0.]);
    }
    if h.wired {
        if left && h.screws {
            f.ring(h.span(&["@/Screw/0"])?.middle(), 3.5, 'G');
        }
        figures.push(f);
        return Ok(figures);
    }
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
    }
    figures.push(f);
    Ok(figures)
}

/// The side from the right, with the slope of the keys.
fn side(h: &Half, slope: f64) -> Result<Figure> {
    let ([_, y0, desk], [x1, y1, top]) = (h.body.low, h.body.high);
    // Of the keys only the last of each row, which hides the others.
    let keys = h.parts(&["@/Cap/*"]);
    let last = h.m.pick(&[&keys[0]]).into_iter().filter(|p| {
        let s = Span::of(p.points.iter().copied());
        let beside = |q: &Span<3>| (q.middle()[1] - s.middle()[1]).abs() < 9.;
        let row = h.m.pick(&[&keys[0]]);
        let row = row.iter().map(|p| Span::of(p.points.iter().copied()));
        row.filter(beside).all(|q| q.high[0] <= s.high[0])
    });
    let last: Vec<String> = last.map(|p| p.name.clone()).collect();
    let shown: Vec<&str> = (OUTSIDE.into_iter())
        .filter(|n| *n != "@/Cap/*")
        .chain(last.iter().map(|n| &n[..]))
        .collect();
    let mut f = h.view("side", "Side", "옆면", 1., RIGHT, &shown)?;
    f.anchor = f.at([0., h.body.middle()[1], desk]);
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    f.dim(Left, [x1, y0, desk], [x1, y1, top]);
    f.dim(Below, [x1, y0, desk], [x1, h.end, desk]);
    // The upper edge of the case leans as the keys do. The angle stands behind its rear end.
    let rim = contour(&h.cut(&["@/Base"], 0, x1 - 1.)?, (1, 1.), 0.05, 1., |p| {
        p[0] > y1 - 3.
    });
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

/// What the numbers in the drawings of the free places stand for.
fn notes(halves: bool, switch: Switch, magnet: bool) -> Vec<Words> {
    let pick = |two: [&'static str; 2], one: [&'static str; 2]| if halves { two } else { one };
    let note = |en: String, ko: String| words(&en, &ko);
    let (wide, high, way, travel) = (mm(PLUG_WIDE), mm(PLUG_HIGH), mm(SWITCH), mm(switch.travel));
    let mut out = Vec::new();
    let [en, ko] = pick([", one in each half", ", 양쪽에 하나씩"], ["", ""]);
    out.push(note(
        format!("Antenna{en}. Keep metal away from here, above and below too."),
        format!("안테나{ko}. 위와 아래를 포함해 금속을 가까이 두지 마세요."),
    ));
    let [en, ko] = pick([", 3×", ", 3곳"], ["", ""]);
    out.push(note(
        format!("USB-C plug{en}. Its housing may be up to {wide} × {high}."),
        format!("USB-C 플러그{ko}. 플러그 몸체는 최대 {wide} × {high}입니다."),
    ));
    let [en, ko] = pick([", 2×", ", 2곳"], ["", ""]);
    out.push(note(
        format!("Power switch{en}. It moves {way}."),
        format!("전원 스위치{ko}. {way} 움직입니다."),
    ));
    out.push(note(
        format!("Keys. They go down {travel}."),
        format!("키. {travel} 내려갑니다."),
    ));
    let [en, ko] = pick(["4×", "4개"], ["2×", "2개"]);
    out.push(note(
        format!("Battery doors, {en}. They come off downwards."),
        format!("배터리 문, {ko}. 아래로 빠집니다."),
    ));
    if halves && magnet {
        out.push(words(
            "Magnet place, one under each half. No other metal between it and the stand.",
            "자석 자리, 양쪽에 하나씩. 거치대와의 사이에 다른 금속이 없어야 합니다.",
        ));
    }
    out
}

/// The same for a keyboard without cells.
fn wired_notes(halves: bool, switch: Switch, magnet: bool) -> Vec<Words> {
    let (wide, high, travel) = (mm(PLUG_WIDE), mm(PLUG_HIGH), mm(switch.travel));
    let mut out = vec![
        words(
            &format!("USB-C plug. Housing up to {wide} × {high}."),
            &format!("USB-C 플러그. 몸체는 최대 {wide} × {high}입니다."),
        ),
        words(
            &format!("Keys. They go down {travel}."),
            &format!("키. {travel} 내려갑니다."),
        ),
    ];
    if halves {
        let link = mm(LINK_PLUG);
        let plugs = words(
            &format!("Four-pole 3.5 mm plugs, 2×. Housing up to Ø{link}."),
            &format!("3.5 mm 4극 플러그 2곳. 몸체 지름은 최대 {link}입니다."),
        );
        out.insert(0, plugs);
    }
    if halves && magnet {
        out.push(words(
            "Magnet place, one under each half. No other metal between it and the stand.",
            "자석 자리, 양쪽에 하나씩. 거치대와의 사이에 다른 금속이 없어야 합니다.",
        ));
    }
    out
}
