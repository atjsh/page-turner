//! Where one K120 is cut for a keyboard: its sheet of domes, the foil under it and the spacer between them. Most domes
//! stay in the sheet, a few are cut out singly or in pairs for other places. Every cut is straight and keeps away from
//! the domes. Frame of the sheet: that of the keys of the whole keyboard, x from the left, y from the front.
mod detail;
mod draw;
pub(crate) mod guide;
mod measure;
mod picture;
mod print;
use crate::{Design, P, Pass, board::Board, board::foot::field, case::deck, measured};
use anyhow::{Context, Result, ensure};
use cad::{C, rect};
use keyboard::U;
use std::{fs, path::Path};

/// Half the side of the square of a single dome. Domes of a pair have as much round both.
pub const SQUARE: f64 = 7.0;
/// Radius of the foot of a dome.
const FOOT: f64 = measured::FOOT.mm / 2.;
/// Least room between the foot of a dome and a cut: in the Korean unit, which the plan uses, and in the US one.
const ROOM: P = [1.5, 1.35];
/// The rear edge lies under the rim of the deck, behind the edge of the board; so do the left and the right one.
const REAR: f64 = 92.65;
const LEFT: f64 = 2.7;
/// The long cut beside Backspace. The keys on its right give the single domes.
pub const RIGHT: f64 = 283.05;
/// The front edge, and the lines midway between two rows.
const FRONT: f64 = 21.8;
const ROWS: [f64; 3] = [2. * U, 3. * U, 4. * U];
/// The opening for Control reaches to here; it is open to the left.
const OPEN: f64 = 30.;
/// At the cell on the left the front edge runs from the left end of the sheet, level with the middle of Shift, to below
/// that middle.
const SLANT: [P; 2] = [[LEFT, 29.0], [21.5, FRONT]];
/// Ends of the front row of the sheet and of its rear row: two keys each stand on domes of their own there.
const SHIFT: f64 = 236.;
const BACK: f64 = 244.7;
/// The line between two halves: in the rear and the front row, and in both between them.
const BETWEEN: P = [135.6, 126.2];
/// A flat wedge in the front edge at a cell between two domes: half its width, and its depth.
const WEDGE: P = [5.56, 2.1];
/// Radius of a cell with a little air.
const CELL: f64 = 10.1;
/// A dome lies at most this far from the middle of its key.
const OFF: f64 = 0.6;

/// x, x, y, y.
type Rect = [f64; 4];

/// One dome or a pair that is cut out for other keys.
pub struct Single {
    /// Middle of its place and of where it is cut out.
    at: P,
    from: P,
    half: usize,
    /// Half its width and depth.
    size: P,
    /// Index of each dome, with the middle of its key and what stands on that.
    domes: Vec<(usize, P, String)>,
    /// What lies over a cell goes.
    cells: Vec<P>,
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
    sheet: Vec<P>,
}
pub struct Plan<'a> {
    halves: Vec<Half<'a>>,
    all: &'a [Dome],
    /// The domes that stay in the sheet with their half, and the single ones.
    kept: Vec<(P, usize)>,
    single: Vec<Single>,
    faults: Vec<String>,
}

fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn less(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
fn rectangle([a, b, c, d]: Rect) -> C {
    rect(b - a, d - c, (a + b) / 2., (c + d) / 2., 0.)
}
fn polygon(q: &[P]) -> C {
    C::from_simple_polygon(q)
}
fn disc([x, y]: P, r: f64) -> C {
    C::circle(r, 72).translate(x, y)
}
/// From a point to the nearest cut of an outline; negative for a point outside.
fn room(p: P, q: &[P]) -> f64 {
    let side = |i: usize| {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        let (u, v) = (less(b, a), less(p, a));
        let t = (u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1]);
        let t = t.clamp(0., 1.);
        far(p, [a[0] + t * u[0], a[1] + t * u[1]])
    };
    let least = (0..q.len()).map(side).fold(f64::MAX, f64::min);
    let inside = (&disc(p, 0.01) - &polygon(q)).area() < 1e-9;
    if inside { least } else { -least }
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

/// x of a board in the frame of the sheet. The halves together have a key more than a row of the sheet: the second one
/// ends with the sheet.
pub(crate) fn shift(design: &Design) -> f64 {
    match design.side {
        "R" => 15. * U - design.width(),
        _ => 0.,
    }
}
/// A cell between two domes of the front row, in the frame of the sheet.
fn wedges(design: &Design) -> impl Iterator<Item = [P; 3]> {
    let cells = design.free().map(|x| x + shift(design)).into_iter();
    let [half, deep] = WEDGE;
    cells
        .filter(|x| (40. ..230.).contains(x))
        .map(move |x| [[x - half, FRONT], [x, FRONT + deep], [x + half, FRONT]])
}
/// What stays of the sheet on a board in one piece, against the clock from the left front.
fn main(design: &Design) -> Vec<P> {
    let [low, mid, high] = ROWS;
    let [out, inner] = BETWEEN;
    let (left, right) = (design.side != "R", design.side != "L");
    let mut q = vec![];
    q.extend(if left {
        SLANT.to_vec()
    } else {
        vec![[out, FRONT]]
    });
    q.extend(wedges(design).flatten());
    q.extend(if right {
        [
            [SHIFT, FRONT],
            [SHIFT, low],
            [RIGHT, low],
            [RIGHT, high],
            [BACK, high],
            [BACK, REAR],
        ]
    } else {
        [
            [out, FRONT],
            [out, low],
            [inner, low],
            [inner, high],
            [out, high],
            [out, REAR],
        ]
    });
    q.extend(if left {
        [
            [LEFT, REAR],
            [LEFT, mid],
            [OPEN, mid],
            [OPEN, low],
            [LEFT, low],
        ]
    } else {
        [
            [out, REAR],
            [out, high],
            [inner, high],
            [inner, low],
            [out, low],
        ]
    });
    q
}
/// The sheet of a board in its own frame: the large piece and the single ones, each for itself.
pub fn sheet(design: &Design) -> Result<Vec<C>> {
    let (x, keys) = (shift(design), design.keys()?);
    let large = &polygon(&main(design)) ^ &picture::original();
    let mut out = vec![large.translate(-x, 0.)];
    for s in design.single {
        let places = places(design, &keys, s.keys)?;
        let (at, size) = frame(&places);
        out.push(polygon(&piece(at, size, &cells(design))));
    }
    Ok(out)
}
/// Name, middle and half size of every single piece on a board.
pub fn frames(board: &Board) -> Vec<(&'static str, P, P)> {
    let one = |s: &crate::Piece| {
        let keys = board.keys.iter().filter(|k| s.keys.contains(&&k.id[..]));
        let (at, size) = frame(&keys.map(|k| k.at).collect::<Vec<_>>());
        (s.keys[0], at, size)
    };
    board.design.single.iter().map(one).collect()
}
/// Middles of the domes of these keys.
fn places(design: &Design, all: &[keyboard::keys::Key], ids: &[&str]) -> Result<Vec<P>> {
    let one = |id: &&str| {
        let k = all.iter().find(|k| k.id == **id);
        Ok(design.dome(k.with_context(|| format!("no key {id}"))?))
    };
    ids.iter().map(one).collect()
}
/// Middle and half size of the piece of domes at these places.
fn frame(at: &[P]) -> (P, P) {
    let side = |i: usize| {
        let of = at.iter().map(|p| p[i]);
        let (low, high) = (of.clone().fold(f64::MAX, f64::min), of.fold(0., f64::max));
        ((low + high) / 2., (high - low) / 2. + SQUARE)
    };
    let (x, y) = (side(0), side(1));
    ([x.0, y.0], [x.1, y.1])
}
fn cells(design: &Design) -> Vec<P> {
    let y = crate::case::cell::YC;
    design.free().map(|x| [x, y]).into()
}
/// Outline of a single piece: a rectangle, with one corner cut off where it lies over a cell.
fn piece([x, y]: P, [w, h]: P, cells: &[P]) -> Vec<P> {
    let mut q = rectangle([x - w, x + w, y - h, y + h]);
    for c in cells {
        if (&q ^ &disc(*c, CELL)).area() > 1e-6 {
            // All below the side of the wedge that faces this piece, drawn out.
            let [half, deep] = WEDGE.map(|v| 4. * v);
            let top = FRONT + WEDGE[1];
            let to = if x > c[0] { half } else { -half };
            let low = [c[0] - to, top - deep];
            let mut side = [[c[0] - to, top + deep], low, [c[0] + to, top - deep]];
            if to < 0. {
                side.reverse();
            }
            q = &q - &polygon(&side);
        }
    }
    let all = q.simplify(0.001).to_polygons();
    all.into_iter().next().unwrap_or_default()
}

impl Half<'_> {
    fn edge(&self) -> C {
        C::from_polygons(std::slice::from_ref(&self.board.edge)).translate(self.x, 0.)
    }
    fn on(&self, [x, y]: P) -> bool {
        self.board.inside([x - self.x, y])
    }
    fn screws(&self) -> impl Iterator<Item = (P, Pass)> {
        let screws = self.board.design.screws.iter();
        screws.map(|&([x, y], pass)| ([x + self.x, y], pass))
    }
}
impl Single {
    fn outline(&self) -> Vec<P> {
        piece(self.at, self.size, &self.cells)
    }
    /// The same where it is cut out.
    fn cut(&self) -> Vec<P> {
        let by = less(self.from, self.at);
        self.outline().into_iter().map(|p| add(p, by)).collect()
    }
}

