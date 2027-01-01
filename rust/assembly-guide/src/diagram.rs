//! Place a figure, its lines, numbers, labels and arrows. Run with cargo test -p assembly-guide.
use super::*;
use rstar::{AABB, Envelope};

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
        self.label.iter().map(|l| &l.text)
    }

    pub(super) fn shows(&self, name: &str) -> bool {
        listed(&self.show, name) && !listed(&self.hide, name)
    }

    pub(super) fn aside(&self, name: &str) -> bool {
        !self.focus.is_empty() && !listed(&self.focus, name)
    }

    /// In hand, or moving together with what is. All of it has one outline.
    pub(super) fn held(&self, name: &str, all: &[&str]) -> bool {
        let with = |m: &Move| {
            listed(&m.parts, name)
                && (all.iter()).any(|n| listed(&m.parts, n) && listed(&self.hand, n))
        };
        listed(&self.hand, name) || self.moves.iter().any(with)
    }

    pub(super) fn plays(&self) -> bool {
        !self.lay.is_empty() || self.moves.iter().any(|m| m.play.is_some())
    }

    /// Drawn to the edges of a square, the frame of a step. The 3D view shows exactly the same.
    fn square(&self) -> bool {
        (self.square).unwrap_or_else(|| self.crop.is_some() || self.plays())
    }
}

/// A square round what matters, with a rim. Above and below wires there is room for their names and settings.
pub(super) fn square(inner: AABB<P2>, wires: bool) -> AABB<P2> {
    let (low, high) = (inner.lower(), inner.upper());
    let [above, below] = if wires { [0.085, 0.135] } else { [RIM; 2] };
    let [w, h] = [high[0] - low[0], high[1] - low[1]];
    let side = (w / (1. - 2. * RIM)).max(h / (1. - above - below)).ceil();
    let top = ((low[1] + high[1] - side) / 2.)
        .min(low[1] - above * side)
        .max(high[1] - (1. - below) * side);
    let left = (low[0] + high[0] - side) / 2.;
    AABB::from_corners([left, top], [left + side, top + side])
}

/// The place that all movements take on the page. Wires may lead out of it.
fn sweep(
    parts: &[Part],
    f: &Figure,
    (book, tracks): (&Book, &motion::Tracks),
    camera: &Camera,
) -> Result<AABB<P2>> {
    let mut area = AABB::new_empty();
    for m in f.moves.iter().filter(|m| m.play.is_some()) {
        let way = motion::path(m, tracks)?;
        let moving = |p: &&Part| {
            f.shows(&p.name) && listed(&m.parts, &p.name) && !listed(&book.wire, &p.name)
        };
        for p in parts.iter().filter(moving) {
            for i in 0..=40 {
                let at = |&q: &V3| AABB::from_point(camera.flat(way.point(q, f64::from(i) / 40.)));
                p.points.iter().for_each(|q| area.merge(&at(q)));
            }
        }
    }
    Ok(area)
}

struct Svg {
    paths: String,
    texts: String,
    bounds: AABB<P2>,
}

impl Mark {
    /// From its place to its circle.
    fn ends(&self, at: P2) -> (P2, P2) {
        (at, [at[0] + self.to[0], at[1] + self.to[1]])
    }
}

impl Svg {
    fn new(bounds: AABB<P2>) -> Self {
        Self {
            paths: String::new(),
            texts: String::new(),
            bounds,
        }
    }

    fn arrow(&mut self, a: &Arrow, figure: &str, camera: &Camera) -> Result<()> {
        let line: Vec<P2> = match (a.to, a.around) {
            (Some(to), None) => vec![camera.flat(a.from), camera.flat(to)],
            (None, Some((centre, axis, degrees))) => (0..=24)
                .map(|i| camera.flat(turned(a.from, (centre, axis, degrees * i as f64 / 24.))))
                .collect(),
            _ => bail!("{figure}: an arrow needs either `to` or `around`"),
        };
        let [end, before] = [line[line.len() - 1], line[line.len() - 2]];
        let angle = (end[1] - before[1]).atan2(end[0] - before[0]);
        let wing = |turn: f64| {
            let a = angle + PI + turn;
            [end[0] + 9. * a.cos(), end[1] + 9. * a.sin()]
        };
        let head = vec![wing(0.75), end, wing(-0.75)];
        self.bounds
            .merge(&AABB::from_points(line.iter().chain(&head)));
        let d = path(&[line, head], false);
        write!(
            self.paths,
            r##"<path stroke="#fff" stroke-width="7" d="{d}"/><path stroke="{BLACK}" stroke-width="3.5" d="{d}"/>"##
        )?;
        Ok(())
    }

