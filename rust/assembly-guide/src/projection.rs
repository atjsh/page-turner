//! Camera, visible surfaces and landing shadows. Run with cargo test -p assembly-guide.
use super::*;
/// From mm to the drawing: right, down, and toward the viewer.
pub(super) struct Camera {
    pub(super) axes: [V3; 3],
    pub(super) target: V3,
    /// One divided by the distance of the viewer.
    pub(super) near: f64,
    pub(super) scale: f64,
    pub(super) origin: P2,
}
impl Camera {
    pub(super) fn new([a, e, roll]: V3) -> Self {
        let ((sa, ca), (se, ce)) = (a.to_radians().sin_cos(), e.to_radians().sin_cos());
        let near = [ce * sa, -ce * ca, se];
        let right = [ca, sa, 0.];
        let up = cross(near, right);
        let (s, c) = roll.to_radians().sin_cos();
        let x = add(mul(right, c), mul(up, s));
        let y = sub(mul(right, s), mul(up, c));
        Self {
            axes: [x, y, near],
            target: [0.; 3],
            near: 0.,
            scale: 1.,
            origin: [0.; 2],
        }
    }
    /// Straight lines stay straight and flat faces flat, also in depth, so the buffer needs no other rules.
    pub(super) fn see(&self, p: V3) -> V3 {
        let place = self.axes.map(|a| dot(a, sub(p, self.target)));
        let larger = 1. / (1. - place[2] * self.near);
        let [x, y, z] = place.map(|v| v * self.scale * larger);
        [x - self.origin[0], y - self.origin[1], z]
    }
    /// Back from the drawing to mm.
    pub(super) fn back(&self, [x, y, z]: V3) -> V3 {
        let larger = self.scale + z * self.near;
        let place = [x + self.origin[0], y + self.origin[1], z].map(|v| v / larger);
        (self.axes.iter().zip(place)).fold(self.target, |p, (a, v)| add(p, mul(*a, v)))
    }
    pub(super) fn flat(&self, p: V3) -> P2 {
        let [x, y, _] = self.see(p);
        [x, y]
    }
}

/// Samples of what is in front, with one row more on every side than the figure shows.
#[derive(Clone)]
pub(super) struct Buffer {
    pub(super) w: usize,
    pub(super) h: usize,
    pub(super) depth: Vec<f32>,
    pub(super) part: Vec<u16>,
}
impl Buffer {
    pub(super) fn triangle(&mut self, part: u16, corners: [V3; 3]) {
        let [a, b, c] = corners.map(|[x, y, z]| [x * FINE + 0.5, y * FINE + 0.5, z]);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return;
        }
        let range = |i: usize, size: usize| {
            let low = a[i].min(b[i]).min(c[i]).ceil().max(0.);
            let high = a[i].max(b[i]).max(c[i]).floor().min(size as f64 - 1.);
            (low as i64, high as i64)
        };
        let ((x0, x1), (y0, y1)) = (range(0, self.w), range(1, self.h));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f64, y as f64);
                let side = |p: V3, q: V3| (q[0] - p[0]) * (py - p[1]) - (q[1] - p[1]) * (px - p[0]);
                let (u, v, w) = (side(b, c) / area, side(c, a) / area, side(a, b) / area);
                if u < -1e-9 || v < -1e-9 || w < -1e-9 {
                    continue;
                }
                let z = (u * a[2] + v * b[2] + w * c[2]) as f32;
                let i = y as usize * self.w + x as usize;
                if z > self.depth[i] {
                    self.depth[i] = z;
                    self.part[i] = part;
                }
            }
        }
    }
    /// Nothing lies in front of the point, or it lies on the rim of what does.
    pub(super) fn sees(&self, [x, y, z]: V3, slack: f64) -> bool {
        let (x, y) = ((x * FINE) as usize, (y * FINE) as usize);
        let mut open = 0;
        for y in y..y + 3 {
            for x in x..x + 3 {
                if f64::from(self.depth[y * self.w + x]) <= z + slack {
                    open += 1;
                }
            }
        }
        open >= 2
    }
    pub(super) fn new(w: f64, h: f64) -> Self {
        let (w, h) = (
            (w * FINE).ceil() as usize + 3,
            (h * FINE).ceil() as usize + 3,
        );
        Self {
            w,
            h,
            depth: vec![f32::MIN; w * h],
            part: vec![u16::MAX; w * h],
        }
    }
    /// Outlines of the area where a part is in front, as closed rings.
    pub(super) fn rings(&self, wanted: &dyn Fn(u16) -> bool) -> Vec<Vec<P2>> {
        let inside = |x: i64, y: i64| {
            x > 0
                && y > 0
                && x < self.w as i64 - 1
                && y < self.h as i64 - 1
                && wanted(self.part[y as usize * self.w + x as usize])
        };
        // Every border between two samples is one step, with the area on its right.
        let mut steps: BTreeMap<(i64, i64), Vec<(i64, i64)>> = BTreeMap::new();
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                if !inside(x, y) {
                    continue;
                }
                for (dx, dy, from, to) in [
                    (0, -1, (x, y), (x + 1, y)),
                    (1, 0, (x + 1, y), (x + 1, y + 1)),
                    (0, 1, (x + 1, y + 1), (x, y + 1)),
                    (-1, 0, (x, y + 1), (x, y)),
                ] {
                    if !inside(x + dx, y + dy) {
                        steps.entry(from).or_default().push(to);
                    }
                }
            }
        }
        let mut rings = Vec::new();
        while let Some(&start) = steps.keys().next() {
            let (mut ring, mut at) = (vec![start], start);
            while let Some(next) = steps.get_mut(&at).and_then(Vec::pop) {
                if steps[&at].is_empty() {
                    steps.remove(&at);
                }
                at = next;
                ring.push(at);
                if at == start {
                    break;
                }
            }
            if ring.len() > 12 {
                rings.push(simple(
                    &ring
                        .iter()
                        .map(|&(x, y)| [(x - 1) as f64 / FINE, (y - 1) as f64 / FINE])
                        .collect::<Vec<_>>(),
                    0.22,
                ));
            }
        }
        rings
    }
}

