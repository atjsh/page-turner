// Run via python check.py. Check oriented STL edges and sample wall thickness
// in the three axes of the key frame, including slopes up to 0.085.
use std::{collections::HashMap, env, fs};
const STEP: f64 = 0.10;
type Point = [u32; 3];
fn root(p: &mut [usize], mut a: usize) -> usize {
    while p[a] != a {
        p[a] = p[p[a]];
        a = p[a];
    }
    a
}
fn check(file: &str, data: &[u8]) -> Vec<[[f64; 3]; 3]> {
    let mut tris = Vec::new();
    let n = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
    assert_eq!(data.len(), 84 + 50 * n);
    let mut edges = HashMap::<(Point, Point), Vec<(usize, bool)>>::new();
    let mut comp: Vec<usize> = (0..n).collect();
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    let mut v = 0.;
    for (i, f) in data[84..].chunks_exact(50).enumerate() {
        let mut a = [[0f64; 3]; 3];
        let mut b = [[0u32; 3]; 3];
        for j in 0..3 {
            for k in 0..3 {
                let t = 12 + j * 12 + k * 4;
                let z = f32::from_le_bytes(f[t..t + 4].try_into().unwrap());
                assert!(z.is_finite());
                a[j][k] = z as f64;
                b[j][k] = if z == 0. { 0 } else { z.to_bits() };
                lo[k] = lo[k].min(z as f64);
                hi[k] = hi[k].max(z as f64);
            }
        }
        let (sin, cos) = 3f64.to_radians().sin_cos();
        tris.push(a.map(|[x, y, z]| [x, y * cos + z * sin, z * cos - y * sin]));
        let mut s = 0.;
        for j in 0..3 {
            let u = b[j];
            let w = b[(j + 1) % 3];
            edges
                .entry((u.min(w), u.max(w)))
                .or_default()
                .push((i, u < w));
            let (k, l) = ((j + 1) % 3, (j + 2) % 3);
            let area = (a[1][k] - a[0][k]) * (a[2][l] - a[0][l])
                - (a[2][k] - a[0][k]) * (a[1][l] - a[0][l]);
            s += area * area;
            v += a[0][j] * area / 6000.;
        }
        assert!(s > 0., "{file} zero area at {i}");
    }
    for edge in edges.values() {
        assert_eq!(edge.len(), 2, "{file} edge count");
        assert_ne!(edge[0].1, edge[1].1);
        let (i, j) = (root(&mut comp, edge[0].0), root(&mut comp, edge[1].0));
        comp[i] = j;
    }
    let c = (0..n).filter(|&i| i == comp[i]).count();
    assert_eq!(c, 1);
    assert!(v > 0.);
    println!("{file:24} PASS 1 closed oriented shell, {n:5} triangles, {:.3} x {:.3} x {:.3} mm, {v:.5} cm3",hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]);
    tris
}

fn main() {
    for name in env::args().skip(1) {
        let tris = check(&name, &fs::read(&name).unwrap());
        for axis in 0..3 {
            let a = (axis + 1) % 3;
            let b = (axis + 2) % 3;
            let mut rays = vec![Vec::new(); 1850 * 1850];

            for [p, q, r] in &tris {
                let u = q[a] - p[a];
                let v = q[b] - p[b];
                let j = r[a] - p[a];
                let k = r[b] - p[b];
                let det = u * k - v * j;
                if det.abs() < 1e-10 {
                    continue;
                }
                let hu = q[axis] - p[axis];
                let hv = r[axis] - p[axis];
                let grad = ((k * hu - v * hv) / det).hypot((u * hv - j * hu) / det);
                let range = |d: usize| {
                    (((p[d].min(q[d]).min(r[d]) + 10.) / STEP).floor() as usize)
                        ..=(((p[d].max(q[d]).max(r[d]) + 10.) / STEP).ceil() as usize)
                };
                for x in range(a) {
                    for y in range(b) {
                        let h = (x as f64 + 0.3085) * STEP - 10. - p[a];
                        let l = (y as f64 + 0.6437) * STEP - 10. - p[b];
                        let e = (k * h - j * l) / det;
                        let f = (u * l - v * h) / det;
                        if e >= 0. && f >= 0. && e + f <= 1. {
                            rays[x * 1850 + y].push((p[axis] + hu * e + hv * f, grad, det > 0.));
                        }
                    }
                }
            }

            let mut bad = 0;
            let mut worst = f64::INFINITY;
            for t in &mut rays {
                if t.len() < 2 {
                    continue;
                }
                t.sort_by(|a, b| a.0.total_cmp(&b.0));
                for g in t.chunks_exact(2) {
                    if g[0].2 || !g[1].2 || g[0].1.max(g[1].1) > 0.085 {
                        continue;
                    }
                    let thick = g[1].0 - g[0].0;
                    if thick < 0.9999 {
                        bad += 1;
                    }
                    worst = worst.min(thick);
                }
            }
            assert_eq!(
                bad, 0,
                "{name} axis {axis}: min {worst} mm, {bad} rays below 1 mm"
            );
        }
    }
}
