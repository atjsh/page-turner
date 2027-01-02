//! The port, the switch, the door, the place for a magnet and the corner of one half.
use super::*;

fn usb_port(h: &Half) -> Result<Vec<Figure>> {
    let ([_, _, desk], [_, y1, top]) = (h.body.low, h.body.high);
    let rear = |q: P2| [q[0], y1, q[1]];
    let mut figures = Vec::new();
    let arc = |h: &Half, at: P2| -> Result<(P2, f64)> {
        let base = h.parts(&["@/Base"]).remove(0);
        let arcs = h.m.opening(&base, 1, h.wall, at)?.arcs();
        let low = arcs
            .into_iter()
            .filter(|a| a.radius < 5.)
            .min_by(|a, b| (a.on[0] + a.on[1]).total_cmp(&(b.on[0] + b.on[1])));
        low.map(|a| (a.on, a.radius)).context("no round corner")
    };

    let usb = h.usb();
    let u = usb.middle();
    let crop = Crop::Circle([-u[0], -u[1]], 8.5);
    let mut f = h.detail(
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
    let housing = round(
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
    let (at, r) = arc(h, u)?;
    f.note(rear(at), same(format!("4× R{}", mm(r))), [1., 1.]);
    f.flag(
        rear([u[0] + 3., u[1] + PLUG_HIGH / 2.]),
        if h.wired && !h.jack { 1 } else { 2 },
        words("plug", "플러그"),
        [-0.6, -1.],
    );
    figures.push(f);

    let port = h.span(&[if h.wired { "@/PCB/USB" } else { "@/XIAO/USB-C" }])?;
    let base = h.span(&["@/Base"])?;
    let crop = Crop::Box(Span::of([[y1 - 26., FLOOR - desk], [y1 + 17., -top - 0.8]]));
    let mut f = h.section(
        "port-cut",
        letter(["Section", "단면"], if h.jack { 'A' } else { 'B' }),
        4.,
        RIGHT,
        [u[0], 0., 0.],
        Some(crop),
    )?;
    f.frame = Span::of([f.at([0., y1 - 26., desk]), f.at([0., y1, top + 0.3])]);
    let (low, high) = (u[1] - PLUG_HIGH / 2., u[1] + PLUG_HIGH / 2.);
    f.ghost(&[
        [0., y1 + 16., low],
        [0., base.high[1], low],
        [0., base.high[1], high],
        [0., y1 + 16., high],
    ]);
    let (tip, a, b) = (
        base.high[1] - SHELL_LONG,
        u[1] - SHELL_HIGH / 2.,
        u[1] + SHELL_HIGH / 2.,
    );
    f.ghost(&[
        [0., base.high[1], a],
        [0., tip, a],
        [0., tip, b],
        [0., base.high[1], b],
    ]);
    f.dim(Below, [0., port.high[1], desk], [0., base.high[1], desk]);
    f.dim(Right, [0., y1, desk], [0., y1, low]);
    f.dim(Right, [0., y1, low], [0., y1, high]);
    figures.push(f);

    Ok(figures)
}

/// All larger. `other` has the corner at the right.
pub fn details(h: &Half, other: &Half) -> Result<Vec<Figure>> {
    let ([_, y0, desk], [_, y1, _]) = (h.body.low, h.body.high);
    let rear = |q: P2| [q[0], y1, q[1]];
    let base = h.span(&["@/Base"])?;
    if h.wired {
        let mut figures = usb_port(other)?;
        if h.jack {
            figures.extend(jack(h)?);
        }
        if h.screws {
            figures.extend(screw(h)?);
        }
        if let Some(p) = &h.magnet {
            figures.push(magnet(h, p)?);
        }
        figures.push(corner(other)?);
        return Ok(figures);
    }
    let mut figures = usb_port(h)?;
    // The switch.
    let (power, button, p) = (h.power, h.button, h.power.middle());
    let crop = Crop::Circle([-p[0], -p[1]], 6.5);
    let mut f = h.detail(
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
    let off: Vec<P3> = round(button, 0.65)
        .iter()
        .map(|q| rear([q[0] + SWITCH, q[1]]))
        .collect();
    f.ghost(&[&off[..], &off[..1]].concat());
    f.dim(
        Below,
        rear([button.high[0], button.low[1]]),
        rear([button.high[0] + SWITCH, button.low[1]]),
    );
    f.note(
        rear([button.low[0], button.middle()[1]]),
        words("On", "켬"),
        [1., 0.4],
    );
    f.note(
        rear([button.high[0] + SWITCH, button.middle()[1]]),
        words("Off", "끔"),
        [-1., 0.4],
    );
    figures.push(f);

    let crop = Crop::Box(Span::of([
        [y1 - 12., FLOOR - desk],
        [h.end + 0.5, -desk - 9.],
    ]));
    let mut f = h.section(
        "power-cut",
        words("Section through the switch", "스위치 단면"),
        4.,
        RIGHT,
        [h.button.middle()[0], 0., 0.],
        Some(crop),
    )?;
    f.frame = Span::of([f.at([0., y1 - 12., desk]), f.at([0., h.end, desk + 9.])]);
    f.dim(Below, [0., base.high[1], desk], [0., h.end, desk]);
    figures.push(f);

    // A door and its screw.
    let (door, screw) = (h.span(&["@/Door/1"])?, h.span(&["@/Door screw/1"])?);
    // A door close to the side of the case shows that side, not a piece of its corner.
    let side = h.body.low[0];
    let from = if door.low[0] - side < 2.5 {
        side - 0.3
    } else {
        door.low[0] - 1.5
    };
    let crop = Crop::Box(Span::of([
        [from, door.low[1] - 1.5],
        [door.high[0] + 1.5, door.high[1] + 1.5],
    ]));
    let mut f = h.detail(
        "door",
        letter(["Detail", "상세"], 'G'),
        3.,
        BOTTOM,
        &OUTSIDE,
        crop,
    )?;
    let (s, seen) = (screw.middle(), h.cut(&["@/Door/1"], 2, desk + 0.3)?);
    let outline = seen
        .iter()
        .map(Loop::span)
        .max_by(|a, b| a.size()[0].total_cmp(&b.size()[0]))
        .context("no door")?;
    f.dim(
        Above,
        [outline.low[0], outline.low[1], desk],
        [outline.high[0], outline.low[1], desk],
    );
    f.short = 7.;
    let base_name = h.parts(&["@/Base"]).remove(0);
    // The gap round it, where the base has an opening of its own beside the screw.
    let beside = [
        s[0] + 6. * (door.middle()[0] - s[0]).signum(),
        door.middle()[1],
    ];
    if let Ok(hole) = h.m.opening(&base_name, 2, desk + 0.3, beside) {
        let hole = hole.span();
        f.dim(
            Above,
            [hole.low[0], outline.low[1], desk],
            [outline.low[0], outline.low[1], desk],
        );
    }
    f.dim(
        Left,
        [outline.low[0], outline.low[1], desk],
        [outline.low[0], outline.high[1], desk],
    );
    f.middle(Below, [outline.low[0], outline.high[1], desk], s, 2.);
    f.middle(Right, [outline.high[0], outline.low[1], desk], s, 2.);
    figures.push(f);

    let crop = Crop::Box(Span::of([
        [y0 - 0.2, FLOOR - desk],
        [y0 + 31., -desk - 12.],
    ]));
    let mut f = h.section(
        "door-cut",
        words("Section through the door screw", "배터리 문 나사 단면"),
        4.,
        RIGHT,
        [s[0], 0., 0.],
        Some(crop),
    )?;
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y0 + 31., desk + 12.])]);
    f.dim(Left, [0., s[1], screw.low[2]], [0., s[1], screw.high[2]]);
    f.dim(Left, [0., s[1], desk], [0., s[1], screw.low[2]]);
    f.dim(
        Right,
        [0., door.high[1], desk],
        [0., door.high[1], door.high[2]],
    );
    figures.push(f);

    // The place for a magnet, at its rim.
    if let Some(p) = &h.magnet {
        figures.push(magnet(h, p)?);
    }
    figures.push(corner(other)?);
    Ok(figures)
}

