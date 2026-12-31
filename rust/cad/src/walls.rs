//! Wall thickness. `shell`, `walls` and `check` test a printed part as its binary STL has it,
//! without Manifold, which would repair what the test must find. `depths` samples the surface
//! of a sound solid and measures the wall under each sample.
use crate::M;
use anyhow::{Context, Result, ensure};
use glam::DVec3;
use rayon::prelude::*;
use std::{fs, path::Path};

type Triangle = [[f64; 3]; 3];
/// A corner by the bits of its numbers, so that only equal corners join.
type Point = [u32; 3];

/// Where the rays start, and their place inside a step in both directions across them. The odd
/// fractions keep the rays off edges and corners.
const ORIGIN: f64 = -10.;
const PHASE: [f64; 2] = [0.3085, 0.6437];

/// One closed body with its faces outwards, in millimetres as in the file.
pub struct Shell {
    pub triangles: Vec<Triangle>,
    pub size: [f64; 3],
    /// mm³
    pub volume: f64,
}
impl Shell {
    pub fn count(&self) -> usize {
        self.triangles.len()
    }
}

/// How to sample walls. The rays run along the axes of a frame that leans by `tilt` degrees
/// about x against the file.
pub struct Grid {
    pub tilt: f64,
    /// Distance between rays in mm.
    pub step: f64,
    /// A wall counts if neither face slopes more than this against the plane across the ray.
    pub slope: f64,
    /// A thinner wall is bad, in mm.
    pub least: f64,
    /// Rays along each axis that may meet a bad wall, for places known to be thin.
    pub spare: [usize; 3],
}

/// A wall where a ray enters it, in the coordinates of the file.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub thickness: f64,
    pub at: [f64; 3],
}

/// The walls met by the rays along one axis of the tilted frame.
#[derive(Default, Debug)]
pub struct Axis {
    /// Walls thinner than `Grid::least`, counted once for each ray through them.
    pub bad: usize,
    /// The thinnest wall, if any counted.
    pub worst: Option<Wall>,
}
impl Axis {
    fn meet(&mut self, wall: Wall) {
        if self.worst.is_none_or(|w| wall.thickness < w.thickness) {
            self.worst = Some(wall);
        }
    }
    fn join(mut self, other: Self) -> Self {
        self.bad += other.bad;
        if let Some(wall) = other.worst {
            self.meet(wall);
        }
        self
    }
}

fn root(of: &mut [usize], mut a: usize) -> usize {
    while of[a] != a {
        of[a] = of[of[a]];
        a = of[a];
    }
    a
}
fn place(p: [f64; 3]) -> String {
    format!("({:.3}, {:.3}, {:.3})", p[0], p[1], p[2])
}

