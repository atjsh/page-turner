//! Kailh Choc V1 stabiliser, a bought part, from the maker's drawings BSPG1350-WD002 (stem),
//! -WD003 (housing) and BWPG1350-07002 and -07003 (wires of 76.00 and 24.00).
//! It is pushed into the plate from below until the flange meets a 1.20 lid. The wire lies
//! between lid and housing.
use crate::*;

/// The stems stand this far behind the switch, so that the wire clears its catch.
pub const BEHIND: f64 = 0.50;

fn placed(q: M, y: f64, rear: bool) -> M {
    let q = if rear { q } else { q.mirror([0., 1., 0.]) };
    q.translate(0., y, 0.)
}

/// Housings, stems and wire of a wide key with its stems at `at`. `y` is the line of the switch,
/// `rear` puts the wire behind it, `plate` is the height of the top of the plate.
pub fn stab(at: [f64; 2], y: f64, rear: bool, plate: f64) -> [M; 3] {
    let (c, top) = (BEHIND + 0.45, plate + 0.80);
    let (axis_y, axis_z) = (c + 7.31, top - 2.47);
    let pin = top + 5.0;
    let (mut housings, mut crosses, mut wire) = (vec![], vec![], vec![]);
    for x in at {
        let mut body = &block(x - 3.15, x + 3.15, c - 3.30, c + 3.30, top - 3., top)
            + &block(x - 3.65, x + 3.65, c - 3.80, c + 3.80, top - 3., top - 2.);
        body.cut(&block(
            x - 2.25,
            x + 2.25,
            c - 2.40,
            c + 2.40,
            top - 4.,
            top + 1.,
        ));
        for s in [-1., 1.] {
            let (a, b) = (x + s * 3.0, x + s * 3.35);
            body.add(&block(
                a.min(b),
                a.max(b),
                c - 0.75,
                c + 0.75,
                top - 0.75,
                top - 0.15,
            ));
        }
        let mut tongue = block(x - 1.6, x + 1.6, c + 3.2, c + 6.76, top - 3., top);
        tongue.add(&block(
            x - 1.6,
            x + 1.6,
            c + 5.29,
            c + 8.32,
            top - 4.3,
            top - 1.9,
        ));
        tongue.add(&block(
            x - 1.6,
            x + 1.6,
            c + 7.8,
            c + 9.01,
            top - 3.,
            top - 1.9,
        ));
        tongue.cut(&block(x - 3., x + 3., c + 6.76, c + 7.86, top - 2.45, top));
        tongue.cut(&block(
            x - 0.8,
            x + 0.8,
            c + 3.,
            c + 7.3,
            top - 2.4,
            top + 1.,
        ));
        tongue.cut(
            &M::cylinder(9., 0.55, 0.55, 24, true)
                .rotate(0., 90., 0.)
                .translate(x, axis_y, top - 2.45),
        );
        housings.push(&body + &tongue);
        let mut slider = block(x - 2., x + 2., c - 2.15, c + 2.15, pin - 6.7, pin - 2.2);
        slider.cut(&block(
            x - 0.7,
            x + 0.7,
            c - 3.,
            c + 3.,
            pin - 5.4,
            pin - 2.6,
        ));
        slider.add(&block(
            x - 2.1,
            x + 2.1,
            BEHIND - 0.5,
            BEHIND + 0.5,
            pin - 2.2,
            pin,
        ));
        crosses.push(&slider + &block(x - 0.5, x + 0.5, BEHIND - 2., BEHIND + 2., pin - 2.2, pin));
        let angle = (pin - 3.73 - axis_z).atan2(axis_y - BEHIND).to_degrees();
        let leg = M::cylinder(9.5, 0.5, 0.5, 24, false).rotate(90. - angle, 0., 0.);
        wire.push(leg.translate(x, axis_y, axis_z));
    }
    let bar = M::cylinder(at[1] - at[0] + 1., 0.5, 0.5, 24, false);
    wire.push(
        bar.rotate(0., 90., 0.)
            .translate(at[0] - 0.5, axis_y, axis_z),
    );
    [housings, crosses, wire].map(|q| placed(union(&q), y, rear))
}
