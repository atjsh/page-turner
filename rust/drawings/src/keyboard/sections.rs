//! One half cut open, and its edges.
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
    let caps = ["@/Cap/3", "@/Cap/E", "@/Cap/D", "@/Cap/C", "@/Cap/Command"].map(|n| h.span(&[n]));
    for (cap, side) in [(&caps[4], Left), (&caps[0], Right)] {
        let cap = cap.as_ref().map_err(|e| anyhow::anyhow!("{e}"))?;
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
        2.,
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
    let u1 = other.outer;
    let y = other.span(&["@/Cap/Quote"])?.middle()[1];
    let crop = Crop::Box(Span::of([[u1 - 6., -desk], [u1 + 0.3, -desk - 23.5]]));
    let mut f = other.section(
        "edge",
        words("Outer edge", "바깥쪽 모서리"),
        5.,
        FRONT,
        [0., y, 0.],
        Some(crop),
    )?;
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
            .filter(|p| p[2] > desk + 9.)
            .copied()
            .collect::<Vec<_>>(),
    );
    f.steps(
        Below,
        [u1, 0., 0.],
        &edge
            .iter()
            .filter(|p| p[2] <= desk + 9.)
            .copied()
            .collect::<Vec<_>>(),
    );
    figures.push(f);

    let crop = Crop::Box(Span::of([[y0 - 0.3, -desk], [y0 + 6., -desk - 21.]]));
    let mut f = h.section(
        "front-edge",
        words("Front edge", "앞쪽 모서리"),
        5.,
        RIGHT,
        [key[0], 0., 0.],
        Some(crop),
    )?;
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
            .filter(|p| p[2] > desk + 9.)
            .copied()
            .collect::<Vec<_>>(),
    );
    f.steps(
        Below,
        [0., y0, 0.],
        &edge
            .iter()
            .filter(|p| p[2] <= desk + 9.)
            .copied()
            .collect::<Vec<_>>(),
    );
    figures.push(f);
    Ok(figures)
}
