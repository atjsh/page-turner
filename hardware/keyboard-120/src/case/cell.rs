//! The bay of a coin cell in base and deck: the holder of the Air keyboards on its back, the door with its screw at
//! the outer front corner.
use super::*;
use keyboard::{bay, cyl, fasteners};

/// Middle of the cells in y, between the neck and the guides of the row behind.
pub const YC: f64 = 13.0;
/// The same in `keyboard::bay`.
pub const AIR_Y: f64 = 13.30;
/// Height of the door nut.
pub const DOOR_NUT: f64 = bay::DOOR_NUT - 0.4;

pub struct Bay {
    pub door: M,
    pub opening: M,
    /// Room for the holder in the deck, the same up to the caps, and the shell that covers it where no block stands.
    pub room: M,
    pub over: M,
    pub hood: M,
    /// What a cap over it must leave free when it is pressed.
    pub clear: M,
    /// What the deck gets for the nut, and what is cut from it.
    pub post: M,
    pub slot: M,
    pub ledge: M,
    pub bought: [(&'static str, M); 4],
    /// Place of the door screw.
    pub screw: P,
}

/// Two x beside `x`, `a` and `b` towards the side `s`, in order.
fn away(x: f64, s: f64, a: f64, b: f64) -> [f64; 2] {
    let (p, q) = (x + s * a, x + s * b);
    [p.min(q), p.max(q)]
}

pub fn bay(case: &Case, x: f64, s: f64) -> Bay {
    let low = |q: &M| case.frame.low(q);
    // From the holder of Air, which lies the other way up.
    let over = |q: M| {
        let q = q.translate(-x, -AIR_Y, 0.).rotate(180., 0., 0.);
        let q = if s > 0. { q.rotate(0., 0., 180.) } else { q };
        q.translate(x, YC, 6.86)
    };
    // A block from `a` to `b` towards the positive tab.
    let beside = |[a, b]: P, [y, y2]: P, [z, top]: P| {
        let [a, b] = away(x, -s, a, b);
        block(a, b, y, y2, z, top)
    };
    let mid = |half: f64| [YC - half, YC + half];
    let (sx, sy) = (x + s * 10.15, 5.2);
    let coin = over(cyl(x, AIR_Y, 10., 1.15, 4.35));
    let holder = &over(bay::holder(x, 5.5)) - &over(cyl(x, AIR_Y, 10.15, 1.15, 7.));
    // The outline of the holder, `grow` larger.
    let round = |grow: f64, z: f64, top: f64| {
        let h = [z, top];
        let body = beside([-11.5 - grow, 13.3 + grow], mid(8.1 + grow), h);
        union(&[
            &cyl(x, YC, 11.5 + grow, z, top) ^ &body,
            &body ^ &beside([0., 13.3 + grow], [-9., 99.], h),
            beside([9., 14.6 + grow], mid(1.8 + grow), h),
            beside([-12.3 - grow, -9.], mid(1.4 + grow), h),
        ])
    };
    // The cell reaches out of its holder in front and behind.
    let disc = |grow: f64, top: f64| cyl(x, YC, 10. + grow, 1.2, top);
    let room = union(&[
        round(0.35, 1.2, 7.25),
        disc(0.30, 5.95),
        beside([9., 15.2], mid(2.15), [1.2, 7.25]),
    ]);
    let room = &room - &beside([-99., -12.3 - 0.12], [-9., 99.], [0., 20.]);
    // Beside the body of the holder it has no roof, so that the skirts of the caps stay whole.
    let body = beside([-11.35, 11.75], [3.7, 18.6], [0., 20.]);
    let tab = beside([11.75, 16.6], [3.7, 18.6], [0., 7.0]);
    let hood = &round(1.2, 3., 8.05) + &beside([9., 16.], mid(3.), [3., 8.05]);
    let hood = &hood ^ &(&body + &tab);
    let near = &beside([-11.75, 12.15], [2.7, 18.9], [0., 20.])
        + &beside([12.3, 16.6], [2.7, 18.9], [0., 7.35]);
    let clear = &(&round(1.7, 1.2, 8.05 + 0.4) ^ &near)
        + &union(&[
            round(0.6, 1.2, 7.25),
            disc(1.6, 6.9),
            beside([-12., 14.], [YC, 23.4], [1.2, 7.25]),
            // Up to the inner face of the sleeve of the key beside it, so that no film of its wall stays.
            beside([15., 16.45], mid(3.5), [3., 7.35]),
        ]);

    let pad = |g: f64, z: f64, top: f64| {
        &prism(&rect(23.2 + 2. * g, 21.8 + 2. * g, x, 13.1, 1.3), z, top)
            + &cyl(sx, sy, 3.0 + g, z, top)
    };
    let mut door = pad(0., 0., 1.0);
    door.add(&cyl(sx, sy, 3.0, 0., 2.6));
    door.add(&cyl(x, YC, 8.7, 0.5, 1.5));
    for a in [x - 7., x + 7.] {
        door.add(&block(a - 2., a + 2., 22.6, 26.0, 1.25, 2.25));
        door.add(&block(a - 2., a + 2., 22.6, 23.9, 0.5, 2.25));
    }
    door.cut(&(&cyl(sx, sy, 2.0, -1., bay::DOOR_HEAD) + &cyl(sx, sy, 1.04, -1., 9.)));
    // Beside the holder the seat of the screw is flat.
    door.cut(&round(0.15, 1.05, 9.));
    let opening = &pad(0.35, -1., 1.25) + &cyl(sx, sy, 3.35, -1., 3.);

    let nut = DOOR_NUT;
    let post = cyl(sx, sy, 2.9, 2.85, nut + 2.9);
    let way = |a: f64, z: f64, top: f64| {
        let [a, b] = away(sx, -s, a, 5.);
        block(a, b, sy - 1.78, sy + 1.78, z, top)
    };
    // Beside the post no film stays under the slot.
    let slot = &(&way(-1.78, nut, nut + 1.6) + &cyl(sx, sy, 0.95, 0., 9.))
        + &way(2.3, nut - 1.2, nut + 0.1);
    // Two stops beside the shelf of the holder.
    let ledge = [7.3, 17.3].map(|y| beside([13.4, 14.5], [y, y + 2.], [0.4, 2.6]));
    let thread = fasteners::nut(3.2, 1.3).translate(sx, sy, nut);
    Bay {
        door: low(&door),
        opening: low(&opening),
        room: low(&room),
        over: low(&(&round(0.35, 5.5, 20.) + &disc(0.30, 20.))),
        hood: low(&hood),
        clear: low(&clear),
        post: low(&post),
        slot: low(&slot),
        ledge: low(&union(&ledge)),
        screw: [sx, sy],
        bought: [
            ("holder", low(&holder)),
            ("cell", low(&coin)),
            ("door screw", low(&fasteners::screw(sx, sy, bay::DOOR_HEAD))),
            ("door nut", low(&thread)),
        ],
    }
}