    fn label(&mut self, l: &Label, flat: &[P2], text: &str) -> Result<()> {
        let first = *flat.first().context("A label needs a place")?;
        let [x, y] = [first[0] + l.to[0], first[1] + l.to[1]];
        // From each place straight up or down to the height of the text, then along to it.
        // From places above one another first along, then up or down.
        let stacked = flat.len() > 1 && flat.iter().all(|p| (p[0] - first[0]).abs() < 0.5);
        let leaders: Vec<Vec<P2>> = flat
            .iter()
            .map(|&p| {
                if (p[1] - y).abs() < 0.5 || (p[0] - x).abs() < 0.5 {
                    vec![p, [x, y]]
                } else if stacked {
                    vec![p, [x, p[1]], [x, y]]
                } else {
                    vec![p, [p[0], y], [x, y]]
                }
            })
            .collect();
        let d = path(&leaders, false);
        write!(
            self.paths,
            r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{GREY}" d="{d}"/>"##
        )?;
        let rows: Vec<&str> = text.split('\n').collect();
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
        self.bounds
            .merge(&AABB::from_corners([left, top], [left + wide, top + tall]));
        for (i, row) in rows.iter().enumerate() {
            let ty = top + high * (i as f64 + 0.78);
            write!(
                self.texts,
                r#"<text x="{}" y="{}" text-anchor="{anchor}">{}</text>"#,
                number(tx),
                number(ty),
                plain(row)
            )?;
        }
        Ok(())
    }

    fn mark(&mut self, m: &Mark, (from, [x, y]): (P2, P2), joint: bool) -> Result<()> {
        if m.to != [0., 0.] {
            let d = path(&[vec![from, [x, y]]], false);
            write!(
                self.paths,
                r##"<path stroke="#fff" stroke-width="3" stroke-linecap="butt" d="{d}"/><path stroke="{BLACK}" stroke-width="1.2" d="{d}"/>"##
            )?;
        }
        let (back, ink) = if joint {
            (BLACK, "#fff")
        } else {
            ("#fff", BLACK)
        };
        self.bounds.merge(&AABB::from_corners(
            [x - MARK, y - MARK],
            [x + MARK, y + MARK],
        ));
        write!(
            self.texts,
            r##"<circle cx="{0}" cy="{1}" r="{2}" fill="#fff"/><circle cx="{0}" cy="{1}" r="{MARK}" fill="{back}" stroke="{BLACK}" stroke-width="1.2"/><text x="{0}" y="{3}" text-anchor="middle" font-size="11" font-weight="700" fill="{ink}">{4}</text>"##,
            number(x),
            number(y),
            MARK + 2.,
            number(y + 3.9),
            plain(&m.text)
        )?;
        Ok(())
    }

    /// A line between two arrow heads, with the number in a gap of it, and thin lines from there to the two places.
    fn measure(
        &mut self,
        m: &Measure,
        [a, b]: [P2; 2],
        scale: f64,
        long: Option<f64>,
        figure: &str,
    ) -> Result<()> {
        let (i, line) = match (m.x, m.y) {
            (Some(x), None) => (1, x),
            (None, Some(y)) => (0, y),
            _ => bail!("{figure}: a measure needs either `x` or `y`"),
        };
        let on = |along: f64, across: f64| {
            if i == 0 {
                [along, across]
            } else {
                [across, along]
            }
        };
        let [low, high] = [a[i].min(b[i]), a[i].max(b[i])];
        let middle = (low + high) / 2.;
        let text = format!("{:.*}", m.digits, long.unwrap_or((high - low) / scale));
        let gap = if i == 0 {
            text_width(&text) / 2. + 3.
        } else {
            TEXT * 0.6
        };
        ensure!(
            high - low > 2. * gap + 12.,
            "{figure}: no room for {}",
            text
        );
        let sides = [a, b].map(|p| {
            let past = line + 4. * (line - p[1 - i]).signum();
            vec![p, on(p[i], past)]
        });
        let head = |at: f64, way: f64| {
            vec![
                on(at + 5. * way, line - 3.),
                on(at, line),
                on(at + 5. * way, line + 3.),
            ]
        };
        let lines = [
            vec![on(low, line), on(middle - gap, line)],
            vec![on(middle + gap, line), on(high, line)],
            head(low, 1.),
            head(high, -1.),
        ];
        for p in lines.iter().chain(&sides).flatten() {
            self.bounds.merge(&AABB::from_point(*p));
        }
        let [x, y] = on(middle, line);
        let half = text_width(&text) / 2.;
        self.bounds.merge(&AABB::from_corners(
            [x - half, y - TEXT / 2.],
            [x + half, y + TEXT / 2.],
        ));
        write!(
            self.paths,
            r##"<path stroke="{GREY}" stroke-width="{THIN}" d="{}"/><path stroke="{BLACK}" d="{}"/>"##,
            path(&sides, false),
            path(&lines, false)
        )?;
        write!(
            self.texts,
            r#"<text x="{}" y="{}" text-anchor="middle">{}</text>"#,
            number(x),
            number(y + 4.6),
            plain(&text)
        )?;
        Ok(())
    }

