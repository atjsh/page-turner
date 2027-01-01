//! USB-C socket HRO TYPE-C-31-M-12 flat under the board, with four legs through it.
use crate::P;

/// y of its mouth, where the sockets of the other keyboards end too.
pub const MOUTH: f64 = super::socket::MOUTH;
/// Axis of the port under the board.
pub const AXIS: f64 = 1.63;
/// The shell: half its width, its height and its depth from the mouth.
pub const SHELL: [f64; 3] = [4.47, 3.26, 7.35];
/// Its contacts end here, from the mouth.
pub const DEEP: f64 = 9.0;
/// Half the width of the tongue of the board that carries it.
pub const TONGUE: f64 = 5.95;
/// Slots for the legs: x from the middle, depth from the mouth, width and length.
pub const LEGS: [[f64; 4]; 4] = [
    [-4.32, 2.60, 0.6, 1.2],
    [4.32, 2.60, 0.6, 1.2],
    [-4.32, 6.78, 0.6, 1.7],
    [4.32, 6.78, 0.6, 1.7],
];
/// Holes for its pegs.
pub const PEGS: [P; 2] = [[-2.89, 6.25], [2.89, 6.25]];
pub const PEG: f64 = 0.65;
