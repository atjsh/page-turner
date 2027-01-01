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
        let at = [dome.at[0] + by(s[0], 2.1), dome.at[1] + by(s[1], 2.4)];
        self.label(at, size * 0.85, 4.6, name);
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
            d.arrows(k.at, &of(i), size, wanted != "9");
        }
        d.svg(part, scale)
    }
    /// A hole between two domes.
    fn hole(&self) -> String {
        let [x, y] = self
            .holes()
            .into_iter()
            .find(|h| h[0] > 90.)
            .expect("holes");
        let mut d = Drawing::default();
        d.rect([x - 20., x + 20., y - 20., y + 20.], fill(WHITE));
        let near = self.all.iter().filter(|k| far(k.at, [x, y]) < 12.);
        for k in near {
            d.circle(k.at, FOOT, DOME);
            let side = (k.at[0] - x).signum();
            d.label([k.at[0] + side * 2.2, k.at[1]], 2.6, 4.6, legend(&k.name));
            d.circle(k.at, 0.25, fill(BLACK));
        }
        d.cut_round(&C::circle(SCREW, 72).translate(x, y), 0.3);
        d.circle([x, y], 0.25, fill(BLACK));
        for s in [-1., 1.] {
            let a = [x + s * U / 2., y];
            d.path(&[a, [x, y]], line(0.1, BLACK));
            d.path(&[a, [a[0], y + 8.]], line(0.1, BLACK));
            d.measure([x, y + 7.], [a[0], y + 7.], 2., 0., Some(0.));
        }
        d.path(&[[x, y], [x, y + 8.]], line(0.1, BLACK));
        d.text([x, y - 5.2], 2.2, &format!("Ø {}", number(2. * SCREW)));
        d.svg([x - 16., x + 16., y - 8., y + 10.], 14.)
    }
    /// An opening with its four measures from the middle of one dome.
    fn measured_opening(&self, [a, b, c, e]: Rect, name: &str) -> String {
        let dome = self.all.iter().find(|k| k.name == name).expect("a dome").at;
        let mut d = Drawing::default();
        let part = [
            a.min(dome[0] - FOOT) - 8.,
            b.max(dome[0] + FOOT) + 8.,
            c.min(dome[1] - FOOT) - 2.,
            e.max(dome[1] + FOOT) + 2.,
        ];
        // The measures along x on the side away from the dome, those along y to the left and the right.
        let over = dome[1] < (c + e) / 2.;
        let y = if over { e + 3.5 } else { c - 3.5 };
        let part = [part[0], part[1], part[2].min(y - 2.), part[3].max(y + 2.)];
        d.rect(part, fill(WHITE));
        d.rect([a, b, c, e], fill(WASTE));
        for k in self.all {
            d.circle(k.at, FOOT, DOME.on(WHITE));
            let side = if over { -2.5 } else { 2.5 };
            if k.name == name {
                d.label([k.at[0], k.at[1] + side], 2.4, 4.6, legend(&k.name));
            } else if within(
                [part[0] + 3., part[1] - 3., part[2] + 3., part[3] - 3.],
                k.at,
            ) {
                d.label(k.at, 2.4, 8., legend(&k.name));
            }
        }
        d.cut_round(&rectangle([a, b, c, e]), 0.3);
        let thin = line(0.1, BLACK);
        d.path(&[dome, [dome[0], y]], thin);
        for (x, from) in [(a, if over { e } else { c }), (b, if over { e } else { c })] {
            d.path(&[[x, from], [x, y]], thin);
            d.measure([dome[0], y], [x, y], 2., 0., Some(0.));
        }
        for (x, edge, to) in [(a - 4., a, c), (b + 4., b, e)] {
            d.path(&[dome, [x, dome[1]]], thin);
            d.path(&[[edge, to], [x, to]], thin);
            d.measure([x, dome[1]], [x, to], 2., 0., Some(0.));
        }
        d.circle(dome, 0.25, fill(BLACK));
        d.svg(part, 14.)
    }
    /// The first notch, between two domes.
    fn notch(&self) -> String {
        let [a, b, c, top] = self.notches()[0];
        let x = (a + b) / 2.;
        let mut d = Drawing::default();
        d.rect([x - 20., x + 20., top, top + 20.], fill(WASTE));
        d.rect([a, b, c, top + 1.], fill(WASTE));
        let near = self
            .all
            .iter()
            .filter(|k| (k.at[0] - x).abs() < 12. && (k.at[1] - c).abs() < 5.);
        let domes: Vec<_> = near.collect();
        for k in &domes {
            d.circle(k.at, FOOT, DOME);
            d.label([k.at[0], k.at[1] - 2.3], 2.4, 4.6, legend(&k.name));
            d.circle(k.at, 0.25, fill(BLACK));
        }
        let edge = [
            [x - 20., top],
            [a, top],
            [a, c],
            [b, c],
            [b, top],
            [x + 20., top],
        ];
        d.cut(&edge, 0.3);
        let [l, r] = [domes[0].at, domes[1].at];
        d.measure(l, [a, l[1]], 2., FOOT, None);
        d.measure(r, [b, r[1]], 2., FOOT, None);
        d.measure(l, [l[0], top], 2., FOOT, Some(0.));
        d.path(&[l, [x + 1., l[1]]], line(0.1, BLACK));
        d.measure([x, l[1]], [x, c], 2., 0., Some(0.));
        d.svg([x - 16., x + 16., c - 8., top + 5.], 14.)
    }
    /// A single piece with the measures from the middle of its dome, this at `c`.
    fn single(&self, d: &mut Drawing, s: &Single, c: P, size: f64) {
        let by = [c[0] - s.at[0], c[1] - s.at[1]];
        let piece = self.piece(s).translate(by[0], by[1]);
        d.area(&piece, fill(WHITE));
        d.cut_round(&piece, 0.35);
        d.circle(c, FOOT, DOME);
        let name = self.all.iter().find(|k| k.at == s.from).expect("a dome");
        let name = legend(&name.name).replace('|', " ");
        d.goes([c[0], c[1] + 11.4], 3., 23., &name, &s.key);
        // Straight sides, each once.
        let mut done: Vec<(usize, f64)> = vec![];
        for q in self.outline(s).to_polygons() {
            for k in 0..q.len() {
                let (a, b) = (q[k], q[(k + 1) % q.len()]);
                let n = usize::from((a[1] - b[1]).abs() < 1e-6);
                let at = a[n] - s.at[n];
                if far(a, b) < 0.3 || done.iter().any(|d| d.0 == n && (d.1 - at).abs() < 0.01) {
                    continue;
                }
                done.push((n, at));
                let middle = (a[1 - n] + b[1 - n]) / 2. - s.at[1 - n];
                let (mut from, mut to) = (c, c);
                // Beside the measures of a hole or a step.
                let hole = self
                    .screws_near(s)
                    .into_iter()
                    .any(|h| (h[0] - s.at[0]) * at > 0.);
                let aside = if n == 0 && hole {
                    5.6
                } else if middle.abs() > 3. && far(a, b) < 12. {
                    if middle.abs() > 5. {
                        middle
                    } else {
                        5f64.copysign(middle).clamp(-4., 5.)
                    }
                } else {
                    0.
                };
                from[1 - n] += aside;
                to[1 - n] += aside;
                to[n] += at;
                d.path(&[c, from], line(0.1, BLACK));
                d.measure(from, to, size, 0., Some(0.));
            }
        }
        for [x, y] in self.screws_near(s) {
            let p = [x + by[0], y + by[1]];
            d.circle(p, SCREW, line(0.15, THIN));
            d.path(&[c, [p[0], c[1]]], line(0.1, BLACK));
            d.measure(c, [p[0], c[1]], size, 0., Some(0.));
            if (p[1] - c[1]).abs() > 0.1 {
                d.measure([p[0], c[1]], p, size, 0., Some(0.));
            }
        }
        d.circle(c, 0.25, fill(BLACK));
    }
    /// All of them enlarged.
    fn pieces(&self) -> String {
        let mut d = Drawing::default();
        let wide = if self.single.len().is_multiple_of(4) {
            4
        } else {
            5
        };
        let (w, h) = (25., 28.);
        for (i, s) in self.single.iter().enumerate() {
            let c = [(i % wide) as f64 * w, -((i / wide) as f64) * h];
            self.single(&mut d, s, c, 2.3);
        }
        let rows = self.single.len().div_ceil(wide) as f64;
        d.svg(
            [-13., wide as f64 * w - 12., -(rows - 1.) * h - 11., 14.],
            7.,
        )
    }
    /// One with a step in its corner.
    fn piece_alone(&self) -> String {
        let mut d = Drawing::default();
        let s = self
            .single
            .iter()
            .find(|s| s.key == "R Shift")
            .expect("the right Shift");
        self.single(&mut d, s, [0., 0.], 2.);
        d.svg([-15., 15., -10., 13.5], 14.)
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
            d.label(at, 4., 8., legend(&k.name));
        }
        for s in &self.single {
            let by = apart(s.half);
            d.area(&self.piece(s).translate(by, 0.), line(0.4, BLACK).on(WHITE));
            let at = [s.at[0] + by, s.at[1]];
            d.circle(at, FOOT, DOME);
            let size = 4f64.min(13. / width(&s.key, 1.));
            d.write(at, size, BLACK, true, &s.key);
        }
        d.svg([-3., end + 3., -3., 98.], 3.)
    }
    pub fn details(&self) -> Vec<(&'static str, String)> {
        let all = self.measures();
        let mut out = vec![
            ("holes", self.hole()),
            ("caps", self.measured_opening(self.opening(), "Caps")),
            ("notch", self.notch()),
            (
                "left",
                self.part([-12.5, 139., 0., 97.], 6., 3., "5678", &all),
            ),
            (
                "right",
                self.part([137.5, 289., 0., 97.], 6., 3., "5678", &all),
            ),
            ("piece", self.piece_alone()),
            ("pieces", self.pieces()),
            ("places", self.places()),
        ];
        match self.windows[..] {
            [w] => out.extend([
                ("window", self.measured_opening(w, "7")),
                ("which", which()),
            ]),
            [l, r] => out.extend([
                ("window-left", self.measured_opening(l, "Tab")),
                ("window-right", self.measured_opening(r, "\\")),
                (
                    "halves-rear",
                    self.part([103., 163., 58., 97.], 12., 2., "9", &all),
                ),
                (
                    "halves-front",
                    self.part([103., 163., 0., 56.], 12., 2., "9", &all),
                ),
            ]),
            _ => {}
        }
        out
    }
}
