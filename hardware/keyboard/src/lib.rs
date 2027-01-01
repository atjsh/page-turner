//! What the cases of the keyboards share. Millimetres. The key frame has its origin at the front left
//! pitch corner, y to the USB ports and z normal to the keys. The floor frame is level, z = 1 is the top
//! of the floor. Sizes of one product are arguments.
pub mod bay;
pub mod board;
pub mod covers;
pub mod fasteners;
pub mod guide;
pub mod keys;
pub mod leads;
pub mod moves;
pub mod prints;
pub mod seats;
pub mod shell;
pub mod web;
pub mod xiao;
use cad::*;
use glam::{DVec3, dvec3};
use std::f64::consts::PI;

pub const U: f64 = switch::PITCH;
/// Depth of the case.
pub const D: f64 = 95.25;
/// Rear end of the outside of the case.
pub const Y: f64 = 94.525;
/// Height of the middle of the USB port and of the power knob over the floor frame.
pub const PORT_Z: f64 = 4.325;

/// Where the keys lie in the case. They slope three degrees, the floor and the rear openings are level.
#[derive(Clone, Copy)]
pub struct Frame {
    /// From the switch plane at the front down to the floor frame. Sets the height of the case.
    pub depth: f64,
    /// Depth of the place for a magnet ring in the bottom. The base is thicker by the same amount.
    pub pocket: f64,
}

/// Cosine and sine of the slope.
pub fn slope() -> (f64, f64) {
    let a = PI / 60.;
    (a.cos(), a.sin())
}

impl Frame {
    /// Height of the floor in the key frame.
    pub fn floor(&self, y: f64) -> f64 {
        -self.depth - (y + 1.2) * (PI / 60.).tan()
    }
    /// Height of the floor frame's origin.
    pub fn height(&self) -> f64 {
        -self.floor(0.) * slope().0
    }
    /// y of the outside of the rear wall in the floor frame.
    pub fn rear(&self) -> f64 {
        let (c, s) = slope();
        Y / c + (self.height() - PORT_Z) * s / c
    }
    /// Key frame to floor frame.
    pub fn to_floor(&self, q: &M) -> M {
        q.rotate(3., 0., 0.).translate(0., 0., self.height())
    }
    /// A point of the key frame in the floor frame.
    pub fn level(&self, p: DVec3) -> DVec3 {
        let (c, s) = slope();
        dvec3(p.x, p.y * c - p.z * s, p.y * s + p.z * c + self.height())
    }
    #[allow(clippy::wrong_self_convention)] // takes a solid from the floor frame
    pub fn from_floor(&self, q: &M) -> M {
        q.translate(0., 0., -self.height()).rotate(-3., 0., 0.)
    }
    /// Key frame to desk frame, z = 0 is the desk.
    pub fn world(&self, q: &M) -> M {
        self.to_floor(q).translate(0., 0., self.pocket)
    }
    /// Desk frame to key frame.
    pub fn local(&self, q: &M) -> M {
        self.from_floor(&q.translate(0., 0., -self.pocket))
    }
    /// Moves a shape of the key frame straight down to the desk.
    pub fn lower(&self, q: &M, by: f64) -> M {
        let (c, s) = slope();
        q.translate(0., -by * s, -by * c)
    }
    /// Places a shape drawn flat on the floor: it keeps its plan and is turned with the keys.
    pub fn low(&self, q: &M) -> M {
        let (c, s) = slope();
        self.from_floor(&q.translate(0., self.height() * s / c, 0.))
    }
    /// An opening of rounded section through the rear wall, level, from `from` to `to` beyond its outside.
    pub fn axis(&self, x: f64, width: f64, height: f64, from: f64, to: f64, radius: f64) -> M {
        let f = self.rear();
        let section = rr(
            x - width / 2.,
            x + width / 2.,
            -height / 2.,
            height / 2.,
            [radius; 4],
        );
        let points: Vec<_> = section
            .iter()
            .flat_map(|&[i, z]| [f + from, f + to].map(|j| [i, j, z + PORT_Z]))
            .collect();
        self.from_floor(&M::hull_pts(&points))
    }
}

pub struct Case {
    pub frame: Frame,
    pub width: f64,
}

/// A cylinder of 32 sides and radius r.
pub fn cyl(x: f64, y: f64, r: f64, z: f64, top: f64) -> M {
    M::cylinder(top - z, r, r, 32, false).translate(x, y, z)
}
/// Turns a point by quarter turns, counterclockwise.
pub fn rot(point: [f64; 2], turn: i32) -> [f64; 2] {
    let [mut x, mut y] = point;
    for _ in 0..turn.rem_euclid(360) / 90 {
        (x, y) = (-y, x);
    }
    [x, y]
}