    /// A square comes with the width and height that are enough of it on paper.
    fn finish(self, camera: &Camera, paper: Option<P2>) -> (String, [f64; 5]) {
        let ([x0, y0], [x1, y1]) = (self.bounds.lower(), self.bounds.upper());
        let rim = if paper.is_some() { 0. } else { 3. };
        let (x0, y0) = (x0 - rim, y0 - rim);
        let [mut w, mut h] = [x1 - x0, y1 - y0].map(|v| (v + rim - 1e-6).ceil());
        if paper.is_some() {
            (w, h) = (w.max(h), w.max(h));
        }
        let paper = paper.map_or(String::new(), |[w, h]| {
            format!(r#" data-paper="{} {}""#, w.ceil(), h.ceil())
        });
        let viewport = [
            w,
            h,
            camera.scale,
            camera.origin[0] + x0,
            camera.origin[1] + y0,
        ];
        let doc = format!(
            concat!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}"{}>"##,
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
            paper,
            FULL,
            self.paths,
            TEXT,
            self.texts
        );
        (doc, viewport)
    }
}

fn frame_camera(parts: &[Part], shown: &[Shown], f: &Figure) -> Result<(Camera, P2)> {
    let mut camera = Camera::new(f.view);
    if let Some((target, distance)) = f.eye {
        (camera.target, camera.near) = (target, 1. / distance);
    }
    let mut box2 = AABB::new_empty();
    let mut include = |points: &[V3]| {
        for &p in points {
            box2.merge(&AABB::from_point(camera.flat(p)));
        }
    };
    for pattern in &f.frame {
        if !shown.iter().any(|s| matches(pattern, s.name)) {
            for part in parts.iter().filter(|p| matches(pattern, &p.name)) {
                include(&part.points);
            }
        }
    }
    for s in shown
        .iter()
        .filter(|s| f.frame.is_empty() || listed(&f.frame, s.name))
    {
        include(&s.points);
    }
    ensure!(box2 != AABB::new_empty(), "{}: nothing to show", f.name);
    let ([x0, y0], [x1, y1]) = (box2.lower(), box2.upper());
    let rim = f.crop.unwrap_or(0.);
    let (x0, y0, x1, y1) = (x0 - rim, y0 - rim, x1 + rim, y1 + rim);
    camera.scale = (f.size[0] / (x1 - x0)).min(f.size[1] / (y1 - y0));
    camera.origin = [x0 * camera.scale, y0 * camera.scale];
    let size = [(x1 - x0) * camera.scale, (y1 - y0) * camera.scale];
    Ok((camera, size))
}

