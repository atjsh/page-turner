//! The case of a keyboard or half in the key frame: deck with the guides, neck and blank blocks in one piece, base
//! and doors. The outer walls are those of the Air keyboards.
mod arms;
mod base;
mod bought;
pub(crate) mod cell;
pub(crate) mod deck;
pub mod rear;
mod wired;
use crate::{
    Design, P, Pass,
    caps::{self, Cap},
    key,
    stack::*,
};
use anyhow::Result;
pub use arms::{hinge, wire};
pub(crate) use bought::module;
pub use bought::{HOLE, layers, slider};
use cad::*;
use cell::Bay;
use keyboard::{Case, D, U, Y, keys::Key, shell};
pub(crate) use wired::{link, ports, support};

/// Bearing face of a case screw and the lower face of its nut. Near the front, where the floor is high, both lie higher. In a sleeve the head lies lower, so that the skirts of
/// two rows pass over it.
pub(crate) fn heights(pass: Pass) -> P {
    match pass {
        Pass::Beside => [0.2, -4.35],
        Pass::Post => [1.15, -3.8],
        _ => [-1.25, -5.55],
    }
}
/// How far a screw draws its boss down before that stands on the board.
pub(crate) const DRAW: f64 = 0.15;
/// A sleeve: its radius, and the post of the base under it, which carries the board round the hole.
pub(crate) const SLEEVE: P = [2.7, 4.2];
/// The deck begins this far inside the outline of the keys.
const INSET: f64 = 2.55;
/// Top of the lip of the base between wall and deck, and the lower end of the band of the deck behind the rim.
const LIP_TOP: f64 = RIM - 0.32;
const BAND: f64 = LIP_TOP + 0.12;
/// Power switch axis below the board.
pub(crate) const SWITCH_DROP: f64 = 2.9;
/// Seeed v15 STEP, from the centre of the module to the lip, and from its face to the axis.
pub(crate) const MOUTH: f64 = crate::board::MODULE + 12.004;
pub(crate) const AXIS: f64 = 1.605;
pub(crate) const THIN: f64 = 1.30;
pub(crate) const THICK: f64 = 1.60;

/// What the parts of the case are drawn from.
pub struct Site<'a> {
    pub design: &'a Design,
    pub board: crate::board::Board<'a>,
    pub keys: Vec<Key>,
    pub case: Case,
    pub(crate) bays: Vec<Bay>,
}
impl<'a> Site<'a> {
    pub fn new(design: &'a Design) -> Result<Self> {
        let (case, keys) = (design.case(), design.keys()?);
        Ok(Self {
            design,
            board: crate::board::Board::new(design, &keys)?,
            bays: design
                .cells()
                .iter()
                .map(|c| cell::bay(&case, c.x, c.side))
                .collect(),
            keys,
            case,
        })
    }
    /// Keys without the blank blocks.
    pub fn real(&self) -> impl Iterator<Item = &Key> {
        self.keys.iter().filter(|k| !k.cover())
    }
    pub fn cap(&self, k: &Key) -> Cap {
        Cap::of(k, self.design.dome(k)[0], self.design.blades)
    }
    /// The cap of a key at its place. Over a cell it is cut free for the whole stroke; the second is true then.
    pub fn placed(&self, k: &Key) -> (M, bool) {
        let whole = caps::build(&self.cap(k), &fit(&k.edges)).translate(k.x, k.y, 0.);
        let mut q = whole.clone();
        for (c, b) in self.design.cells().iter().zip(&self.bays) {
            if (c.x - k.x).abs() < 18. + k.span * U / 2. && k.y < 2. * U {
                q.cut(&b.clear);
                q.cut(&b.clear.translate(0., 0., STROKE));
            }
        }
        if (whole.volume() - q.volume()).abs() < TOUCH {
            return (whole, false);
        }
        // What a cut leaves without a hold is not printed.
        let pieces = q.decompose().into_iter();
        let largest = pieces.max_by(|a, b| a.volume().total_cmp(&b.volume()));
        (largest.unwrap_or(q), true)
    }
}

pub struct Unit<'a> {
    pub site: Site<'a>,
    pub deck: M,
    pub base: M,
    pub doors: Vec<M>,
    /// Bought parts by name, and the printed slider of the power switch.
    pub others: Parts,
    /// The caps in the order of the keys, and whether a cell changes them.
    pub caps: Vec<(String, M, bool)>,
}

pub fn build(design: &Design) -> Result<Unit<'_>> {
    let site = Site::new(design)?;
    let caps = site.real().map(|k| {
        let (q, own) = site.placed(k);
        (k.id.clone(), q, own)
    });
    Ok(Unit {
        caps: caps.collect(),
        deck: deck::deck(&site),
        base: base::base(&site),
        doors: site.bays.iter().map(|b| b.door.clone()).collect(),
        others: bought::bought(&site),
        site,
    })
}
/// The door of a cell at x = 0 with its screw at the side `s`.
pub fn door(s: f64) -> M {
    let case = Case {
        frame: crate::frame(),
        width: 0.,
    };
    cell::bay(&case, 0., s).door
}

/// Rim and band meet in a slope of 45 degrees, so that the rim has no thin edge. What lies inside it, `out` wider.
fn joint(case: &Case, out: f64, z: f64) -> M {
    let at = |z: f64| {
        let inset = caps::APRON - out + (RIM - z);
        shell::ring(case, inset, z - 0.001, z, 1.2 + out)
    };
    (&at(RIM) + &at(z)).hull()
}
/// Room of a cap and its legs through the whole stroke, for neck and lip.
fn swept(site: &Site, k: &Key, z: f64) -> M {
    let ([x, y], r) = (site.design.dome(k), key::SLEEVE + key::ROOM);
    // The wall of the band stays before a key at an edge of the case.
    let e = caps::APRON + caps::WALL;
    let low = |a: f64| if a < 3.5 { e } else { a };
    let w = site.case.width;
    block(
        low(x - r),
        if x + r > w - 3.5 { w - e } else { x + r },
        low(y - r),
        (y + r).min(D - rear::BACK),
        z,
        20.,
    )
}
/// All of these, for the real keys.
fn all_swept(site: &Site) -> M {
    union(&site.real().map(|k| swept(site, k, -9.)).collect::<Vec<_>>())
}