fn magnet(h: &Half, p: &Place) -> Result<Figure> {
    let desk = h.body.low[2];
    let rim = p.at[1] + p.wide / 2.;
    let crop = Crop::Box(Span::of([[rim - 6., FLOOR - desk], [rim + 4., -desk - 7.]]));
    let mut f = h.section(
        "magnet",
        letter(["Detail", "상세"], 'H'),
        8.,
        RIGHT,
        [p.at[0], 0., 0.],
        Some(crop),
    )?;
    f.dim(Left, [0., rim - 5., desk], [0., rim - 5., p.face]);
    let under = h.cut(&["@/Base"], 0, p.at[0])?;
    let floor = crossings(&under, 1, rim - 5.);
    ensure!(floor.len() > 1, "no floor over the magnet");
    f.dim(Left, [0., rim - 5., floor[0]], [0., rim - 5., floor[1]]);
    // Its bevel, if it has one.
    let bevel = under
        .iter()
        .flat_map(|l| &l.points)
        .filter(|q| (q[1] - desk).abs() < 0.01 && q[0] > rim && q[0] < rim + 2.)
        .map(|q| q[0])
        .fold(f64::MAX, f64::min);
    if bevel > rim + 0.05 {
        f.dim(Below, [0., rim, desk], [0., bevel, desk]);
    }
    Ok(f)
}