fn visible_lines(
    shown: &[Shown],
    f: &Figure,
    wire: &[String],
    buffer: &Buffer,
    scale: f64,
    [w, h]: P2,
) -> BTreeMap<(&'static str, &'static str), Vec<[P2; 2]>> {
    let mut lines = BTreeMap::<_, Vec<_>>::new();
    // At least the depth that a slope of 45 degrees has from one sample to the next, or lines in corners fall apart.
    let slack = (0.04 * scale).max(1.2 / FINE);
    for s in shown {
        let colour = if f.aside(s.name) { PALE } else { BLACK };
        let width = if listed(&f.thin, s.name) {
            THIN
        } else if colour == PALE || listed(wire, s.name) {
            FULL
        } else {
            LINE
        };
        let all = (edges(&s.points, s.faces, f.bend.unwrap_or(BEND))
            .into_iter()
            .map(|e| (width, e)))
        .chain(s.rounds.iter().map(|&e| (THIN, e)));
        for (width, [a, b]) in all {
            let length = (b[0] - a[0]).hypot(b[1] - a[1]);
            let count = (length * FINE).ceil().max(1.) as usize;
            let along = |t: f64| add(a, mul(sub(b, a), t));
            let visible = |i: usize| {
                let p = along((i as f64 + 0.5) / count as f64);
                // Keep points on the crop boundary after floating-point projection.
                (-1e-6..=w + 1e-6).contains(&p[0])
                    && (-1e-6..=h + 1e-6).contains(&p[1])
                    && buffer.sees(p, slack)
            };
            let out = lines.entry((colour, width)).or_default();
            let mut start = None;
            for i in 0..=count {
                match (i < count && visible(i), start) {
                    (true, None) => start = Some(i),
                    (false, Some(s)) => {
                        let [p, q] = [s, i].map(|k| along(k as f64 / count as f64));
                        out.push([[p[0], p[1]], [q[0], q[1]]]);
                        start = None;
                    }
                    _ => {}
                }
            }
        }
    }
    lines
}

