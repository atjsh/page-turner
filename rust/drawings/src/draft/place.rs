//! Finds a free place for each figure, note and mark.
use super::*;

impl Draft {
    /// A line between two arrow heads beside the drawing, as near as there is room.
    pub(super) fn measure(&mut self, d: &Dim, ends: [P2; 2]) -> bool {
        // `i` goes along the measure and `j` away from the drawing.
        let (i, way) = d.side.axis();
        let j = 1 - i;
        let on = |along: f64, across: f64| {
            if i == 0 {
                [along, across]
            } else {
                [across, along]
            }
        };
        let flip = ends[0][i] >= ends[1][i];
        let ([low, high], middles) = if flip {
            ([ends[1], ends[0]], [d.middle[1], d.middle[0]])
        } else {
            (ends, d.middle)
        };
        let long = high[i] - low[i];
        let half = [width(&d.text, self.text) / 2., self.text * 0.42];
        let need = half[i] + 3.;
        let edge = if way > 0. {
            self.frame.high[j]
        } else {
            -self.frame.low[j]
        };
        let mut best: Option<(f64, Put)> = None;
        for step in 0..60 {
            let far = edge + 13. + 4. * f64::from(step);
            if best.as_ref().is_some_and(|(cost, _)| *cost < far) {
                break;
            }
            let rail = way * far;
            // Shares of the line for the number in a gap of it, then the places before and behind it.
            let inside = long >= 2. * need + 16.;
            // Between the lines with the arrow heads outside, if only the number has room there.
            let snug = long >= 2. * half[i] + 5.;
            let places: &[f64] = if inside {
                &[0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8]
            } else if snug {
                &[0.5, 2., -1.]
            } else {
                &[2., -1.]
            };
            for (n, &share) in places.iter().enumerate() {
                let along = match share {
                    2. => high[i] + 10. + need,
                    -1. => low[i] - 10. - need,
                    _ => low[i] + share * long,
                };
                if inside && (along - need < low[i] + 8. || along + need > high[i] - 8.) {
                    continue;
                }
                let c = on(along, rail);
                let word = Span {
                    low: [c[0] - half[0], c[1] - half[1]],
                    high: [c[0] + half[0], c[1] + half[1]],
                };
                let mut thin = Vec::new();
                let heads = if inside {
                    thin.push([on(low[i], rail), on(along - need, rail)]);
                    thin.push([on(along + need, rail), on(high[i], rail)]);
                    vec![
                        head(on(low[i], rail), on(-1., 0.)),
                        head(on(high[i], rail), on(1., 0.)),
                    ]
                } else {
                    if share == 0.5 {
                        thin.push([on(low[i] - 10., rail), on(low[i], rail)]);
                        thin.push([on(high[i], rail), on(high[i] + 10., rail)]);
                    } else {
                        thin.push([on(low[i] - 10., rail), on(high[i] + 10., rail)]);
                    }
                    vec![
                        head(on(low[i], rail), on(1., 0.)),
                        head(on(high[i], rail), on(-1., 0.)),
                    ]
                };
                let bar = Span::of(thin.iter().flatten().copied()).grown(1.);
                let bar = Span {
                    low: on(bar.low[i] + 2., rail - 5.),
                    high: on(bar.high[i] - 2., rail + 5.),
                }
                .with(&word);
                let mut dashed = Vec::new();
                for (end, middle) in [low, high].into_iter().zip(middles) {
                    let to = on(end[i], rail + 3. * way);
                    if middle {
                        dashed.push([on(end[i], end[j] - way * (d.over * self.scale + 4.)), to]);
                    } else if (end[j] - rail) * way < -2. {
                        thin.push([on(end[i], end[j] + 2. * way), to]);
                    }
                }
                let new = || thin.iter().chain(&dashed);
                let clear = self.free(&word, 7.)
                    && !self.rails.iter().any(|r| r.meets(&bar))
                    && !new().any(|&l| self.words.iter().any(|w| through(l, &w.grown(1.5))));
                if !clear {
                    continue;
                }
                let over = new()
                    .flat_map(|&l| self.thin.iter().map(move |&m| crosses(l, m)))
                    .filter(|&c| c)
                    .count() as f64;
                // Beside one that is there already is best, as both then are one chain.
                let chain = self
                    .rails
                    .iter()
                    .any(|r| (r.middle()[j] - rail).abs() < 0.1);
                let cost = far + 9. * over + n as f64 * 0.5 - if chain { 5. } else { 0. };
                if best.as_ref().is_none_or(|(c, _)| cost < *c) {
                    best = Some((
                        cost,
                        Put {
                            rail: bar,
                            word,
                            thin,
                            dashed,
                            heads,
                        },
                    ));
                }
            }
        }
        let Some((_, put)) = best else { return false };
        self.write(&[&d.text], put.word.middle(), self.text);
        self.rails.push(put.rail);
        self.words.push(put.word);
        self.thin.extend(put.thin);
        self.dashed.extend(put.dashed.map_lines());
        self.heads.extend(put.heads);
        true
    }

