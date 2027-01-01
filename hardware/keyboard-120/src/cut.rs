//! Where one K120 is cut for a keyboard: its sheet of domes, the foil under it and the spacer between them. Most domes
//! stay in the sheet, a few are cut out singly for other places. Frame of the sheet: that of the keys of the whole
//! keyboard, x from the left, y from the front.
mod detail;
mod draw;
pub(crate) mod guide;
mod measure;
mod picture;
mod print;
use crate::{Design, P, board::Board, board::foot::field, measured};
use anyhow::{Context, Result, ensure};
use cad::{C, rect};
use keyboard::U;
use std::{fs, path::Path};

/// Half of the square of a single dome.
pub const SQUARE: f64 = 8.5;
/// Hole round a screw of the case, radius.
pub const SCREW: f64 = 3.25;
/// Nothing lies at the USB socket: up to this far to the right of its axis, and behind this y.
pub const SOCKET: P = [6.65, 85.0];
/// Radius of the foot of a dome.
const FOOT: f64 = measured::FOOT.mm / 2.;
/// Room round the square of a single dome in the sheet.
const ROOM: f64 = 0.2;
/// Narrower strips of the sheet do not stay, at the front edge not even these, unless a blade of the deck stands there.
const STRIP: f64 = 4.0;
const FRONT: f64 = 12.0;
/// Domes in front of this line lie in the row of the Space bar, which needs single ones.
const LAST: f64 = 15.0;
/// A dome lies at most this far from the middle of its key.
const OFF: f64 = 0.6;
/// Domes for the single places, the best first: their squares are free of holes and edges.
const SPARE: [&str; 12] = [
    "Ins", "Home", "PgUp", "Del", "PrSc", "ScLk", "Pause", "Up", "N1", "N2", "N4", "N7",
];

/// x, x, y, y.
type Rect = [f64; 4];

pub struct Single {
    at: P,
    half: usize,
    /// Where it is cut out.
    from: P,
    /// The key it goes to.
    key: String,
}
/// A dome of the K120: its place in the Korean unit, which the plan uses, and in the US one.
pub(crate) struct Dome {
    pub name: String,
    pub at: P,
    us: Option<P>,
}
/// A board in the frame of the sheet, moved by `x`.
struct Half<'a> {
    board: &'a Board<'a>,
    x: f64,
}
/// The part of the sheet between two lines along x and two along y: 1 or 2 for a half, 0 is waste.
#[derive(Default)]
struct Cells {
    x: Vec<f64>,
    y: Vec<f64>,
    of: Vec<Vec<usize>>,
}
pub struct Plan<'a> {
    halves: Vec<Half<'a>>,
    all: &'a [Dome],
    /// The domes that stay in the sheet with their half, the single ones, and those that go.
    kept: Vec<(P, usize)>,
    single: Vec<Single>,
    gone: Vec<P>,
    /// The line between two halves: its x for all that lies behind y, row by row.
    step: Vec<P>,
    /// No sheet here, on one half or on both.
    away: Vec<(Rect, Option<usize>)>,
    cells: Cells,
    cuts: Vec<[P; 2]>,
    /// Over the antennas foil and spacer may go.
    windows: Vec<Rect>,
    faults: Vec<String>,
}

fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn square([x, y]: P, h: f64) -> Rect {
    [x - h, x + h, y - h, y + h]
}
fn within([a, b, c, d]: Rect, [x, y]: P) -> bool {
    a < x && x < b && c < y && y < d
}
/// From a point to a rectangle.
fn gap(p: P, [a, b, c, d]: Rect) -> f64 {
    far(p, [p[0].clamp(a, b), p[1].clamp(c, d)])
}
fn around([x, y]: P, r: f64) -> impl Iterator<Item = P> {
    (0..72).map(move |i| {
        let (s, c) = (f64::from(i) * 5.).to_radians().sin_cos();
        [x + r * c, y + r * s]
    })
}
/// The domes of the K120, with those that only the Korean one has.
pub(crate) fn domes() -> Result<Vec<Dome>> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("domes.csv");
    let mut out = vec![];
    for row in csv::Reader::from_path(file)?.deserialize() {
        let (name, x, y, u, v): (_, _, _, Option<f64>, Option<f64>) = row?;
        let us = u.zip(v).map(|(u, v)| [u, v]);
        out.push(Dome {
            name,
            at: [x, y],
            us,
        });
    }
    Ok(out)
}

