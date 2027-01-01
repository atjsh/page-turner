//! The keys in their own plane, without the slope: where each one is, and one keycap in detail.
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, Words, contour, mm, same, words};
use crate::model::{Loop, Model, P2, P3, Span};
use crate::sheet::{Area, Table, grid, letter};
use crate::view::{BOTTOM, FRONT, RIGHT, TOP};
use anyhow::{Context, Result};
use std::collections::BTreeMap;

const NAMES: &str = include_str!("../../../hardware/keyboard/key-names.json");

pub struct Keys {
    pub figures: Vec<Figure>,
    pub tables: Vec<Table>,
    pub area: Area,
}

/// All keys of each half, and the cap that most of them have.
pub fn book(m: &Model, slope: f64, halves: &[&str], switch: Switch) -> Result<Keys> {
    let m = m.turned(&["?/Cap/*", "?/Cover/*", "?/Switch/*", "?/Deck"], -slope);
    let names: BTreeMap<String, String> = serde_json::from_str(NAMES)?;
    let (mut figures, mut tables) = (Vec::new(), Vec::new());
    for half in halves {
        let caps = format!("{half}/Cap/*");
        // The covers are parts of their own or belong to the deck.
        let mut covers = format!("{half}/Cover/*");
        if m.pick(&[&covers]).is_empty() {
            covers = format!("{half}/Deck");
        }
        let all = m.span(&[&caps, &covers])?;
        let [x0, y0, _] = all.low;
        let title = words(
            "Keys, at right angles to their plane",
            "키 배열, 키 면에 수직으로 본 모습",
        );
        let mut f = Figure::view(
            &m,
            &format!("{}-keys", half.to_lowercase()),
            title,
            1.,
            TOP,
            &[&caps, &covers],
        )?;
        f.near = 1.8;
        let mut keys: Vec<(String, Span<3>)> = (m.pick(&[&caps]).iter())
            .map(|p| {
                let name = p.name.rsplit('/').next().unwrap_or_default();
                (label(&names, name), Span::of(p.points.iter().copied()))
            })
            .collect();
        // Row by row from the rear, each from the left.
        let row = |s: &Span<3>| ((all.high[1] - s.middle()[1]) / 19.05) as usize;
        keys.sort_by(|(_, a), (_, b)| row(a).cmp(&row(b)).then(a.low[0].total_cmp(&b.low[0])));
        for (name, s) in &keys {
            f.label(
                [s.middle()[0], s.middle()[1], 0.],
                same(name.clone()),
                s.size()[0] - 5.,
            );
        }
        let of = |n: usize| {
            keys.iter()
                .filter(move |(_, s)| row(s) == n)
                .map(|(_, s)| s)
        };
        let (rear, front) = (of(0).collect::<Vec<_>>(), of(4).collect::<Vec<_>>());
        f.steps(
            Above,
            [x0, y0, 0.],
            &rear
                .iter()
                .map(|s| [s.middle()[0], s.high[1], 0.])
                .chain([[x0, all.high[1] - 3., 0.]])
                .collect::<Vec<P3>>(),
        );
        f.steps(
            Below,
            [x0, y0, 0.],
            &front
                .iter()
                .map(|s| [s.middle()[0], s.low[1], 0.])
                .chain([[x0, y0 + 3., 0.]])
                .collect::<Vec<P3>>(),
        );
        // The rows, from the left end, by their first key.
        let first: Vec<P3> = (0..5)
            .filter_map(|n| of(n).next())
            .map(|s| [x0, s.middle()[1], 0.])
            .collect();
        f.steps(
            Left,
            [x0, y0, 0.],
            &[&first[..], &[[x0 + 3., y0, 0.]]].concat(),
        );
        figures.push(f);
        let figure = |v: f64| same(mm(v));
        let mut table = |title: Words, pick: &dyn Fn(usize) -> bool| {
            let rows = keys.iter().filter(|(_, s)| pick(row(s))).map(|(name, s)| {
                vec![
                    same(name.clone()),
                    figure(s.middle()[0] - x0),
                    figure(s.middle()[1] - y0),
                    figure(s.size()[0]),
                    figure(s.size()[1]),
                ]
            });
            tables.push(Table {
                title,
                head: vec![
                    words("Key", "키"),
                    same("x"),
                    same("y"),
                    words("Width", "너비"),
                    words("Depth", "깊이"),
                ],
                rows: rows.collect(),
            });
        };
        match *half {
            "L" => table(words("Left half", "왼쪽"), &|_| true),
            "R" => table(words("Right half", "오른쪽"), &|_| true),
            // From the rear.
            _ => (0..5).for_each(|n| {
                let title = words(&format!("Row {}", n + 1), &format!("{}행", n + 1));
                table(title, &|row| row == n);
            }),
        }
    }
    figures.extend(cap(&m, halves[0], switch)?);
    let area = Area::Column(vec![
        Area::Row(vec![grid("cap-side"), grid("cap-front")]),
        Area::Row(vec![grid("cap-below"), grid("cap-mount"), Area::Block]),
    ]);
    Ok(Keys {
        figures,
        tables,
        area,
    })
}

