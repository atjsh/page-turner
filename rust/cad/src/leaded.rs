//! Leaded parts and wires for the drawings of the assembly guides. Bodies lie on z = 0.
use crate::{C, M, glb::Mesh, union};
use glam::{DVec3, dvec3};
use std::f64::consts::TAU;

/// What page-turner-air.blend calls the parts of the XIAO.
pub const XIAO: [&str; 8] = [
    "XIAO board",
    "XIAO shield",
    "XIAO pads",
    "XIAO antenna",
    "XIAO small parts",
    "USB-C",
    "USB-C tongue",
    "USB-C contacts",
];

pub fn cylinder(height: f64, d: f64, sides: i32) -> M {
    M::cylinder(height, d / 2., d / 2., sides, false)
}
/// A rod from point to point.
pub fn between(a: DVec3, b: DVec3, d: f64, sides: i32) -> M {
    tapered(a, b, d, d, sides)
}
/// A rod with another diameter at b.
pub fn tapered(a: DVec3, b: DVec3, d: f64, end: f64, sides: i32) -> M {
    let length = (b - a).length();
    let z = (b - a) / length;
    let x = if z.y.abs() < 0.9 { DVec3::Y } else { DVec3::X };
    let x = x.cross(z);
    let x = x / x.length();
    let frame = [x, z.cross(x), z, a].map(|v| v.to_array());
    M::cylinder(length, d / 2., end / 2., sides, false)
        .transform(frame.as_flattened().try_into().unwrap())
}

/// A round wire through the points, with round corners as wide as itself.
pub fn wire(points: &[DVec3], d: f64) -> M {
    let mut pieces: Vec<_> = points
        .windows(2)
        .map(|p| between(p[0], p[1], d, 12))
        .collect();
    let corners = &points[1..points.len() - 1];
    pieces.extend(
        corners
            .iter()
            .map(|p| M::sphere(d / 2., 12).translate(p.x, p.y, p.z)),
    );
    union(&pieces)
}

/// A resistor or diode between two holes, given as points on the board: its leads, which go
/// `deep` into it, and a body as long and thick as `body`.
pub fn axial(a: DVec3, b: DVec3, [length, d]: [f64; 2], lead: f64, deep: f64) -> [M; 2] {
    let (up, down) = (dvec3(0., 0., d / 2.), dvec3(0., 0., deep));
    let way = (b - a) / (b - a).length();
    let middle = (a + b) / 2. + up;
    [
        wire(&[a - down, a + up, b + up, b - down], lead),
        between(
            middle - way * length / 2.,
            middle + way * length / 2.,
            d,
            32,
        ),
    ]
}

/// The cathode ring of a diode drawn by `axial`, `from` the end of its body near a. It stands a little proud.
pub fn ring(a: DVec3, b: DVec3, [length, d]: [f64; 2], from: f64) -> M {
    let way = (b - a) / (b - a).length();
    let at = (a + b) / 2. + dvec3(0., 0., d / 2.) - way * (length / 2. - from);
    between(at, at + way * 0.45, d + 0.04, 32)
}

/// An electrolytic capacitor that lies on the board: middle of its lead side, and direction to its top.
pub fn can(base: DVec3, way: DVec3, d: f64, length: f64) -> M {
    let way = way / way.length();
    let foot = base + dvec3(0., 0., d / 2.);
    let ring = |from: f64, to: f64, d| between(foot + way * from, foot + way * to, d, 48);
    union(&[
        ring(0., 0.9, d),
        ring(0.9, 1.5, d - 0.5),
        ring(1.5, length, d),
    ])
}

/// The body of a TO-92 standing on z = 0 with its flat side at -y.
pub fn to92() -> M {
    let (width, depth, height) = (4.6, 3.6, 4.6);
    let flat = C::square(width + 1., depth, true).translate(0., width / 2. - depth / 2.);
    M::extrude(&(&C::circle(width / 2., 48) ^ &flat), height)
}

/// A wire as one skin, so that its bends draw no lines.
pub fn tube(p: &[DVec3], d: f64) -> Mesh {
    skin(p, d, 12)
}
/// The same with another number of sides.
pub fn skin(p: &[DVec3], d: f64, sides: usize) -> Mesh {
    let n = p.len();
    let ways = (0..n).map(|k| match k {
        0 => p[1] - p[0],
        k if k == n - 1 => p[k] - p[k - 1],
        k => (p[k + 1] - p[k - 1]) / 2.,
    });
    let mut side = None;
    let mut mesh = Mesh::default();
    for (&at, way) in p.iter().zip(ways) {
        let way = way / way.length();
        let from = side.unwrap_or_else(|| {
            way.cross(if way.z.abs() < 0.9 {
                DVec3::Z
            } else {
                DVec3::X
            })
        });
        let from = from - way * from.dot(way);
        let from = from / from.length();
        let up = way.cross(from);
        mesh.points.extend((0..sides).map(|i| {
            let (s, c) = (i as f64 * (TAU / sides as f64)).sin_cos();
            (at + (from * c + up * s) * d / 2.).to_array()
        }));
        side = Some(from);
    }
    mesh.faces = crate::sides(sides, n).collect();
    let last = ((n - 1) * sides) as u32;
    for i in 1..sides as u32 - 1 {
        mesh.faces
            .extend([[0, i + 1, i], [last, last + i, last + i + 1]])
    }
    mesh
}

/// The dipped body of a small capacitor, lying.
pub fn pillow() -> M {
    let ring = |w: f64, z: f64| {
        [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
            .into_iter()
            .enumerate()
            .flat_map(move |(k, (sx, sy))| {
                (0..9).map(move |i| {
                    let (s, c) = (90. * k as f64 + 90. * i as f64 / 8.)
                        .to_radians()
                        .sin_cos();
                    [(w - 1.2) * sx + 1.2 * c, (w - 1.2) * sy + 1.2 * s, z]
                })
            })
    };
    let rings = [(2.3, -1.6), (2.75, -1.2), (2.75, 1.2), (2.3, 1.6)];
    let hulls = rings.windows(2).map(|p| {
        M::hull_pts(
            &ring(p[0].0, p[0].1)
                .chain(ring(p[1].0, p[1].1))
                .collect::<Vec<_>>(),
        )
    });
    union(&hulls.collect::<Vec<_>>())
}