    /// Figures in a row beside the drawing, each with a line to its place. The zero has a frame.
    pub(super) fn steps(&mut self, side: Side, zero: f64, at: &[P2]) {
        let (i, way) = side.axis();
        let j = 1 - i;
        let on = |along: f64, across: f64| {
            if i == 0 {
                [along, across]
            } else {
                [across, along]
            }
        };
        let mut all: Vec<(f64, f64)> = at.iter().map(|p| (p[i], p[j])).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.dedup_by(|b, a| {
            // From the one that is nearer to the side.
            let same = (a.0 - b.0).abs() < 0.004 * self.scale;
            if same && b.1 * way > a.1 * way {
                a.1 = b.1;
            }
            same
        });
        // Two that are all but the same say nothing more than one.
        let origin = |v: f64| (v - zero).abs() < 0.004 * self.scale;
        for i in (1..all.len()).rev() {
            if (all[i].0 - all[i - 1].0).abs() < APART * self.scale {
                all.remove(
                    if origin(all[i].0) || (i + 1 == all.len() && !origin(all[i - 1].0)) {
                        i - 1
                    } else {
                        i
                    },
                );
            }
        }
        let edge = if way > 0. {
            self.frame.high[j]
        } else {
            self.frame.low[j]
        };
        let places = spread(
            &all.iter().map(|a| a.0).collect::<Vec<_>>(),
            self.text * 1.3,
        );
        let jogs = places.iter().zip(&all).any(|(p, a)| (p - a.0).abs() > 0.2);
        let near = edge + 5. * way;
        let text = |along: f64| format!("{:.2}", ((along - zero) / self.scale).abs());
        let word = |along: f64, place: f64, far: f64| {
            let long = width(&text(along), self.text);
            let c = on(place, far + (3. + long / 2.) * way);
            let half = if i == 0 {
                [self.text * 0.42, long / 2.]
            } else {
                [long / 2., self.text * 0.42]
            };
            Span {
                low: [c[0] - half[0], c[1] - half[1]],
                high: [c[0] + half[0], c[1] + half[1]],
            }
        };
        let first = edge + if jogs { 17. } else { 9. } * way;
        let taken = |far: f64| {
            all.iter().zip(&places).any(|(a, &p)| {
                self.words
                    .iter()
                    .any(|w| w.meets(&word(a.0, p, far).grown(5.)))
            })
        };
        let far = (0..20)
            .map(|n| first + 5. * f64::from(n) * way)
            .find(|&far| !taken(far))
            .unwrap_or(first);
        for (&(along, from), &place) in all.iter().zip(&places) {
            self.thin
                .push([on(along, from + 1.5 * way), on(along, near)]);
            self.thin.push([on(along, near), on(place, far)]);
            let (text, word) = (text(along), word(along, place, far));
            let [x, y] = word.middle();
            let down = self.text * 0.355;
            if i == 0 {
                write!(
                    self.texts,
                    r#"<text transform="translate({} {})rotate(-90)" y="{}">{text}</text>"#,
                    number(x),
                    number(y),
                    number(down)
                )
                .unwrap();
            } else {
                write!(
                    self.texts,
                    r#"<text x="{}" y="{}">{text}</text>"#,
                    number(x),
                    number(y + down)
                )
                .unwrap();
            }
            if origin(along) {
                let b = word.grown(1.8);
                let ([x0, y0], [x1, y1]) = (b.low, b.high);
                self.curves
                    .push(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]);
            }
            self.words.push(word);
            let end = if way > 0. { word.high[j] } else { word.low[j] };
            self.rails.push(Span::of([
                on(place - 3., edge),
                on(place + 3., end + 3. * way),
            ]));
        }
    }

    /// Words with a line to a place. Those of a detail or section are larger.
    pub(super) fn note(
        &mut self,
        tip: P2,
        text: &str,
        way: P2,
        flag: Option<usize>,
        larger: f64,
    ) -> Result<()> {
        let size = self.text * larger;
        let rows: Vec<&str> = text.split('\n').collect();
        let boxed = if flag.is_some() { size * 1.9 } else { 0. };
        let wide = rows.iter().map(|r| width(r, size)).fold(0., f64::max) + boxed;
        let half = [wide / 2., size * (0.6 * rows.len() as f64 - 0.18)];
        let first = way[1].atan2(way[0]);
        let mut best: Option<(f64, Span<2>, [P2; 2])> = None;
        for turn in [0., 15., -15., 30., -30., 45., -45., 60., -60.] {
            let (s, c) = (first + f64::to_radians(turn)).sin_cos();
            for step in 0..60 {
                let far = 12. + 4. * f64::from(step);
                let end = [tip[0] + far * c, tip[1] + far * s];
                // The line ends at the nearest side of the words.
                let centre = if c.abs() > 0.45 {
                    [end[0] + c.signum() * (half[0] + 3.), end[1]]
                } else {
                    [end[0], end[1] + s.signum() * (half[1] + 2.)]
                };
                let word = Span {
                    low: [centre[0] - half[0], centre[1] - half[1]],
                    high: [centre[0] + half[0], centre[1] + half[1]],
                };
                let line = [tip, end];
                let hit = self
                    .words
                    .iter()
                    .any(|w| through(line, &w.grown(2.)) || w.meets(&word.grown(self.text)));
                if hit || !self.free(&word, 8.) {
                    continue;
                }
                let over = self.thin.iter().filter(|&&m| crosses(line, m)).count() as f64;
                let cost = far + turn.abs() * 0.8 + 6. * over;
                if best.as_ref().is_none_or(|(b, ..)| cost < *b) {
                    best = Some((cost, word, line));
                }
                break;
            }
        }
        let (_, word, line) = best.with_context(|| format!("no room for {text}"))?;
        let [dx, dy] = [line[0][0] - line[1][0], line[0][1] - line[1][1]];
        let long = dx.hypot(dy);
        self.heads.push(head(tip, [dx / long, dy / long]));
        self.thin.push(line);
        let c = word.middle();
        self.write(&rows, [c[0] + boxed / 2., c[1]], size);
        if let Some(n) = flag {
            let top = [word.low[0] + size * 0.75, word.low[1] + size * 0.42];
            self.flag(n, top, size);
        }
        self.words.push(word);
        Ok(())
    }

    /// The number of a note in a box.
    pub(super) fn flag(&mut self, n: usize, at: P2, size: f64) {
        let r = size * 0.68;
        let [x0, y0, x1, y1] = [at[0] - r, at[1] - r, at[0] + r, at[1] + r];
        self.curves
            .push(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]);
        self.write(&[&n.to_string()], at, size);
    }

    /// An arc between two directions from a corner, with arrow heads from outside.
    pub(super) fn angle(&mut self, corner: P2, from: f64, to: f64) {
        let at = |turn: f64, far: f64| {
            let (s, c) = turn.to_radians().sin_cos();
            [corner[0] + far * c, corner[1] + far * s]
        };
        let (far, more) = (54., 24.);
        let arc = |a: f64, b: f64| {
            (0..=12)
                .map(|i| at(a + (b - a) * f64::from(i) / 12., far))
                .collect::<Vec<P2>>()
        };
        self.curves.push(arc(from - more, to + more));
        self.thin.push([at(from, 3.), at(from, far + 10.)]);
        self.thin.push([at(to, 3.), at(to, far + 10.)]);
        // A head is as long as 6 units of the arc.
        let half = (3_f64 / far).to_degrees();
        let (s, c) = (from - half).to_radians().sin_cos();
        self.heads.push(head(at(from, far), [-s, c]));
        let (s, c) = (to + half).to_radians().sin_cos();
        self.heads.push(head(at(to, far), [s, -c]));
        let text = format!("{:.2}°", (to - from).abs());
        let wide = width(&text, self.text);
        let (s, c) = ((from + to) / 2.).to_radians().sin_cos();
        let m = [
            corner[0] + (far + 14. + wide / 2.) * c,
            corner[1] + (far + 14.) * s,
        ];
        self.write(&[&text], m, self.text);
        self.words.push(Span {
            low: [m[0] - wide / 2., m[1] - self.text * 0.42],
            high: [m[0] + wide / 2., m[1] + self.text * 0.42],
        });
    }

    /// Thick ends of a cutting line with arrows and letters. It stands outside of everything that is there.
    pub(super) fn plane(&mut self, ends: [P2; 2], letter: char, way: P2) {
        let along = [ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]];
        let long = along[0].hypot(along[1]);
        let u = [along[0] / long, along[1] / long];
        let size = self.text * 1.5;
        for (end, out) in [(ends[0], [-u[0], -u[1]]), (ends[1], u)] {
            for step in 0..60 {
                let far = 6. + 4. * f64::from(step);
                let p = [end[0] + out[0] * far, end[1] + out[1] * far];
                let q = [p[0] + out[0] * 11., p[1] + out[1] * 11.];
                let tip = [q[0] + way[0] * 13., q[1] + way[1] * 13.];
                // The letter keeps the sides free for measures.
                let beside = tip[0] + way[0] * 9.;
                let ends = [self.frame.low[0], self.frame.high[0]]
                    .iter()
                    .any(|e| (e - beside).abs() < size);
                let c = if way[1] == 0. && !ends {
                    [beside, tip[1]]
                } else {
                    [q[0] + out[0] * 10., q[1] + out[1] * 10.]
                };
                let word = Span { low: c, high: c }.grown(size * 0.5);
                let all = Span::of([p, q, tip]).grown(2.);
                if self.free(&word, 4.) && self.free(&all, 2.) {
                    self.thick.push([p, q]);
                    self.thin.push([q, tip]);
                    self.heads.push(head(tip, way));
                    self.write(&[&letter.to_string()], c, size);
                    self.words.push(word);
                    self.rails.push(all.with(&word));
                    self.dashed
                        .push(vec![[end[0] - out[0] * 2., end[1] - out[1] * 2.], p]);
                    break;
                }
            }
        }
    }
}
