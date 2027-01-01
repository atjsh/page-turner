//! The pictures of the plan: the whole sheet of the K120 with every cut, and the measures of the cuts.
use super::draw::*;
use super::*;

/// The straight cut that parts the numbers from the keys on the right, between the domes of both.
pub const PART: f64 = 286.0;
/// Width of the line for a cut.
pub const CUT: f64 = 0.6;
pub const DOME: Ink = line(0.25, THIN);

/// Which K120. Only the Korean one has two keys beside a short Space bar.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Korean,
    Us,
}
/// One cut, or several of a kind: its number in the order of cutting, its lines, and where the number stands.
pub struct Cut {
    pub number: &'static str,
    pub lines: Vec<Vec<P>>,
    pub marks: Vec<P>,
}

/// What stands on a key, lines parted by |.
pub fn legend(name: &str) -> &str {
    match name {
        "Back" => "Back|space",
        "Caps" => "Caps|Lock",
        "LShift" | "RShift" => "Shift",
        "LCtrl" | "RCtrl" => "Ctrl",
        "LWin" | "RWin" => "Win",
        "LAlt" | "RAlt" => "Alt",
        "Hanja" => "한자",
        "Han" => "한/영",
        "PrSc" => "Print|Screen",
        "ScLk" => "Scroll|Lock",
        "PgUp" => "Page|Up",
        "PgDn" => "Page|Down",
        "NumLk" => "Num|Lock",
        "Ins" => "Insert",
        "Del" => "Delete",
        "N-" => "−",
        _ => match name.strip_prefix('N') {
            Some(rest) if !rest.is_empty() => rest,
            _ => name,
        },
    }
}
/// Without the points inside straight pieces.
fn straight(line: &mut Vec<P>) {
    let mut i = 1;
    while i + 1 < line.len() {
        let (a, b, c) = (line[i - 1], line[i], line[i + 1]);
        let flat = |k: usize| (a[k] - b[k]).abs() < 1e-6 && (b[k] - c[k]).abs() < 1e-6;
        if flat(0) || flat(1) {
            line.remove(i);
        } else {
            i += 1;
        }
    }
}
/// The pieces of a line that do not lie on another one. All parts of both run along x or y.
fn apart(line: &[P], other: &[P]) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = vec![];
    for w in line.windows(2) {
        let c = usize::from((w[0][1] - w[1][1]).abs() < 1e-3);
        let k = 1 - c;
        let way = (w[1][k] - w[0][k]).signum();
        // Along the piece from its start, without what the other line covers.
        let mut free = vec![(0., (w[1][k] - w[0][k]).abs())];
        for o in other.windows(2) {
            let on = |p: P| (p[c] - w[0][c]).abs() < 0.01;
            if on(o[0]) && on(o[1]) {
                let [a, b] = [o[0], o[1]].map(|p| (p[k] - w[0][k]) * way);
                let (a, b) = (a.min(b), a.max(b));
                let cut = |(u, v): (f64, f64)| [(u, v.min(a)), (u.max(b), v)];
                free = free
                    .into_iter()
                    .flat_map(cut)
                    .filter(|(u, v)| v - u > 0.01)
                    .collect();
            }
        }
        for (u, v) in free {
            let at = |t: f64| {
                let mut p = w[0];
                p[k] += t * way;
                p
            };
            match out.last_mut() {
                Some(l) if far(l[l.len() - 1], at(u)) < 0.01 => l.push(at(v)),
                _ => out.push(vec![at(u), at(v)]),
            }
        }
    }
    out
}
/// The sheet of the K120 with its own holes.
pub fn original() -> C {
    let sum = |all: &[Rect]| all.iter().fold(C::empty(), |a, r| &a + &rectangle(*r));
    let disc = |[x, y, r]: [f64; 3]| C::circle(r, 48).translate(x, y);
    let mut out = sum(&measured::BLOCKS);
    for q in measured::ROUND.iter().chain(&measured::HOLES) {
        out = &out - &disc(*q);
    }
    &(&out - &sum(&measured::WINDOWS)) - &rectangle(measured::NOTCH)
}

