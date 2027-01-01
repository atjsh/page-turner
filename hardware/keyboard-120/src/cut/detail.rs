//! Enlarged parts of the plan with their measures.
use super::draw::*;
use super::measure::Measure;
use super::picture::*;
use super::*;

impl Drawing {
    /// The dome, its name out of the way of its measures, and these.
    fn measured(&mut self, dome: &Dome, all: &[&Measure], size: f64) {
        self.circle(dome.at, FOOT, DOME.on(WHITE));
        let mut s = [0.; 2];
        for m in all {
            let long = far(dome.at, m.to);
            s = [
                s[0] - (m.to[0] - dome.at[0]) / long,
                s[1] - (m.to[1] - dome.at[1]) / long,
            ];
        }
        if dome.us.is_none() {
            return;
        }
        let name = legend(&dome.name);
        if all.is_empty() {
            return self.label(dome.at, 4., 8., name);
        }
        let by = |v: f64, k: f64| k * v.clamp(-1., 1.);
        let at = [dome.at[0] + by(s[0], 2.9), dome.at[1] + by(s[1], 2.4)];
        self.label(
            at,
            size * 0.85,
            if s[0].abs() > 0.5 { 3.7 } else { 4.6 },
            name,
        );
    }
    fn arrows(&mut self, dome: P, all: &[&Measure], size: f64, beyond: bool) {
        for m in all {
            self.path(&[dome, m.from], line(0.05 * size, BLACK));
            self.circle(dome, 0.13 * size, fill(BLACK));
            let inside = far(dome, m.from) <= FOOT;
            // Two numbers below one dome keep apart.
            let low = all.len() > 1 && (m.from[0] - m.to[0]).abs() < 1e-6;
            let lean = if low { -0.8 * size } else { 0. };
            let room = if inside { FOOT } else { 0. };
            self.measure(m.from, m.to, size, room, beyond.then_some(lean));
        }
    }
}

/// The keys beside the Space bar that tell the Korean K120, above, from the US one.
fn which() -> String {
    let mut d = Drawing::default();
    let korean = [
        ("Alt", 1.25),
        ("한자", 1.),
        ("Space", 4.),
        ("한/영", 1.),
        ("Alt", 1.25),
    ];
    let us = [("Alt", 1.25), ("Space", 6.), ("Alt", 1.25)];
    for (row, y) in [(&korean[..], 30.), (&us[..], 0.)] {
        let mut x = 0.;
        for (name, units) in row {
            let w = units * U;
            let key = rect(w - 1.5, U - 1.5, x + w / 2., y, 2.);
            let ground = if *name == "Space" { WASTE } else { WHITE };
            d.area(&key, line(0.4, BLACK).on(ground));
            d.label([x + w / 2., y], 5.5, w - 4., name);
            x += w;
        }
    }
    d.svg([-2., 8.5 * U + 2., -11., 41.], 4.)
}