/// Reads a binary STL and fails unless it is one closed shell with every face outwards.
pub fn shell(path: impl AsRef<Path>) -> Result<Shell> {
    let file = path.as_ref().display().to_string();
    let data = fs::read(&path).with_context(|| file.clone())?;
    ensure!(
        data.len() >= 84,
        "{file}: {} bytes are too few for a binary STL",
        data.len()
    );
    let n = u32::from_le_bytes(data[80..84].try_into()?) as usize;
    ensure!(
        data.len() == 84 + 50 * n,
        "{file}: {} bytes, but {n} triangles take {}",
        data.len(),
        84 + 50 * n
    );
    let mut triangles = Vec::with_capacity(n);
    // Each side of each triangle: its two ends in order, the way round, and the triangle.
    let mut edges: Vec<(Point, Point, bool, usize)> = Vec::with_capacity(3 * n);
    let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut volume = 0.;
    for (i, f) in data[84..].chunks_exact(50).enumerate() {
        let mut a: Triangle = [[0.; 3]; 3];
        let mut bits: [Point; 3] = [[0; 3]; 3];
        for j in 0..3 {
            for k in 0..3 {
                let t = 12 + j * 12 + k * 4;
                let v = f32::from_le_bytes(f[t..t + 4].try_into()?);
                ensure!(v.is_finite(), "{file}: triangle {i} has a coordinate {v}");
                a[j][k] = v as f64;
                bits[j][k] = if v == 0. { 0 } else { v.to_bits() };
                low[k] = low[k].min(v as f64);
                high[k] = high[k].max(v as f64);
            }
        }
        let mut square = 0.;
        for j in 0..3 {
            let (u, w) = (bits[j], bits[(j + 1) % 3]);
            edges.push((u.min(w), u.max(w), u < w, i));
            // Twice the area of the triangle seen along axis j.
            let (k, l) = ((j + 1) % 3, (j + 2) % 3);
            let area = (a[1][k] - a[0][k]) * (a[2][l] - a[0][l])
                - (a[2][k] - a[0][k]) * (a[1][l] - a[0][l]);
            square += area * area;
            volume += a[0][j] * area / 6.;
        }
        ensure!(
            square > 0.,
            "{file}: triangle {i} at {} has no area",
            place(a[0])
        );
        triangles.push(a);
    }
    edges.sort_unstable();
    let mut of: Vec<usize> = (0..n).collect();
    for edge in edges.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        let ends = || {
            let [from, to] =
                [edge[0].0, edge[0].1].map(|p| place(p.map(|bits| f32::from_bits(bits) as f64)));
            format!("the edge from {from} to {to}")
        };
        ensure!(
            edge.len() == 2,
            "{file}: {} has {} triangles, not 2",
            ends(),
            edge.len()
        );
        ensure!(
            edge[0].2 != edge[1].2,
            "{file}: {} runs the same way in both its triangles, one is flipped",
            ends()
        );
        let (i, j) = (root(&mut of, edge[0].3), root(&mut of, edge[1].3));
        of[i] = j;
    }
    let shells: Vec<usize> = (0..n).filter(|&i| i == of[i]).collect();
    ensure!(
        shells.len() == 1,
        "{file}: {} shells, not 1{}",
        shells.len(),
        shells.get(1).map_or(String::new(), |&i| format!(
            ", one of them at {}",
            place(triangles[i][0])
        ))
    );
    ensure!(
        volume > 0.,
        "{file}: the volume is {volume} mm³, not positive"
    );
    Ok(Shell {
        triangles,
        size: [0, 1, 2].map(|k| high[k] - low[k]),
        volume,
    })
}

/// Sends rays through the shell along the three axes of the tilted frame, on the caller's
/// rayon pool. The result does not depend on the number of threads.
pub fn walls(shell: &Shell, grid: &Grid) -> [Axis; 3] {
    let (sin, cos) = grid.tilt.to_radians().sin_cos();
    let tilted: Vec<Triangle> = shell
        .triangles
        .iter()
        .map(|t| t.map(|[x, y, z]| [x, y * cos + z * sin, z * cos - y * sin]))
        .collect();
    [0, 1, 2].map(|axis| {
        let mut found = along(&tilted, axis, grid);
        if let Some(wall) = &mut found.worst {
            let [x, y, z] = wall.at;
            wall.at = [x, y * cos - z * sin, y * sin + z * cos];
        }
        found
    })
}

