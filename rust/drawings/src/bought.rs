//! Figures of bought parts that the model does not hold, each from its maker or its standard.

/// USB Type-C Compliance Document 2.1b, table B-1: the largest housing of a plug, and its metal shell from the side.
pub const PLUG_WIDE: f64 = 12.35;
pub const PLUG_HIGH: f64 = 6.5;
pub const SHELL_HIGH: f64 = 2.4;
pub const SHELL_LONG: f64 = 6.65;
/// Maximum housing diameter of the four-pole cable between the halves.
pub const LINK_PLUG: f64 = 10.;
/// What holds a keycap: four holes for the stem of a switch, a cross in a post, or a sleeve round a guide of the case.
#[derive(Clone, Copy, PartialEq)]
pub enum Mount {
    Holes,
    Cross,
    Guide,
}
/// A key switch: the way of a key, and the mount of its keycap.
#[derive(Clone, Copy)]
pub struct Switch {
    pub travel: f64,
    pub mount: Mount,
}
/// Kailh Islet.
pub const ISLET: Switch = Switch {
    travel: 2.8,
    mount: Mount::Holes,
};
/// Wingtree Bubble.
pub const BUBBLE: Switch = Switch {
    travel: 3.8,
    mount: Mount::Cross,
};
/// A rubber dome under a cap that slides on a guide. The legs of the cap end its way on the sheet.
pub const DOME: Switch = Switch {
    travel: 3.2,
    mount: Mount::Guide,
};
/// Seeed XIAO: its antenna, from the corner of the board at the lower left, with the port to the rear.
pub const ANTENNA: [[f64; 2]; 2] = [[5.47, 0.27], [8.67, 1.87]];
/// The way of the lever of the power switch.
pub const SWITCH: f64 = 1.5;