fn rectangle([a, b, c, d]: Rect) -> C {
    rect(b - a, d - c, (a + b) / 2., (c + d) / 2., 0.)
}

fn crosses(piece: &C, edge: &C) -> bool {
    (piece - edge).area() > 1e-6
}
impl Half<'_> {
    fn edge(&self) -> C {
        C::from_polygons(std::slice::from_ref(&self.board.edge)).translate(self.x, 0.)
    }
    /// The line of its rear edge.
    fn rear(&self) -> f64 {
        self.board
            .edge
            .iter()
            .map(|p| p[1])
            .fold(f64::MIN, f64::max)
    }
    fn on(&self, [x, y]: P) -> bool {
        self.board.inside([x - self.x, y])
    }
    fn screws(&self) -> impl Iterator<Item = P> {
        let screws = self.board.design.screws.iter();
        screws.map(|&[x, y]| [x + self.x, y])
    }
}

impl Cells {
    fn sheet(&self, half: usize) -> C {
        let mut out = C::empty();
        for (j, y) in self.y.windows(2).enumerate() {
            for (k, x) in self.x.windows(2).enumerate() {
                if self.of[k][j] == half + 1 {
                    out = &out + &rectangle([x[0], x[1], y[0], y[1]]);
                }
            }
        }
        out.simplify(0.001)
    }
    fn at(&self, [x, y]: P) -> usize {
        let find = |v: &[f64], c: f64| {
            let i = v.iter().rposition(|x| *x <= c).unwrap_or(0);
            i.min(v.len() - 2)
        };
        self.of[find(&self.x, x)][find(&self.y, y)]
    }
    /// Strips too narrow to cut and to hold go too, along x or along y.
    fn thin(&mut self, along_x: bool) {
        let (m, n) = (self.of.len(), self.of[0].len());
        let (long, rows) = if along_x { (m, n) } else { (n, m) };
        for row in 0..rows {
            let at = |i: usize| if along_x { (i, row) } else { (row, i) };
            let mut i = 0;
            while i < long {
                let of = |i: usize| self.of[at(i).0][at(i).1];
                let end = (i..long).find(|&e| of(e) != of(i)).unwrap_or(long);
                let line = if along_x { &self.x } else { &self.y };
                if line[end] - line[i] < STRIP {
                    for (a, b) in (i..end).map(at) {
                        self.of[a][b] = 0;
                    }
                }
                i = end;
            }
        }
    }
    /// Nor do narrow strips that end at the front.
    fn front(&mut self, blades: &[f64]) {
        for j in 0..self.y.len() - 1 {
            let mut i = 0;
            while i < self.of.len() {
                let half = self.of[i][j];
                let same = |k: &usize| self.of[*k][j] == half;
                let end = (i..self.of.len()).find(|k| !same(k));
                let end = end.unwrap_or(self.of.len());
                let (a, b) = (self.x[i], self.x[end]);
                let open = j == 0 || (i..end).all(|k| self.of[k][j - 1] != half);
                let blade = blades.iter().any(|x| a < *x && *x < b);
                if half != 0 && open && b - a < FRONT && !blade {
                    (i..end).for_each(|k| self.of[k][j] = 0);
                }
                i = end;
            }
        }
    }
    /// The lines between different cells, pieces of one line joined.
    fn cuts(&self) -> Vec<[P; 2]> {
        let mut cuts: Vec<[P; 2]> = vec![];
        let mut add = |a: P, b: P| match cuts.last_mut() {
            Some(c) if far(c[1], a) < 1e-9 && (c[0][0] == b[0] || c[0][1] == b[1]) => c[1] = b,
            _ => cuts.push([a, b]),
        };
        let (x, y, of) = (&self.x, &self.y, &self.of);
        for i in 1..of.len() {
            for (j, y) in y.windows(2).enumerate() {
                if of[i][j] != of[i - 1][j] {
                    add([x[i], y[0]], [x[i], y[1]]);
                }
            }
        }
        for (j, &y) in y.iter().enumerate().take(of[0].len()).skip(1) {
            for i in (0..of.len()).filter(|&i| of[i][j] != of[i][j - 1]) {
                add([x[i], y], [x[i + 1], y]);
            }
        }
        cuts
    }
}

