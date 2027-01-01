//! The pictures of the plan: the whole sheet of the K120 with every cut, and the measures of the cuts.
use super::draw::*;
use super::*;

/// Width of the line for a cut.
pub const CUT: f64 = 0.6;
/// Radius of the holes that take a screw.
const SCREW: f64 = 3.9;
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

/// The long cut goes over the whole sheet, and a little further.
const LONG: P = [-1.7, 121.];
/// The left edge of the sheet, where cuts begin.
const EDGE: f64 = 0.5;

impl Plan<'_> {
    /// What stays of the sheet on one board.
    pub fn stays(&self, half: usize) -> C {
        &polygon(&self.halves[half].sheet) ^ &original()
    }

    /// The holes of the K120 that the screws of the case go through.
    pub fn screws(&self) -> Vec<P> {
        let holes = measured::HOLES.iter().filter(|h| h[2] == SCREW);
        let kept = holes.filter(|[x, y, r]| {
            let hole = disc([*x, *y], *r);
            let at = |h: &Half| !(&hole ^ &polygon(&h.sheet)).is_empty();
            self.halves.iter().any(at)
        });
        kept.map(|h| [h[0], h[1]]).collect()
    }

    /// All cuts in their order, each from an edge. The opening comes first, while the sheet still lies flat in one
    /// piece, then the outside, then the line between two halves. The single pieces, which are easily lost, are last.
    pub fn order(&self) -> Vec<Cut> {
        let [low, mid, high] = ROWS;
        let cut = |number, lines, marks| Cut {
            number,
            lines,
            marks,
        };
        let [[x, y], foot] = SLANT;
        let start = y + (x - EDGE) * (y - foot[1]) / (foot[0] - x);
        let mut front = vec![[EDGE, start], foot];
        let wedges = self.halves.iter().flat_map(|h| wedges(h.board.design));
        front.extend(wedges.flatten());
        front.extend([[SHIFT, FRONT], [SHIFT, low], [RIGHT, low]]);
        let open = vec![[EDGE, mid], [OPEN, mid], [OPEN, low], [EDGE, low]];
        let rear = vec![[EDGE, REAR], [BACK, REAR], [BACK, high], [RIGHT, high]];
        let mut cuts = vec![
            cut("1", vec![open], vec![[26.5, low]]),
            cut(
                "2",
                vec![vec![[RIGHT, LONG[1]], [RIGHT, LONG[0]]]],
                vec![[RIGHT, 102.]],
            ),
            cut("3", vec![rear], vec![[19., REAR], [210., REAR]]),
            cut(
                "4",
                vec![
                    vec![[LEFT, REAR], [LEFT, mid]],
                    vec![[LEFT, low], [LEFT, y]],
                ],
                vec![[LEFT, 75.], [LEFT, (low + y) / 2.]],
            ),
            cut("5", vec![front], vec![[62., FRONT], [212., FRONT]]),
        ];
        if self.halves.len() == 2 {
            let [out, inner] = BETWEEN;
            let line = [
                [out, REAR],
                [out, high],
                [inner, high],
                [inner, low],
                [out, low],
                [out, FRONT],
            ];
            cuts.push(cut("6", vec![line.to_vec()], vec![[inner, 57.15]]));
        }
        cuts
    }

    fn known(&self, kind: Kind) -> impl Iterator<Item = &Dome> {
        self.all
            .iter()
            .filter(move |d| kind == Kind::Korean || d.us.is_some())
    }
    /// The sheet with the part that stays in white, and all domes with their names.
    pub fn ground(&self, d: &mut Drawing, kind: Kind) {
        d.area(&original(), line(0.3, THIN).on(WASTE));
        for i in 0..self.halves.len() {
            d.area(&self.stays(i), fill(WHITE));
        }
        for at in self.screws() {
            d.circle(at, SCREW, line(0.5, BLACK).on(WHITE));
            for [u, v] in [[1.9, 0.], [0., 1.9]] {
                let ends = [[at[0] - u, at[1] - v], [at[0] + u, at[1] + v]];
                d.path(&ends, line(0.5, BLACK));
            }
        }
        for s in &self.single {
            let piece = polygon(&s.cut());
            d.area(&piece, fill(WHITE));
            d.cut_round(&piece, CUT);
        }
        for k in self.known(kind) {
            d.circle(k.at, FOOT, DOME.on(WHITE));
            d.label(k.at, 5., 7.8, legend(&k.name));
        }
    }
    /// The keys that the single pieces go to, below each dome, or below the sheet where its edge is near.
    pub fn targets(&self, d: &mut Drawing) {
        let edge = original().bounds().min()[1];
        for s in &self.single {
            let low = s.from[1] - s.size[1] - 2.52;
            let low = if low - edge < 3. { edge - 2.8 } else { low };
            for (i, _, key) in &s.domes {
                d.goes([self.all[*i].at[0], low], 3.0, 16., "", key);
            }
        }
    }
    /// Number of the last cuts, the single pieces.
    pub fn last(&self) -> String {
        (self.halves.len() + 5).to_string()
    }
    /// The number of the last cuts, on each piece.
    pub fn mark_singles(&self, d: &mut Drawing, r: f64) {
        for s in &self.single {
            let at = [s.from[0] - s.size[0], s.from[1] + s.size[1]];
            d.disc(at, r, false, &self.last());
        }
    }
    /// The lines of all cuts and the numbers of these.
    pub fn lines(&self, d: &mut Drawing, numbers: &str, wide: f64) {
        let order = self.order();
        for l in order.iter().flat_map(|c| &c.lines) {
            d.cut(l, wide);
        }
        for c in order.iter().filter(|c| numbers.contains(c.number)) {
            for m in &c.marks {
                d.disc(*m, 5. * wide, false, c.number);
            }
        }
    }
    fn whole(&self, kind: Kind) -> String {
        let mut d = Drawing::default();
        self.ground(&mut d, kind);
        self.lines(&mut d, "123456", CUT);
        self.targets(&mut d);
        self.mark_singles(&mut d, 2.4);
        for c in self.order() {
            let a = c.lines[0][0];
            match c.number {
                "2" => d.scissors([a[0], a[1] + 1.], [0., -1.], 7.),
                "1" | "3" | "5" => d.scissors([a[0] - 1., a[1]], [1., 0.], 7.),
                _ => {}
            }
        }
        d.svg([-8.5, 434., -8., 130.], 3.)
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