/// What stands on a key. A keyboard in one piece has the left and the right one of some keys.
fn label(names: &BTreeMap<String, String>, name: &str) -> String {
    let one = (name.strip_prefix(['L', 'R'])).filter(|r| r.starts_with(char::is_uppercase));
    let name = one.unwrap_or(name);
    names.get(name).cloned().unwrap_or_else(|| name.into())
}

fn cap(m: &Model, half: &str, kind: Switch) -> Result<Vec<Figure>> {
    let part = |kind: &str| format!("{half}/{kind}");
    let (name, next) = (part("Cap/D"), part("Cap/F"));
    let (cap, other, rear) = (
        m.span(&[&name])?,
        m.span(&[&next])?,
        m.span(&[&part("Cap/E")])?,
    );
    let ([x0, y0, low], [x1, y1, top]) = (cap.low, cap.high);
    let [x, y, _] = cap.middle();
    let switch = ["Base", "Cover", "Stem"].map(|p| part(&format!("Switch/D/{p}")));
    let mut figures = Vec::new();
    // The outline of a cut in the order of the axis, without the underside.
    let over = |loops: &[Loop]| -> Vec<P2> {
        let mut out = contour(loops, (1, 1.), 0.01, 0.05, |_| true);
        out.sort_by(|a, b| a[0].total_cmp(&b[0]));
        out
    };

    let shown: Vec<&str> = [&name, &next]
        .into_iter()
        .chain(&switch)
        .map(|s| &s[..])
        .collect();
    let crop = Crop::Box(Span::of([
        [x0 - 0.5, -low + 6.],
        [other.low[0] + 4., -top - 0.2],
    ]));
    let mut f = Figure::section(
        m,
        "cap-front",
        words("Keycap, across", "키캡, 가로 단면"),
        5.,
        FRONT,
        &shown,
        [0., y, 0.],
        Some(crop),
    )?;
    f.hatched = vec!["*/Cap/*"];
    f.frame = Span::of([f.at([x0, 0., low - 6.]), f.at([other.low[0] + 4., 0., top])]);
    let cut = m.cut(&[&name], 1, y)?;
    let line = over(&cut);
    let edge = cut.iter().map(|l| l.span().low[1]).fold(f64::MAX, f64::min);
    let face: Vec<P2> = line.iter().filter(|p| p[1] > top - 1.2).copied().collect();
    let (from, to) = (
        face.first().context("no key top")?,
        face.last().context("no key top")?,
    );
    let dip = face
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .context("no key top")?;
    f.dim(Above, [x0, 0., edge], [x1, 0., edge]);
    f.dim(Above, [x1, 0., edge], [other.low[0], 0., edge]);
    f.dim(Above, [from[0], 0., from[1]], [to[0], 0., to[1]]);
    f.dim(Left, [x0, 0., edge], [x0, 0., top]);
    f.dim(Right, [dip[0], 0., dip[1]], [to[0], 0., top]);
    // The pressed key, with its outer sides straight down.
    let upper = line.iter().filter(|p| p[1] > edge + 0.5).copied();
    let pressed = ([[x0, edge]].into_iter().chain(upper)).chain([[x1, edge]]);
    f.ghost(
        &pressed
            .map(|p| [p[0], 0., p[1] - kind.travel])
            .collect::<Vec<_>>(),
    );
    f.dim(
        Left,
        [from[0], 0., from[1]],
        [from[0], 0., from[1] - kind.travel],
    );
    figures.push(f);

    let crop = Crop::Box(Span::of([
        [y0 - 0.5, -low + 6.],
        [rear.low[1] + 4., -top - 0.2],
    ]));
    let behind = part("Cap/E");
    let shown: Vec<&str> = [&name, &behind]
        .into_iter()
        .chain(&switch)
        .map(|s| &s[..])
        .collect();
    let mut f = Figure::section(
        m,
        "cap-side",
        words("Keycap, front to rear", "키캡, 세로 단면"),
        5.,
        RIGHT,
        &shown,
        [x, 0., 0.],
        Some(crop),
    )?;
    f.hatched = vec!["*/Cap/*"];
    f.frame = Span::of([f.at([0., y0, low - 6.]), f.at([0., rear.low[1] + 4., top])]);
    let outline = m.cut(&[&name], 0, x)?;
    let bend = |way: f64| contour(&outline, (0, way), 0.05, 0.4, |p| p[1] > low - 0.01);
    f.dim(Below, [0., y0, low], [0., y1, low]);
    f.dim(Below, [0., y1, low], [0., rear.low[1], low]);
    f.steps(
        Left,
        [0., 0., low],
        &bend(-1.)
            .iter()
            .map(|p| [0., p[0], p[1]])
            .collect::<Vec<P3>>(),
    );
    f.steps(
        Above,
        [0., y0, 0.],
        &bend(-1.)
            .iter()
            .map(|p| [0., p[0], p[1]])
            .collect::<Vec<P3>>(),
    );
    figures.push(f);

    let mut f = Figure::view(
        m,
        "cap-below",
        words("Keycap from below", "키캡 아래쪽"),
        4.,
        BOTTOM,
        &[&name],
    )?;
    f.dim(Below, [x0, y1, 0.], [x1, y1, 0.]);
    f.dim(Left, [x0, y0, 0.], [x0, y1, 0.]);
    let stem = m.span(&[&switch[2]])?.middle();
    f.middle(Below, [x0, y1, 0.], stem, 3.);
    f.middle(Right, [x1, y1, 0.], stem, 3.);
    f.ring(stem, 4., 'P');
    figures.push(f);
    let title = letter(["Detail", "상세"], 'P');
    figures.push(if kind.cross {
        cross(m, &name, stem, m.span(&[&switch[2]])?.high[2] - 1., title)?
    } else {
        mount(m, &name, stem, low + 2.5, title)?
    });
    Ok(figures)
}

