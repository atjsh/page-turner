//! Plug seats in the key frame. The bevel runs out before the ordinary rear wall.
use cad::{M, port};
pub const USB_FACE: f64 = 94.21;
pub const JACK_FACE: f64 = 93.78;

pub fn usb(x: f64, z: f64, face: f64) -> M {
    let inner = port(x, z, 17.4, 10.0, face, face + 0.01, 1.3);
    let outer = port(x, z, 20.4, 13.0, 94.54, 95., 2.8);
    (&inner + &outer).hull()
}

pub fn jack(x: f64, z: f64, face: f64) -> M {
    M::cylinder(94.55 - face, 5.8, 6.8, 96, false)
        .rotate(-90., 0., 0.)
        .translate(x, face, z)
}
