//! Heights in the key frame, z normal to the keys. The rim of the case is at 0.42 as in the Air keyboards, so the
//! walls and hooks of their case fit.
use crate::measured::*;

/// Thickness of the board, and its underside over the desk at y = 0.
pub const BOARD: f64 = 1.6;
pub const FRONT: f64 = 1.3;
/// Upper face of the deck, level with the seam of the case, and its thickness.
pub const DECK: f64 = 0.42;
pub const PLATE: f64 = 1.3;
/// The lips at the edges of the case reach this much lower than the other skirts, and so does the rim of the base.
pub const LIP: f64 = 0.30;
pub const RIM: f64 = DECK - LIP;
/// Upper face of the sheet, under the deck.
pub const SHEET_TOP: f64 = DECK - PLATE;
pub const BOARD_TOP: f64 = SHEET_TOP - SHEET.mm - FOIL.mm;
pub const BOARD_LOW: f64 = BOARD_TOP - BOARD;
/// The legs of the cap stop the stroke on the pads of the sheet.
pub const STROKE: f64 = 3.2;
/// Air above the guide at the end of the stroke.
pub const AIR: f64 = 0.2;
pub const ROOF: f64 = 0.9;
/// Sag of the dish of a cap.
pub const SAG: f64 = 0.8;
/// Room round the foot of a dome in the deck, so that it may stand off the middle.
pub const PLACE: f64 = 0.35;

/// How a cap fits its guide.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// Between guide and cap, each side.
    pub gap: f64,
    /// Length held in the guide at rest.
    pub hold: f64,
    /// Longer ring than for a dome of the measured height.
    pub ring: f64,
    /// Legs shorter by this, for more travel.
    pub legs: f64,
    /// Sleeve of the cap and hole of the collar closer by this than `gap`.
    pub tight: f64,
}
pub const FIT: Fit = Fit {
    gap: 0.40,
    hold: 3.5,
    ring: 0.3,
    legs: 0.,
    tight: 0.,
};
/// Keys at an edge of the case: their lip runs round the wall, so they may shift less.
pub const EDGE_FIT: Fit = Fit { tight: 0.10, ..FIT };
pub fn fit(edges: &str) -> Fit {
    if edges.is_empty() { FIT } else { EDGE_FIT }
}

impl Fit {
    pub fn ring(&self) -> f64 {
        SHEET_TOP + DOME.mm - self.ring
    }
    /// End of the legs at rest.
    pub fn leg(&self) -> f64 {
        SHEET_TOP + PAD.mm + STROKE + self.legs
    }
    /// Top of the guide in its corners.
    pub fn guide(&self) -> f64 {
        SHEET_TOP + PAD.mm + STROKE + self.hold
    }
    /// Lower face of the roof where it is lowest over a corner of the guide.
    pub fn over(&self) -> f64 {
        self.guide() + STROKE + AIR.max(AIR + self.legs)
    }
    /// Edge of the skirt at rest.
    pub fn skirt(&self) -> f64 {
        DECK + STROKE + self.legs + 0.3
    }
}
