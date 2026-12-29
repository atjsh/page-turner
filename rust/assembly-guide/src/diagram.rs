//! Place a figure, its lines, numbers, labels and arrows. Run with cargo test -p assembly-guide.
use super::*;
#[derive(Default)]
pub(super) struct Bounds(pub(super) Option<[f64; 4]>);
impl Bounds {
    pub(super) fn add(&mut self, [x, y]: P2) {
        let b = self.0.unwrap_or([x, y, x, y]);
        self.0 = Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]);
    }
}

fn plain(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

fn text_width(text: &str) -> f64 {
    let wide = |c: char| match c {
        '가'..='힣' | '①'..='⑳' => 0.93,
        ' ' | '.' | ',' | 'i' | 'l' | '(' | ')' | '·' => 0.32,
        'm' | 'w' => 0.88,
        'A'..='Z' | '×' | 'Ω' | 'µ' => 0.72,
        _ => 0.58,
    };
    text.chars().map(wide).sum::<f64>() * TEXT
}

impl Figure {
    /// What is written on it, apart from numbers.
    pub(super) fn texts(&self) -> impl Iterator<Item = &String> {
        (self.label.iter().map(|l| &l.text)).chain(self.mark.iter().map(|m| &m.name))
    }
}

pub(super) fn figure(
    parts: &[Part],
    f: &Figure,
    book: &Book,
    words: &Words,
) -> Result<(String, [f64; 5])> {
    let is_wire = |name: &str| listed(&book.wire, name);
    let round = &book.round;
    let say = |text| words.get(text).unwrap_or(text);
    let mut shown: Vec<Shown> = Vec::new();
    let mut rounds: Vec<Vec<[V3; 2]>> = Vec::new();
    let mut names: Vec<(&str, V3)> = Vec::new();
    for part in parts {
        if !listed(&f.show, &part.name) || listed(&f.hide, &part.name) {
            continue;
        }
        let moved = |p: V3| {
            (f.moves.iter())
                .filter(|m| listed(&m.parts, &part.name))
                .fold(p, |p, m| add(m.turn.map_or(p, |t| turned(p, t)), m.by))
        };
        let points: Vec<V3> = part.points.iter().map(|&p| moved(p)).collect();
        if let Some(name) = f.names.iter().find(|n| matches(n, &part.name)) {
            let (low, high) = bounds(&points);
            let head = name.find('*').unwrap_or(0);
            names.push((&part.name[head..], mul(add(low, high), 0.5)));
            continue;
        }
        rounds.push(if listed(round, &part.name) {
            let lines = round_edges(&part.points, &part.faces);
            lines.into_iter().map(|l| l.map(moved)).collect()
        } else {
            Vec::new()
        });
        shown.push((&part.name, points, &part.faces));
    }
    // A name that means nothing here is a mistake in the file.
    for pattern in f.show.iter().chain(&f.hide) {
        ensure!(
            parts.iter().any(|p| matches(pattern, &p.name)),
            "{}: no part is called {pattern}",
            f.name
        );
    }
    let used = [&f.focus, &f.thin, &f.hand, &f.clear, &f.black].into_iter();
    let used = used.chain(f.moves.iter().map(|m| &m.parts));
    let used = used.chain(f.shade.iter().map(|s| &s.parts)).flatten();
    for pattern in used {
        ensure!(
            shown.iter().any(|s| matches(pattern, s.0)),
            "{}: {pattern} is not shown",
            f.name
        );
    }
    ensure!(
        f.crop.is_none() || !f.frame.is_empty(),
        "{}: crop needs a frame",
        f.name
    );
    let boxes: Vec<(&str, V3, V3)> = (shown.iter())
        .map(|(name, points, _)| {
            let (low, high) = bounds(points);
            (*name, low, high)
        })
        .collect();
    let place = |p: &Place| -> Result<V3> {
        let (name, share) = match p {
            Place::Point(p) => return Ok(*p),
            Place::Part(name) => (name, [0.5; 3]),
            Place::In(name, share) => (name, *share),
        };
        let (low, high) = (boxes.iter())
            .filter(|b| matches(name, b.0))
            .map(|b| (b.1, b.2))
            .reduce(|a, b| {
                (
                    [0, 1, 2].map(|i| a.0[i].min(b.0[i])),
                    [0, 1, 2].map(|i| a.1[i].max(b.1[i])),
                )
            })
            .with_context(|| format!("{}: {name} is not shown", f.name))?;
        Ok([0, 1, 2].map(|i| low[i] + (high[i] - low[i]) * share[i]))
    };

    // Scale and place.
    let mut camera = Camera::new(f.view);
    if let Some((target, distance)) = f.eye {
        (camera.target, camera.near) = (target, 1. / distance);
    }
    let mut box2 = Bounds::default();
    for pattern in &f.frame {
        let hidden = !shown.iter().any(|s| matches(pattern, s.0));
        for part in parts.iter().filter(|p| hidden && matches(pattern, &p.name)) {
            (part.points.iter()).for_each(|&p| box2.add(camera.flat(p)));
        }
    }
    for (_, points, _) in (shown.iter()).filter(|s| f.frame.is_empty() || listed(&f.frame, s.0)) {
        points.iter().for_each(|&p| box2.add(camera.flat(p)));
    }
    let Some([x0, y0, x1, y1]) = box2.0 else {
        bail!("{}: nothing to show", f.name)
    };
    let rim = if f.frame.is_empty() {
        0.
    } else {
        f.crop.unwrap_or(0.)
    };
    let (x0, y0, x1, y1) = (x0 - rim, y0 - rim, x1 + rim, y1 + rim);
    camera.scale = (f.size[0] / (x1 - x0)).min(f.size[1] / (y1 - y0));
    camera.origin = [x0 * camera.scale, y0 * camera.scale];
    let (w, h) = ((x1 - x0) * camera.scale, (y1 - y0) * camera.scale);
    for (_, points, _) in &mut shown {
        points.iter_mut().for_each(|p| *p = camera.see(*p));
    }
    for line in rounds.iter_mut().flatten() {
        *line = line.map(|p| camera.see(p));
    }

    let mut buffer = Buffer::new(w, h);
    for (i, (name, points, faces)) in shown.iter().enumerate() {
        if !listed(&f.clear, name) {
            for face in *faces {
                buffer.triangle(i as u16, face.map(|c| points[c]));
            }
        }
    }
    let aside = |name: &str| !f.focus.is_empty() && !listed(&f.focus, name);

    // Lines by colour.
    let mut lines: BTreeMap<(&str, &str), Vec<[P2; 2]>> = BTreeMap::new();
    // At least the depth that a slope of 45 degrees has from one sample to the next, or lines in corners fall apart.
    let slack = (0.04 * camera.scale).max(1.2 / FINE);
    for ((name, points, faces), round) in shown.iter().zip(rounds) {
        let colour = if aside(name) { PALE } else { BLACK };
        let width = if listed(&f.thin, name) {
            THIN
        } else if colour == PALE || is_wire(name) {
            FULL
        } else {
            LINE
        };
        let all = (edges(points, faces, f.bend.unwrap_or(32.))
            .into_iter()
            .map(|e| (width, e)))
        .chain(round.into_iter().map(|e| (THIN, e)));
        for (width, [a, b]) in all {
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let count = (length * FINE).ceil().max(1.) as usize;
            let along = |t: f64| add(a, mul(sub(b, a), t));
            // The colour of a piece, or none where something hides it.
            let line_colour = |i: usize| {
                let p = along((i as f64 + 0.5) / count as f64);
                // Keep points on the crop boundary after floating-point projection.
                let inside =
                    (-1e-6..=w + 1e-6).contains(&p[0]) && (-1e-6..=h + 1e-6).contains(&p[1]);
                (inside && buffer.sees(p, slack)).then_some(colour)
            };
            let mut start = None;
            for i in 0..=count {
                let now = if i < count { line_colour(i) } else { None };
                if now == start.map(|(_, colour)| colour) {
                    continue;
                }
                if let Some((s, colour)) = start {
                    let [p, q] = [s, i].map(|k| along(k as f64 / count as f64));
                    let out = lines.entry((colour, width)).or_default();
                    out.push([[p[0], p[1]], [q[0], q[1]]]);
                }
                start = now.map(|colour| (i, colour));
            }
        }
    }

    let mut out = String::new();
    let mut whole = Bounds::default();
    // Where a crop shows nothing, no space stays empty.
    (lines.values().flatten().flatten()).for_each(|p| whole.add(*p));
    if f.crop.is_none() || whole.0.is_none() {
        whole.add([0., 0.]);
        whole.add([w, h]);
    }
    for s in &f.shade {
        let rings = shadow(s, &shown, &camera, &buffer);
        ensure!(!rings.is_empty(), "{}: a shadow is not seen", f.name);
        let d = path(&rings, true);
        write!(out, r#"<path fill="{SHADE}" stroke="none" d="{d}"/>"#)?;
    }
    // Areas, the grey ones of the surroundings first.
    let area = |buffer: &Buffer, list: &[String], apart: Option<bool>| {
        buffer.rings(&|i| {
            (shown.get(i as usize))
                .is_some_and(|s| listed(list, s.0) && apart.is_none_or(|a| aside(s.0) == a))
        })
    };
    let filled = |colour: &str, apart: bool| {
        let rings = area(&buffer, &f.black, Some(apart));
        if rings.is_empty() {
            return String::new();
        }
        let d = path(&rings, true);
        format!(r#"<path fill="{colour}" stroke="none" d="{d}"/>"#)
    };
    out += &filled(GREY, true);
    // Pale lines first, so that black areas and dark lines lie on top.
    let mut strokes = |pale: bool| -> Result<String> {
        let mut out = String::new();
        for (&(colour, width), pieces) in &mut lines {
            if (colour == PALE) != pale {
                continue;
            }
            let long: Vec<_> = chains(std::mem::take(pieces))
                .into_iter()
                .filter(|l| {
                    l.windows(2)
                        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
                        .sum::<f64>()
                        > 1.
                })
                .map(|l| simple(&l, 0.06))
                .collect();
            if !long.is_empty() {
                let d = path(&long, false);
                write!(
                    out,
                    r#"<path stroke="{colour}" stroke-width="{width}" d="{d}"/>"#
                )?;
            }
        }
        Ok(out)
    };
    out += &strokes(true)?;
    out += &filled(BLACK, false);
    out += &strokes(false)?;
    let mut hand = Bounds::default();
    for (_, points, _) in shown.iter().filter(|s| listed(&f.hand, s.0)) {
        points.iter().for_each(|p| hand.add([p[0], p[1]]));
    }
    if let Some(reach) = hand.0 {
        let d = path(
            &outlines(area(&buffer, &f.hand, None), reach, [w, h]),
            false,
        );
        write!(
            out,
            r#"<path stroke="{BLACK}" stroke-width="{THICK}" d="{d}"/>"#
        )?;
    }

    for a in &f.arrow {
        let line: Vec<P2> = match (a.to, a.around) {
            (Some(to), None) => vec![camera.flat(a.from), camera.flat(to)],
            (None, Some((centre, axis, degrees))) => (0..=24)
                .map(|i| camera.flat(turned(a.from, (centre, axis, degrees * i as f64 / 24.))))
                .collect(),
            _ => bail!("{}: an arrow needs either `to` or `around`", f.name),
        };
        let [end, before] = [line[line.len() - 1], line[line.len() - 2]];
        let angle = (end[1] - before[1]).atan2(end[0] - before[0]);
        let wing = |turn: f64| {
            let a = angle + PI + turn;
            [end[0] + 9. * a.cos(), end[1] + 9. * a.sin()]
        };
        let head = vec![wing(0.75), end, wing(-0.75)];
        line.iter().chain(&head).for_each(|p| whole.add(*p));
        let d = path(&[line, head], false);
        write!(
            out,
            r##"<path stroke="#fff" stroke-width="7" d="{d}"/><path stroke="{BLACK}" stroke-width="3.5" d="{d}"/>"##
        )?;
    }

    let mut texts = String::new();
    let marks = (f.mark.iter())
        .map(|m| Ok(camera.flat(place(&m.at)?)))
        .collect::<Result<Vec<P2>>>()?;
    let marks: Vec<_> = (f.mark.iter().zip(marks))
        .map(|(m, p)| (p, [p[0] + m.to[0], p[1] + m.to[1]]))
        .collect();
    for (name, at) in names {
        let [x, y] = camera.flat(at);
        if x < 0. || y < 0. || x > w || y > h {
            continue;
        }
        // The nearest place that is clear of numbers and wires.
        let half = text_width(name) * 11. / TEXT / 2.;
        let clear = |&[dx, dy]: &P2| {
            let (x, y) = (x + dx, y + dy);
            let free = |&[mx, my]: &P2| {
                let out = [(x - mx).abs() - half, (y - my).abs() - 6.5];
                out[0].max(0.).hypot(out[1].max(0.)) > MARK + 1.
            };
            let wire = |u: f64, v: f64| {
                let (i, j) = ((u * FINE) as usize + 1, (v * FINE) as usize + 1);
                let part = (u > 0. && v > 0. && i < buffer.w && j < buffer.h)
                    .then(|| shown.get(buffer.part[j * buffer.w + i] as usize));
                part.flatten().is_some_and(|s| is_wire(s.0))
            };
            marks.iter().all(|m| free(&m.1))
                && (-13..=13).all(|v| {
                    let steps = (half / 0.5) as i32;
                    let v = y + f64::from(v) * 0.5;
                    (-steps..=steps).all(|u| !wire(x + f64::from(u) * 0.5, v))
                })
        };
        let mut ways: Vec<P2> = (-15..=15)
            .flat_map(|i| (-12..=12).map(move |j| [f64::from(i) * 2., f64::from(j) * 2.]))
            .collect();
        ways.sort_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
        let [dx, dy] = ways.into_iter().find(clear).unwrap_or_default();
        let (x, y) = (x + dx, y + dy);
        write!(
            texts,
            r##"<text x="{}" y="{}" text-anchor="middle" font-size="11" fill="#6f6f6f" stroke="#fff" stroke-width="3" paint-order="stroke">{}</text>"##,
            number(x),
            number(y + 3.9),
            plain(name)
        )?;
    }
    for l in &f.label {
        let points = l.at.iter().map(place).collect::<Result<Vec<_>>>()?;
        let flat: Vec<P2> = points.into_iter().map(|p| camera.flat(p)).collect();
        let first = *flat.first().context("A label needs a place")?;
        let [x, y] = [first[0] + l.to[0], first[1] + l.to[1]];
        // From each place straight up or down to the height of the text, then along to it.
        // From places above one another first along, then up or down.
        let stacked = flat.len() > 1 && flat.iter().all(|p| (p[0] - first[0]).abs() < 0.5);
        let mut leaders: Vec<Vec<P2>> = Vec::new();
        for p in &flat {
            leaders.push(if (p[1] - y).abs() < 0.5 || (p[0] - x).abs() < 0.5 {
                vec![*p, [x, y]]
            } else if stacked {
                vec![*p, [x, p[1]], [x, y]]
            } else {
                vec![*p, [p[0], y], [x, y]]
            });
        }
        let d = path(&leaders, false);
        write!(
            out,
            r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{GREY}" d="{d}"/>"##
        )?;
        let rows: Vec<&str> = say(&l.text).split('\n').collect();
        let wide = rows.iter().map(|r| text_width(r)).fold(0., f64::max);
        let (anchor, tx, left) = if l.to[0].abs() < 0.5 {
            ("middle", x, x - wide / 2.)
        } else if l.to[0] > 0. {
            ("start", x + 5., x + 5.)
        } else {
            ("end", x - 5., x - 5. - wide)
        };
        let high = TEXT * 1.25;
        let tall = high * rows.len() as f64;
        let top = match (anchor, l.to[1] < 0.) {
            ("middle", true) => y - 4. - tall,
            ("middle", false) => y + 4.,
            _ => y - tall / 2.,
        };
        whole.add([left, top]);
        whole.add([left + wide, top + tall]);
        for (i, row) in rows.iter().enumerate() {
            let ty = top + high * (i as f64 + 0.78);
            let row = plain(row);
            write!(
                texts,
                r#"<text x="{}" y="{}" text-anchor="{anchor}">{row}</text>"#,
                number(tx),
                number(ty)
            )?;
        }
    }
    for (m, (from, [x, y])) in f.mark.iter().zip(marks) {
        let r = MARK;
        let joint = matches!(&m.at, Place::Part(name) if listed(&book.joint,name));
        if m.to != [0., 0.] {
            let d = path(&[vec![from, [x, y]]], false);
            write!(
                out,
                r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{BLACK}" stroke-width="1.2" d="{d}"/>"##
            )?;
        }
        let (back, ink) = if joint {
            (BLACK, "#fff")
        } else {
            ("#fff", BLACK)
        };
        whole.add([x - r, y - r]);
        whole.add([x + r, y + r]);
        write!(
            texts,
            r##"<circle cx="{0}" cy="{1}" r="{2}" fill="#fff"/><circle cx="{0}" cy="{1}" r="{r}" fill="{back}" stroke="{BLACK}" stroke-width="1.2"/><text x="{0}" y="{3}" text-anchor="middle" font-size="11" font-weight="700" fill="{ink}">{4}</text>"##,
            number(x),
            number(y),
            r + 2.,
            number(y + 3.9),
            plain(&m.text)
        )?;
        let name = say(&m.name);
        if !name.is_empty() {
            let (side, anchor) = if m.to[0] < 0. {
                (-1., "end")
            } else {
                (1., "start")
            };
            let x = x + side * (r + 5.);
            whole.add([x + side * text_width(name), y]);
            write!(
                texts,
                r##"<text x="{}" y="{}" text-anchor="{anchor}" stroke="#fff" stroke-width="4" paint-order="stroke">{}</text>"##,
                number(x),
                number(y + 4.6),
                plain(name)
            )?;
        }
    }
    let [x0, y0, x1, y1] = whole.0.unwrap();
    let (x0, y0) = (x0 - 3., y0 - 3.);
    let (w, h) = ((x1 - x0 + 3.).ceil(), (y1 - y0 + 3.).ceil());
    let viewport = [
        w,
        h,
        camera.scale,
        camera.origin[0] + x0,
        camera.origin[1] + y0,
    ];
    Ok((
        format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}">"##,
                r##"<g fill="none" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round">{}</g>"##,
                r##"<g font-family="-apple-system,BlinkMacSystemFont,'Apple SD Gothic Neo','Noto Sans KR','Malgun Gothic',sans-serif" "##,
                r##"font-size="{}">{}</g></svg>"##,
                "\n"
            ),
            w,
            h,
            number(x0),
            number(y0),
            w,
            h,
            FULL,
            out,
            TEXT,
            texts
        ),
        viewport,
    ))
}
