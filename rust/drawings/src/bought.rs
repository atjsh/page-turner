//! Figures of bought parts that the model does not hold, each from its maker or its standard.

/// USB Type-C Compliance Document 2.1b, table B-1: the largest housing of a plug, and its metal shell from the side.
pub const PLUG_WIDE: f64 = 12.35;
pub const PLUG_HIGH: f64 = 6.5;
pub const SHELL_HIGH: f64 = 2.4;
pub const SHELL_LONG: f64 = 6.65;
/// A key switch: the way of a key, and whether the stem of a keycap has a cross for it instead of four holes.
#[derive(Clone, Copy)]
pub struct Switch {
    pub travel: f64,
    pub cross: bool,
}
/// Kailh Islet.
pub const ISLET: Switch = Switch {
    travel: 2.8,
    cross: false,
};
/// Wingtree Bubble.
pub const BUBBLE: Switch = Switch {
    travel: 3.8,
    cross: true,
};
/// Seeed XIAO: its antenna, from the corner of the board at the lower left, with the port to the rear.
pub const ANTENNA: [[f64; 2]; 2] = [[5.47, 0.27], [8.67, 1.87]];
/// The way of the lever of the power switch.
pub const SWITCH: f64 = 1.5;
