//! Screws, nuts and the joints between plate and base.
use crate::*;

/// Height of the head of a case screw.
pub const HEAD: f64 = 1.30;
/// Width of a nut slot across its flats.
pub const ACROSS: f64 = 3.56;

/// M1.6 × 5 pan head. `h` is the bearing surface.
pub fn screw(x: f64, y: f64, h: f64) -> M {
    let (z, top) = (h - 1.40, h - 0.82);
    let head = &(&cyl(x, y, 1.6, h - HEAD, h)
        - &block(x - 1.1, x + 1.1, y - 0.20, y + 0.20, z, top))
        - &block(x - 0.20, x + 0.20, y - 1.1, y + 1.1, z, top);
    &cyl(x, y, 0.8, h - 0.10, h + 5.0) + &head
}

/// A hex nut, `width` across its flats.
pub fn nut(width: f64, height: f64) -> M {
    &M::cylinder(height, width / 3f64.sqrt(), width / 3f64.sqrt(), 6, false)
        - &cyl(0., 0., 0.82, -0.1, height + 0.1)
}

/// Height of the bearing face of a case screw. It follows the floor to hide each head.
pub fn head(y: f64) -> f64 {
    let (c, s) = slope();
    // Rounded to 0.001, half to even.
    format!("{:.3}", 1.94 - y * s / c).parse().unwrap()
}

/// A case screw, head down.
pub fn bolt(x: f64, y: f64) -> M {
    screw(0., 0., 0.)
        .rotate(180., 0., 0.)
        .translate(x, y, head(y))
}

/// The post of a case screw and its nut. The slot of the nut opens toward +x before `turn`.
pub fn saddle(case: &Case, x: f64, y: f64, turn: f64) -> [M; 2] {
    let z = head(y);
    let (low, top) = (case.frame.floor(y) + 0.55, z - HEAD);
    let post = &cyl(0., 0., 3.12, low, top) ^ &block(-3.1, 2.3, -2.8, 2.8, low, top);
    let step = ACROSS / (2. * 3f64.sqrt());
    let mut slot = block(-step, 4., -ACROSS / 2., ACROSS / 2., z - 4.15, z - 2.50);
    slot.add(&nut(ACROSS, 1.65).hull().translate(0., 0., z - 4.15));
    let post = &post - &(&slot + &cyl(0., 0., 1., low - 1., top + 1.));
    let thread = nut(3.2, 1.30).translate(0., 0., z - 3.80);
    [post, thread].map(|q| q.rotate(0., 0., turn).translate(x, y, 0.))
}

/// A hole or ring drawn out by `play` to both sides in x.
pub(crate) fn along(q: M, play: f64) -> M {
    if play == 0. {
        return q;
    }
    M::batch_hull(&[q.translate(-play, 0., 0.), q.translate(play, 0., 0.)])
}

/// The guard round a screw head, which blocks oblique views through the key gaps. At the origin.
pub fn guard(height: f64, play: f64) -> M {
    along(cyl(0., 0., 2.835, 1.50, height), play)
}

/// Guard, pad, hole and counterbore of a case screw in the plate. `guard` is given at the origin, and `play`
/// draws the other shapes out in x.
pub fn boss(plate: &mut M, x: f64, y: f64, guard: Option<M>, play: f64) {
    let z = head(y);
    if let Some(guard) = guard {
        plate.add(&guard.translate(x, y, 0.));
    }
    if z - HEAD < -1.60 {
        plate.add(&along(cyl(x, y, 2.25, z - HEAD, -1.45), play));
    }
    let hole =
        &along(cyl(x, y, 1.815, z, 6.), play) + &along(cyl(x, y, 1.04, z - 1.40, z + 0.10), play);
    plate.cut(&hole);
    plate.cut(&along(cyl(x, y, 3.44, -3.80, z - HEAD), play));
}

/// Toe on the plate and matching rear ledge in the base.
pub fn hook(x: f64) -> [M; 2] {
    let rib = |points: &[[f64; 2]]| {
        let points: Vec<_> = [x - 2.5, x + 2.5]
            .iter()
            .flat_map(|&u| points.iter().map(move |&[y, z]| [u, y, z]))
            .collect();
        M::hull_pts(&points)
    };
    let mut toe = block(x - 2.5, x + 2.5, 89.05, 90.51, -5.58, -1.16);
    toe.add(&block(x - 2.5, x + 2.5, 89.05, 92.94, -5.58, -4.30));
    toe.add(&rib(&[[90.33, -3.48], [90.33, -4.44], [91.31, -4.44]]));
    let ledge = rib(&[
        [90.92, -1.96],
        [90.92, -3.04],
        [91.95, -3.775],
        [93.69, -3.775],
        [93.69, -1.96],
    ]);
    [toe, ledge]
}
