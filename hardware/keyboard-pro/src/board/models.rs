//! Simple 3D models of the parts under the board, in mm with the underside of the board at z 0.
use super::{
    MODULE,
    foot::{self, wires},
};
use crate::{Module, P};
use glam::{DVec3, dvec3};
use std::f64::consts::TAU;

type Color = [f64; 3];
const METAL: Color = [0.75, 0.75, 0.73];
const DARK: Color = [0.08, 0.08, 0.09];
const BOARD: Color = [0.05, 0.05, 0.06];

/// The case is level under a board that rises to the rear.
const LEAN: f64 = 0.0524;
/// Underside of the board over the desk, at y 0.
const UNDER: f64 = 3.2;

struct Vrml(String);
impl Vrml {
    fn solid(&mut self, [r, g, b]: Color, points: &[[f64; 3]], faces: &[Vec<usize>]) {
        let point = |p: &[f64; 3]| {
            let [x, y, z] = p.map(|v| v / 2.54);
            format!("{x:.4} {y:.4} {z:.4}, ")
        };
        let face = |f: &Vec<usize>| {
            let f: String = f.iter().map(|i| format!("{i}, ")).collect();
            f + "-1, "
        };
        let p: String = points.iter().map(point).collect();
        let f: String = faces.iter().map(face).collect();
        self.0 += &format!(
            "Shape {{ appearance Appearance {{ material Material {{ diffuseColor {r} {g} {b} }} }} geometry IndexedFaceSet {{ solid FALSE coord Coordinate {{ point [ {p}] }} coordIndex [ {f}] }} }}\n"
        );
    }
    /// x, x, y, y, z, z; `place` moves its corners.
    fn block(
        &mut self,
        c: Color,
        [a, b, d, e, z, t]: [f64; 6],
        place: impl Fn([f64; 3]) -> [f64; 3],
    ) {
        let ring = |h: f64| [[a, d], [b, d], [b, e], [a, e]].map(|[x, y]| place([x, y, h]));
        let p = [ring(z), ring(t)].concat();
        let f = [
            [3, 2, 1, 0],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ];
        self.solid(c, &p, &f.map(|f| f.to_vec()));
    }
    /// A round bar upwards.
    fn bar(&mut self, c: Color, [x, y, z]: [f64; 3], length: f64, r: f64) {
        let k = 24;
        let ring = |l: f64| {
            (0..k).map(move |i| {
                let (s, c) = (TAU * i as f64 / k as f64).sin_cos();
                [x + r * c, y + r * s, z + l]
            })
        };
        let p: Vec<_> = ring(0.).chain(ring(length)).collect();
        let side = |i| vec![i, (i + 1) % k, (i + 1) % k + k, i + k];
        let mut f: Vec<Vec<usize>> = (0..k).map(side).collect();
        f.push((0..k).collect());
        f.push((k..2 * k).collect());
        self.solid(c, &p, &f);
    }
    /// A thread through the points, `r` thick from its middle.
    fn thread(&mut self, c: Color, at: &[DVec3], r: f64) {
        let k = 8;
        let mut p = vec![];
        for (i, q) in at.iter().enumerate() {
            let d = (at[(i + 1).min(at.len() - 1)] - at[i.saturating_sub(1)]).normalize();
            // Two directions across the thread.
            let u = if d.z.abs() < 0.9 {
                dvec3(d.y, -d.x, 0.)
            } else {
                dvec3(0., d.z, -d.y)
            };
            let u = u.normalize();
            let v = d.cross(u);
            for j in 0..k {
                let (s, c) = (TAU * j as f64 / k as f64).sin_cos();
                p.push((*q + r * (c * u + s * v)).to_array());
            }
        }
        let side = |i: usize, j: usize| {
            let next = (j + 1) % k;
            vec![i * k + j, i * k + next, (i + 1) * k + next, (i + 1) * k + j]
        };
        let f = (0..at.len() - 1).flat_map(|i| (0..k).map(move |j| side(i, j)));
        self.solid(c, &p, &f.collect::<Vec<_>>());
    }
}

