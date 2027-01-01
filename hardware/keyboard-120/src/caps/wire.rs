//! The wire of a wide key: it hangs in two clips of the cap, its two arms turn and slide in lugs of the deck.
//! It lies in front of the guide, under the shoulder of the cap. The wire of a Space bar lies higher and further
//! back, in the crown, so that the wall of the case in front of it stays whole.
use super::{Cap, shoulder};
use crate::{key, measured, stack::*};
use cad::*;

/// Half width of the bent wire of the keys of 1.75 units. Its lugs just stay inside the crown.
const NARROW: f64 = 11.1;
/// Lugs of a Space bar, behind the middle of the key.
const LUG_SPACE: f64 = 2.8;
/// Where the lugs guide the cap, from the arm of the wire inwards.
pub const RAIL: [f64; 2] = [3.0, 1.3];
/// Width of the nose of a clip.
const NOSE: f64 = 2.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wire {
    /// Its arms from the middle of the cap.
    pub half: f64,
    /// Length of an arm from the middle of the bar.
    pub arm: f64,
    pub thick: f64,
}
impl Wire {
    /// The wire of a key by its width.
    pub fn of(units: f64) -> Option<Self> {
        let bent = |half| Self {
            half,
            arm: 10.3,
            thick: 1.2,
        };
        let found = |w: measured::Wire| Self {
            half: w.wide.mm / 2.,
            arm: w.arm.mm,
            thick: w.thick.mm,
        };
        match units {
            1.75 => Some(bent(NARROW)),
            2.25 => Some(found(measured::WIRE_SHIFT)),
            3.25 => Some(bent(25.3)),
            4.75 => Some(found(measured::WIRE_SPACE)),
            7. => Some(bent(58.)),
            _ => None,
        }
    }
    pub fn r(&self) -> f64 {
        self.thick / 2.
    }
    pub fn narrow(&self) -> bool {
        self.half <= NARROW
    }
    /// Air round an arm in its lug. A finished print takes a wire of the drawn thickness that is twice this wider or
    /// narrower.
    pub fn air(&self, space: bool) -> f64 {
        if space || self.narrow() { 0.15 } else { 0.25 }
    }
    /// Middle of the bar at rest. Any thickness lies against the same wall and the same roof.
    pub fn bar(&self, space: bool) -> [f64; 2] {
        let r = self.r();
        if space {
            [r - 5.98, FIT.over() - r - 0.02]
        } else {
            [r - 8.18, shoulder(&FIT) - 0.95 - r - 0.17]
        }
    }
}
/// Middle of a lug in y and half its thickness.
pub fn lug(space: bool) -> [f64; 2] {
    if space { [LUG_SPACE, 0.5] } else { [1.1, 0.9] }
}

/// The wire lies against the wall in front of it and the roof over it. A finger behind it, which runs along the wire
/// from a foot at the roof, reaches under it with a nose. It is long enough to bend. All from the middle of the
/// wire.
struct Finger {
    /// The tip ends this far beside the arm of the wire.
    tip: f64,
    long: f64,
    thick: f64,
    /// Face behind the wire, lower and upper edge.
    face: f64,
    low: f64,
    high: f64,
    /// Edge of the nose, behind the wire and under it. Half the wire less this is the snap.
    nose: [f64; 2],
    foot: [f64; 2],
}
const FINGER: Finger = Finger {
    tip: 1.6,
    long: 5.0,
    thick: 1.2,
    face: 0.78,
    low: -1.4,
    high: 0.2,
    nose: [0.20, -0.58],
    foot: [2.0, 2.0],
};
/// Beside the sleeve of a key of 1.75 units there is only room for a shorter one.
const SHORT: Finger = Finger {
    tip: 1.1,
    long: 4.0,
    thick: 0.85,
    nose: [0.25, -0.58],
    ..FINGER
};
/// Drawn for 1.2. For another thickness it moves with the back and the underside of the wire: the snap stays, but the
/// nose never presses on a thin wire in its place.
fn finger(w: &Wire) -> Finger {
    let (g, d) = (if w.narrow() { SHORT } else { FINGER }, w.r() - 0.6);
    let under = g.nose[1] - d;
    let free = ((w.r() + 0.0135).powi(2) - under * under).sqrt();
    Finger {
        face: g.face + d,
        low: g.low - d,
        nose: [(g.nose[0] + d).max(free), under],
        ..g
    }
}

/// Both clips of a cap, and what they need cut from it: the way of the wire from below and room for the fingers.
pub struct Clips {
    pub solid: M,
    pub way: M,
    pub bend: M,
}
pub fn clips(c: &Cap, w: &Wire, f: &Fit) -> Clips {
    let (g, [y, z], r, half) = (finger(w), w.bar(c.space), w.r(), w.half);
    let (tip, root) = (half - g.tip, half - g.tip - g.long);
    let (face, roof) = (y + g.face, z + r + 0.3);
    let mut q = block(root - 0.1, tip, face, face + g.thick, z + g.low, z + g.high);
    q.add(&block(
        root - g.foot[0],
        root,
        face,
        face + g.foot[1],
        z + g.low,
        roof,
    ));
    let nose = [
        [face + 0.1, z + g.low],
        [face + 0.1, z - 0.1],
        [face, z - 0.1],
        [y + g.nose[0], z + g.nose[1]],
        [face, z + g.low],
    ];
    q.add(&along_y(&nose, -tip, -tip + NOSE).rotate(0., 0., 90.));
    if !c.space {
        // The arm needs air under the shoulder, the wire a roof.
        q.add(&block(tip - 3., tip, y - 0.5, y + 0.5, z + r + 0.02, roof));
    }
    // The foot ends at the sleeve: inside it the guide runs.
    let sleeve = prism(&key::slot(f), 0., 30.).translate(c.guide, 0., 0.);
    let long = half + r + 0.6;
    let bend = [(root, half - 1.), (1. - half, -root)];
    let bend = bend.map(|(a, b)| block(a, b, face, face + g.thick + 0.40, -9., z + r + 0.02));
    Clips {
        solid: &(&q + &q.mirror([1., 0., 0.])) - &sleeve,
        way: block(-long, long, y - r - 0.02, y + r + 0.12, -9., z + r + 0.02),
        bend: union(&bend),
    }
}
