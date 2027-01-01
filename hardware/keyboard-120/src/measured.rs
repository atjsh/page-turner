//! Sizes of the K120, each with its error, in millimetres. The rest follows from them.
pub struct Size {
    pub mm: f64,
    pub error: f64,
}
const fn size(mm: f64, error: f64) -> Size {
    Size { mm, error }
}
/// Free height of a dome over its sheet, and its travel until it is flat.
pub const DOME: Size = size(4.5, 0.3);
pub const TRAVEL: Size = size(3.0, 0.5);
/// Foot of a dome, its flat top and the dimple in it.
pub const FOOT: Size = size(9.9, 0.3);
pub const TOP: Size = size(5.3, 0.2);
pub const DIMPLE: Size = size(2.55, 0.15);
/// The ring of a cap that presses the dome.
pub const RING: Size = size(5.2, 0.1);
/// Thin pads at the corners of a dome, where the legs of a cap come down.
pub const PAD: Size = size(0.3, 0.1);
/// The rubber sheet, and the upper foil with its spacer.
pub const SHEET: Size = size(0.3, 0.1);
pub const FOIL: Size = size(0.2, 0.05);
/// A U of steel under a wide key: between the middles of its arms, and from the middle of its bar to their ends.
pub struct Wire {
    pub wide: Size,
    pub arm: Size,
    pub thick: Size,
}
/// Wires of a key of 2.25 units and of the Space bar, judged from photos. Case and caps follow when they are drawn again
/// with measured values: 28 to 32 and 61 to 71 wide, 1.0 to 1.4 thick. What a finished print takes is far less, see
/// `Wire::air`.
pub const WIRE_SHIFT: Wire = Wire {
    wide: size(31., 3.),
    arm: size(10.3, 1.),
    thick: size(1.2, 0.2),
};
pub const WIRE_SPACE: Wire = Wire {
    wide: size(66., 5.),
    arm: size(10.3, 1.),
    thick: size(1.2, 0.2),
};
/// The rubber sheet of the K120 in the frame of the plan, from photos: of the US unit within 0.5, of the Korean one
/// within 1 to 2. Holes: x, y, radius.
pub const HOLES: [[f64; 3]; 8] = [
    [35.0, 76.0, 2.3],
    [27.1, 58.5, 3.9],
    [105.3, 58.3, 3.9],
    [181.8, 58.3, 3.9],
    [258.4, 58.5, 3.9],
    [330.5, 58.4, 3.9],
    [392.4, 75.9, 2.3],
    [412.5, 58.9, 3.9],
];
/// Windows: x, x, y, y.
pub const WINDOWS: [[f64; 4]; 3] = [
    [43.9, 52.6, 55.9, 60.9],
    [213.0, 220.5, 94.8, 102.5],
    [389.8, 398.1, 56.2, 61.0],
];
/// The sheet consists of these blocks.
pub const BLOCKS: [[f64; 4]; 3] = [
    [0.5, 350.0, -1.7, 95.0],
    [12.3, 350.0, 90.0, 121.0],
    [349.0, 432.0, -1.5, 94.8],
];
/// Notches in its edge: round ones at the screws, x, y, radius, and a square one.
pub const ROUND: [[f64; 3]; 7] = [
    [104.2, 122.3, 5.7],
    [217.0, 122.5, 5.5],
    [329.1, 122.3, 5.7],
    [111.0, -5.8, 5.0],
    [216.5, -6.0, 5.0],
    [322.0, -5.7, 5.5],
    [425.0, -4.6, 5.4],
];
pub const NOTCH: [f64; 4] = [342.3, 363.2, -9.0, 2.8];
