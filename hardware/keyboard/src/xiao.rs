//! The Seeed XIAO nRF52840 in a case, shield up, its board aligned to the level port, and what holds it.
//! `x` is the middle of the port.
use crate::*;

/// The controller as the case sees it: `inshell` of its port, `inboard` and `inshield`.
pub fn xiao(case: &Case, x: f64) -> Parts {
    let f = case.frame.rear();
    let outline = rr(x - 8.89, x + 8.89, f - 22.475, f - 1.525, [1.905; 4]);
    let board = loft(&[(&outline, 1.12), (&outline, 2.72)]);
    let shield = block(x - 6.3, x + 6.3, f - 19.06, f - 8.46, 2.72, 4.72);
    [
        ("inshell", case.frame.axis(x, 9.0, 3.21, -7.365, 0.0, 1.425)),
        ("inboard", case.frame.from_floor(&board)),
        ("inshield", case.frame.from_floor(&shield)),
    ]
    .map(|(name, q)| (name.to_owned(), q))
    .into()
}

/// What one long side of the module gets.
#[derive(Clone, Copy)]
pub struct Side {
    /// The stop behind the shield that the module rotates under, else a short one.
    pub full: bool,
    /// A foot outside the module on the floor.
    pub outer: bool,
    /// Another place for the stop at the rear end: x from, x to, y from, y to, x from the port and y from the
    /// rear wall.
    pub rear: Option<[f64; 4]>,
}

/// Feet on the floor of the base and stops that hang from the plate. `sides` are left and right of the port.
pub fn seat(case: &Case, x: f64, sides: [Side; 2]) -> [M; 2] {
    let f = case.frame.rear();
    let bx = |[a, b]: [f64; 2], c: f64, d: f64, h: f64, k: f64| {
        case.frame
            .from_floor(&block(x + a, x + b, f + c, f + d, h, k))
    };
    let down = |u: [f64; 2], c: f64, d: f64, h: f64| {
        &bx(u, c, d, h, 11.0) ^ &block(x - 10., x + 10., 68., 95., -10., -0.42)
    };
    let (mut feet, mut outer, mut stops) = (vec![], vec![], vec![]);
    for (s, side) in [-1., 1.].into_iter().zip(sides) {
        let ab = |u: f64, v: f64| {
            let (u, v): (f64, f64) = (u * s, v * s);
            [u.min(v), u.max(v)]
        };
        feet.push(bx(ab(2.10, 3.20), -7.1, -2.6, 0.45, 1.12));
        feet.push(bx(ab(4.6, 6.0), -21.58, -17.58, 0.45, 1.12));
        if side.outer {
            outer.push(bx(ab(9.24, 10.36), -17., -7., 0.4, 2.6));
        }
        stops.push(match side.rear {
            Some([a, b, c, d]) => down([a, b], c, d, 1.42),
            None => down(ab(5.10, 6.50), -24.05, -22.82, 1.42),
        });
        if side.full {
            let u = ab(5.12, 6.38);
            // Step the foot behind the shield during rotation about the rear.
            stops.push(down(u, -7.93, -6.86, 4.90));
            stops.push(bx(u, -7.93, -4.95, 4.90, 5.91));
            stops.push(bx(u, -6.02, -4.95, 3.06, 4.96));
        } else {
            stops.push(down(ab(6.10, 7.33), -3.80, -2.50, 3.06));
        }
    }
    feet.append(&mut outer);
    [union(&feet), union(&stops)]
}