impl<'a> Plan<'a> {
    /// For the boards of one keyboard, from the left to the right.
    fn new(boards: &'a [Board<'a>], domes: &'a [Dome]) -> Result<Self> {
        let halves = boards.iter().map(|board| Half {
            board,
            x: shift(board.design),
            sheet: main(board.design),
        });
        let mut plan = Self {
            halves: halves.collect(),
            all: domes,
            kept: vec![],
            single: vec![],
            faults: vec![],
        };
        plan.share()?;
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
    fn share(&mut self) -> Result<()> {
        let names = self.names()?;
        let mut used = vec![false; self.all.len()];
        for (h, half) in self.halves.iter().enumerate() {
            let design = half.board.design;
            let keys = design.keys()?;
            for s in design.single {
                let places = places(design, &keys, s.keys)?;
                let places: Vec<P> = places.into_iter().map(|p| [p[0] + half.x, p[1]]).collect();
                let (at, size) = frame(&places);
                let mut domes = vec![];
                // Midway between the outermost places in both units.
                let mut ends = [[f64::MAX, f64::MIN]; 2];
                for ((name, id), p) in s.domes.iter().zip(s.keys).zip(&places) {
                    let i = self.all.iter().position(|d| d.name == *name);
                    let i = i.with_context(|| format!("no dome {name}"))?;
                    used[i] = true;
                    let key = names.get(*id).context("a key without a name")?.clone();
                    domes.push((i, *p, key));
                    for q in [Some(self.all[i].at), self.all[i].us].into_iter().flatten() {
                        for (e, v) in ends.iter_mut().zip(q) {
                            *e = [e[0].min(v), e[1].max(v)];
                        }
                    }
                }
                let cells = cells(design).into_iter();
                self.single.push(Single {
                    at,
                    from: ends.map(|e| (e[0] + e[1]) / 2.),
                    half: h,
                    size,
                    domes,
                    cells: cells.map(|c| [c[0] + half.x, c[1]]).collect(),
                });
            }
            let single = |id: &str| design.single.iter().any(|s| s.keys.contains(&id));
            for k in half.board.keys.iter().filter(|k| !single(&k.id)) {
                let at = [k.at[0] + half.x, k.at[1]];
                let near = |i: &usize| far(self.all[*i].at, at);
                let i = (0..self.all.len()).min_by(|a, b| near(a).total_cmp(&near(b)));
                let i = i.context("no domes")?;
                if near(&i) > OFF {
                    self.faults.push(format!("{} has no dome", k.id));
                }
                if std::mem::replace(&mut used[i], true) {
                    let name = &self.all[i].name;
                    self.faults.push(format!("two keys want the dome {name}"));
                }
                self.kept.push((self.all[i].at, h));
            }
        }
        Ok(())
    }