impl Plan<'_> {
    /// What stays of the sheet on one board.
    pub fn stays(&self, half: usize) -> C {
        let screws = self.halves[half].screws();
        let sheet = &self.cells.sheet(half) ^ &original();
        screws.fold(sheet, |a, [x, y]| {
            &a - &C::circle(SCREW, 48).translate(x, y)
        })
    }
    /// The screw holes that touch what stays.
    pub fn holes(&self) -> Vec<P> {
        let touched = |s: &P| around(*s, SCREW).any(|p| self.cells.at(p) != 0);
        self.screws().filter(touched).collect()
    }
    /// The four sides of the sheet of a half from corner to corner: rear, right, front, left.
    pub fn sides(&self, half: usize) -> [Vec<P>; 4] {
        let c = self.cells.sheet(half);
        let all = c.to_polygons();
        let long = |q: &&Vec<P>| {
            let x = q.iter().map(|p| p[0]);
            x.clone().fold(f64::MIN, f64::max) - x.fold(f64::MAX, f64::min)
        };
        let ring = all.iter().max_by(|a, b| long(a).total_cmp(&long(b)));
        // Clockwise, seen from above.
        let mut ring: Vec<P> = ring.expect("a sheet").clone();
        ring.reverse();
        let corner = |u: f64, v: f64| {
            let of = |p: &P| u * p[0] + v * p[1];
            (0..ring.len()).max_by(|a, b| of(&ring[*a]).total_cmp(&of(&ring[*b])))
        };
        let c = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)];
        let c = c.map(|(u, v)| corner(u, v).expect("corners"));
        [0, 1, 2, 3].map(|i| {
            let (a, mut b) = (c[i], c[(i + 1) % 4]);
            if b < a {
                b += ring.len();
            }
            (a..=b).map(|k| ring[k % ring.len()]).collect()
        })
    }
    /// The opening round the single dome beside A.
    pub fn opening(&self) -> Rect {
        let s = &self.single[0];
        square(s.at, SQUARE + ROOM)
    }

    /// All cuts in their order. Openings come first, while the sheet still lies flat in one piece, then the outside,
    /// then the line between two halves. The single pieces, which are easily lost, are last.
    pub fn order(&self) -> Vec<Cut> {
        let ring = |[a, b, c, d]: Rect| vec![[a, c], [b, c], [b, d], [a, d], [a, c]];
        let circle = |c: &P| {
            let mut q: Vec<P> = around(*c, SCREW).collect();
            q.push(q[0]);
            q
        };
        let cut = |number, lines, marks| Cut {
            number,
            lines,
            marks,
        };
        let beside =
            |&[a, b, c, d]: &Rect| [if b < 200. { b + 3.6 } else { a - 3.6 }, (c + d) / 2.];
        let [a, b, c, _] = self.opening();
        let holes = self.holes();
        let n = self.halves.len();
        let all: Vec<_> = (0..n).map(|i| self.sides(i)).collect();
        let side = |i: usize| all.iter().map(|s| s[i].clone()).collect::<Vec<_>>();
        let mut front = side(2);
        // From the edge of the sheet to the long cut.
        let mut rear = side(0);
        let start = rear[0][0][1];
        rear[0].insert(0, [0.5, start]);
        let end = rear[n - 1][rear[n - 1].len() - 1][1];
        rear[n - 1].push([PART, end]);
        let end = front[0][front[0].len() - 1][1];
        front[0].push([0.5, end]);
        let end = front[n - 1][0][1];
        front[n - 1].insert(0, [PART, end]);
        for l in rear.iter_mut().chain(&mut front) {
            straight(l);
        }
        let on = |line: &[P], at: f64| {
            let (p, q) = (line[0], line[1]);
            [p[0] + (q[0] - p[0]) * at, p[1] + (q[1] - p[1]) * at]
        };
        let right = all[n - 1][1].clone();
        let left = all[0][3].clone();
        let mark = |line: &[P], x: f64| {
            let pairs = line.windows(2);
            let mut flat = pairs.filter(|w| (w[0][1] - w[1][1]).abs() < 1e-6);
            let w = flat.find(|w| (w[0][0] - x) * (w[1][0] - x) <= 0.);
            [x, w.expect("a line there")[0][1]]
        };
        let fronts = front
            .iter()
            .enumerate()
            .map(|(i, l)| mark(l, if i == 0 { 62. } else { 232. }));
        let rears = rear
            .iter()
            .enumerate()
            .map(|(i, l)| mark(l, if i == 0 { 19. } else { 210. }));
        let mut cuts = vec![
            cut("1", holes.iter().map(circle).collect(), vec![self.note()]),
            cut("2", vec![ring(self.opening())], vec![[(a + b) / 2., c]]),
            cut(
                "3",
                self.windows.iter().map(|w| ring(*w)).collect(),
                self.windows.iter().map(beside).collect(),
            ),
            cut(
                "4",
                vec![vec![[PART, 121.], [PART, -1.7]]],
                vec![[PART, 103.]],
            ),
            cut("5", rear.clone(), rears.collect()),
            cut("6", vec![left.clone()], vec![on(&left, 0.5)]),
            cut("7", vec![right.clone()], vec![on(&right, 0.5)]),
            cut("8", front.clone(), fronts.collect()),
        ];
        if n == 2 {
            let mut between = apart(&all[1][3], &all[0][1]);
            between.insert(0, all[0][1].clone());
            cuts.push(cut(
                "9",
                between,
                vec![[self.step[0][0], self.halves[0].rear()]],
            ));
        }
        cuts
    }

    fn known(&self, kind: Kind) -> impl Iterator<Item = &Dome> {
        self.all
            .iter()
            .filter(move |d| kind == Kind::Korean || d.us.is_some())
    }
    /// The sheet with the part that stays in white, and all domes with their names.
    pub fn ground(&self, d: &mut Drawing, kind: Kind, rings: bool) {
        d.area(&original(), line(0.3, THIN).on(WASTE));
        for i in 0..self.halves.len() {
            d.area(&self.stays(i), fill(WHITE));
        }
        for s in &self.single {
            let by = [s.from[0] - s.at[0], s.from[1] - s.at[1]];
            let piece = self.piece(s).translate(by[0], by[1]);
            d.area(&piece, fill(WHITE));
            d.cut_round(&piece, CUT);
        }
        for k in self.known(kind) {
            d.circle(k.at, FOOT, DOME.on(WHITE));
            // Ink that crosses one of the inner rings is scratched through.
            let used =
                self.kept.iter().any(|q| q.0 == k.at) || self.single.iter().any(|q| q.from == k.at);
            if rings && used {
                d.circle(k.at, 3., line(0.2, BLACK));
                d.label(k.at, 3.6, 4.9, legend(&k.name));
            } else {
                d.label(k.at, 5., 8.2, legend(&k.name));
            }
        }
    }
    /// A single piece at its place, with the parts of screw holes in it.
    pub fn piece(&self, s: &Single) -> C {
        let near = self.screws_near(s).into_iter();
        near.fold(self.outline(s), |a, [x, y]| {
            &a - &C::circle(SCREW, 48).translate(x, y)
        })
    }
    /// The keys that the single pieces go to, in the free strip of each.
    pub fn targets(&self, d: &mut Drawing) {
        for s in &self.single {
            let c = self.piece(s);
            let strip = |y: f64, w: f64| {
                let r = [s.at[0] - w, s.at[0] + w, y - 1.3, y + 1.3];
                (&rectangle(r) - &c).area() < 0.3
            };
            let all = [7.6, 6.4, 5.2].into_iter();
            let mut all = all.flat_map(|w| [(s.at[1] - 6.7, w), (s.at[1] + 6.7, w)]);
            let (y, w) = all
                .find(|(y, w)| strip(*y, *w))
                .unwrap_or((s.at[1] - 6.7, 4.6));
            let at = [s.from[0], y + s.from[1] - s.at[1]];
            d.goes(at, 3.5, 2. * w, "", &s.key);
        }
    }
    /// Number of the last cuts, the single pieces.
    pub fn last(&self) -> String {
        (self.halves.len() + 8).to_string()
    }
    /// Where the number of the screw holes stands: between two rows, with a thin line to one of them.
    pub fn note(&self) -> P {
        let mut holes = self.holes().into_iter();
        let [x, y] = holes.find(|h| h[0] < 60. && h[1] < 40.).expect("a hole");
        [x + 8., y + 9.8]
    }
    /// The lines of all cuts and the numbers of these.
    pub fn lines(&self, d: &mut Drawing, numbers: &str, wide: f64) {
        let order = self.order();
        for c in &order {
            for l in &c.lines {
                d.cut(l, if c.number == "3" { 0.6 * wide } else { wide });
            }
        }
        for c in order.iter().filter(|c| numbers.contains(c.number)) {
            for m in &c.marks {
                d.disc(*m, 5. * wide, false, c.number);
            }
            if c.number == "1" {
                let [x, y] = c.marks[0];
                let hole = [x - 8., y - 9.8];
                let long = far(hole, [x, y]);
                let on = |r: f64| [hole[0] + 8. * r / long, hole[1] + 9.8 * r / long];
                d.path(&[on(SCREW + 0.3), on(long - 3.1)], line(0.2, BLACK));
                let text = format!("{} × Ø {}", c.lines.len(), number(2. * SCREW));
                d.text([x + 5. + width(&text, 4.) / 2., y], 4., &text);
            }
        }
    }
    fn whole(&self, kind: Kind) -> String {
        let mut d = Drawing::default();
        self.ground(&mut d, kind, false);
        self.lines(&mut d, "123456789", CUT);
        self.targets(&mut d);
        let [x, y] = self.single[0].from;
        d.disc([x - SQUARE, y + 3.], 3., false, &self.last());
        for c in self.order() {
            let (a, line) = (c.lines[0][0], &c.lines[0]);
            match c.number {
                "4" => d.scissors([a[0], a[1] + 1.], [0., -1.], 7.),
                "5" => d.scissors([a[0] - 1., a[1]], [1., 0.], 7.),
                "8" => d.scissors([-0.5, line[line.len() - 1][1]], [1., 0.], 7.),
                _ => {}
            }
        }
        d.svg([-8.5, 434., -5., 130.], 3.)
    }

    pub fn pictures(&self) -> Vec<(&'static str, String)> {
        let mut all = vec![
            ("korean", self.whole(Kind::Korean)),
            ("us", self.whole(Kind::Us)),
        ];
        all.extend(self.details());
        all
    }
}
