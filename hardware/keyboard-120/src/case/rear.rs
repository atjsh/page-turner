//! The wall behind the caps of the rear row. It stands on the base, closes the case under the lips and holds the deck
//! with a tooth between every two keys. The deck goes under the teeth first, then its front comes down.
use super::*;

/// Inner face of the wall from the outline of the keys, at the teeth, and the rear edge of the deck before it.
const WALL: f64 = caps::APRON + 1.;
const EDGE: f64 = WALL + 0.35;
/// Beside the caps it stands further back, in one plane from foot to top, so that no leg finds a step on its way.
pub(super) const BACK: f64 = caps::APRON + 0.675;
/// Under the skirts of the caps it has a shoulder outside, where the teeth bend it most.
const SHOULDER: f64 = RIM + 0.3;
/// The teeth reach this far over the deck.
const REACH: f64 = 0.9;
/// Front of a tooth, and air round it.
pub(super) const FRONT: f64 = D - EDGE - REACH;
const AIR: f64 = 0.35;
/// They press the deck down by this much, so that it still lies on the sheet with a tooth printed a little too high.
const PRESS: f64 = 0.05;
/// A tooth in a blank block ends this far from its sides.
const INSIDE: f64 = 4.5;
/// The narrowest tooth.
const LEAST: f64 = 1.5;
/// Under a blank block at the right end the wall ends square, this far from the outline and up to this height, below
/// the lip of the block. The tooth beside it bends the wall most at its end.
const SQUARE: f64 = 1.5;
const SQUARE_TOP: f64 = 2.5;
/// Room over wall and teeth in the blank blocks, for the way in.
const OVER: f64 = caps::NECK_TOP + 0.35;

/// The teeth, x from and to, in the free places between the guides of the rear row.
pub fn teeth(site: &Site) -> Vec<P> {
    let r = key::SLEEVE + key::ROOM;
    let rear = site.keys.iter().filter(|k| k.y > 4. * U);
    let mut taken: Vec<P> = rear
        .map(|k| match k.cover() {
            true => [k.start, k.start + k.span * U],
            false => [-r, r].map(|v| site.design.dome(k)[0] + v),
        })
        .collect();
    taken.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let free = taken.windows(2).map(|w| [w[0][1] + 0.1, w[1][0] - 0.1]);
    // A blank block has room for one in itself.
    let blank = site.keys.iter().filter(|k| k.y > 4. * U && k.cover());
    let inside = blank.map(|k| [k.start + INSIDE, k.start + k.span * U - INSIDE]);
    free.chain(inside).filter(|[a, b]| b - a >= LEAST).collect()
}

/// Wall and teeth, for the base.
pub fn wall(site: &Site) -> M {
    let (case, w) = (&site.case, site.case.width);
    let ring = |inset: f64, z: f64, top: f64, r: f64| shell::ring(case, inset, z, top, r);
    // Down to the lip of the base, without a groove before the outer wall.
    let wall = &(&ring(caps::APRON, -0.5, caps::NECK_TOP, 1.2)
        + &ring(caps::APRON - 0.4, -0.5, SHOULDER, 1.5))
        - &ring(WALL, -9., 9., 0.5);
    let wall = &(&wall ^ &block(-9., w + 9., D - WALL, 99., -9., 9.)) - &all_swept(site);
    let tooth = |[a, b]: P| {
        let side = [
            // The deck swings in under the slope, which also prints without a support.
            [FRONT, DECK + REACH - 0.35],
            [D - EDGE - 0.35, DECK - PRESS],
            [D - WALL + 0.3, DECK - PRESS],
            [D - WALL + 0.3, caps::NECK_TOP],
            [FRONT, caps::NECK_TOP],
        ];
        along_y(&side, -b, -a).rotate(0., 0., 90.)
    };
    let mut wall = &wall + &union(&teeth(site).into_iter().map(tooth).collect::<Vec<_>>());
    let blank = |k: &&Key| k.y > 4. * U && k.cover() && k.edges.contains('r');
    if site.keys.iter().any(|k| blank(&k)) {
        let end = |out: f64, top: f64| {
            let q = rr(
                w - SQUARE - 2.1,
                w - SQUARE + out.min(0.35),
                D - WALL,
                D - caps::APRON + out,
                [0.3; 4],
            );
            loft(&[(&q, -0.5), (&q, top)])
        };
        wall = &wall + &(&end(0., SQUARE_TOP) + &end(0.4, SHOULDER));
    }
    wall
}

/// The deck as the teeth press it, also a little beside its place.
pub fn pressed(site: &Site, deck: &M) -> M {
    let one = |[a, b]: P| {
        let (a, b) = (a - AIR, b + AIR);
        block(a, b, FRONT - AIR, D, DECK - PRESS, DECK + 0.01)
    };
    deck - &union(&teeth(site).into_iter().map(one).collect::<Vec<_>>())
}

/// Room for them, and for their way in, in the deck. The lips of the blank blocks stay.
pub fn room(site: &Site) -> M {
    let w = site.case.width;
    let wall = &shell::ring(&site.case, 1.28, -9., OVER, 1.7) ^ &block(0., w, D - EDGE, D, -9., 9.);
    // Nothing of the neck stays before it in a blank block.
    let neck = block(EDGE, w - EDGE, D - 3.75, D - EDGE + 0.1, DECK, OVER);
    let wall = &wall + &neck;
    let teeth = teeth(site).into_iter().map(|[a, b]| {
        let (a, b) = (a - AIR, b + AIR);
        block(a, b, FRONT - AIR, D, DECK, OVER)
    });
    &wall + &union(&teeth.collect::<Vec<_>>())
}
