//! The bought USB-C outlet, Adafruit 4396, in the case of the right half. Floor frame, its B face up.
use crate::case::PORT;
use cad::*;
use keyboard::Case;
use std::f64::consts::PI;

pub struct Breakout {
    pub shell: M,
    /// The board on both sides of the connector.
    pub wings: M,
    pub anchors: M,
    /// Solder and leads on the lands of the four wires.
    pub lands: M,
}

pub fn breakout(case: &Case) -> Breakout {
    let (x, f) = (PORT, case.frame.rear());
    let bx = |a, b, c, d, z, top| block(x + a, x + b, f - d, f - c, z, top);
    // Full-height shoulder to 10.25, shaped rear tails and anchors beyond.
    let (w, h, r) = (9.0, 3.20, 1.35);
    let mut points = vec![];
    for (u, v) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        for (s, c) in (0..25).map(|j| (j as f64 * PI / 48.).sin_cos()) {
            let (y, z) = (u * (w / 2. - r + r * c), v * (h / 2. - r + r * s));
            points.extend([0., 10.25].map(|d| [x + y, f - d, keyboard::PORT_Z + z]));
        }
    }
    let shell = M::hull_pts(&points);
    let wings = &bx(-7.8, 7.8, 2.0, 17.0, 3.525, 5.125) - &bx(-5.1, 5.1, 1.9, 11.5, 3.0, 5.6);
    let metal = &(&bx(-3.50, 3.50, 10.25, 12.40, 2.95, 5.70)
        + &bx(-5.26, -3.50, 8.50, 12.85, 2.95, 5.70))
        + &bx(3.50, 5.26, 8.50, 12.85, 2.95, 5.70);
    let anchors = &metal - &shell;
    // Leads tack to inner ends of lands: A5 and V below, B5 and G above.
    // Stay inside x 16.62 at G to leave the stop clear.
    let lands = [
        [-1.0, -0.22, 2.83, 3.525],
        [-3.0, -1.4, 2.83, 3.525],
        [0.38, 1.28, 5.125, 5.55],
        [4.77, 5.77, 5.125, 5.55],
    ]
    .map(|[a, b, z, top]| bx(a, b, 15.12, 17.0, z, top));
    Breakout {
        wings: &wings - &anchors,
        lands: union(&lands),
        shell,
        anchors,
    }
}