    /// The least room between the foot of a dome and the next cut in one of the two units, for the domes that stay and
    /// for the single ones.
    fn room(&self, us: bool) -> (f64, f64) {
        let place = |d: &Dome| if us { d.us } else { Some(d.at) };
        let kept = self.kept.iter().map(|(at, h)| {
            let dome = self.all.iter().find(|d| d.at == *at).and_then(place);
            dome.map_or(f64::MIN, |p| room(p, &self.halves[*h].sheet) - FOOT)
        });
        let single = self.single.iter().flat_map(|s| {
            let q = s.cut();
            s.domes
                .iter()
                .map(move |(i, _, _)| place(&self.all[*i]).map_or(f64::MIN, |p| room(p, &q) - FOOT))
        });
        (
            kept.fold(f64::MAX, f64::min),
            single.fold(f64::MAX, f64::min),
        )
    }
    /// Every cut has its room, every dome its place, and nothing lies on something else.
    fn check(&mut self) {
        let mut bad = vec![];
        for (us, least) in [false, true].into_iter().zip(ROOM) {
            let (kept, single) = self.room(us);
            if kept < least || single < least {
                let name = if us { "US" } else { "Korean" };
                bad.push(format!(
                    "a cut too near to a dome of the {name} K120: {kept:.2}, {single:.2}"
                ));
            }
        }
        for (i, h) in self.halves.iter().enumerate() {
            let name = h.board.design.name;
            let sheet = polygon(&h.sheet);
            // The case ends 2.24 from the outline of the keys.
            let (x, end) = (h.x + 2.24, h.x + h.board.design.width() - 2.24);
            let case = rectangle([x, end, 2.24, 4. * U + 16.8]);
            let singles = self.single.iter().filter(|s| s.half == i);
            let mut all = vec![sheet.clone()];
            all.extend(singles.clone().map(|s| polygon(&s.outline())));
            let batteries = cells(h.board.design).into_iter();
            let batteries: Vec<C> = batteries.map(|c| disc([c[0] + h.x, c[1]], CELL)).collect();
            for (n, q) in all.iter().enumerate() {
                if (q - &case).area() > 1e-6 {
                    bad.push(format!("{name}: piece {n} reaches the wall of the case"));
                }
                if all[..n].iter().any(|o| (o ^ q).area() > 1e-6) {
                    bad.push(format!("{name}: piece {n} lies on another one"));
                }
                if batteries.iter().any(|b| (b ^ q).area() > 1e-3) {
                    bad.push(format!("{name}: piece {n} lies on a cell"));
                }
            }
            for (p, pass) in h.screws() {
                // The holes of the K120 are known to half a millimetre.
                let r = match pass {
                    Pass::Beside | Pass::Post => deck::BOSS,
                    _ => deck::COLLAR + 0.5,
                };
                let mut boss = disc(p, r);
                if pass == Pass::Post && p[1] < deck::BESIDE {
                    // Beside a cap of the front row the boss ends where the cap comes down.
                    let reach = crate::key::SLEEVE + crate::key::ROOM;
                    for k in &h.board.keys {
                        let [x, y] = [k.at[0] + h.x, k.at[1]];
                        boss = &boss - &rectangle([x - reach, x + reach, y - reach, y + reach]);
                    }
                }
                let lies = |q: &C| (&(q ^ &picture::original()) ^ &boss).area() > 1e-6;
                if all.iter().any(lies) {
                    bad.push(format!("{name}: the sheet at the screw at {p:.1?}"));
                }
                if h.board
                    .keys
                    .iter()
                    .any(|k| far(p, [k.at[0] + h.x, k.at[1]]) < FOOT + 3.)
                {
                    bad.push(format!(
                        "{name}: the screw at {p:.1?} is too near to a dome"
                    ));
                }
            }
            // The legs of a cap stand on the sheet, three of them whole, wherever there is board.
            for k in &h.board.keys {
                let c = [k.at[0] + h.x, k.at[1]];
                let legs = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
                let missing = legs.iter().filter(|s| {
                    let p = [c[0] + 5.35 * s[0], c[1] + 5.35 * s[1]];
                    h.on(p) && !all.iter().any(|q| (&disc(p, 0.9) - q).area() < 0.05)
                });
                if missing.count() > 1 {
                    bad.push(format!("no sheet under the legs of {}", k.id));
                }
                let whole = disc(c, field::SEAT.max(FOOT));
                if !all.iter().any(|q| (&whole - q).area() < 1e-6) {
                    bad.push(format!("no whole seat for {}", k.id));
                }
            }
        }
        for s in &self.single {
            let q = polygon(&s.cut());
            let name = &self.all[s.domes[0].0].name;
            if (&q - &picture::original()).area() > 1e-6 {
                bad.push(format!("the piece of {name} has a hole"));
            }
            let own = |i: usize| s.domes.iter().any(|d| d.0 == i);
            let mut others = self.all.iter().enumerate().filter(|(i, _)| !own(*i));
            if others.any(|(_, d)| (&q ^ &disc(d.at, FOOT)).area() > 1e-6) {
                bad.push(format!("the piece of {name} reaches another dome"));
            }
            // Each dome comes to the middle of its key.
            for us in [false, true] {
                let place = |i: usize| {
                    if us {
                        self.all[i].us
                    } else {
                        Some(self.all[i].at)
                    }
                };
                let off = s
                    .domes
                    .iter()
                    .filter_map(|(i, p, _)| Some(less(place(*i)?, *p)));
                let off: Vec<P> = off.collect();
                if off
                    .iter()
                    .any(|a| off.iter().any(|b| far(*a, *b) > 2. * OFF))
                {
                    bad.push(format!("the pair of {name} does not fit its keys"));
                }
            }
            if self
                .halves
                .iter()
                .any(|h| (&q ^ &polygon(&h.sheet)).area() > 1e-6)
            {
                bad.push(format!("the piece of {name} lies in the sheet"));
            }
        }
        self.faults.extend(bad);
    }
}