/// The corner at the front of a cover, which is that of the outline.
fn corner(other: &Half) -> Result<Figure> {
    let ([_, v0, _], [u1, ..]) = (other.body.low, other.body.high);
    let crop = Crop::Box(Span::of([[u1 - 5., -v0], [u1, -v0 - 5.]]));
    let mut f = other.detail(
        "corner",
        letter(["Detail", "상세"], 'C'),
        10.,
        TOP,
        &[&KEYS[..], &["@/Deck"]].concat(),
        crop,
    )?;
    // At the height where it reaches out most.
    let caps = other.span(&["@/Cap/Space"])?;
    let (mut rim, mut most) = (Vec::new(), f64::MIN);
    for i in 1..20 {
        let level = caps.low[2] + caps.size()[2] * f64::from(i) / 20.;
        let all = other.cut(&["@/Cover/*", "@/Deck"], 2, level)?;
        let points = all.iter().flat_map(|l| &l.points);
        let reach = points.map(|p| p[0] - p[1]).fold(f64::MIN, f64::max);
        if reach > most + 1e-4 {
            (rim, most) = (all, reach);
        }
    }
    let inside = |p: &P2| p[0] > u1 - 4.5 && p[1] < v0 + 4.5;
    let mut curve = contour(&rim, (0, 1.), 0.02, 0.3, inside);
    // Where the edge leans, no height has the whole outline. Then it is the hull of all points of the corner.
    let names = other.parts(&["@/Cover/*", "@/Deck"]);
    let parts = other
        .m
        .pick(&names.iter().map(|s| &s[..]).collect::<Vec<_>>());
    let points = parts.iter().flat_map(|p| &p.points).map(|p| [p[0], p[1]]);
    let hull = hull(points.filter(inside).collect());
    let on = |p: &P2| {
        let lines = rim.iter().flat_map(|l| {
            (0..l.points.len()).map(|i| [l.points[i], l.points[(i + 1) % l.points.len()]])
        });
        lines
            .into_iter()
            .any(|line| crate::check::off(*p, line) < 0.02)
    };
    if !hull.iter().all(on) {
        curve.clear();
        for p in crate::draft::simple(&hull, 0.02) {
            if !curve.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 0.3) {
                curve.push(p);
            }
        }
    }
    let curve: Vec<P3> = curve.iter().map(|p| [p[0], p[1], 0.]).collect();
    f.steps(
        Above,
        [u1, v0, 0.],
        &[&curve[..], &[[u1, v0 + 4.5, 0.]]].concat(),
    );
    f.steps(
        Right,
        [u1, v0, 0.],
        &[&curve[..], &[[u1 - 4.5, v0, 0.]]].concat(),
    );
    Ok(f)
}