impl<'a> Plan<'a> {
    /// For the boards of one keyboard, from the left to the right.
    fn new(boards: &'a [Board<'a>], domes: &'a [Dome]) -> Result<Self> {
        let whole: f64 = boards.iter().map(|b| b.design.width()).sum();
        // The halves together have a key more than the row of the sheet: the second one ends with the sheet.
        let sheet = whole.min(15. * U);
        let halves = boards.iter().enumerate().map(|(i, board)| Half {
            board,
            x: if i == 0 {
                0.
            } else {
                sheet - board.design.width()
            },
        });
        let mut plan = Self {
            halves: halves.collect(),
            all: domes,
            kept: vec![],
            single: vec![],
            gone: vec![],
            step: vec![],
            away: vec![],
            cells: Cells::default(),
            cuts: vec![],
            windows: vec![],
            faults: vec![],
        };
        plan.share(domes)?;
        plan.divide();
        plan.windows = plan.windows();
        plan.check();
        Ok(plan)
    }

    /// What stands on the caps, with the half if there are two of a name.
    fn names(&self) -> Result<std::collections::BTreeMap<String, String>> {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../keyboard/key-names.json");
        let short: serde_json::Value = serde_json::from_str(&fs::read_to_string(file)?)?;
        let mut all = vec![];
        for h in &self.halves {
            all.extend(h.board.design.keys()?.into_iter().filter(|k| !k.cover()));
        }
        let name = |k: &keyboard::keys::Key| {
            let twice = all.iter().filter(|q| q.name == k.name).count() > 1;
            let side = if twice {
                format!("{} ", &k.id[..1])
            } else {
                String::new()
            };
            side + short[&k.name].as_str().unwrap_or(&k.name)
        };
        Ok(all.iter().map(|k| (k.id.clone(), name(k))).collect())
    }
    /// Which dome is whose.
    fn share(&mut self, domes: &[Dome]) -> Result<()> {
        let mut spare = SPARE.iter().map(|n| domes.iter().find(|d| d.name == *n));
        let mut used = vec![false; domes.len()];
        // Row, half, x of the dome and y of the key.
        let mut rows = vec![];
        let names = self.names()?;
        for (h, half) in self.halves.iter().enumerate() {
            for k in &half.board.keys {
                let at = [k.at[0] + half.x, k.at[1]];
                if half.board.design.single.contains(&&k.id[..]) {
                    let from = spare.next().flatten().context("not enough domes")?.at;
                    let key = names.get(&k.id).context("a key without a name")?.clone();
                    self.single.push(Single {
                        at,
                        half: h,
                        from,
                        key,
                    });
                    continue;
                }
                let near = |i: &usize| far(domes[*i].at, at);
                let i = (0..domes.len()).min_by(|a, b| near(a).total_cmp(&near(b)));
                let i = i.context("no domes")?;
                if near(&i) > OFF {
                    self.faults.push(format!("{} has no dome", k.id));
                }
                if std::mem::replace(&mut used[i], true) {
                    self.faults
                        .push(format!("two keys want the dome {}", domes[i].name));
                }
                self.kept.push((domes[i].at, h));
                rows.push((k.id.as_bytes()[1], h, domes[i].at[0], at[1]));
            }
        }
        let rest = domes.iter().zip(used).filter(|d| !d.1);
        self.gone = rest.map(|d| d.0.at).collect();
        // Between the last dome of the left half and the first of the right one. The line of the last row goes on.
        if self.halves.len() == 2 {
            for r in b'0'..=b'3' {
                let of = |h: usize| rows.iter().filter(move |q| q.0 == r && q.1 == h);
                let left = of(0).max_by(|a, b| a.2.total_cmp(&b.2));
                let right = of(1).min_by(|a, b| a.2.total_cmp(&b.2));
                let (l, r) = left.zip(right).context("a row without keys")?;
                self.step.push([(l.2 + r.2) / 2., l.3 - U / 2.]);
            }
            // Here it runs beside the dome of the Space bar that goes.
            let space = domes.iter().find(|d| d.name == "Space");
            let space = space.context("no Space")?.at[0];
            self.step[3] = [self.step[3][0].max(space + FOOT + 0.35), -99.];
        }
        Ok(())
    }

    /// The parts of the sheet. All lines are straight along x or y.
    fn divide(&mut self) {
        // As far back as the single ones of our front row, for one straight line.
        let rear = 0.5 * U + SQUARE + ROOM;
        let gone = self.gone.iter().map(|g| {
            let mut r = square(*g, FOOT + 0.35);
            if g[1] < LAST {
                (r[2], r[3]) = (-50., rear);
            }
            (r, None)
        });
        let single = self.single.iter();
        let single = single.map(|s| (square(s.at, SQUARE + ROOM), Some(s.half)));
        let socket = self.halves.iter().enumerate().filter_map(|(i, h)| {
            let x = h.board.design.outlet? + h.x;
            Some(([h.x - 9., x + SOCKET[0], SOCKET[1], 99.], Some(i)))
        });
        self.away = gone.chain(single).chain(socket).collect();
        let (mut x, mut y) = (vec![-50., 500.], vec![-50., 500.]);
        for ([a, b, c, d], _) in &self.away {
            x.extend([a, b]);
            y.extend([c, d]);
        }
        let edges = self.halves.iter();
        let edges = edges.flat_map(|h| h.board.edge.iter().map(|p| [p[0] + h.x, p[1]]));
        for [a, b] in edges.chain(self.step.iter().copied()) {
            x.push(a);
            y.push(b);
        }
        for v in [&mut x, &mut y] {
            v.sort_by(f64::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        }
        let column = |a: &[f64]| {
            let cell = |b: &[f64]| self.half([(a[0] + a[1]) / 2., (b[0] + b[1]) / 2.]);
            y.windows(2).map(cell).collect()
        };
        let of = x.windows(2).map(column).collect();
        self.cells = Cells { x, y, of };
        self.cells.thin(true);
        self.cells.thin(false);
        let blades = self.halves.iter();
        let blades = blades.flat_map(|h| h.board.design.blades.iter().map(|x| x + h.x));
        self.cells.front(&blades.collect::<Vec<_>>());
        self.cuts = self.cells.cuts();
    }
    /// Which half a point of the sheet belongs to, 1 or 2, or 0.
    fn half(&self, p: P) -> usize {
        let step = self.step.iter().find(|s| p[1] > s[1]);
        let h = step.map_or(0, |s| usize::from(p[0] > s[0]));
        let mut away = self.away.iter();
        let away = away.any(|(r, of)| within(*r, p) && of.is_none_or(|o| o == h));
        if away || !self.halves[h].on(p) {
            0
        } else {
            h + 1
        }
    }
    /// Over the antenna, clear of the seat of every dome.
    fn windows(&self) -> Vec<Rect> {
        let window = |h: &Half| {
            let [a, b, mut low, mut high] = h.board.antenna;
            let (a, b) = (a + h.x, b + h.x);
            let room = field::SEAT + 0.3;
            for ([x, y], _) in &self.kept {
                if x + field::SEAT > a && x - field::SEAT < b {
                    if *y < low {
                        low = low.max(y + room);
                    } else if *y > high {
                        high = high.min(y - room);
                    }
                }
            }
            // No thin strip of foil between the window and a cut behind it.
            let free = |y: &&f64| {
                **y > high && **y < high + STRIP && self.cells.at([(a + b) / 2., **y + 0.01]) == 0
            };
            let high = self.cells.y.iter().find(free).copied().unwrap_or(high);
            [a, b, low, high]
        };
        self.halves.iter().map(window).collect()
    }

    fn screws(&self) -> impl Iterator<Item = P> {
        self.halves.iter().flat_map(Half::screws)
    }
    /// Screws whose hole reaches into the square of a single dome.
    fn screws_near(&self, s: &Single) -> Vec<P> {
        let r = self.square_of(s);
        let screws = self.halves[s.half].screws();
        screws.filter(|c| gap(*c, r) < SCREW).collect()
    }
    /// The square of a single dome, without what would stand over the edge of its board.
    fn square_of(&self, s: &Single) -> Rect {
        let (half, mut r) = (&self.halves[s.half], square(s.at, SQUARE));
        for (i, d) in [(0, 1.), (1, -1.), (2, 1.), (3, -1.)] {
            let p = |v: f64| if i < 2 { [v, s.at[1]] } else { [s.at[0], v] };
            while !half.on(p(r[i] + d * 1e-6)) {
                r[i] += d * 0.05;
            }
        }
        r
    }

    /// A notch can cut the corner even when both centre lines fit.
    fn outline(&self, s: &Single) -> C {
        &rectangle(self.square_of(s)) ^ &self.halves[s.half].edge()
    }

    /// The least room between the foot of a dome and the next cut in one of the two units, for the domes that stay and for
    /// the single ones.
    fn room(&self, us: bool) -> (f64, f64) {
        let place = |at: P| {
            let dome = self.all.iter().find(|d| d.at == at);
            dome.and_then(|d| if us { d.us } else { Some(d.at) })
                .unwrap_or([f64::NAN; 2])
        };
        let least = |p: P, c: &C| {
            let mut room = f64::MAX;
            for q in c.to_polygons() {
                for i in 0..q.len() {
                    let (a, b) = (q[i], q[(i + 1) % q.len()]);
                    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
                    let t = (u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1]);
                    let t = t.clamp(0., 1.);
                    room = room.min(far(p, [a[0] + t * u[0], a[1] + t * u[1]]));
                }
            }
            // Outside there is none.
            let dot = &C::circle(0.01, 8).translate(p[0], p[1]) - c;
            if dot.area() > 1e-9 {
                f64::MIN
            } else {
                room - FOOT
            }
        };
        let sheets: Vec<C> = (0..self.halves.len()).map(|i| self.stays(i)).collect();
        let kept = self
            .kept
            .iter()
            .map(|(at, h)| least(place(*at), &sheets[*h]));
        let single = self.single.iter().map(|s| {
            let [x, y] = place(s.from);
            least(
                [x - s.from[0] + s.at[0], y - s.from[1] + s.at[1]],
                &self.piece(s),
            )
        });
        // A place that is not known counts as none.
        let min = |a: f64, b: f64| if b.is_nan() { f64::MIN } else { a.min(b) };
        (kept.fold(f64::MAX, min), single.fold(f64::MAX, min))
    }
    /// Every dome that stays is whole and has its half under it, every single place is free, every single dome whole.
    fn check(&mut self) {
        let mut bad = vec![];
        for (i, h) in self.halves.iter().enumerate() {
            if crosses(&self.cells.sheet(i), &h.edge()) {
                bad.push(format!(
                    "sheet {} crosses the board edge",
                    h.board.design.name
                ));
            }
        }
        for (c, h) in &self.kept {
            let half = &self.halves[*h];
            if around(*c, FOOT).any(|p| self.cells.at(p) != h + 1) {
                bad.push(format!("a cut goes through the dome at {c:.1?}"));
            }
            // The legs of a cap stand on the sheet, wherever there is board.
            let legs = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
            let legs = legs.map(|s| [3.8, 6.9].map(|l| [c[0] + l * s[0], c[1] + l * s[1]]));
            let mut legs = legs.into_iter().flatten();
            if legs.any(|p| half.on(p) && self.cells.at(p) != h + 1) {
                bad.push(format!("no sheet under a leg of the cap at {c:.1?}"));
            }
            let line = |[a, b]: &[P; 2]| {
                let sides = [0, 1].map(|i| [a[i].min(b[i]), a[i].max(b[i])]);
                gap(*c, [sides[0][0], sides[0][1], sides[1][0], sides[1][1]])
            };
            let near = self.cuts.iter().map(line);
            let near = near.chain(self.screws().map(|s| far(*c, s) - SCREW));
            // Behind a cell the edge of the board comes to 0.15.
            if near.fold(f64::MAX, f64::min) - FOOT < 0.1 {
                bad.push(format!("a cut too near to the dome at {c:.1?}"));
            }
            let mut windows = self.windows.iter();
            if windows.any(|w| gap(*c, *w) < field::SEAT) {
                bad.push(format!("a window reaches the dome at {c:.1?}"));
            }
        }
        for us in [false, true] {
            let name = if us { "US" } else { "Korean" };
            let (kept, single) = self.room(us);
            if kept < 0. || single < 0. {
                bad.push(format!(
                    "a cut goes through a dome of the {name} K120: {kept:.2}, {single:.2}"
                ));
            }
        }
        for g in &self.gone {
            if around(*g, FOOT).chain([*g]).any(|p| self.cells.at(p) != 0) {
                bad.push(format!("the dome at {g:.1?} stays"));
            }
        }
        for s in &self.single {
            let (at, r) = (s.at, self.square_of(s));
            let outline = self.outline(s);
            let edge = self.halves[s.half].edge();
            if crosses(&outline, &edge) {
                bad.push(format!("single piece at {at:.1?} crosses the board edge"));
            }
            // This square keeps the whole foot and contact seat, with room for tape at its corners.
            let keep = rectangle(square(at, FOOT.max(field::SEAT)));
            if outline.to_polygons().len() != 1 || (&keep - &outline).area() > 1e-6 {
                bad.push(format!("no room for the dome and tape at {at:.1?}"));
            }
            let mut near = self.kept.iter().filter(|k| k.1 == s.half);
            if near.any(|k| gap(k.0, r) < FOOT) {
                bad.push(format!("the square at {at:.1?} lies on a dome"));
            }
            let mut screws = self.screws_near(s).into_iter();
            if screws.any(|c| far(c, at) < SCREW + FOOT + 0.4) {
                bad.push(format!("a screw cuts the single dome at {at:.1?}"));
            }
            let r = square(s.from, SQUARE);
            let mut others = self.all.iter().map(|q| q.at).filter(|q| *q != s.from);
            let mut holes = measured::HOLES.iter();
            if holes.any(|&[x, y, d]| gap([x, y], r) < d + 0.5) || others.any(|q| gap(q, r) < FOOT)
            {
                bad.push(format!("no whole square at {:.1?}", s.from));
            }
        }
        self.faults.extend(bad);
    }
}

