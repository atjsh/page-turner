//! The sheets of Page Turner Air. Everything is measured on the model.
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, Words, around, mm, same, words};
use crate::model::{Loop, Model, P2, P3, Span};
use crate::sheet::{Area, Book, Sheet, grid, letter};
use crate::two_keys::{corner, edge, lanyard, mouth, plug, press, ways};
use crate::view::{BOTTOM, FRONT, LEFT, Look, REAR, TOP};
use anyhow::{Context, Result};

const CASE: [&str; 2] = ["Frame", "Base"];
const CAPS: [&str; 2] = ["Left keycap", "Right keycap"];
const FEET: [&str; 2] = ["Left foot", "Right foot"];
const OUTSIDE: [&str; 11] = [
    "Frame",
    "Base",
    "Left keycap",
    "Right keycap",
    "Left foot",
    "Right foot",
    "Slider 1",
    "Screw",
    "Board/XIAO USB-C",
    "Board/fine/XIAO USB-C tongue",
    "Board/fine/SW1 lever",
];
/// What the sections show besides.
const INSIDE: [&str; 13] = [
    "Nut",
    "Board/PCB",
    "Board/XIAO board",
    "Board/XIAO shield",
    "Board/Holder",
    "Board/C1 body",
    "Board/Q1 body",
    "CR2032*",
    "Left switch base",
    "Left switch stem",
    "Right switch base",
    "Right switch stem",
    "Board/fine/SW1",
];
const PRINTED: [&str; 5] = ["Frame", "Base", "Left keycap", "Right keycap", "Slider 1"];