/// The plan of a keyboard with these boards as files: the print on paper and the pictures of the guide.
fn drawings(designs: &[Design]) -> Result<Vec<(std::path::PathBuf, Vec<u8>)>> {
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
    // The guide of a wired keyboard shows the pictures of the wireless one where both are the same.
    let wireless = slug.strip_suffix("-se");
    for (name, svg) in plan.pictures() {
        let file = |slug: &str| site.join(format!("src/manual/{slug}/cut-{name}.svg"));
        if wireless.is_some_and(|slug| fs::read(file(slug)).is_ok_and(|old| old == svg.as_bytes()))
        {
            continue;
        }
        files.push((file(&slug), svg.into_bytes()));
    }
    println!(
        "{slug}: {} domes stay in the sheet, {} pieces beside it",
        plan.kept.len(),
        plan.single.len()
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
        fs::create_dir_all(path.parent().context("a folder")?)?;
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
    fn a_piece_over_a_cell_loses_one_corner() {
        let whole = piece([50., 28.], [SQUARE, SQUARE], &[[16., 13.]]);
        assert_eq!(whole.len(), 4);
        let cut = piece([22.3, 28.6], [SQUARE, SQUARE], &[[16., 13.]]);
        assert_eq!(cut.len(), 5);
        assert!(room([22.3, 28.6], &cut) - FOOT > ROOM[0]);
    }
}