/// The outer points of a corner at the front right, from the foremost to the one furthest right.
fn hull(mut points: Vec<P2>) -> Vec<P2> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let turn =
        |o: &P2, a: &P2, b: &P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    // The lower side of the hull, from left to right.
    let mut out: Vec<P2> = Vec::new();
    for p in points {
        while out.len() > 1 && turn(&out[out.len() - 2], &out[out.len() - 1], &p) <= 1e-9 {
            out.pop();
        }
        out.push(p);
    }
    let first = (0..out.len()).min_by(|&i, &j| out[i][1].total_cmp(&out[j][1]));
    out.split_off(first.unwrap_or(0))
}

/// Jack and plug at the rear.
fn jack(h: &Half) -> Result<Vec<Figure>> {
    let ([_, _, desk], [_, y1, top]) = (h.body.low, h.body.high);
    let jack = h.ports[0];
    let [x, z] = jack.middle();
    let r = LINK_PLUG / 2.;
    let mut f = h.detail(
        "jack",
        letter(["Detail", "상세"], 'F'),
        5.,
        REAR,
        &OUTSIDE,
        Crop::Circle([-x, -z], 6.5),
    )?;
    let plug: Vec<_> = (0..=72)
        .map(|i| {
            let (s, c) = f64::from(i * 5).to_radians().sin_cos();
            [x + c * r, y1, z + s * r]
        })
        .collect();
    f.ghost(&plug);
    f.dim(Above, [x - r, y1, z], [x + r, y1, z]);
    f.dim(Below, [jack.low[0], y1, z], [jack.high[0], y1, z]);
    f.flag([x + r, y1, z], 1, words("plug", "플러그"), [-1., -0.5]);
    let crop = Crop::Box(Span::of([[y1 - 20., FLOOR - desk], [y1 + 17., -top - 0.8]]));
    let mut cut = h.section(
        "jack-cut",
        letter(["Section", "단면"], 'B'),
        4.,
        RIGHT,
        [x, 0., 0.],
        Some(crop),
    )?;
    cut.frame = Span::of([cut.at([0., y1 - 20., desk]), cut.at([0., h.end, top + 0.3])]);
    cut.ghost(&[
        [x, y1 + 16., z - r],
        [x, h.end, z - r],
        [x, h.end, z + r],
        [x, y1 + 16., z + r],
    ]);
    cut.dim(Right, [x, y1, desk], [x, y1, z - r]);
    cut.dim(Right, [x, y1, z - r], [x, y1, z + r]);
    Ok(vec![f, cut])
}

/// The screw under the front corner.
fn screw(h: &Half) -> Result<Vec<Figure>> {
    let [x0, y0, desk] = h.body.low;
    let screw = h.span(&["@/Screw/0"])?;
    let s = screw.middle();
    let crop = Crop::Box(Span::of([[x0 - 0.2, y0 - 0.2], [x0 + 15., y0 + 15.]]));
    let mut bottom = h.detail(
        "screw",
        letter(["Detail", "상세"], 'G'),
        6.,
        BOTTOM,
        &OUTSIDE,
        crop,
    )?;
    let hole =
        h.m.opening(&h.parts(&["@/Base"])[0], 2, desk + 0.3, [s[0], s[1]])?
            .span();
    bottom.dim(Below, [hole.low[0], s[1], desk], [hole.high[0], s[1], desk]);
    bottom.dim(
        Above,
        [screw.low[0], s[1], desk],
        [screw.high[0], s[1], desk],
    );
    let crop = Crop::Box(Span::of([
        [y0 - 0.2, FLOOR - desk],
        [y0 + 23., -desk - 12.],
    ]));
    let mut bolt = h.section(
        "screw-cut",
        words("Section through the case screw", "케이스 나사 단면"),
        6.,
        RIGHT,
        [s[0], 0., 0.],
        Some(crop),
    )?;
    bolt.frame = Span::of([bolt.at([0., y0, desk]), bolt.at([0., y0 + 23., desk + 12.])]);
    bolt.dim(Left, [0., s[1], screw.low[2]], [0., s[1], screw.high[2]]);
    bolt.dim(Left, [0., s[1], desk], [0., s[1], screw.low[2]]);
    Ok(vec![bottom, bolt])
}