/// The rays along `axis` lie in rows across axis a and columns across axis b. One row is
/// handled at a time, with all its hits in one list.
fn along(triangles: &[Triangle], axis: usize, grid: &Grid) -> Axis {
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let step = grid.step;
    let lines = |t: &Triangle, d: usize| {
        let [p, q, r] = t.map(|v| v[d]);
        (((p.min(q).min(r) - ORIGIN) / step).floor() as i64)
            ..=(((p.max(q).max(r) - ORIGIN) / step).ceil() as i64)
    };
    let ray = |i: i64, phase: f64| (i as f64 + phase) * step + ORIGIN;
    // Twice the area seen along the ray. Triangles seen edge on are never hit.
    let seen = |[p, q, r]: &Triangle| (q[a] - p[a]) * (r[b] - p[b]) - (q[b] - p[b]) * (r[a] - p[a]);
    let hit: Vec<&Triangle> = triangles
        .iter()
        .filter(|t| seen(t).abs() >= 1e-10)
        .collect();
    let Some(first) = hit.iter().map(|t| *lines(t, a).start()).min() else {
        return Axis::default();
    };
    let last = hit
        .iter()
        .map(|t| *lines(t, a).end())
        .max()
        .unwrap_or(first);
    let row = |i: i64| (i - first) as usize;
    // The triangles of row n are list[start[n]..start[n + 1]], in their order in the file.
    let mut start = vec![0; row(last) + 2];
    for t in &hit {
        for i in lines(t, a) {
            start[row(i) + 1] += 1;
        }
    }
    for n in 1..start.len() {
        start[n] += start[n - 1];
    }
    let mut next = start.clone();
    let mut list = vec![0; start[start.len() - 1]];
    for (k, t) in hit.iter().enumerate() {
        for i in lines(t, a) {
            list[next[row(i)]] = k;
            next[row(i)] += 1;
        }
    }
    (0..row(last) + 1)
        .into_par_iter()
        .map_init(Vec::new, |hits, n| {
            // Column, depth, slope of the face, and whether the face looks along the axis.
            hits.clear();
            let across = ray(first + n as i64, PHASE[0]);
            for &index in &list[start[n]..start[n + 1]] {
                let t = hit[index];
                let [p, q, r] = *t;
                let (u, v) = (q[a] - p[a], q[b] - p[b]);
                let (j, k) = (r[a] - p[a], r[b] - p[b]);
                let det = seen(t);
                let (hu, hv) = (q[axis] - p[axis], r[axis] - p[axis]);
                let slope = ((k * hu - v * hv) / det).hypot((u * hv - j * hu) / det);
                let h = across - p[a];
                for column in lines(t, b) {
                    let l = ray(column, PHASE[1]) - p[b];
                    let e = (k * h - j * l) / det;
                    let f = (u * l - v * h) / det;
                    if e >= 0. && f >= 0. && e + f <= 1. {
                        hits.push((column, p[axis] + hu * e + hv * f, slope, det > 0.));
                    }
                }
            }
            // Stable, so that equal depths keep the order of the file.
            hits.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.total_cmp(&y.1)));
            let mut found = Axis::default();
            for one in hits.chunk_by(|x, y| x.0 == y.0) {
                for pair in one.chunks_exact(2) {
                    let [enter, leave] = [pair[0], pair[1]];
                    if enter.3 || !leave.3 || enter.2.max(leave.2) > grid.slope {
                        continue;
                    }
                    let thickness = leave.1 - enter.1;
                    found.bad += usize::from(thickness < grid.least);
                    let mut at = [0.; 3];
                    at[axis] = enter.1;
                    at[a] = across;
                    at[b] = ray(enter.0, PHASE[1]);
                    found.meet(Wall { thickness, at });
                }
            }
            found
        })
        .reduce(Axis::default, Axis::join)
}

/// Reads a part and fails unless it is one closed shell without a wall thinner than the grid
/// allows.
pub fn check(path: impl AsRef<Path>, grid: &Grid) -> Result<(Shell, [Axis; 3])> {
    let shell = shell(&path)?;
    let axes = walls(&shell, grid);
    for ((name, axis), spare) in ["x", "y", "z"].iter().zip(&axes).zip(grid.spare) {
        if let (true, Some(worst)) = (axis.bad > spare, axis.worst) {
            anyhow::bail!(
                "{}: along {name}, a wall of {:.5} mm at {}; {} rays below {} mm",
                path.as_ref().display(),
                worst.thickness,
                place(worst.at),
                axis.bad,
                grid.least
            );
        }
    }
    Ok((shell, axes))
}

/// One sample of a surface: its middle, the unit vector into the solid, and how far the solid
/// reaches that way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Depth {
    pub at: [f64; 3],
    pub inward: [f64; 3],
    pub depth: f64,
}

/// A ray starts this far below the surface, so that it does not meet its own sample.
const BELOW: f64 = 1e-5;

