//! Low profile keycaps for the Kailh Islet switch. `SHAPES` is every shape that exists, a product
//! picks its caps by name. A cap is centred on itself in the switch plane, millimetres.
pub mod check;
pub mod fit;
mod lips;
mod shape;
use anyhow::{Context, Result};
use cad::M;
use std::path::{Path, PathBuf};

pub use lips::lips;
pub use shape::{build, dots};

/// Pitch of one unit.
pub const U: f64 = cad::switch::PITCH;
pub const SKIRT: f64 = 4.30;
/// The face that bears on the switch.
pub const SEAT: f64 = 8.62;
/// Only the switch grip varies. The neck and the sockets of the stabilisers keep their slots.
pub const SLOTS: [(&str, f64); 3] = [("", 1.20), ("-tight", 1.10), ("-wide", 1.30)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Top {
    Dish,
    /// A dish with a ridge to feel for.
    Bar,
    Flat,
}

/// One printed blank.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub name: &'static str,
    /// Width in units.
    pub units: f64,
    /// Sides where the skirt hangs lower, of "bflr" (back, front, left, right) seen from above.
    pub edges: &'static str,
    /// The switch from the middle of the cap.
    pub dx: f64,
    pub dy: f64,
    pub top: Top,
    /// Stems of the stabiliser from the middle of the cap.
    pub stems: Option<[f64; 2]>,
    /// Dots under the cap that tell shapes of one width apart: x from the middle and their number.
    pub marks: Option<(f64, usize)>,
}

#[rustfmt::skip]
pub const SHAPES: [Shape; 14] = {
    use Top::{Bar, Dish, Flat};
    #[allow(clippy::too_many_arguments)]
    const fn s(name: &'static str, units: f64, edges: &'static str, dx: f64, dy: f64, top: Top,
               stems: Option<[f64; 2]>, marks: Option<(f64, usize)>) -> Shape {
        Shape { name, units, edges, dx, dy, top, stems, marks }
    }
    [
        s("1u-corner-left",  1.,   "bl", 1.325,     -1.325, Dish, None, Some((-3.88, 1))),
        s("1u",              1.,   "b",  0.,        -1.19,  Dish, None, None),
        s("1.5u-side",       1.5,  "l",  0.,        0.,     Dish, None, None),
        s("1.75u-side",      1.75, "l",  4.00125,   0.,     Dish, None, Some((-5.70, 1))),
        s("1u-bar",          1.,   "f",  0.,        1.19,   Bar,  None, None),
        s("2.25u",           2.25, "l",  0.,        0.5,    Dish, Some([-12., 12.]), None),
        s("1u-right",        1.,   "r",  -1.325,    0.5,    Dish, None, Some((3.88, 3))),
        s("1.5u-front",      1.5,  "f",  0.,        1.19,   Dish, None, Some((-8.50, 1))),
        s("3.25u",           3.25, "fr", 11.29375,  1.325,  Flat, Some([-0.77625, 23.22375]), None),
        s("1u-corner-right", 1.,   "br", -1.325,    -1.325, Dish, None, Some((3.88, 2))),
        s("1u-left",         1.,   "l",  1.325,     1.19,   Dish, None, Some((-3.88, 4))),
        s("1.75u",           1.75, "",   -4.01875,  0.55,   Dish, None, Some((7.70, 2))),
        s("4.75u",           4.75, "fl", -11.24375, 1.325,  Flat, Some([-37.49375, 38.50625]), None),
        s("7u",              7.,   "f",  0.,        1.325,  Flat, Some([-38., 38.]), None),
    ]
};

impl Shape {
    pub fn half(&self) -> f64 {
        self.units * U / 2. - 0.525
    }
    /// After half a turn in the plane. Dish and switch seat look the same.
    pub fn turned(self) -> Shape {
        let edges = match self.edges {
            "b" => "f",
            "f" => "b",
            "l" => "r",
            "r" => "l",
            "bl" => "fr",
            "fr" => "bl",
            "br" => "fl",
            "fl" => "br",
            same => same,
        };
        Shape {
            edges,
            dx: -self.dx,
            dy: -self.dy,
            stems: self.stems.map(|[a, b]| [-b, -a]),
            ..self
        }
    }
    /// The shape as it lies on a keyboard.
    pub fn placed(self, turned: bool) -> Shape {
        if turned { self.turned() } else { self }
    }
}

pub fn shape(name: &str) -> Result<Shape> {
    let found = SHAPES.iter().find(|s| s.name == name);
    found.copied().with_context(|| format!("No cap {name}"))
}

/// Degrees about z from the printed blank to the installed cap.
pub fn turn(turned: bool) -> f64 {
    if turned { 180. } else { 0. }
}
fn turned_by(q: M, turned: bool) -> M {
    q.rotate(0., 0., turn(turned))
}

/// The cap as it lies on a keyboard, with its marks.
pub fn cap(name: &str, turned: bool) -> Result<M> {
    Ok(turned_by(build(&shape(name)?, SLOTS[0].1), turned))
}
/// The cap with fewer triangles, for drawing.
pub fn light(name: &str, turned: bool) -> Result<M> {
    Ok(turned_by(light_blank(&shape(name)?), turned))
}
pub fn light_blank(k: &Shape) -> M {
    build(k, SLOTS[0].1).simplify(0.10)
}
/// The dots alone, where `cap` has them. Empty for a cap without.
pub fn marks(name: &str, turned: bool) -> Result<M> {
    Ok(turned_by(dots(&shape(name)?), turned))
}

/// Where the print files are.
pub fn stl_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("stl")
}
pub fn stl(name: &str, slot: &str) -> PathBuf {
    let dir = stl_dir();
    dir.join(format!("cap-{name}{slot}.stl"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table() {
        let names: std::collections::BTreeSet<_> = SHAPES.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), SHAPES.len());
        for k in SHAPES {
            let back = k.turned().turned();
            assert_eq!((back.edges, back.dx, back.dy), (k.edges, k.dx, k.dy));
            assert_eq!(back.stems, k.stems);
            assert_eq!(k.marks.is_some(), !dots(&k).is_empty(), "{}", k.name);
        }
    }
}
