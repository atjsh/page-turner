//! Intersection volume for contacting solids. Check with cargo test -p assembly-guide.
use super::check::{Tree, Tri};
use super::*;
use rstar::AABB;

// Project along Z. Along a vertical ray the signed faces above a point sum to the
// indicator of a closed solid. Multiplying the two indicators pairs their faces.
// The shared height under each pair is min(a.z, b.z), integrated over their common XY.
pub(super) fn volume(points: &[V3], faces: &[[usize; 3]], other: &Tree) -> f64 {
    let mut total = 0.;
    for face in faces {
        let tri = face.map(|i| points[i]);
        if normal(tri)[2].abs() < 1e-12 {
            continue;
        }
        let bounds = AABB::from_points(&tri);
        let (mut low, mut high) = (bounds.lower(), bounds.upper());
        low[2] = f64::NEG_INFINITY;
        high[2] = f64::INFINITY;
        let column = AABB::from_corners(low, high);
        for other in other.locate_in_envelope_intersecting(&column) {
            let b = other.data;
            let n = normal(b);
            if n[2].abs() < 1e-12 {
                continue;
            }
            let sign = n[2].signum();
            let mut poly = tri.to_vec();
            for i in 0..3 {
                let p = b[i];
                let d = sub(b[(i + 1) % 3], p);
                poly = clip(&poly, |q| sign * cross(d, sub(q, p))[2]);
                if poly.len() < 3 {
                    break;
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let above = |q| dot(n, sub(q, b[0])) / n[2];
            total += sign * (integral(&poly, |p| p[2]) - integral(&clip(&poly, above), above));
        }
    }
    total.abs()
}

fn normal([a, b, c]: Tri) -> V3 {
    cross(sub(b, a), sub(c, a))
}

fn clip(poly: &[V3], value: impl Fn(V3) -> f64) -> Vec<V3> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let mut p = poly[poly.len() - 1];
    let mut a = value(p);
    for &q in poly {
        let b = value(q);
        if (a >= 0.) != (b >= 0.) {
            out.push(add(p, mul(sub(q, p), a / (a - b))))
        }
        if b >= 0. {
            out.push(q)
        }
        p = q;
        a = b;
    }
    out
}

fn integral(poly: &[V3], value: impl Fn(V3) -> f64) -> f64 {
    if poly.len() < 3 {
        return 0.;
    }
    let p = poly[0];
    poly[1..]
        .windows(2)
        .map(|q| normal([p, q[0], q[1]])[2] * (value(p) + value(q[0]) + value(q[1])) / 6.)
        .sum()
}