/// Halves each triangle at its longest side until no side is longer than `sample`, and sends a
/// ray inwards from the middle of each piece, up to `reach`. A ray that meets nothing counts as
/// `reach`. The samples are folded as they come, none is kept: `add` takes each into a value
/// that begins as `start()`, and `join` puts two such values together in the order of the
/// triangles. It runs on the caller's rayon pool.
///
/// The least depth of a solid:
/// `depths(&q, 0.27, 3., || 3., |least, s| f64::min(least, s.depth), f64::min)`
pub fn depths<T: Send>(
    solid: &M,
    sample: f64,
    reach: f64,
    start: impl Fn() -> T + Sync + Send,
    add: impl Fn(T, Depth) -> T + Sync + Send,
    join: impl Fn(T, T) -> T + Sync + Send,
) -> T {
    // In single precision, as a printed file has the points.
    let (points, stride, faces) = solid.to_mesh_f32();
    faces
        .par_chunks_exact(3)
        .map(|face| {
            let corner = |i: usize| {
                let p = &points[face[i] as usize * stride..];
                DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
            };
            let mut found = start();
            let mut left = vec![[corner(0), corner(1), corner(2)]];
            while let Some(t) = left.pop() {
                let sides = [0, 1, 2].map(|i| (t[i] - t[(i + 1) % 3]).length_squared());
                // The first of equal sides.
                let long = (1..3).fold(0, |a, i| if sides[i] > sides[a] { i } else { a });
                if sides[long] > sample * sample {
                    let [a, b, c] = [0, 1, 2].map(|i| t[(long + i) % 3]);
                    let mid = (a + b) / 2.;
                    left.extend([[mid, b, c], [a, mid, c]]);
                    continue;
                }
                let [a, b, c] = t;
                let normal = (c - a).cross(b - a);
                let inward = normal / normal.length();
                let at = (a + b + c) / 3.;
                let hits = solid.ray_cast(
                    (at + inward * BELOW).to_array(),
                    (at + inward * reach).to_array(),
                );
                let first = hits.iter().map(|h| h.distance).reduce(f64::min);
                let depth = first.map_or(reach, |d| BELOW + (reach - BELOW) * d);
                let (at, inward) = (at.to_array(), inward.to_array());
                found = add(found, Depth { at, inward, depth });
            }
            found
        })
        .reduce(&start, &join)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const GRID: Grid = Grid {
        tilt: 0.,
        step: 0.1,
        slope: 0.085,
        least: 0.9999,
        spare: [0; 3],
    };

    /// A body drawn in x and z and drawn out along y from 0 to `deep`. The triangles go round
    /// the outline anticlockwise.
    fn prism(points: &[[f64; 2]], triangles: &[[usize; 3]], deep: f64) -> Vec<Triangle> {
        let at = |i: usize, y: f64| [points[i][0], y, points[i][1]];
        let mut out = vec![];
        for &[a, b, c] in triangles {
            out.push([at(a, 0.), at(b, 0.), at(c, 0.)]);
            out.push([at(a, deep), at(c, deep), at(b, deep)]);
        }
        // The outline is made of the sides that only one triangle has.
        let sides = triangles
            .iter()
            .flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]);
        for (p, q) in sides.clone() {
            if !sides.clone().any(|side| side == (q, p)) {
                out.push([at(p, 0.), at(p, deep), at(q, deep)]);
                out.push([at(p, 0.), at(q, deep), at(q, 0.)]);
            }
        }
        out
    }
    fn block(from: [f64; 2], to: [f64; 2], deep: f64) -> Vec<Triangle> {
        let points = [from, [to[0], from[1]], to, [from[0], to[1]]];
        prism(&points, &[[0, 1, 2], [0, 2, 3]], deep)
    }
    fn stl(triangles: &[Triangle]) -> tempfile::NamedTempFile {
        let mut data = vec![0; 80];
        data.extend((triangles.len() as u32).to_le_bytes());
        for t in triangles {
            data.extend([0; 12]);
            for &v in t.as_flattened() {
                data.extend((v as f32).to_le_bytes());
            }
            data.extend([0; 2]);
        }
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(&data).unwrap();
        file
    }
    fn fault(triangles: &[Triangle]) -> String {
        let file = stl(triangles);
        let error = check(file.path(), &GRID).err().unwrap().to_string();
        assert!(error.starts_with(&file.path().display().to_string()));
        error
    }
    fn cube() -> Vec<Triangle> {
        block([0., 0.], [3., 3.], 3.)
    }

    #[test]
    fn sound_body() {
        let file = stl(&cube());
        let (shell, axes) = check(file.path(), &GRID).unwrap();
        assert_eq!((shell.count(), shell.size), (12, [3.; 3]));
        assert!((shell.volume - 27.).abs() < 1e-9);
        for axis in axes {
            assert_eq!(axis.bad, 0);
            assert!((axis.worst.unwrap().thickness - 3.).abs() < 1e-9);
        }
    }

    /// Rays are not cut off far from the origin, on either side.
    #[test]
    fn far_from_the_origin() {
        for x in [-300., 300.] {
            let file = stl(&block([x, 0.], [x + 0.5, 2.], 2.));
            let found = walls(&shell(file.path()).unwrap(), &GRID);
            assert_eq!(found[0].bad, 20 * 20);
            assert!((found[0].worst.unwrap().at[0] - x).abs() < 1e-4);
        }
    }

    #[test]
    fn open_edge() {
        let mut body = cube();
        body.pop();
        assert!(fault(&body).contains("has 1 triangles, not 2"));
    }

    #[test]
    fn flipped_triangle() {
        let mut body = cube();
        body[0].swap(1, 2);
        assert!(fault(&body).contains("flipped"));
    }

    #[test]
    fn two_shells() {
        let mut body = cube();
        body.extend(block([5., 0.], [8., 3.], 3.));
        assert!(fault(&body).contains("2 shells, not 1"));
    }

    #[test]
    fn thin_wall() {
        let error = fault(&block([0., 0.], [3., 0.98], 3.));
        assert!(
            error.contains("along z, a wall of 0.98000 mm at ("),
            "{error}"
        );
    }

    /// An upright 0.98 mm wall on a thick foot shows along x only. It also leans with the grid.
    #[test]
    fn thin_along_one_axis() {
        let points = [
            [0., 0.],
            [5., 0.],
            [5., 2.],
            [0.98, 2.],
            [0.98, 7.],
            [0., 7.],
            [0., 2.],
        ];
        let triangles = [[0, 1, 2], [0, 2, 3], [0, 3, 6], [6, 3, 4], [6, 4, 5]];
        let body = prism(&points, &triangles, 4.);
        let (sin, cos) = 3f64.to_radians().sin_cos();
        let leaning: Vec<_> = body
            .iter()
            .map(|t| t.map(|[x, y, z]| [x, y * cos - z * sin, y * sin + z * cos]))
            .collect();
        for (body, tilt) in [(body, 0.), (leaning, 3.)] {
            let file = stl(&body);
            let grid = Grid { tilt, ..GRID };
            let found = walls(&shell(file.path()).unwrap(), &grid);
            assert!(found[0].bad > 0);
            assert_eq!([found[1].bad, found[2].bad], [0, 0]);
            assert!((found[0].worst.unwrap().thickness - 0.98).abs() < 1e-5);
            let error = check(file.path(), &grid).err().unwrap().to_string();
            assert!(error.contains("along x"), "{error}");
        }
    }

    fn all(solid: &M, threads: usize) -> Vec<Depth> {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads);
        pool.build().unwrap().install(|| {
            let add = |mut list: Vec<Depth>, s| {
                list.push(s);
                list
            };
            depths(solid, 0.27, 3., Vec::new, add, |a, b| [a, b].concat())
        })
    }
    /// The depths of the samples on the faces that look along z.
    fn flat(found: &[Depth]) -> impl Iterator<Item = f64> {
        found
            .iter()
            .filter(|s| s.inward[2].abs() > 0.5)
            .map(|s| s.depth)
    }

    #[test]
    fn depth_of_a_known_wall() {
        for wall in [2., 0.98] {
            let found = all(&M::cube(5., 4., wall, false), 2);
            // 40 mm² in pieces with sides of 0.27 mm at most.
            assert!(found.len() > 1000);
            assert!(flat(&found).all(|d| (d - wall).abs() < 1e-6));
            let least = found.iter().map(|s| s.depth).fold(3., f64::min);
            assert!((least - wall).abs() < 1e-6, "{least}");
        }
    }

    #[test]
    fn depth_stops_at_reach() {
        let found = all(&M::cube(5., 6., 7., false), 2);
        assert!(found.iter().all(|s| s.depth == 3.));
    }

    #[test]
    fn depths_do_not_depend_on_threads() {
        let body = &M::cube(5., 4., 2., false) - &M::sphere(1.5, 48);
        assert!(all(&body, 1) == all(&body, 4));
    }
}
