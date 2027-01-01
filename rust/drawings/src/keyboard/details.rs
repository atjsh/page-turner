//! The port, the switch, the door, the place for a magnet and the corner of one half.
use super::*;

/// All larger. `other` has the corner at the right.
pub fn details(h: &Half, other: &Half) -> Result<Vec<Figure>> {
    let ([_, y0, desk], [_, y1, top]) = (h.body.low, h.body.high);
    let rear = |q: P2| [q[0], y1, q[1]];
    let mut figures = Vec::new();
    let arc = |h: &Half, at: P2| -> Result<(P2, f64)> {
        let base = h.parts(&["@/Base"]).remove(0);
        let arcs =
            h.m.opening(&base, 1, h.span(&["@/Base"])?.high[1] - 0.35, at)?
                .arcs();
        let low = arcs
            .into_iter()
            .filter(|a| a.radius < 5.)
            .min_by(|a, b| (a.on[0] + a.on[1]).total_cmp(&(b.on[0] + b.on[1])));
        low.map(|a| (a.on, a.radius)).context("no round corner")
    };

    let (usb, u) = (h.ports[0], h.ports[0].middle());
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
        2,
        words("plug", "플러그"),
        [-0.6, -1.],
    );
    figures.push(f);

    let port = h.span(&["@/XIAO/USB-C"])?;
    let base = h.span(&["@/Base"])?;
    let crop = Crop::Box(Span::of([[y1 - 26., FLOOR - desk], [y1 + 17., -top - 0.8]]));
    let mut f = h.section(
        "port-cut",
        letter(["Section", "단면"], 'B'),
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
    let crop = Crop::Box(Span::of([
        [door.low[0] - 1.5, door.low[1] - 1.5],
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
    let hole =
        h.m.opening(&base_name, 2, desk + 0.3, [s[0] - 6., door.middle()[1]])?
            .span();
    f.dim(
        Above,
        [hole.low[0], outline.low[1], desk],
        [outline.low[0], outline.low[1], desk],
    );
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
    let curve: Vec<P3> = contour(&rim, (0, 1.), 0.02, 0.3, inside)
        .iter()
        .map(|p| [p[0], p[1], 0.])
        .collect();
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
