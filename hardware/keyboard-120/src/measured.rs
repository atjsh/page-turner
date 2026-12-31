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
/// Wires of a key of 2.25 units and of the Space bar. Case and caps take 28 to 32 and 61 to 71 wide, arms of 9.9 to
/// 10.9, and 1.0 to 1.4 thick.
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
/// Holes of sheet and foil beside the domes: x, y, radius.
pub const HOLES: [[f64; 3]; 8] = [
    [26., 57.2, 3.75],
    [105., 57.2, 3.75],
    [181., 57.2, 3.75],
    [257., 57.2, 3.75],
    [330., 57.2, 3.75],
    [392., 75., 4.5],
    [393., 58., 6.],
    [413., 58., 4.5],
];
