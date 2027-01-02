//! The lanyard in the drawings of both Page Turners.
use cad::{glb::Mesh, leaded};
use glam::{DVec3, dvec3};

/// A lanyard as one closed cord. Each point is the middle between its two strands, then the way from
/// there to one of them. It starts with the small loop beside the case and ends with the large one.
fn lanyard(way: &[[f64; 6]]) -> Mesh {
    let strand = |k: f64| {
        way.iter()
            .map(move |p| dvec3(-p[0] - k * p[3], p[1] + k * p[4], p[2] + k * p[5]))
    };
    // Both loops end in one point.
    let back = strand(-1.).rev().skip(1).take(way.len() - 2);
    let mut points: Vec<_> = strand(1.).chain(back).collect();
    points.rotate_left(6); // The seam lies in the tunnel.
    leaded::tube(&smooth(&points, 0.3), 1.2)
}

/// The lanyard pushed through the tunnel, and with its large loop put through the small one. `POST` and the width of its tunnel
/// say where that is.
pub fn lanyards([x, y, r, z]: [f64; 4], opening: f64) -> [(String, Mesh); 2] {
    let (r, h) = (r + opening / 2., 0.63);
    let c = r * 0.5f64.sqrt();
    let round = [
        [x + 1.5, y - r, z, 0., 0., h],
        [x, y - r, z, 0., 0., h],
        [x - c, y - c, z, 0., 0., h],
        [x - r, y, z, 0., 0., h],
        [x - r, y + 2., z, 0., 0., h],
    ];
    let small = [
        [x + 10., y - r, z, 0., 0., 0.],
        [x + 9.4, y - r, z, 0., 0., 1.4],
        [x + 8., y - r, z, 0., 0., 2.],
        [x + 5.5, y - r, z, 0., 0., 1.9],
    ];
    // Out at the rear, side by side and down to the desk.
    let away = [
        [x - r, y + 8., z - 0.3, 0.6, 0., 0.7],
        [x - r - 1., y + 15., z - 1.5, 2.6, 0., 0.3],
        [x - r - 3., y + 25., z - 3., 5., 0., 0.],
        [x - r - 4.5, y + 34., z - 3., 5., 0., 0.],
        [x - r - 5., y + 38., z - 3., 3.5, 0., 0.],
        [x - r - 5.2, y + 39.5, z - 3., 0., 0., 0.],
    ];
    // Round the corner outside, through the small loop and away from the case.
    let through = [
        [x - r + 0.5, y + 5.2, z, 0., 0., h],
        [x + 2.2, y + 6.0, z, 0.1, 0.1, h],
        [x + 5.3, y + 3.4, z, 0.45, 0.2, 0.4],
        [x + 6.2, y - r, z, 0.63, 0., 0.],
        [x + 7.2, y - 7., z - 0.5, 0.8, 0.2, 0.],
        [x + 11., y - 13., z - 2., 2.2, 1.5, 0.],
        [x + 17., y - 20., z - 3., 4., 3.4, 0.],
        [x + 23., y - 27., z - 3., 3.8, 3.2, 0.],
        [x + 25.6, y - 30.1, z - 3., 2.7, 2.3, 0.],
        [x + 26.6, y - 31.3, z - 3., 0., 0., 0.],
    ];
    [("in", &away[..]), ("on", &through[..])].map(|(name, end)| {
        let way = [&small[..], &round[..], end].concat();
        (format!("Lanyard {name}"), lanyard(&way))
    })
}

/// A closed curve through the points, without swinging out where they are unevenly spaced.
fn smooth(points: &[DVec3], step: f64) -> Vec<DVec3> {
    let n = points.len();
    let mut out = vec![];
    for i in 0..n {
        let p: [_; 4] = std::array::from_fn(|k| points[(i + n + k - 1) % n]);
        let t = [0, 1, 2].map(|k| p[k].distance(p[k + 1]).sqrt());
        let slope = |a: DVec3, b: DVec3, c: DVec3, s: f64, t: f64| {
            (b - a) / s - (c - a) / (s + t) + (c - b) / t
        };
        let from = slope(p[0], p[1], p[2], t[0], t[1]) * t[1];
        let to = slope(p[1], p[2], p[3], t[1], t[2]) * t[1];
        let pieces = (p[1].distance(p[2]) / step).ceil() as usize;
        out.extend((0..pieces).map(|k| {
            let u = k as f64 / pieces as f64;
            let (v, w) = (u * u, u * u * u);
            p[1] * (2. * w - 3. * v + 1.)
                + from * (w - 2. * v + u)
                + p[2] * (3. * v - 2. * w)
                + to * (w - v)
        }));
    }
    out.push(out[0]);
    out
}
