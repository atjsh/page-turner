//! What holds the deck to the base: screws and the toes behind the rear row.
use super::*;
use cad::Shape as _;
use keyboard::{cyl, shell::NECK};

/// Bearing face of a case screw.
pub const HEAD: f64 = BOARD + 0.90;

/// Lower end of the place of its nut, and the nut there.
const NEST: f64 = HEAD - 5.0 + 0.10;
pub const NUT: f64 = NEST + 0.30;

/// Radius of its post in the base.
pub const POST: f64 = 3.12;

/// One case screw.
pub struct Screw {
    /// Sleeve of the deck on the board, and its bore.
    pub sleeve: M,
    pub bore: M,
    /// Post of the base with the place of the nut.
    pub post: M,
    pub bolt: M,
    pub nut: M,
}

pub fn screw(site: &Site, [x, y]: P) -> Screw {
    let g = site.stretch(x);
    let slot =
        |r: f64, z: f64, top: f64| (&cyl(x - g, y, r, z, top) + &cyl(x + g, y, r, z, top)).hull();
    let floor = site.case.frame.floor(y) + 1.1;
    let nut = NEST;
    let mut post = cyl(x, y, POST, floor, LOW);
    let across = fasteners::ACROSS;
    let side = across / (2. * 3f64.sqrt());
    let mut nest = block(-side, 4., -across / 2., across / 2., nut, nut + 1.65);
    nest.add(&fasteners::nut(across, 1.65).hull().translate(0., 0., nut));
    post.cut(&(&nest.translate(x - g, y, 0.) + &nest.translate(x + g, y, 0.)));
    post.cut(&slot(1.15, nut - 0.6, 0.));
    if (37. ..38.).contains(&y) {
        // Flat side beside the socket behind it.
        post.cut(&block(x - 4., x + 4., y + 2.80, y + 4., LOW - 2.2, 0.));
    }
    Screw {
        sleeve: cyl(x, y, 3.0, BOARD, PLATE),
        bore: &slot(1.75, HEAD, 20.) + &slot(1.15, BOARD - 1., HEAD + 0.1),
        post,
        bolt: fasteners::screw(0., 0., 0.)
            .rotate(180., 0., 0.)
            .translate(x, y, HEAD),
        nut: fasteners::nut(3.2, 1.30).translate(x, y, NUT),
    }
}

/// Fills the corner behind the face of a toe, `r` wide: `up` under the wall above it, else at the root of its tongue.
fn fillet(x: f64, h: f64, r: f64, grow: f64, up: bool) -> M {
    let y = 92.0;
    let (z, turn) = if up { (NECK, -1.) } else { (BOARD + 1.35, 1.) };
    let (a, b) = (z - turn * 0.02, z + turn * (r + grow));
    let q = block(x - h, x + h, y - 0.02, y + r + grow, a.min(b), a.max(b));
    let round = M::cylinder(2. * h + 2., r - grow, r - grow, 48, false).rotate(0., 90., 0.);
    &q - &round.translate(x - h - 1., y + r, z + turn * r)
}

/// Toe of the deck behind the rear row, in a gap between two switches.
pub fn toe(x: f64) -> M {
    let h = 2.2;
    &block(x - h, x + h, 90.4, 92.0, BOARD + 0.15, PLATE - 1.)
        + &block(x - h, x + h, 90.4, 93.05, BOARD + 0.15, BOARD + 1.35)
}
/// Its rounded corners, or a pulled cap tears there.
pub fn rounding(x: f64) -> M {
    &fillet(x, 2.2, 0.65, 0., true) + &fillet(x, 2.2, 0.45, 0., false)
}
/// Ledge of the base over the toe, and the room of the toe in the lip.
pub fn ledge(x: f64) -> [M; 2] {
    let h = 2.2;
    let q = block(x - h - 0.4, x + h + 0.4, 92.40, 93.6, BOARD + 1.60, NECK);
    let q = &(&q - &fillet(x, h + 0.5, 0.65, 0.30, true)) - &fillet(x, h + 0.5, 0.45, 0.25, false);
    [q, block(x - h - 0.8, x + h + 0.8, 91.0, 93.7, BOARD, NECK)]
}