pub fn book(m: &Model, state: String) -> Result<Book> {
    let all: Vec<&str> = [&OUTSIDE[..], &INSIDE[..]].concat();
    let body = m.span(&[&CASE[..], &CAPS, &FEET].concat())?;
    let ([x0, y0, desk], [x1, y1, top]) = (body.low, body.high);
    let mid = body.middle();
    let (left, right) = (m.span(&["Left keycap"])?, m.span(&["Right keycap"])?);
    let knob = m.span(&["Slider 1"])?;
    let (base, feet) = (m.span(&["Base"])?, m.span(&["Right foot"])?);
    let other = m.span(&["Left foot"])?;
    let under = right.low[2];

    // The openings in the rear wall, where their edges are straight.
    let wall = y1 - 0.35;
    let rear_cut = m.cut(&["Frame", "Slider 1"], 1, wall)?;
    let hole = |x: f64, z: f64| -> Result<Span<2>> {
        let frame: Vec<Loop> = rear_cut
            .iter()
            .filter(|l| l.part == "Frame")
            .cloned()
            .collect();
        Ok(around(&frame, [x, z])
            .with_context(|| format!("no opening at {x}, {z}"))?
            .span())
    };
    let port = m.span(&["Board/XIAO USB-C"])?;
    let usb = hole(port.middle()[0], port.middle()[2])?;
    let radius = |x: f64, z: f64| -> Result<(P2, f64)> {
        let frame: Vec<Loop> = rear_cut
            .iter()
            .filter(|l| l.part == "Frame")
            .cloned()
            .collect();
        let arcs = around(&frame, [x, z]).context("no opening")?.arcs();
        // The corner at the lower right in the view from behind.
        let low = arcs
            .into_iter()
            .filter(|a| a.radius < 5.)
            .min_by(|a, b| (a.on[0] + a.on[1]).total_cmp(&(b.on[0] + b.on[1])));
        low.map(|a| (a.on, a.radius)).context("no round corner")
    };
    let power = hole(knob.middle()[0], (knob.low[2] + knob.high[2]) / 2. - 0.3)?;
    let button = (rear_cut.iter().find(|l| l.part == "Slider 1"))
        .context("no knob in the wall")?
        .span();
    let screw = hole(0., m.span(&["Screw"])?.middle()[2])?;
    let (u, p, s) = (usb.middle(), power.middle(), screw.middle());
    let rear = |q: P2| [q[0], y1, q[1]];
    // The hole for the lanyard goes through the corner, from the rear wall to the left one.
    let cord = lanyard(m, "Frame", [x0, y1])?;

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
    f.plane([[u[0], y0, 0.], [u[0], y1, 0.]], 'B', [-1., 0.]);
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
    f.dim(Above, [0., y1, top], [0., knob.high[1], button.high[1]]);
    f.ring([0., cord.side[0], cord.side[1]], 3.4, 'J');
    f.middle(Below, [0., y1, desk], [0., cord.side[0], cord.side[1]], 1.6);
    f.middle(Right, [0., y0, desk], [0., cord.side[0], cord.side[1]], 1.6);
    figures.push(f);

    let mut f = view("rear", "Rear", "뒷면", REAR)?;
    f.anchor = f.at([mid[0], 0., desk]);
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.between(Below, rear(s), rear(u), 2.);
    f.between(Below, rear(s), rear(p), 2.);
    f.middle(Below, [x0, y1, desk], rear(cord.rear), 1.6);
    f.middle(Left, [x1, y1, desk], rear(u), 5.2);
    f.middle(Right, [x0, y1, desk], rear(p), 3.6);
    f.ring(rear(u), 6.6, 'E');
    f.ring(rear(p), 5., 'F');
    figures.push(f);

    let mut f = view("bottom", "Underside", "밑면", BOTTOM)?;
    f.anchor = f.at(mid);
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    f.between(Above, other.middle(), feet.middle(), 0.);
    f.dim(
        Left,
        [other.low[0], other.low[1], 0.],
        [other.low[0], other.high[1], 0.],
    );
    f.dim(
        Below,
        [other.low[0], other.high[1], 0.],
        [other.high[0], other.high[1], 0.],
    );
    figures.push(f);

    for (name, en, ko, look) in [
        (
            "above",
            "From above",
            "위에서 본 모습",
            Look::corner(38., 28.),
        ),
        (
            "below",
            "From below",
            "아래에서 본 모습",
            Look::corner(218., -24.),
        ),
    ] {
        figures.push(Figure::view(m, name, words(en, ko), 1., look, &OUTSIDE)?);
    }

    // Corner and edge.
    figures.push(corner(m, "Right keycap", &OUTSIDE)?);

    let parts: Vec<&str> = all
        .iter()
        .filter(|p| !p.starts_with("Board/fine"))
        .copied()
        .collect();
    let foot = feet.middle()[0];
    let solid = [&CASE[..], &["Right keycap", "Right foot"]].concat();
    figures.push(edge(m, &solid, &parts, &PRINTED, foot)?);

    // The port.
    figures.push(mouth(m, &OUTSIDE, usb, radius(u[0], u[1])?, y1, 2)?);

    let mut f = Figure::section(
        m,
        "port-cut",
        letter(["Section", "단면"], 'B'),
        3.,
        Look {
            right: [0., 1., 0.],
            up: [0., 0., 1.],
        },
        &all,
        [u[0], 0., 0.],
        None,
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    let (low, high) = (u[1] - PLUG_HIGH / 2., u[1] + PLUG_HIGH / 2.);
    plug(&mut f, y1, u[1]);
    f.dim(Below, [0., port.high[1], desk], [0., y1, desk]);
    f.dim(Right, [0., y1, desk], [0., y1, low]);
    f.dim(Right, [0., y1, low], [0., y1, high]);
    figures.push(f);

    // The switch.
    let crop = Crop::Circle([-p[0], -p[1]], 6.5);
    let mut f = Figure::detail(
        m,
        "power",
        letter(["Detail", "상세"], 'F'),
        5.,
        REAR,
        &OUTSIDE,
        crop,
    )?;
    f.dim(
        Above,
        rear([power.low[0], p[1]]),
        rear([power.high[0], p[1]]),
    );
    f.dim(
        Right,
        rear([power.low[0] + 1.5, power.low[1]]),
        rear([power.low[0] + 1.5, power.high[1]]),
    );
    f.dim(
        Left,
        rear([button.middle()[0], button.low[1]]),
        rear([button.middle()[0], button.high[1]]),
    );
    f.dim(
        Below,
        rear([button.low[0], button.low[1]]),
        rear([button.high[0], button.low[1]]),
    );
    let off: Vec<P3> = crate::figure::round(button, 0.65)
        .iter()
        .map(|q| rear([q[0] - SWITCH, q[1]]))
        .collect();
    f.ghost(&[&off[..], &off[..1]].concat());
    f.dim(
        Below,
        rear([button.low[0], button.low[1]]),
        rear([button.low[0] - SWITCH, button.low[1]]),
    );
    f.note(
        rear([button.high[0], button.middle()[1]]),
        words("On", "켬"),
        [-1., 0.4],
    );
    f.note(
        rear([button.low[0] - SWITCH, button.middle()[1]]),
        words("Off", "끔"),
        [1., 0.4],
    );
    figures.push(f);

    // Level through the rear openings.
    let crop = Crop::Box(Span::of([[x0 - 0.3, -y1 - 1.6], [x1 + 0.3, -8.]]));
    let mut f = Figure::section(
        m,
        "level",
        letter(["Section", "단면"], 'G'),
        3.,
        TOP,
        &all,
        [0., 0., u[1]],
        Some(crop),
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame = Span::of([f.at([x0, 8., 0.]), f.at([x1, y1, 0.])]);
    f.strip([x0, y1 - 11., 0.], [x0 + 9., y1, 0.], 'K');
    let bolt = m.span(&["Screw"])?;
    f.note(
        [screw.high[0], y1 - 0.2, 0.],
        same(format!("Ø{}", mm(screw.size()[0]))),
        [1., -1.],
    );
    figures.push(f);

    // The hole for the lanyard from the side, and its way through the corner.
    figures.extend(ways(m, &cord, &OUTSIDE, &all, &PRINTED, u[1], [x0, y1])?);

    // A foot in its groove.
    let crop = Crop::Box(Span::of([
        [feet.low[0] - 2.5, -desk],
        [feet.high[0] + 2.5, -desk - 3.],
    ]));
    let mut f = Figure::section(
        m,
        "foot",
        letter(["Detail", "상세"], 'L'),
        8.,
        FRONT,
        &[&CASE[..], &FEET].concat(),
        [0.; 3],
        Some(crop),
    )?;
    f.hatched = PRINTED.to_vec();
    f.dim(Below, [feet.low[0], 0., desk], [feet.high[0], 0., desk]);
    f.dim(
        Right,
        [feet.high[0], 0., desk],
        [feet.high[0], 0., base.low[2]],
    );
    f.dim(
        Right,
        [feet.high[0], 0., base.low[2]],
        [feet.high[0], 0., feet.high[2]],
    );
    figures.push(f);

    // From front to rear, and across the keys.
    let mut f = Figure::section(
        m,
        "middle",
        letter(["Section", "단면"], 'A'),
        3.,
        Look {
            right: [0., 1., 0.],
            up: [0., 0., 1.],
        },
        &all,
        [0., 0., 0.],
        None,
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    f.middle(Right, [0., y1, desk], rear(s), 2.);
    // The length of a screw counts from under its head.
    let shank = m.cut(&["Screw"], 0, 0.)?;
    let seat = (shank.iter().flat_map(|l| &l.points))
        .filter(|q| (q[1] - s[1]).abs() > 1.2)
        .map(|q| q[0])
        .fold(f64::MAX, f64::min);
    f.dim(Below, [0., bolt.low[1], desk], [0., seat, desk]);
    f.dim(Below, [0., bolt.high[1], desk], [0., y1, desk]);
    figures.push(f);

    let mut f = Figure::section(
        m,
        "keys",
        letter(["Section", "단면"], 'H'),
        3.,
        FRONT,
        &all,
        [0., 0., 0.],
        None,
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    f.strip([x1 - 5., 0., desk], [x1, 0., top], 'D');
    f.strip(
        [other.low[0] - 2., 0., desk],
        [other.high[0] + 2., 0., desk + 2.5],
        'L',
    );
    press(
        &mut f,
        m,
        ["Left keycap", "Right keycap"],
        "Frame",
        ISLET.travel,
    )?;
    figures.push(f);

    let mut f = Figure::view(
        m,
        "cap",
        words("Keycap from below", "키캡 아래쪽"),
        2.,
        BOTTOM,
        &["Right keycap"],
    )?;
    f.dim(Below, [right.low[0], y1, 0.], [right.high[0], y1, 0.]);
    f.dim(Right, [x1, y0, 0.], [x1, y1, 0.]);
    let stem = m.span(&["Right switch stem"])?.middle();
    f.ring(stem, 4., 'M');
    f.middle(Below, [right.low[0], y1, 0.], stem, 3.);
    f.middle(Left, [right.low[0], y1, 0.], stem, 3.);
    figures.push(f);
    figures.push(crate::keys::mount(
        m,
        "Right keycap",
        stem,
        top - 4.,
        letter(["Detail", "상세"], 'M'),
    )?);

    // Where nothing should be.
    let mut f = view("free", "Keep free", "비워 둘 곳", TOP)?;
    f.scale = 2.;
    f.frame = Span::of([f.at([x0, y0, 0.]), f.at([x1, y1, 0.])]);
    let antenna = m.span(&["Board/fine/XIAO antenna"])?;
    let square = |a: P2, b: P2| {
        [
            [a[0], a[1], 0.],
            [b[0], a[1], 0.],
            [b[0], b[1], 0.],
            [a[0], b[1], 0.],
        ]
    };
    f.area(&square(
        [antenna.low[0], antenna.low[1]],
        [antenna.high[0], antenna.high[1]],
    ));
    f.area(&square(
        [u[0] - PLUG_WIDE / 2., y1 + 0.3],
        [u[0] + PLUG_WIDE / 2., y1 + 16.],
    ));
    f.area(&square(
        [button.low[0] - SWITCH, y1],
        [button.high[0], knob.high[1] + 2.],
    ));
    f.flag(
        [antenna.high[0], antenna.middle()[1], 0.],
        1,
        words("antenna", "안테나"),
        [1., 0.],
    );
    f.flag(
        [u[0] + PLUG_WIDE / 2., y1 + 9., 0.],
        2,
        words("plug", "플러그"),
        [1., 0.],
    );
    f.flag(
        [button.low[0] - SWITCH, y1 + 2., 0.],
        3,
        words("switch", "스위치"),
        [-1., -0.5],
    );
    f.flag(
        [right.low[0] + 4., y0 + 8., 0.],
        4,
        words("keys", "키"),
        [1., -0.3],
    );
    f.flag([0., y1, 0.], 5, words("screw", "나사"), [-0.2, -1.]);
    f.middle(Right, [x1, y0, 0.], antenna.middle(), 0.);
    f.middle(Below, [x1, y0, 0.], antenna.middle(), 0.);
    figures.push(f);

    let note = |en: &str, ko: &str| -> Words { words(en, ko) };
    Ok(Book {
        product: words("Page Turner Air", "페이지 터너 에어"),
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
                title: words("Port, switch, lanyard", "포트, 스위치, 랜야드"),
                area: Area::Column(vec![
                    Area::Row(vec![
                        grid("port"),
                        grid("power"),
                        Area::Column(vec![grid("level")]),
                    ]),
                    Area::Row(vec![
                        grid("port-cut"),
                        grid("lanyard"),
                        Area::Column(vec![grid("way"), Area::Block]),
                    ]),
                ]),
            },
            Sheet {
                title: words("Edges, sections", "모서리, 단면"),
                area: Area::Row(vec![
                    Area::Column(vec![grid("edge"), grid("foot")]),
                    Area::Column(vec![
                        grid("corner"),
                        Area::Row(vec![grid("cap"), grid("cap-mount")]),
                    ]),
                    Area::Column(vec![grid("middle"), grid("keys"), Area::Block]),
                ]),
            },
        ],
        notes: vec![
            note(
                "Antenna. Keep metal away from here, above and below too.",
                "안테나. 위와 아래를 포함해 금속을 가까이 두지 마세요.",
            ),
            note(
                &format!(
                    "USB-C plug. Its housing may be up to {} × {}.",
                    mm(PLUG_WIDE),
                    mm(PLUG_HIGH)
                ),
                &format!(
                    "USB-C 플러그. 플러그 몸체는 최대 {} × {}입니다.",
                    mm(PLUG_WIDE),
                    mm(PLUG_HIGH)
                ),
            ),
            note(
                &format!("Power switch. It moves {}.", mm(SWITCH)),
                &format!("전원 스위치. {} 움직입니다.", mm(SWITCH)),
            ),
            note(
                &format!(
                    "Keys. They go down {}. Nothing may rest on them.",
                    mm(ISLET.travel)
                ),
                &format!(
                    "키. {} 내려갑니다. 키를 누르는 것이 없어야 합니다.",
                    mm(ISLET.travel)
                ),
            ),
            note(
                "Screw at the rear. It must be reached to change the battery.",
                "뒷면 나사. 배터리를 바꿀 때 풀어야 하므로 막지 마세요.",
            ),
        ],
        tables: Vec::new(),
    })
}
