//! Select, join and simplify projected edges for SVG. Run with cargo test -p assembly-guide.
use super::*;
use geo::{LineString, Simplify};
use rstar::AABB;

pub(super) fn polyline_length(line: &[P2]) -> f64 {
    line.windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum()
}

pub(super) fn twice_area(ring: &[P2]) -> f64 {
    ring.windows(2)
        .map(|p| p[0][0] * p[1][1] - p[1][0] * p[0][1])
        .sum()
}

/// The lines round areas, without those round holes. They stay open where the frame cuts through parts that reach further.
pub(super) fn outlines(rings: Vec<Vec<P2>>, reach: AABB<P2>, [w, h]: P2) -> Vec<Vec<P2>> {
    let ([x0, y0], [x1, y1]) = (reach.lower(), reach.upper());
    let cut = |a: P2, b: P2| {
        let on = |i: usize, at: f64| (a[i] - at).abs() < 0.5 && (b[i] - at).abs() < 0.5;
        (x0 < -0.5 && on(0, 0.))
            || (y0 < -0.5 && on(1, 0.))
            || (x1 > w + 0.5 && on(0, w))
            || (y1 > h + 0.5 && on(1, h))
    };
    let mut lines = Vec::new();
    for ring in rings {
        if twice_area(&ring) < 0. {
            continue;
        }
        let mut line = vec![ring[0]];
        for p in ring.windows(2) {
            if cut(p[0], p[1]) {
                lines.push(std::mem::take(&mut line));
            }
            line.push(p[1]);
        }
        lines.push(line);
    }
    lines.retain(|l| l.len() > 1);
    lines
}

/// Leaves out points that lie closer than `slack` to the line between their neighbours.
pub(super) fn simple(line: &[P2], slack: f64) -> Vec<P2> {
    let line: LineString = line.to_vec().into();
    line.simplify(&slack).0.iter().map(|p| [p.x, p.y]).collect()
}

/// The directions of the faces at each edge.
fn sides(points: &[V3], faces: &[[usize; 3]]) -> HashMap<(usize, usize), Vec<V3>> {
    let mut sides: HashMap<(usize, usize), Vec<V3>> = HashMap::new();
    for f in faces {
        let n = normal(f.map(|i| points[i]));
        if dot(n, n) < 1e-16 {
            continue;
        }
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            sides.entry((a.min(b), a.max(b))).or_default().push(unit(n));
        }
    }
    sides
}

/// The middle between the bends of a part that get a line and those that do not. Packing turns narrow faces by some
/// degrees, so the player needs the limit that is farthest from both.
pub(super) fn limit(points: &[V3], faces: &[[usize; 3]]) -> f64 {
    let bends = sides(points, faces)
        .into_values()
        .filter_map(|n| match n[..] {
            [a, b] => Some(dot(a, b).clamp(-1., 1.).acos().to_degrees()),
            _ => None,
        });
    let (low, high) = bends.fold((0_f64, 90_f64), |(low, high), bend| {
        if bend > BEND {
            (low, high.min(bend))
        } else {
            (low.max(bend), high)
        }
    });
    (low + high) / 2.
}

/// Edges worth a line: sharp ones, open ones, and those between a face that is seen and one that is not.
pub(super) fn edges(points: &[V3], faces: &[[usize; 3]], bend: f64) -> Vec<[V3; 2]> {
    let sharp = bend.to_radians().cos();
    let mut list: Vec<_> = sides(points, faces)
        .into_iter()
        .filter(|(_, n)| match n[..] {
            [a, b] => dot(a, b) < sharp || (a[2] > 1e-6) != (b[2] > 1e-6),
            _ => true,
        })
        .map(|(e, _)| e)
        .collect();
    list.sort_unstable();
    list.into_iter()
        .map(|(a, b)| [points[a], points[b]])
        .collect()
}