pub(super) fn figure(
    parts: &[Part],
    f: &Figure,
    book: &Book,
    words: &Words,
    tracks: &motion::Tracks,
) -> Result<(String, [f64; 5])> {
    let say = |text| words.get(text).unwrap_or(text);
    let mut shown: Vec<Shown> = Vec::new();
    let mut names: Vec<(&str, V3)> = Vec::new();
    for part in parts {
        if !f.shows(&part.name) {
            continue;
        }
        let moved = |p: V3| {
            (f.moves.iter())
                .filter(|m| !f.landed && listed(&m.parts, &part.name))
                .fold(p, |p, m| add(m.turn.map_or(p, |t| turned(p, t)), m.by))
        };
        let points: Vec<V3> = part.points.iter().map(|&p| moved(p)).collect();
        if let Some(name) = f.names.iter().find(|n| matches(n, &part.name)) {
            let head = name.find('*').unwrap_or(0);
            names.push((&part.name[head..], AABB::from_points(&points).center()));
            continue;
        }
        let rounds = if listed(&book.round, &part.name) {
            let lines = round_edges(&part.points, &part.faces);
            lines.into_iter().map(|l| l.map(moved)).collect()
        } else {
            Vec::new()
        };
        shown.push(Shown {
            rounds,
            name: &part.name,
            points,
            faces: &part.faces,
        });
    }
    // A name that means nothing here is a mistake in the file.
    for pattern in f.show.iter().chain(&f.hide) {
        ensure!(
            parts.iter().any(|p| matches(pattern, &p.name)),
            "{}: no part is called {pattern}",
            f.name
        );
    }
    let used = [&f.focus, &f.thin, &f.hand, &f.black]
        .into_iter()
        .chain(f.moves.iter().map(|m| &m.parts))
        .chain(f.shade.iter().map(|s| &s.parts))
        .flatten();
    for pattern in used {
        ensure!(
            shown.iter().any(|s| matches(pattern, s.name)),
            "{}: {pattern} is not shown",
            f.name
        );
    }
    ensure!(
        f.crop.is_none() || !f.frame.is_empty(),
        "{}: crop needs a frame",
        f.name
    );
    let boxes: Vec<_> = shown
        .iter()
        .map(|s| (s.name, AABB::from_points(&s.points)))
        .collect();
    let place = |p: &Place| -> Result<V3> {
        let (name, share) = match p {
            Place::Point(p) => return Ok(*p),
            Place::Part(name) => (name, [0.5; 3]),
            Place::In(name, share) => (name, *share),
        };
        let bounds = boxes
            .iter()
            .filter(|(part, _)| matches(name, part))
            .map(|(_, b)| *b)
            .reduce(|a, b| a.merged(&b))
            .with_context(|| format!("{}: {name} is not shown", f.name))?;
        let (low, high) = (bounds.lower(), bounds.upper());
        Ok([0, 1, 2].map(|i| low[i] + (high[i] - low[i]) * share[i]))
    };

    let notes = |svg: &mut Svg, camera: &Camera| -> Result<()> {
        for a in &f.arrow {
            svg.arrow(a, &f.name, camera)?;
        }
        for l in &f.label {
            let flat = (l.at.iter())
                .map(|p| Ok(camera.flat(place(p)?)))
                .collect::<Result<Vec<_>>>()?;
            svg.label(l, &flat, say(&l.text))?;
        }
        for m in &f.measure {
            let (a, b) = (place(&m.from)?, place(&m.to)?);
            let long = m.real.then(|| dot(sub(a, b), sub(a, b)).sqrt());
            svg.measure(
                m,
                [camera.flat(a), camera.flat(b)],
                camera.scale,
                long,
                &f.name,
            )?;
        }
        for m in &f.mark {
            let joint = matches!(&m.at, Place::Part(name) if listed(&book.joint, name));
            svg.mark(m, m.ends(camera.flat(place(&m.at)?)), joint)?;
        }
        Ok(())
    };

    let (mut camera, [mut w, mut h]) = frame_camera(parts, &shown, f)?;
    let page = (f.page).map(|[x0, y0, x1, y1]| AABB::from_corners([x0, y0], [x1, y1]));
    let mut paper = None;
    if f.square() {
        ensure!(f.measure.is_empty(), "{}: no measures in a square", f.name);
        let mut svg = Svg::new(page.unwrap_or(AABB::from_corners([0., 0.], [w, h])));
        notes(&mut svg, &camera)?;
        svg.bounds.merge(&sweep(parts, f, (book, tracks), &camera)?);
        let page = square(svg.bounds, !f.lay.is_empty());
        let side = page.upper()[0] - page.lower()[0];
        let enough = |i: usize| {
            let long = svg.bounds.upper()[i] - svg.bounds.lower()[i];
            (long + 2. * RIM * side).min(side)
        };
        paper = Some(if enough(0) < enough(1) {
            [enough(0), side]
        } else {
            [side, enough(1)]
        });
        camera.origin = [0, 1].map(|i| camera.origin[i] + page.lower()[i]);
        [w, h] = [side; 2];
    }
    for s in &mut shown {
        s.points.iter_mut().for_each(|p| *p = camera.see(*p));
        for line in &mut s.rounds {
            *line = line.map(|p| camera.see(p));
        }
    }

    let mut buffer = Buffer::new(w, h);
    for (i, s) in shown.iter().enumerate() {
        for face in s.faces {
            buffer.triangle(i as u16, face.map(|c| s.points[c]));
        }
    }
    let mut lines = visible_lines(&shown, f, &book.wire, &buffer, camera.scale, [w, h]);

    // Where the crop of a drawing that is no square shows nothing, no space stays empty.
    let mut whole = AABB::from_points(lines.values().flatten().flatten());
    if f.crop.is_none() || paper.is_some() || whole == AABB::new_empty() {
        whole.merge(&AABB::from_corners([0., 0.], [w, h]));
    }
    let mut svg = Svg::new(whole);
    for s in &f.shade {
        let rings = shadow(s, &shown, &camera, &buffer);
        ensure!(!rings.is_empty(), "{}: a shadow is not seen", f.name);
        let d = path(&rings, true);
        write!(svg.paths, r#"<path fill="{SHADE}" stroke="none" d="{d}"/>"#)?;
    }
    // Areas, the grey ones of the surroundings first.
    let area = |list: &[String], aside: bool| {
        buffer.rings(|i| {
            (shown.get(i as usize))
                .is_some_and(|s| listed(list, s.name) && f.aside(s.name) == aside)
        })
    };
    // Those that lie there already are as light as the lines of the surroundings.
    let laid = buffer.rings(|i| {
        (shown.get(i as usize)).is_some_and(|s| {
            f.aside(s.name) && listed(&f.black, s.name) && listed(&book.wire, s.name)
        })
    });
    let grey: Vec<String> = f
        .black
        .iter()
        .filter(|n| !listed(&book.wire, n))
        .cloned()
        .collect();
    for (fill, stroke, list, aside) in [(GREY, PALE, &grey, true), (BLACK, BLACK, &f.black, false)]
    {
        let rings = area(list, aside);
        if !rings.is_empty() {
            let d = path(&rings, true);
            write!(svg.paths, r#"<path fill="{fill}" stroke="none" d="{d}"/>"#)?;
        }
        if aside && !laid.is_empty() {
            let d = path(&laid, true);
            write!(svg.paths, r#"<path fill="{PALE}" stroke="none" d="{d}"/>"#)?;
        }
        for (&(colour, width), pieces) in &mut lines {
            if colour != stroke {
                continue;
            }
            let long: Vec<_> = chains(std::mem::take(pieces))
                .into_iter()
                .filter(|l| polyline_length(l) > 1.)
                .map(|l| simple(&l, 0.06))
                .collect();
            if !long.is_empty() {
                let d = path(&long, false);
                write!(
                    svg.paths,
                    r#"<path stroke="{colour}" stroke-width="{width}" d="{d}"/>"#
                )?;
            }
        }
    }

    let mut hand = AABB::new_empty();
    let all: Vec<_> = shown.iter().map(|s| s.name).collect();
    let held: Vec<_> = all.iter().map(|n| f.held(n, &all)).collect();
    for (s, _) in shown.iter().zip(&held).filter(|(_, held)| **held) {
        for p in &s.points {
            hand.merge(&AABB::from_point([p[0], p[1]]));
        }
    }
    if hand != AABB::new_empty() {
        let rings = buffer.rings(|i| held.get(i as usize) == Some(&true));
        let d = path(&outlines(rings, hand, [w, h]), false);
        write!(
            svg.paths,
            r#"<path stroke="{BLACK}" stroke-width="{THICK}" d="{d}"/>"#
        )?;
    }
    if !names.is_empty() {
        let marks = (f.mark.iter())
            .map(|m| Ok(m.ends(camera.flat(place(&m.at)?))))
            .collect::<Result<Vec<_>>>()?;
        let mut ways: Vec<P2> = (-15..=15)
            .flat_map(|i| (-12..=12).map(move |j| [f64::from(i) * 2., f64::from(j) * 2.]))
            .collect();
        ways.sort_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])));
        for (name, at) in names {
            let [x, y] = camera.flat(at);
            if x < 0. || y < 0. || x > w || y > h {
                continue;
            }
            // The nearest place that is clear of numbers and wires.
            let half = (text_width(name) * 11. / TEXT / 2.).max(4.);
            let clear = |&[dx, dy]: &P2| {
                let (x, y) = (x + dx, y + dy);
                let free = |&[mx, my]: &P2| {
                    let out = [(x - mx).abs() - half, (y - my).abs() - 6.5];
                    out[0].max(0.).hypot(out[1].max(0.)) > MARK + 3.
                };
                let is_wire = |u: f64, v: f64| {
                    let (i, j) = ((u * FINE) as usize + 1, (v * FINE) as usize + 1);
                    let part = (u > 0. && v > 0. && i < buffer.w && j < buffer.h)
                        .then(|| shown.get(buffer.part[j * buffer.w + i] as usize));
                    part.flatten().is_some_and(|s| listed(&book.wire, s.name))
                };
                marks.iter().all(|m| free(&m.1))
                    && (-18..=18).all(|v| {
                        let steps = ((half + 3.) / 0.5) as i32;
                        let v = y + f64::from(v) * 0.5;
                        (-steps..=steps).all(|u| !is_wire(x + f64::from(u) * 0.5, v))
                    })
            };
            let [dx, dy] = (ways.iter().copied().find(clear))
                .with_context(|| format!("{}: no free place for {name}", f.name))?;
            let (x, y) = (x + dx, y + dy);
            svg.bounds.merge(&AABB::from_corners(
                [x - half, y - 6.5],
                [x + half, y + 6.5],
            ));
            write!(
                svg.texts,
                r##"<rect x="{}" y="{}" width="{}" height="13" fill="#fff"/><text x="{}" y="{}" text-anchor="middle" font-size="11" fill="#6f6f6f">{}</text>"##,
                number(x - half - 1.),
                number(y - 6.5),
                number(2. * half + 2.),
                number(x),
                number(y + 3.9),
                plain(name)
            )?;
        }
    }
    notes(&mut svg, &camera)?;
    if let (Some(page), None) = (page, paper) {
        ensure!(
            page.contains_envelope(&svg.bounds),
            "{}: the page has to hold {:?}",
            f.name,
            svg.bounds
        );
        svg.bounds = page;
    }
    Ok(svg.finish(&camera, paper))
}
