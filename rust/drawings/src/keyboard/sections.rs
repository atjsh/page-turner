//! A keyboard or a half cut open, and its edges.
use super::*;

/// Front to rear and across a row, and the edges on all sides.
pub fn sections(h: &Half, other: &Half) -> Result<Vec<Figure>> {
    let ([x0, y0, desk], [x1, y1, top]) = (h.body.low, h.body.high);
    let key = h.span(&["@/Cap/D"])?.middle();
    let mut figures = Vec::new();
    let mut f = h.section(
        "middle",
        letter(["Section", "단면"], 'M'),
        2.,
        RIGHT,
        [key[0], 0., 0.],
        None,
    )?;
    f.frame = Span::of([f.at([0., y0, desk]), f.at([0., y1, top])]);
    // The keys that it cuts.
    let cut = h.parts(&["@/Cap/*"]);
    let mut caps: Vec<Span<3>> = (h.m.pick(&[&cut[0]]).iter())
        .map(|p| Span::of(p.points.iter().copied()))
        .filter(|s| s.low[0] < key[0] && key[0] < s.high[0])
        .collect();
    caps.sort_by(|a, b| a.low[1].total_cmp(&b.low[1]));
    for (cap, side) in [(caps.first(), Left), (caps.last(), Right)] {
        let cap = cap.context("no key")?;
        let y = if side == Left { y0 } else { y1 };
        f.dim(
            side,
            [key[0], y, desk],
            [key[0], cap.middle()[1], cap.high[2]],
        );
    }
    figures.push(f);

    let mut f = h.section(
        "row",
        letter(["Section", "단면"], 'N'),
        if x1 - x0 > 190. { 1. } else { 2. },
        FRONT,
        [0., key[1], 0.],
        None,
    )?;
    f.frame = Span::of([f.at([x0, 0., desk]), f.at([x1, 0., top])]);
    let (a, b) = (h.span(&["@/Cap/S"])?, h.span(&["@/Cap/D"])?);
    f.dim(Above, [a.high[0], 0., a.high[2]], [b.low[0], 0., b.high[2]]);
    f.dim(Above, [b.low[0], 0., a.high[2]], [b.high[0], 0., b.high[2]]);
    f.dim(
        Above,
        [a.high[0], 0., a.high[2]],
        [b.high[0], 0., b.high[2]],
    );
    f.narrow = Some(Span::of([
        f.at([a.low[0] - 1., 0., desk]),
        f.at([b.high[0] + 1., 0., top]),
    ]));
    figures.push(f);

    // The outer edge, and the one at the front.
    let outline = [&CASE[..], &KEYS].concat();
    let u1 = other.body.high[0];
    // What belongs to the keys stands above, the rest below.
    let base = |h: &Half, axis: usize, at: f64| -> Result<f64> {
        let all = h.cut(&["@/Base"], axis, at)?;
        let tops = all.iter().map(|l| l.span().high[1]);
        Ok(tops.fold(f64::MIN, f64::max) + 0.01)
    };
    let y = other.span(&["@/Cap/Quote"])?.middle()[1];
    let crop = Crop::Box(Span::of([[u1 - 6., FLOOR - desk], [u1 + 0.3, 0.3 - top]]));
    let mut f = other.section(
        "edge",
        words("Outer edge", "바깥쪽 모서리"),
        5.,
        FRONT,
        [0., y, 0.],
        Some(crop),
    )?;
    let low = base(other, 1, y)?;
    let edge = contour(&other.cut(&outline, 1, y)?, (0, 1.), 0.04, 0.3, |p| {
        p[0] > u1 - 4.
    });
    let edge: Vec<P3> = edge.iter().map(|p| [p[0], y, p[1]]).collect();
    f.steps(Right, [0., 0., desk], &edge);
    f.steps(
        Above,
        [u1, 0., 0.],
        &edge
            .iter()
            .filter(|p| p[2] > low)
            .copied()
            .collect::<Vec<_>>(),
    );
    f.steps(
        Below,
        [u1, 0., 0.],
        &edge
            .iter()
            .filter(|p| p[2] <= low)
            .copied()
            .collect::<Vec<_>>(),
    );
    figures.push(f);

    let crop = Crop::Box(Span::of([
        [y0 - 0.3, FLOOR - desk],
        [y0 + 6., -h.span(&["@/Cap/Space"])?.high[2] - 2.2],
    ]));
    let mut f = h.section(
        "front-edge",
        words("Front edge", "앞쪽 모서리"),
        5.,
        RIGHT,
        [key[0], 0., 0.],
        Some(crop),
    )?;
    let low = base(h, 0, key[0])?;
    let edge = contour(&h.cut(&outline, 0, key[0])?, (0, -1.), 0.04, 0.3, |p| {
        p[0] < y0 + 4.
    });
    let edge: Vec<P3> = edge.iter().map(|p| [key[0], p[0], p[1]]).collect();
    f.steps(Left, [0., 0., desk], &edge);
    f.steps(
        Above,
        [0., y0, 0.],
        &edge
            .iter()
            .filter(|p| p[2] > low)
            .copied()
            .collect::<Vec<_>>(),
    );
    f.steps(
        Below,
        [0., y0, 0.],
        &edge
            .iter()
            .filter(|p| p[2] <= low)
            .copied()
            .collect::<Vec<_>>(),
    );
    figures.push(f);
    Ok(figures)
}
