//! Simple model of the BOOT button under a board.
use crate::se::{BUTTON_SHAPE, Part};
use cad::{C, M, Shape as _, block, prism, rr, union};
use keyboard::cyl;

/// Air over the stem in a closed case. A board pressed down to its posts or a dropped keyboard takes less.
pub const AIR: f64 = 0.60;

/// Its metal cover with the leads, and its stem. `low` is the underside of the board.
pub fn solids(part: &Part, low: f64) -> [M; 2] {
    let [[wide, wall], [lid, step], [stem, high]] = BUTTON_SHAPE;
    let (x, y) = (part.pads[0].at[0].abs(), part.pads[0].at[1].abs());
    let turned = y > x;
    let (x, y) = (x.max(y), x.min(y));
    let w = wide / 2.;
    let mut cover = vec![
        prism(
            &C::from_simple_polygon(&rr(-w, w, -w, w, [0.9; 4])),
            -wall,
            0.,
        ),
        cyl(0., 0., lid / 2., -step, 0.),
    ];
    for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let end = a * (x + 0.25);
        cover.push(block(
            end.min(a * 2.),
            end.max(a * 2.),
            b * y - 0.25,
            b * y + 0.25,
            -0.30,
            0.,
        ));
    }
    [union(&cover), cyl(0., 0., stem / 2., -high, 0.)].map(|q| {
        q.rotate(0., 0., if turned { 90. } else { 0. })
            .translate(part.at[0], part.at[1], low)
            .light(0.03)
    })
}