/// The round post with a cross in it that holds a keycap on its switch, at a height.
fn cross(m: &Model, name: &str, stem: P3, z: f64, title: Words) -> Result<Figure> {
    let crop = Crop::Circle(BOTTOM.flat(stem), 4.);
    let mut f = Figure::detail(m, "cap-mount", title, 8., BOTTOM, &[name], crop)?;
    // The cross leaves four quarters of the post.
    let quarters: Vec<Span<2>> = (m.cut(&[name], 2, z)?.iter())
        .map(Loop::span)
        .filter(|s| s.size()[0] < 3.)
        .collect();
    let post = Span::of(quarters.iter().flat_map(|s| [s.low, s.high]));
    let all = m.cut(&[name], 2, z)?;
    let round = all.iter().filter(|l| l.span().size()[0] < 3.);
    let radius = (round.flat_map(|l| &l.points))
        .map(|p| (p[0] - stem[0]).hypot(p[1] - stem[1]))
        .fold(0., f64::max);
    let inner = |k: usize, way: f64| {
        let ends = quarters
            .iter()
            .filter(|s| way * (s.middle()[k] - stem[k]) > 0.);
        let ends = ends.map(|s| if way > 0. { s.low[k] } else { s.high[k] });
        ends.min_by(|a, b| (way * a).total_cmp(&(way * b)))
            .context("no cross")
    };
    let (x, y) = (
        [inner(0, -1.)?, inner(0, 1.)?],
        [inner(1, -1.)?, inner(1, 1.)?],
    );
    f.dim(Below, [x[0], post.high[1], 0.], [x[1], post.high[1], 0.]);
    f.dim(Right, [post.high[0], y[0], 0.], [post.high[0], y[1], 0.]);
    let at = radius * 0.5_f64.sqrt();
    f.note(
        [stem[0] - at, stem[1] + at, 0.],
        same(format!("Ø{}", mm(2. * radius))),
        [-1., 1.],
    );
    Ok(f)
}

/// The four holes that hold a keycap on its switch, at a height.
pub fn mount(m: &Model, name: &str, stem: P3, z: f64, title: Words) -> Result<Figure> {
    let crop = Crop::Circle(BOTTOM.flat(stem), 4.);
    let mut f = Figure::detail(m, "cap-mount", title, 8., BOTTOM, &[name], crop)?;
    let holes: Vec<Span<2>> = m
        .cut(&[name], 2, z)?
        .iter()
        .map(Loop::span)
        .filter(|s| s.size()[0] < 2.)
        .collect();
    let end = |x: f64, y: f64| {
        holes.iter().max_by(|a, b| {
            (a.middle()[0] * x + a.middle()[1] * y)
                .total_cmp(&(b.middle()[0] * x + b.middle()[1] * y))
        })
    };
    let (one, last) = (
        end(-1., -1.).context("no mount")?,
        end(1., 1.).context("no mount")?,
    );
    f.dim(
        Below,
        [one.low[0], last.high[1], 0.],
        [one.high[0], last.high[1], 0.],
    );
    f.dim(
        Below,
        [one.high[0], last.high[1], 0.],
        [last.low[0], last.high[1], 0.],
    );
    f.dim(
        Right,
        [last.high[0], one.low[1], 0.],
        [last.high[0], one.high[1], 0.],
    );
    f.dim(
        Right,
        [last.high[0], one.high[1], 0.],
        [last.high[0], last.low[1], 0.],
    );
    Ok(f)
}
