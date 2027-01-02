//! Case of a Pro keyboard or half: base, deck with its blank blocks, board and the bought parts, in the key frame.
//! The deck, the board and the XIAO are one unit: it turns into the base with its rear edge first, the screws go
//! in from above.
mod base;
mod bought;
mod deck;
pub mod fittings;
use crate::{Design, P, board::Board, caps, mx::*};
use anyhow::Result;
pub use bought::{power, slider};
use cad::{M, Parts, block};
pub use fittings::POST;
use keyboard::{
    Case, D, Frame, U,
    bay::{Bay, Place, Post, bay},
    fasteners,
    keys::Key,
    shell, slope,
};

/// The case and the skirts at its two ends stand out by this much more than half a pitch, so that the end walls
/// of the deck have air for the length errors of a print between the skirts and the switches of the end keys.
pub const GROW: f64 = 0.70;
/// Plate top at the front edge over the desk.
const HEIGHT: f64 = 9.80;
/// Lower side of the board.
const LOW: f64 = BOARD - THICK;
/// Below everything of the deck.
const DEEP: f64 = BOARD - 3.;
/// The holders lie further to the front than in the Air keyboards.
pub const BACK: f64 = -0.30;
/// A print longer than this gets more room for its length errors.
const LONG: f64 = 200.;

/// What the parts of the case are drawn from.
pub struct Site<'a> {
    pub design: &'a Design,
    pub board: Board<'a>,
    /// Keys at the two ends are wider by the growth of the case.
    pub keys: Vec<Key>,
    /// The case as wide as its keys, and the real one.
    pub case: Case,
    wide: Case,
    pub bays: [Bay; 2],
}

/// Where the keys of all cases lie.
pub fn frame() -> Frame {
    let (c, s) = slope();
    Frame {
        depth: HEIGHT / c - PLATE - 1.2 * s / c,
        pocket: 0.,
    }
}

pub struct Unit<'a> {
    pub site: Site<'a>,
    pub base: M,
    pub deck: M,
    pub board: M,
    pub slider: M,
    /// Bought parts by name; `switches` and `stabilisers` without the stems, which are `stems`.
    pub bought: Parts,
    /// The caps in the order of the keys.
    pub caps: Vec<(String, M)>,
    /// Moving part of each key beside its cap.
    pub stems: Vec<M>,
}

impl<'a> Site<'a> {
    pub fn new(design: &'a Design) -> Result<Self> {
        let w = design.width();
        let frame = frame();
        let case = Case { frame, width: w };
        let bays = design.cells.each_ref().map(|cell| {
            let post = Post {
                cheek: 9.2,
                cut: [-2.19, 4.95],
                pocket: 7.20,
                open: true,
            };
            let place = Place {
                x: cell.x,
                back: BACK,
                side: cell.side,
                screw: cell.screw,
                end: cell.cut.is_none(),
                play: 0.,
                post,
            };
            bay(&case, &place)
        });
        let mut keys = design.keys()?;
        let board = Board::new(design, &keys)?;
        for k in &mut keys {
            for (c, s) in [('l', -1.), ('r', 1.)] {
                if k.edges.contains(c) {
                    k.x += s * GROW / 2.;
                    k.span += GROW / U;
                }
            }
        }
        Ok(Self {
            design,
            board,
            keys,
            wide: Case {
                frame,
                width: w + 2. * GROW,
            },
            case,
            bays,
        })
    }
    /// Keys without the blank blocks.
    pub fn real(&self) -> impl Iterator<Item = &Key> {
        self.keys.iter().filter(|k| !k.cover())
    }
    pub fn long(&self) -> bool {
        self.case.width > LONG
    }
    /// What the base may fill: the inside of its outer faces without the place of the magnet ring.
    pub fn outside(&self) -> M {
        let outer = out(shell::outer(&self.wide));
        match self.design.ring {
            Some(at) => &outer - &base::ring(&self.case.frame, at),
            None => outer,
        }
    }
    /// Length error of a print at x. The board has none and holds the switches.
    fn stretch(&self, x: f64) -> f64 {
        0.004 * (x - self.case.width / 2.).abs()
    }
    /// Outer face of the wall round the keys at the two ends, and its thickness: 0.60 from the skirts, 0.59 from
    /// the flange of a switch. The shorter halves need 0.33.
    fn ends(&self) -> (f64, f64) {
        if self.long() {
            (1.435, 0.80)
        } else {
            (1.325, RIM_WALL)
        }
    }
}

/// Outer face of the wall round the keys in front and behind, and its thickness.
const SET: f64 = 1.80;
const RIM_WALL: f64 = 1.00;

/// A solid of the wide case in the frame of the keys.
fn out(q: M) -> M {
    q.translate(-GROW, 0., 0.)
}
/// A block between two x in any order.
fn between(x: P, y: P, z: P) -> M {
    block(x[0].min(x[1]), x[0].max(x[1]), y[0], y[1], z[0], z[1])
}
/// Without the crumbs of the cuts.
fn largest(q: &M) -> M {
    let pieces = q.decompose().into_iter();
    pieces
        .max_by(|a, b| a.volume().total_cmp(&b.volume()))
        .expect("a solid")
}

/// Room for a holder that sits 0.55 off to the left or right.
fn beside(b: &Bay) -> M {
    &b.high.translate(-0.55, 0., 0.) + &b.high.translate(0.55, 0., 0.)
}

pub fn build(design: &Design) -> Result<Unit<'_>> {
    assemble(design, None)
}
/// With a wired board, the shell has no doors, power switch or radio seat.
pub fn assemble<'a>(design: &'a Design, board: Option<(M, &[Key])>) -> Result<Unit<'a>> {
    let wired = board.is_some();
    let mut site = Site::new(design)?;
    if let Some((_, keys)) = &board {
        for (k, source) in site.keys.iter_mut().zip(*keys) {
            k.turn = source.turn;
        }
    }
    let caps = site.real().map(|k| {
        let cap = caps::cap(k)?;
        Ok((k.id.clone(), cap.translate(k.x, k.y, 0.)))
    });
    let caps = caps.collect::<Result<_>>()?;
    let (bought, stems) = bought::bought(&site, wired);
    Ok(Unit {
        base: if wired {
            base::wired(&site)
        } else {
            base::base(&site)?
        },
        deck: deck::deck(&site, wired),
        board: board.map(|b| b.0).unwrap_or_else(|| bought::board(&site)),
        slider: if wired {
            M::empty()
        } else {
            slider(&site.case.frame, design.switch)
        },
        bought,
        caps,
        stems,
        site,
    })
}
