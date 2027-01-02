//! The sheets of Page Turner. Everything is measured on the model.
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, Words, around, contour, mm, same, words};
use crate::model::{Loop, Model, P2, P3, Span, crossings};
use crate::sheet::{Area, Book, Sheet, grid, letter};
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
    let cord = lanyard(m, [x0, y1])?;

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
    let plan = m.cut(&["Right keycap"], 2, under + 1.5)?;
    let crop = Crop::Box(Span::of([[x1 - 10., -y0], [x1, -y0 - 10.]]));
    let mut f = Figure::detail(
        m,
        "corner",
        letter(["Detail", "상세"], 'C'),
        8.,
        TOP,
        &OUTSIDE,
        crop,
    )?;
    let curve = contour(&plan, (0, 1.), 0.03, 0.8, |p| {
        p[0] > x1 - 9. && p[1] < y0 + 9.
    });
    let curve: Vec<P3> = curve.iter().map(|p| [p[0], p[1], top]).collect();
    f.steps(
        Above,
        [x1, y0, 0.],
        &[&curve[..], &[[x1, y0 + 9., 0.]]].concat(),
    );
    f.steps(
        Right,
        [x1, y0, 0.],
        &[&curve[..], &[[x1 - 9., y0, 0.]]].concat(),
    );
    figures.push(f);

    let across = m.cut(
        &[&CASE[..], &["Right keycap"], &["Right foot"]].concat(),
        1,
        0.,
    )?;
    let crop = Crop::Box(Span::of([[x1 - 8., -desk], [x1 + 0.4, -top - 0.3]]));
    let parts: Vec<&str> = all
        .iter()
        .filter(|p| !p.starts_with("Board/fine"))
        .copied()
        .collect();
    let mut f = Figure::section(
        m,
        "edge",
        letter(["Detail", "상세"], 'D'),
        5.,
        FRONT,
        &parts,
        [0.; 3],
        Some(crop),
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame.low[1] = -top;
    let edge = contour(&across, (0, 1.), 0.05, 0.35, |p| {
        p[0] > x1 - 2.4 && (p[1] < under - 0.3 || p[1] > under - 0.04)
    });
    let edge: Vec<P3> = edge.iter().map(|p| [p[0], 0., p[1]]).collect();
    f.steps(
        Right,
        [0., 0., desk],
        &[&edge[..], &[[feet.middle()[0], 0., desk]]].concat(),
    );
    f.steps(
        Below,
        [x1, 0., 0.],
        &edge
            .iter()
            .filter(|p| p[2] < base.low[2] + 4.)
            .copied()
            .collect::<Vec<_>>(),
    );
    f.steps(
        Above,
        [x1, 0., 0.],
        &edge
            .iter()
            .filter(|p| p[2] >= base.low[2] + 4.)
            .copied()
            .collect::<Vec<_>>(),
    );
    figures.push(f);

    // The port.
    let crop = Crop::Circle([-u[0], -u[1]], 8.5);
    let mut f = Figure::detail(
        m,
        "port",
        letter(["Detail", "상세"], 'E'),
        5.,
        REAR,
        &OUTSIDE,
        crop,
    )?;
    f.dim(Below, rear([usb.low[0], u[1]]), rear([usb.high[0], u[1]]));
    f.dim(
        Right,
        rear([usb.low[0] + 2., usb.low[1]]),
        rear([usb.low[0] + 2., usb.high[1]]),
    );
    let housing = crate::figure::round(
        Span {
            low: [u[0] - PLUG_WIDE / 2., u[1] - PLUG_HIGH / 2.],
            high: [u[0] + PLUG_WIDE / 2., u[1] + PLUG_HIGH / 2.],
        },
        1.5,
    );
    let housing: Vec<P3> = housing.iter().map(|&p| rear(p)).collect();
    f.ghost(&[&housing[..], &housing[..1]].concat());
    f.dim(
        Above,
        rear([u[0] - PLUG_WIDE / 2., u[1]]),
        rear([u[0] + PLUG_WIDE / 2., u[1]]),
    );
    f.dim(
        Left,
        rear([u[0], u[1] - PLUG_HIGH / 2.]),
        rear([u[0], u[1] + PLUG_HIGH / 2.]),
    );
    let (at, r) = radius(u[0], u[1])?;
    f.note(
        rear(at),
        [format!("4× R{}", mm(r)), format!("4× R{}", mm(r))],
        [1., 1.],
    );
    f.flag(
        rear([u[0] + 3., u[1] + PLUG_HIGH / 2.]),
        2,
        words("plug", "플러그"),
        [-0.6, -1.],
    );
    figures.push(f);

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
    f.ghost(&[
        [0., y1 + 16., low],
        [0., y1, low],
        [0., y1, high],
        [0., y1 + 16., high],
    ]);
    let (tip, a, b) = (
        y1 - SHELL_LONG,
        u[1] - SHELL_HIGH / 2.,
        u[1] + SHELL_HIGH / 2.,
    );
    f.ghost(&[[0., y1, a], [0., tip, a], [0., tip, b], [0., y1, b]]);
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
    let side = [0., cord.side[0], cord.side[1]];
    let crop = Crop::Circle(LEFT.flat(side), 3.4);
    let mut f = Figure::detail(
        m,
        "lanyard",
        letter(["Detail", "상세"], 'J'),
        8.,
        LEFT,
        &OUTSIDE,
        crop,
    )?;
    f.dim(
        Below,
        [x0, cord.channel[1][0], side[2]],
        [x0, cord.channel[1][1], side[2]],
    );
    f.dim(
        Right,
        [x0, side[1], cord.height[0]],
        [x0, side[1], cord.height[1]],
    );
    figures.push(f);

    let crop = Crop::Box(Span::of([[x0 - 0.1, -y1 - 0.1], [x0 + 9., -y1 + 11.]]));
    let mut f = Figure::section(
        m,
        "way",
        letter(["Detail", "상세"], 'K'),
        8.,
        TOP,
        &all,
        [0., 0., u[1]],
        Some(crop),
    )?;
    f.hatched = PRINTED.to_vec();
    f.frame = Span::of([f.at([x0, y1 - 11., 0.]), f.at([x0 + 9., y1, 0.])]);
    f.dim(
        Above,
        [cord.channel[0][0], y1 - 1.9, 0.],
        [cord.channel[0][1], y1 - 1.9, 0.],
    );
    f.dim(
        Left,
        [x0 + 1.2, cord.channel[1][0], 0.],
        [x0 + 1.2, cord.channel[1][1], 0.],
    );
    figures.push(f);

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
    // The top of a key: its ends, its lowest point, and the same pressed.
    let cap = m.cut(&["Right keycap"], 1, 0.)?;
    let mut surface = contour(&cap, (1, 1.), 0.01, 0.05, |p| p[1] > under + 4.);
    surface.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let face: Vec<P2> = surface
        .iter()
        .filter(|p| p[1] > top - 0.6)
        .copied()
        .collect();
    let low = face
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .context("no key top")?;
    f.dim(Right, [low[0], 0., low[1]], [right.high[0], 0., top]);
    let (from, to) = (face[0][0], face[face.len() - 1][0]);
    f.dim(Above, [from, 0., top - 0.5], [to, 0., top - 0.5]);
    let pressed: Vec<P3> = surface
        .iter()
        .map(|q| [q[0], 0., q[1] - ISLET.travel])
        .collect();
    f.ghost(&pressed);
    f.dim(
        Left,
        [left.low[0], 0., top],
        [left.low[0], 0., top - ISLET.travel],
    );
    let neck = m.cut(&["Frame"], 1, 0.)?;
    let ledge = contour(&neck, (0, 1.), 0.05, 0.3, |p| {
        p[1] > -4. && p[1] < under - 0.3
    });
    let ledge = ledge.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    f.dim(Right, [x1, 0., ledge], [x1, 0., under]);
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
        product: words("Page Turner", "페이지 터너"),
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

struct Cord {
    /// The middle of the opening in the rear wall, x and z, and in the side, y and z.
    rear: P2,
    side: P2,
    /// From where to where it is open in the rear wall and in the side.
    channel: [P2; 2],
    /// From where to where it is open upwards.
    height: P2,
}

/// Where the hole through the corner opens: the gaps in the walls, a little inside of their faces.
fn lanyard(m: &Model, [x0, y1]: P2) -> Result<Cord> {
    let z = m.span(&["Lanyard in"])?.middle()[2].clamp(-9., -5.);
    let level = m.cut(&["Frame"], 2, z)?;
    // Free pieces of a line through the frame.
    let free = |loops: &[Loop], axis: usize, at: f64, low: f64, high: f64| -> Result<P2> {
        let all = crossings(loops, axis, at);
        let gap = all
            .as_chunks::<2>()
            .0
            .iter()
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| [w[0][1], w[1][0]])
            .find(|g| g[0] > low && g[1] < high);
        gap.context("no hole for the lanyard")
    };
    let rear = free(&level, 0, y1 - 1.9, x0, x0 + 8.)?;
    let side = free(&level, 1, x0 + 1.2, y1 - 8.5, y1)?;
    let height = |axis: usize, at: f64, place: f64| -> Result<P2> {
        let cut = m.cut(&["Frame"], axis, at)?;
        free(&cut, 1, place, -11., -3.)
    };
    let up = height(1, y1 - 1.9, (rear[0] + rear[1]) / 2.)?;
    let other = height(0, x0 + 1.2, (side[0] + side[1]) / 2.)?;
    let half = |g: P2| (g[0] + g[1]) / 2.;
    Ok(Cord {
        rear: [half(rear), half(up)],
        side: [half(side), half(other)],
        channel: [rear, side],
        height: other,
    })
}
