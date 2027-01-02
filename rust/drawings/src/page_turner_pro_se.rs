//! The sheets of Page Turner Pro SE. Everything is measured on the model.
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, mm, words};
use crate::model::{Model, P2, Span, crossings};
use crate::sheet::{Area, Book, Sheet, grid, letter};
use crate::two_keys::{corner, edge, lanyard, mouth, plug, press, ways};
use crate::view::{BOTTOM, FRONT, LEFT, Look, REAR, RIGHT, TOP};
use anyhow::{Context, Result};

const BODY: [&str; 4] = ["frame", "base", "cap-left", "cap-right"];
const OUTSIDE: [&str; 6] = ["frame", "base", "cap-left", "cap-right", "screw-*", "usb/*"];
/// What the sections show besides.
const INSIDE: [&str; 6] = [
    "nut-*",
    "switch-*",
    "socket-*/Socket plastic",
    "board/Green resist",
    "board/Package",
    "button/*",
];
/// The neck of the frame stops the keys before the switches end their way.
const TRAVEL: f64 = 3.5;

/// The printed parts, screws and nuts are of one stuff each and go by the name of the part alone.
pub fn named(m: Model) -> Model {
    m.renamed(|name| {
        let Some((part, stuff)) = name.split_once('/') else {
            return Some(name.into());
        };
        Some(match stuff {
            "White nylon" | "Steel" => part.into(),
            _ => name.into(),
        })
    })
}