/// The plan of a keyboard with these boards as files: the print on paper and the pictures of the guide.
pub fn drawings(designs: &[Design]) -> Result<Vec<(std::path::PathBuf, Vec<u8>)>> {
    let boards = designs.iter().map(Board::read);
    let boards = boards.collect::<Result<Vec<_>>>()?;
    let domes = domes()?;
    let plan = Plan::new(&boards, &domes)?;
    ensure!(plan.faults.is_empty(), "{}", plan.faults.join("\n"));
    let product = Path::new(designs[0].root).canonicalize()?;
    let slug = product.file_name().context("a folder")?.to_string_lossy();
    let title = designs[0].title.split(',').next().context("a title")?;
    let site = product.join("../../apps/website").canonicalize()?;
    let mut files = vec![(
        site.join(format!("public/{slug}/{slug}-cut.pdf")),
        plan.print(title)?,
    )];
    for (name, svg) in plan.pictures() {
        let file = site.join(format!("src/manual/{slug}/cut-{name}.svg"));
        files.push((file, svg.into_bytes()));
    }
    println!(
        "{slug}: {} domes stay in the sheet, {} single ones, windows {:.1?}",
        plan.kept.len(),
        plan.single.len(),
        plan.windows
    );
    println!(
        "least room at a dome, kept and single: Korean {:.2?}, US {:.2?}",
        plan.room(false),
        plan.room(true)
    );
    Ok(files)
}
pub fn write(designs: &[Design]) -> Result<()> {
    for (path, file) in drawings(designs)? {
        fs::write(path, file)?;
    }
    Ok(())
}
pub fn check(designs: &[Design]) -> Result<()> {
    for (path, file) in drawings(designs)? {
        let same = fs::read(&path).is_ok_and(|old| old == file);
        ensure!(same, "{} is not current", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_beside_the_dome_still_cuts_the_piece() {
        let piece = rectangle(square([0., 0.], SQUARE));
        let board = &rectangle(square([0., 0.], 20.)) - &rectangle([-20., -6.3, 1., 20.]);
        assert!(crosses(&piece, &board));
        assert!(!crosses(&(&piece ^ &board), &board));
    }
    #[test]
    fn spare_domes_are_known() {
        let domes = domes().expect("the list");
        assert!(SPARE.iter().all(|n| domes.iter().any(|d| d.name == *n)));
    }
}
