//! Round jack of 3.5 mm for the cable between the halves, flat under the board: XKB PJ-3585-SMT.
/// Its body under the board: width, height, depth behind the nose.
pub const BODY: [f64; 3] = [6.3, 3.7, 12.1];
/// The middle of the body beside the axis, seen from above.
pub const SIDE: f64 = -0.2;
/// The nose: diameter and length. It passes a plain rear wall by 0.62, for a plug with a flush grip.
pub const NOSE: [f64; 2] = [5.0, 1.9];
/// Axis under the board.
pub const AXIS: f64 = 1.85;
/// y of its mouth.
pub const MOUTH: f64 = 95.09;