pub fn book(m: &Model, state: String) -> Result<Book> {
    let all: Vec<&str> = [&OUTSIDE[..], &INSIDE].concat();
    let body = m.span(&BODY)?;
    let ([x0, y0, desk], [x1, y1, top]) = (body.low, body.high);
    let mid = body.middle();
    let (left, right) = (m.span(&["cap-left"])?, m.span(&["cap-right"])?);
    let under = right.low[2];
    let stem = m.span(&["switch-right/Pink stem"])?;
    let (one, two) = (m.span(&["screw-0"])?, m.span(&["screw-1"])?);

    // The opening for the port, just inside of the wall, which is hollow there.
    let socket = m.span(&["usb/*"])?;
    let up = m.cut(&["frame"], 0, 0.)?;
    let face = crossings(&up, 0, socket.high[2] + 1.5)
        .last()
        .copied()
        .context("no rear wall")?;
    let hole = m.opening("frame", 1, face - 0.35, [0., socket.middle()[2]])?;
    let usb = hole.span();
    let u = usb.middle();
    let bend = (hole.arcs().into_iter())
        .filter(|a| a.radius < 5.)
        .min_by(|a, b| (a.on[0] + a.on[1]).total_cmp(&(b.on[0] + b.on[1])))
        .context("no round corner")?;
    let rear = |q: P2| [q[0], y1, q[1]];
    // The hole for the lanyard goes through the corner, from the rear wall to the left one.
    let cord = lanyard(m, "frame", [x0, y1])?;

    let mut figures = Vec::new();
    let view = |name: &str, en: &str, ko: &str, look: Look| {
        Figure::view(m, name, words(en, ko), 1., look, &OUTSIDE)
    };

    let mut f = view("top", "Top", "윗면", TOP)?;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    f.dim(Below, [x0, y0, 0.], [x1, y0, 0.]);
    f.dim(Left, [x0, y0, 0.], [x0, y1, 0.]);
    f.dim(Above, [x0, y1, 0.], [left.high[0], y1, 0.]);
    f.dim(Above, [left.high[0], y1, 0.], [right.low[0], y1, 0.]);
    f.ring([x1 - 5., y0 + 5., 0.], 7., 'C');
    f.plane([[0., y0, 0.], [0., y1, 0.]], 'A', [-1., 0.]);
    f.plane([[x0, 0., 0.], [x1, 0., 0.]], 'H', [0., -1.]);
    figures.push(f);

    let mut f = view("front", "Front", "앞면", FRONT)?;
    f.anchor = f.at([mid[0], 0., desk]);
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.dim(Left, [x0, 0., desk], [x0, 0., top]);
    f.dim(Right, [x1, 0., desk], [x1, 0., under]);
    f.dim(Right, [x1, 0., under], [x1, 0., top]);
    f.plane([[x0, 0., u[1]], [x1, 0., u[1]]], 'G', [0., 1.]);
    figures.push(f);

    let mut f = view("side", "Left side", "왼쪽 면", LEFT)?;
    f.anchor = f.at([0., mid[1], desk]);
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    let side = [0., cord.side[0], cord.side[1]];
    f.ring(side, 3.4, 'J');
    f.middle(Below, [0., y1, desk], side, 1.6);
    f.middle(Right, [0., y0, desk], side, 1.6);
    figures.push(f);

    let mut f = view("rear", "Rear", "뒷면", REAR)?;
    f.anchor = f.at([mid[0], 0., desk]);
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.middle(Below, [x1, y1, desk], rear(u), 5.2);
    f.middle(Left, [x1, y1, desk], rear(u), 5.2);
    f.middle(Below, [x0, y1, desk], rear(cord.rear), 1.6);
    f.ring(rear(u), 6.6, 'E');
    figures.push(f);

    let mut f = view("bottom", "Underside", "밑면", BOTTOM)?;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    f.between(Below, one.middle(), two.middle(), 2.);
    f.middle(Right, [x1, y1, 0.], two.middle(), 2.);
    let x = two.middle()[0];
    f.plane([[x, y0, 0.], [x, y1, 0.]], 'F', [-1., 0.]);
    figures.push(f);

    // The port stands in front here.
    for (name, en, ko, high) in [
        ("above", "From above", "위에서 본 모습", 28.),
        ("below", "From below", "아래에서 본 모습", -24.),
    ] {
        let look = Look::corner(218., high);
        figures.push(Figure::view(m, name, words(en, ko), 1., look, &OUTSIDE)?);
    }

    // Corner and edge.
    figures.push(corner(m, "cap-right", &OUTSIDE)?);
    let solid = ["frame", "base", "cap-right"];
    let foot = (m.cut(&["base"], 1, 0.)?.iter())
        .flat_map(|l| &l.points)
        .filter(|p| p[1] < desk + 0.01)
        .map(|p| p[0])
        .fold(f64::MIN, f64::max);
    figures.push(edge(m, &solid, &all, &BODY, foot)?);

    // The port, and a section from front to rear through it.
    figures.push(mouth(m, &OUTSIDE, usb, (bend.on, bend.radius), y1, 1)?);
    let title = letter(["Section", "단면"], 'A');
    let mut f = Figure::section(m, "port-cut", title, 3., RIGHT, &all, [0.; 3], None)?;
    f.hatched = BODY.to_vec();
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    plug(&mut f, face, u[1]);
    let (low, high) = (u[1] - PLUG_HIGH / 2., u[1] + PLUG_HIGH / 2.);
    f.dim(Below, [0., socket.high[1], desk], [0., face, desk]);
    f.dim(Right, [0., y1, desk], [0., y1, low]);
    f.dim(Right, [0., y1, low], [0., y1, high]);
    figures.push(f);

    // Level through the port and the hole for the lanyard.
    let crop = Crop::Box(Span::of([[x0 - 0.3, -y1 - 1.6], [x1 + 0.3, -8.]]));
    let title = letter(["Section", "단면"], 'G');
    let at = [0., 0., u[1]];
    let mut f = Figure::section(m, "level", title, 3., TOP, &all, at, Some(crop))?;
    f.hatched = BODY.to_vec();
    f.frame = Span::of([f.at([x0, 8., 0.]), f.at([x1, y1, 0.])]);
    f.strip([x0, y1 - 11., 0.], [x0 + 9., y1, 0.], 'K');
    figures.push(f);
    figures.extend(ways(m, &cord, &OUTSIDE, &all, &BODY, u[1], [x0, y1])?);

    // A screw from below and its nut.
    let s = two.middle();
    let crop = Crop::Box(Span::of([
        [s[1] - 7., 0.05 - desk],
        [y1 + 0.2, -desk - 11.],
    ]));
    let title = letter(["Section", "단면"], 'F');
    let at = [s[0], 0., 0.];
    let mut f = Figure::section(m, "screw", title, 6., RIGHT, &all, at, Some(crop))?;
    f.hatched = BODY.to_vec();
    f.frame = Span::of([f.at([0., s[1] - 7., desk]), f.at([0., y1, desk + 11.])]);
    let floor = m.opening("base", 2, two.low[2] + 0.2, [s[0], s[1]])?.span();
    f.dim(Below, [0., floor.low[1], desk], [0., floor.high[1], desk]);
    f.dim(Left, [0., s[1], desk], [0., s[1], two.low[2]]);
    f.dim(Left, [0., s[1], two.low[2]], [0., s[1], two.high[2]]);
    figures.push(f);

    // Across the keys.
    let title = letter(["Section", "단면"], 'H');
    let mut f = Figure::section(m, "keys", title, 3., FRONT, &all, [0.; 3], None)?;
    f.hatched = BODY.to_vec();
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.strip([x1 - 5., 0., desk], [x1, 0., top], 'D');
    press(&mut f, m, ["cap-left", "cap-right"], "frame", TRAVEL)?;
    figures.push(f);

    let title = words("Keycap from below", "키캡 아래쪽");
    let mut f = Figure::view(m, "cap", title, 2., BOTTOM, &["cap-right"])?;
    f.dim(Below, [right.low[0], y1, 0.], [right.high[0], y1, 0.]);
    f.dim(Right, [x1, y0, 0.], [x1, y1, 0.]);
    f.ring(stem.middle(), 4., 'M');
    f.middle(Below, [right.low[0], y1, 0.], stem.middle(), 3.);
    f.middle(Left, [right.low[0], y1, 0.], stem.middle(), 3.);
    figures.push(f);
    let title = letter(["Detail", "상세"], 'M');
    // Below the walls that close the slots at the root.
    let z = stem.high[2] - 2.5;
    figures.push(crate::keys::cross(m, "cap-right", stem.middle(), z, title)?);

    // Where nothing should be.
    let mut f = view("free", "Keep free", "비워 둘 곳", TOP)?;
    f.scale = 2.;
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    let wide = PLUG_WIDE / 2.;
    f.area(&[
        [-wide, y1 + 0.3, 0.],
        [wide, y1 + 0.3, 0.],
        [wide, y1 + 16., 0.],
        [-wide, y1 + 16., 0.],
    ]);
    f.flag([wide, y1 + 9., 0.], 1, words("plug", "플러그"), [1., 0.]);
    let key = [right.low[0] + 4., y0 + 8., 0.];
    f.flag(key, 2, words("keys", "키"), [1., -0.3]);
    figures.push(f);

    let (wide, high, travel) = (mm(PLUG_WIDE), mm(PLUG_HIGH), mm(TRAVEL));
    Ok(Book {
        product: words("Page Turner Pro SE", "페이지 터너 프로 SE"),
        state,
        size: vec![body.size().map(|v| (v * 100.).round() / 100.)],
        figures,
        sheets: vec![
            Sheet {
                title: words("Views", "전체"),
                area: Area::Row(vec![
                    grid(". top above/side front rear/. bottom below"),
                    Area::Column(vec![grid("free"), Area::Notes(110.), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Port, lanyard, screws", "포트, 랜야드, 나사"),
                area: Area::Column(vec![
                    Area::Row(vec![grid("port"), grid("port-cut"), grid("lanyard")]),
                    Area::Row(vec![
                        grid("level"),
                        grid("way"),
                        Area::Column(vec![grid("screw"), Area::Block]),
                    ]),
                ]),
            },
            Sheet {
                title: words("Edges, keycaps", "모서리, 키캡"),
                area: Area::Row(vec![
                    grid("edge"),
                    grid("corner"),
                    Area::Column(vec![
                        grid("keys"),
                        Area::Row(vec![grid("cap"), grid("cap-mount")]),
                        Area::Block,
                    ]),
                ]),
            },
        ],
        notes: vec![
            words(
                &format!("USB-C plug. Its housing may be up to {wide} × {high}."),
                &format!("USB-C 플러그. 플러그 몸체는 최대 {wide} × {high}입니다."),
            ),
            words(
                &format!("Keys. They go down {travel}. Nothing may rest on them."),
                &format!("키. {travel} 내려갑니다. 키를 누르는 것이 없어야 합니다."),
            ),
        ],
        tables: Vec::new(),
    })
}