/// The middle of every rounded edge between a face that looks up and an upright one: where the smooth surface leans by half.
pub(super) fn round_edges(points: &[V3], faces: &[[usize; 3]]) -> Vec<[V3; 2]> {
    let flat: Vec<V3> = faces.iter().map(|f| normal(f.map(|i| points[i]))).collect();
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for (i, f) in faces.iter().enumerate() {
        f.iter().for_each(|&c| at[c].push(i));
    }
    let sharp = BEND.to_radians().cos();
    let mut list = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        let lean = f.map(|c| {
            let near = |&&n: &&usize| dot(unit(flat[n]), unit(flat[i])) > sharp;
            unit(
                at[c]
                    .iter()
                    .filter(near)
                    .fold([0.; 3], |s, &n| add(s, flat[n])),
            )[2] - 0.7
        });
        let ends: Vec<V3> = [(0, 1), (1, 2), (2, 0)]
            .into_iter()
            .filter(|&(a, b)| (lean[a] > 0.) != (lean[b] > 0.))
            .map(|(a, b)| {
                let (p, q) = (points[f[a]], points[f[b]]);
                add(p, mul(sub(q, p), lean[a] / (lean[a] - lean[b])))
            })
            .collect();
        if let [a, b] = ends[..] {
            list.push([a, b]);
        }
    }
    list
}

/// Joins pieces that share an end into long lines.
pub(super) fn chains(pieces: Vec<[P2; 2]>) -> Vec<Vec<P2>> {
    let key = |p: P2| ((p[0] * 25.).round() as i64, (p[1] * 25.).round() as i64);
    let mut seen = std::collections::HashSet::new();
    let pieces: Vec<_> = pieces
        .into_iter()
        .filter(|[a, b]| {
            let (a, b) = (key(*a), key(*b));
            a != b && seen.insert((a.min(b), a.max(b)))
        })
        .collect();
    let mut at: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, [a, b]) in pieces.iter().enumerate() {
        at.entry(key(*a)).or_default().push(i);
        at.entry(key(*b)).or_default().push(i);
    }
    let mut used = vec![false; pieces.len()];
    let mut lines = Vec::new();
    for i in 0..pieces.len() {
        if std::mem::replace(&mut used[i], true) {
            continue;
        }
        let mut line = pieces[i].to_vec();
        for _ in 0..2 {
            loop {
                let end = line[line.len() - 1];
                let before = line[line.len() - 2];
                let ahead = [end[0] - before[0], end[1] - before[1]];
                // At a crossing the straightest way on.
                let next = at[&key(end)]
                    .iter()
                    .filter(|&&n| !used[n])
                    .map(|&n| {
                        let [a, b] = pieces[n];
                        let to = if key(a) == key(end) { b } else { a };
                        let way = [to[0] - end[0], to[1] - end[1]];
                        let bend = (ahead[0] * way[0] + ahead[1] * way[1])
                            / (ahead[0].hypot(ahead[1]) * way[0].hypot(way[1])).max(1e-12);
                        (n, to, bend)
                    })
                    .max_by(|a, b| a.2.total_cmp(&b.2));
                let Some((n, to, _)) = next else { break };
                used[n] = true;
                line.push(to);
            }
            line.reverse();
        }
        lines.push(line);
    }
    lines
}

pub(super) fn number(v: f64) -> String {
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "-0" | "" => "0".into(),
        _ if text.starts_with("0.") || text.starts_with("-0.") => text.replacen("0.", ".", 1),
        _ => text.into(),
    }
}
/// Path data with short relative steps.
pub(super) fn path(lines: &[Vec<P2>], closed: bool) -> String {
    let mut out = String::new();
    for line in lines {
        let mut at = line[0].map(|v| (v * 100.).round() / 100.);
        write!(out, "M{} {}l", number(at[0]), number(at[1])).unwrap();
        for (i, p) in line[1..].iter().enumerate() {
            let p = p.map(|v| (v * 100.).round() / 100.);
            let (dx, dy) = (number(p[0] - at[0]), number(p[1] - at[1]));
            let gap = |t: &str| if t.starts_with('-') { "" } else { " " };
            write!(
                out,
                "{}{dx}{}{dy}",
                if i == 0 { "" } else { gap(&dx) },
                gap(&dy)
            )
            .unwrap();
            at = p;
        }
        if closed {
            out.push('z');
        }
    }
    out
}