/// The XIAO on the floor of the case with its wires to the board.
fn xiao(v: &mut Vrml, module: &Module) {
    // Its upper side is 2.72 over the desk.
    let top = -(UNDER + LEAN * MODULE - 2.72);
    let place = |[x, y, z]: [f64; 3]| [x, y, top + z - LEAN * y];
    v.block(BOARD, [-8.89, 8.89, -10.48, 10.48, -1.25, 0.], place);
    v.block(METAL, [-6.3, 6.3, -7.06, 3.54, 0., 2.0], place);
    v.block(METAL, [-4.5, 4.5, 4.6, 12.0, 0., 3.21], place);
    v.block(
        [0.9, 0.9, 0.85],
        [-3.45, -0.15, -10.21, -8.6, 0., 1.04],
        place,
    );
    for n in 1..=14 {
        let [x, y] = foot::pin(&n.to_string());
        let r = 0.75;
        v.block(
            [0.85, 0.68, 0.25],
            [x - r, x + r, y - r, y + r, -1.3, 0.05],
            place,
        );
    }
    // From the pins to the front beside the shield, then up to the pads.
    for (i, (pin, name, [x, y], _)) in wires(module).into_iter().enumerate() {
        let [px, py]: P = foot::pin(pin);
        let c = match name {
            "5V" => [0.75, 0.1, 0.08],
            "G" => [0.12, 0.12, 0.13],
            "3V" => [0.9, 0.45, 0.05],
            _ => [0.85, 0.87, 0.9],
        };
        let side = px.signum() * (0.5 * (i % 3) as f64 - 0.3);
        let q = [
            place([px, py, 0.3]),
            place([px + side, py - 5., 2.6]),
            [x, y - 7., -3.2],
            [x, y, 0.],
        ]
        .map(DVec3::from_array);
        let path = (0..=24).map(|j| {
            let s = f64::from(j) / 24.;
            let t = 1. - s;
            t.powi(3) * q[0] + 3. * s * t * t * q[1] + 3. * s * s * t * q[2] + s.powi(3) * q[3]
        });
        v.thread(c, &path.collect::<Vec<_>>(), 0.275);
    }
}

fn outlet(v: &mut Vrml) {
    // Level, its middle 4.325 over the desk.
    let mid = -(UNDER + LEAN * 78.25 - keyboard::PORT_Z);
    let place = |[x, y, z]: [f64; 3]| [x, y, z - LEAN * y];
    v.block(BOARD, [-7.8, 7.8, 0., 15., mid - 0.8, mid + 0.8], place);
    v.block(METAL, [-4.5, 4.5, 6.75, 17.0, mid - 1.6, mid + 1.6], place);
    for x in [-2.85, -0.75, 1.4, 4.9] {
        v.bar(METAL, [x, -1.65, mid - 0.8], -mid + 0.8, 0.3);
    }
}

/// The models by name, that of the XIAO with the wires of this module.
pub fn models(module: &Module) -> Vec<(&'static str, String)> {
    let same = |p| p;
    let new = |draw: &dyn Fn(&mut Vrml)| {
        let mut v = Vrml("#VRML V2.0 utf8\n".into());
        draw(&mut v);
        v.0
    };
    vec![
        (module.model, new(&|v| xiao(v, module))),
        ("outlet", new(&outlet)),
        (
            "relay",
            new(&|v| {
                v.block(
                    [0.92, 0.92, 0.9],
                    [-3.2, 3.2, -2.39, 2.39, -2.9, -0.2],
                    same,
                )
            }),
        ),
        (
            "switch",
            new(&|v| {
                v.block(METAL, [-3.35, 3.35, -0.97, 1.63, -1.4, 0.], same);
                v.block(DARK, [-1.4, -0.1, 1.63, 3.13, -1.2, -0.1], same);
            }),
        ),
        (
            "socket",
            new(&|v| {
                // Three bodies, then the two tabs on their pads.
                for (i, [a, b, c, d, high]) in
                    foot::mx(foot::Socket::Usual).under.into_iter().enumerate()
                {
                    let (color, low) = if i < 3 { (DARK, -high) } else { (METAL, -0.3) };
                    v.block(color, [a, b, c, d, low, 0.], same);
                }
            }),
        ),
    ]
}
