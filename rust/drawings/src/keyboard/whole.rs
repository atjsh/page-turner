//! A whole keyboard, which may be two halves.
use super::*;

/// All of it: from two corners, and what to keep free.
pub fn whole(m: &Model, halves: &[Half]) -> Result<Vec<Figure>> {
    let mut figures = Vec::new();
    let all =
        |names: &[&str]| -> Vec<String> { halves.iter().flat_map(|h| h.parts(names)).collect() };
    let outside = all(&OUTSIDE);
    let outside: Vec<&str> = outside.iter().map(|s| &s[..]).collect();
    for (name, en, ko, look) in [
        (
            "above",
            "From above",
            "위에서 본 모습",
            Look::corner(30., 32.),
        ),
        (
            "below",
            "From below",
            "아래에서 본 모습",
            Look::corner(210., -28.),
        ),
    ] {
        let mut f = Figure::view(m, name, words(en, ko), 0.5, look, &outside)?;
        f.near = FAR;
        figures.push(f);
    }
    let square = |a: P2, b: P2| {
        [
            [a[0], a[1], 0.],
            [b[0], a[1], 0.],
            [b[0], b[1], 0.],
            [a[0], b[1], 0.],
        ]
    };
    let shown: Vec<String> = halves.iter().flat_map(|h| h.parts(&h.surface())).collect();
    let mut f = Figure::view(
        m,
        "free",
        words("Keep free, above", "비워 둘 곳, 위"),
        0.5,
        TOP,
        &shown.iter().map(|s| &s[..]).collect::<Vec<_>>(),
    )?;
    f.near = FAR;
    for h in halves {
        let (y1, left) = (h.body.high[1], h.mark != "R");
        if h.wired {
            let first = if h.jack { LINK_PLUG } else { PLUG_WIDE };
            for (port, width) in h.ports.iter().zip([first, PLUG_WIDE]) {
                let x = port.middle()[0];
                f.area(&square(
                    [x - width / 2., y1 + 0.3],
                    [x + width / 2., y1 + 16.],
                ));
            }
            if h.jack && left {
                f.flag(
                    [h.ports[0].middle()[0] - LINK_PLUG / 2., y1 + 11., 0.],
                    1,
                    words("link", "연결선"),
                    [-1., 0.],
                );
            }
            if left {
                f.flag(
                    h.span(&["@/Cap/D"])?.middle(),
                    if h.jack { 3 } else { 2 },
                    words("keys", "키"),
                    [1., 0.3],
                );
            }
            if !(h.jack && left) {
                f.flag(
                    [h.usb().middle()[0] + PLUG_WIDE / 2., y1 + 11., 0.],
                    if h.jack { 2 } else { 1 },
                    same("USB-C"),
                    [1., 0.],
                );
            }
            continue;
        }
        let antenna = h.antenna()?;
        f.area(&square(
            [antenna.low[0], antenna.low[1]],
            [antenna.high[0], antenna.high[1]],
        ));
        for p in &h.ports {
            f.area(&square(
                [p.middle()[0] - PLUG_WIDE / 2., y1 + 0.3],
                [p.middle()[0] + PLUG_WIDE / 2., y1 + 16.],
            ));
        }
        f.area(&square(
            [h.button.low[0], y1],
            [h.button.high[0] + SWITCH, h.end + 2.],
        ));
        if left {
            // Beside the plug where the port stands in the middle.
            let way = if h.mark == "S" {
                [-0.4, -1.]
            } else {
                [0.4, 1.]
            };
            f.flag(
                [antenna.high[0], antenna.middle()[1], 0.],
                1,
                words("antenna", "안테나"),
                way,
            );
            f.flag(
                [h.button.high[0] + SWITCH, h.end + 1., 0.],
                3,
                words("switch", "스위치"),
                [1., -0.3],
            );
            let key = h.span(&["@/Cap/D"])?.middle();
            f.flag(key, 4, words("keys", "키"), [1., 0.3]);
        } else {
            f.flag(
                [antenna.low[0], antenna.middle()[1], 0.],
                1,
                words("antenna", "안테나"),
                [-0.4, 1.],
            );
        }
        if h.mark != "L" {
            let port = h.ports.last().context("no port")?;
            f.flag(
                [port.middle()[0] + PLUG_WIDE / 2., y1 + 11., 0.],
                2,
                words("plug", "플러그"),
                [1., 0.],
            );
        }
    }
    f.frame.low[1] = f.at([0., halves[0].body.high[1], 0.])[1];
    figures.push(f);
    // Nothing to show below without screws or a magnet place.
    if halves
        .iter()
        .all(|h| h.wired && !h.screws && h.magnet.is_none())
    {
        return Ok(figures);
    }

    let shown = all(&["@/Base", "@/Door/*", "@/Door screw/*"]);
    let mut f = Figure::view(
        m,
        "free-below",
        words("Keep free, below", "비워 둘 곳, 아래"),
        0.5,
        BOTTOM,
        &shown.iter().map(|s| &s[..]).collect::<Vec<_>>(),
    )?;
    f.near = FAR;
    for h in halves {
        for n in ["1", "2"].into_iter().filter(|_| !h.wired) {
            let shape = h.cut(&[&format!("@/Door/{n}")], 2, h.body.low[2] + 0.3)?;
            let outline = shape
                .iter()
                .max_by(|a, b| a.span().size()[0].total_cmp(&b.span().size()[0]))
                .context("no door")?;
            f.area(
                &outline
                    .points
                    .iter()
                    .map(|p| [p[0], p[1], 0.])
                    .collect::<Vec<_>>(),
            );
        }
        if let Some(p) = &h.magnet {
            let ring: Vec<P3> = (0..72)
                .map(|i| f64::from(i * 5).to_radians().sin_cos())
                .map(|(s, c)| [p.at[0] + p.wide / 2. * c, p.at[1] + p.wide / 2. * s, 0.])
                .collect();
            f.area(&ring);
            if h.mark != "R" {
                f.flag(
                    [p.at[0] + p.wide / 2., p.at[1], 0.],
                    if h.wired { 4 } else { 6 },
                    words("magnet", "자석"),
                    [1., 0.],
                );
            }
        }
        if !h.wired && h.mark != "R" {
            let d = h.span(&["@/Door/2"])?;
            f.flag(
                [d.low[0] + 4.5, d.middle()[1] + 3., 0.],
                5,
                words("door", "배터리 문"),
                [-1., 0.],
            );
        }
    }
    figures.push(f);
    Ok(figures)
}