impl Plan<'_> {
    /// A part of the sheet with the measures of some cuts.
    fn part(&self, part: Rect, scale: f64, size: f64, wanted: &str, all: &[Measure]) -> String {
        let mut d = Drawing::default();
        d.area(&original(), line(0.2, THIN).on(WASTE));
        for i in 0..self.halves.len() {
            d.area(&self.stays(i), fill(WHITE));
        }
        let all = all.iter().filter(|m| wanted.contains(m.cut));
        let all: Vec<_> = all.collect();
        let of = |i: usize| {
            all.iter()
                .filter(move |m| m.dome == i)
                .copied()
                .collect::<Vec<_>>()
        };
        for (i, k) in self.all.iter().enumerate() {
            d.measured(k, &of(i), size);
        }
        self.lines(&mut d, wanted, 3. / scale);
        for (i, k) in self.all.iter().enumerate() {
            d.arrows(k.at, &of(i), size, wanted != "6");
        }
        d.svg(part, scale)
    }
    /// The wedges in the front edge, each between its two domes, with a measure from both and from the line of these.
    fn wedge(&self) -> String {
        let all: Vec<_> = self
            .halves
            .iter()
            .flat_map(|h| wedges(h.board.design))
            .collect();
        let mut d = Drawing::default();
        let wide = 36.;
        for (i, [a, b, c]) in all.iter().enumerate() {
            let by = [i as f64 * wide - b[0], 0.];
            let to = |p: P| add(p, by);
            let ends = [b[0] - 16., b[0] + 16.];
            let near = |k: &&Dome| (k.at[1] - 28.6).abs() < 1. && (k.at[0] - b[0]).abs() < 14.;
            let domes: Vec<_> = self.all.iter().filter(near).collect();
            let y = domes[0].at[1];
            let edge = [[ends[0], FRONT], *a, *b, *c, [ends[1], FRONT]];
            let ground = polygon(&[
                to([ends[0], FRONT - 6.]),
                to([ends[1], FRONT - 6.]),
                to([ends[1], y + 8.]),
                to([ends[0], y + 8.]),
            ]);
            let mut stays = edge.to_vec();
            stays.extend([[ends[1], y + 8.], [ends[0], y + 8.]]);
            d.area(&ground, fill(WASTE));
            d.area(&polygon(&stays).translate(by[0], by[1]), fill(WHITE));
            d.cut(&edge.map(to), 0.3);
            for k in &domes {
                d.circle(to(k.at), FOOT, DOME);
                d.label(to([k.at[0], k.at[1] + 2.6]), 2.4, 4.6, legend(&k.name));
            }
            let thin = line(0.1, BLACK);
            let [l, r] = [domes[0].at, domes[1].at];
            d.path(&[to(l), to(r)], thin);
            d.measure(to([b[0], y]), to(*b), 2., 0., Some(0.));
            let low = FRONT - 3.;
            for (k, p) in [(l, a), (r, c)] {
                d.path(&[to(k), to([k[0], low])], thin);
                d.path(&[to(*p), to([p[0], low])], thin);
                d.measure(to([k[0], low]), to([p[0], low]), 2., 0., Some(0.));
                d.circle(to(k), 0.25, fill(BLACK));
            }
        }
        d.svg(
            [-16.5, (all.len() - 1) as f64 * wide + 16.5, FRONT - 6., 37.],
            10.,
        )
    }
    /// A single piece with its measures from the middle of each dome, its middle at `c`.
    fn single(&self, d: &mut Drawing, s: &Single, c: P) {
        let size = 2.3;
        let by = less(c, s.at);
        let q: Vec<P> = s.outline().into_iter().map(|p| add(p, by)).collect();
        d.area(&polygon(&q), fill(WHITE));
        d.cut_round(&polygon(&q), 0.35);
        let domes: Vec<P> = s.domes.iter().map(|k| add(k.1, by)).collect();
        for p in &domes {
            d.circle(*p, FOOT, DOME);
        }
        let thin = line(0.1, BLACK);
        let [w, h] = s.size;
        let (first, last) = (domes[0], domes[domes.len() - 1]);
        d.measure(first, [c[0] - w, first[1]], size, 0., Some(0.));
        d.measure(last, [c[0] + w, last[1]], size, 0., Some(0.));
        d.measure(first, [first[0], c[1] + h], size, 0., Some(0.));
        d.measure(first, [first[0], c[1] - h], size, 0., Some(0.));
        // A corner that is cut off: where its line begins and ends, from the middle of the dome along both sides.
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            if (a[0] - b[0]).abs() < 1e-3 || (a[1] - b[1]).abs() < 1e-3 {
                continue;
            }
            for p in [a, b] {
                let side = usize::from((p[1] - c[1]).abs() > h - 1e-3);
                let along = 1 - side;
                let long = (p[along] - first[along]).abs();
                // The other end is straight below the dome.
                if long < 0.5 {
                    continue;
                }
                let way = (p[side] - c[side]).signum();
                let mut ends = [p; 2];
                ends[0][along] = first[along];
                for e in &mut ends {
                    let from = *e;
                    e[side] += way * 3.;
                    d.path(&[from, *e], thin);
                }
                d.measure(ends[0], ends[1], size, 9., Some(0.));
            }
        }
        for p in domes {
            d.circle(p, 0.25, fill(BLACK));
        }
    }
    /// One piece of each shape: a square, a pair, and the one with a corner cut off.
    fn pieces(&self) -> String {
        let mut d = Drawing::default();
        let mut done: Vec<(usize, usize)> = vec![];
        let mut x = 0.;
        for s in &self.single {
            let shape = (s.domes.len(), s.outline().len());
            if done.contains(&shape) {
                continue;
            }
            done.push(shape);
            let wide = s.size[0] + 8.;
            x += wide;
            self.single(&mut d, s, [x, 0.]);
            if shape.1 > 4 {
                let (i, _, key) = &s.domes[0];
                let name = legend(&self.all[*i].name).replace('|', " ");
                d.goes([x, 12.5], 3., 23., &name, key);
            }
            x += wide;
        }
        d.svg([0., x, -9., 15.], 9.)
    }
    /// Where the single pieces go.
    fn places(&self) -> String {
        let mut d = Drawing::default();
        let apart = |h: usize| if h == 0 { 0. } else { 14. };
        let mut end: f64 = 0.;
        for (i, h) in self.halves.iter().enumerate() {
            let by = apart(i);
            d.area(&h.edge().translate(by, 0.), line(0.4, BLACK).on(WHITE));
            d.area(&self.stays(i).translate(by, 0.), line(0.25, THIN).on(WASTE));
            end = end.max(h.x + h.board.design.width() + by);
        }
        for (c, h) in &self.kept {
            let k = self.all.iter().find(|k| k.at == *c).expect("a dome");
            let at = [c[0] + apart(*h), c[1]];
            d.circle(at, FOOT, DOME.on(WHITE));
            d.label(at, 4., 7.8, legend(&k.name));
        }
        for s in &self.single {
            let by = apart(s.half);
            let piece = polygon(&s.outline()).translate(by, 0.);
            d.area(&piece, line(0.4, BLACK).on(WHITE));
            for (_, p, key) in &s.domes {
                let at = [p[0] + by, p[1]];
                d.circle(at, FOOT, DOME);
                let size = 4f64.min(7.8 / width(key, 1.));
                d.write(at, size, BLACK, true, key);
            }
        }
        d.svg([-3., end + 3., -3., 98.], 3.)
    }
    /// The dots of the foil, and the long lines along which it is scratched. The foil lies with its printed side up, so
    /// left and right change places.
    fn scratch(&self) -> String {
        const WIDE: f64 = 286.;
        let mut d = Drawing::default();
        for i in 0..self.halves.len() {
            let foil = self.stays(i).mirror(1., 0.).translate(WIDE, 0.);
            d.area(&foil, line(0.3, THIN).on(WHITE));
        }
        for ([x, y], _) in &self.kept {
            d.circle([WIDE - x, *y], 1.8, fill(BLACK));
        }
        for [x, end, y] in self.scratches() {
            d.path(&[[WIDE - x, y], [WIDE - end, y]], line(0.7, BLACK));
        }
        d.svg([0., WIDE, 19., 96.], 3.)
    }
    pub fn details(&self) -> Vec<(&'static str, String)> {
        let all = self.measures();
        let mut out = vec![
            (
                "left",
                self.part([-12.5, 139., 14., 97.], 6., 3., "12345", &all),
            ),
            (
                "right",
                self.part([137.5, 291., 2., 118.], 6., 3., "12345", &all),
            ),
            ("scratch", self.scratch()),
            ("pieces", self.pieces()),
            ("places", self.places()),
        ];
        if self.halves.len() == 1 {
            out.push(("which", which()));
        } else {
            let part = [103., 163., 14., 97.];
            out.push(("halves", self.part(part, 9., 2.4, "6", &all)));
            out.push(("wedge", self.wedge()));
        }
        out
    }
}