/// Closes the holes in an area.
fn fill(mask: &mut [bool], w: usize) {
    let mut out = vec![false; mask.len()];
    let rim = |i: usize| i < w || i + w >= out.len() || i % w < 1 || i % w == w - 1;
    let mut next: Vec<usize> = (0..mask.len()).filter(|&i| rim(i)).collect();
    while let Some(i) = next.pop() {
        if !mask[i] && !std::mem::replace(&mut out[i], true) {
            let near = [i.wrapping_sub(1), i + 1, i.wrapping_sub(w), i + w];
            next.extend(near.into_iter().filter(|&n| n < out.len()));
        }
    }
    (mask.iter_mut().zip(out)).for_each(|(m, out)| *m = !out);
}

/// The area of a shadow. What rises over its plane hides it.
pub(super) fn shadow(s: &Shade, shown: &[Shown], camera: &Camera, front: &Buffer) -> Vec<Vec<P2>> {
    let up = camera.axes[2][2].signum();
    let plane = |p: V3| s.at + p[1] * s.slope.to_radians().tan();
    let mut area = front.clone();
    area.depth.fill(f32::MIN);
    area.part.fill(0);
    for (_, points, faces) in shown.iter().filter(|p| listed(&s.parts, p.0)) {
        let down = |&p: &V3| {
            let p = camera.back(p);
            camera.see([p[0], p[1], plane(p)])
        };
        let points: Vec<V3> = points.iter().map(down).collect();
        (faces.iter()).for_each(|t| area.triangle(1, t.map(|c| points[c])));
    }
    let mut dark: Vec<bool> = area.part.iter().map(|&p| p == 1).collect();
    fill(&mut dark, front.w);
    for (i, part) in area.part.iter_mut().enumerate() {
        let [x, y] = [i % front.w, i / front.w].map(|v| (v as f64 - 0.5) / FINE);
        let p = camera.back([x, y, front.depth[i].into()]);
        let over = front.part[i] != u16::MAX && (p[2] - plane(p)) * up > 0.3;
        *part = (dark[i] && !over).into();
    }
    let mut rings = area.rings(&|part| part == 1);
    // Without specks, and without streaks where a wall just reaches the plane.
    rings.retain(|r| {
        let twice = |p: &[P2]| p[0][0] * p[1][1] - p[1][0] * p[0][1];
        let step = |p: &[P2]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let round: f64 = r.windows(2).map(step).sum();
        r.windows(2).map(twice).sum::<f64>().abs() / 2. > (1.5 * round).max(25.)
    });
    rings.iter().map(|r| simple(r, 0.35)).collect()
}
