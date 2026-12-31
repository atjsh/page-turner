//! Ways of the wires: wires.csv, their shapes in the drawings and the centre lines for the 3D steps.
use super::{Guide, Kit, RIGHT, on_floor};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::{Mesh, Meshes},
    leaded::{skin, tube},
    *,
};
use glam::{DVec3, dvec3};
use indexmap::IndexMap;
use key_table::WireRow;
use std::path::Path;

/// AWG30 with its insulation.
pub const WIRE: f64 = 0.55;
/// In the pictures of a whole half: thicker than the wire is, and where it runs below a part.
const BOLD: f64 = 0.9;
const FINE: f64 = 0.3;
/// Degrees between the deck and the base while the boards go in.
const OPEN: f64 = 45.;

/// A row of wires.csv in the key frame. The points of holders run from the tab to the board.
#[derive(Clone)]
pub struct Wire {
    pub half: String,
    pub name: String,
    pub step: usize,
    pub from: String,
    pub to: String,
    pub route: Vec<DVec3>,
    /// First part of the way while the base lies open behind the deck, for the pictures of a whole half. It
    /// starts at the board for holders and at the XIAO for matrix wires.
    bench: Vec<DVec3>,
}

fn points(text: &str) -> Result<Vec<DVec3>> {
    let point = |p: &str| {
        let p: Vec<f64> = p
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        ensure!(p.len() == 3, "a point has three coordinates");
        Ok(dvec3(p[0], p[1], p[2]))
    };
    text.split("; ")
        .filter(|p| !p.is_empty())
        .map(point)
        .collect()
}

pub fn read(path: &Path) -> Result<Vec<Wire>> {
    let mut table = csv::Reader::from_path(path)?;
    let wire = |row: WireRow| {
        Ok(Wire {
            route: points(&row.route)?,
            bench: points(&row.bench)?,
            step: row.step.parse()?,
            half: row.half,
            name: row.wire,
            from: row.from,
            to: row.to,
        })
    };
    table.deserialize().map(|row| wire(row?)).collect()
}

impl Wire {
    /// The part of the board that a wire from a holder goes to.
    fn end(&self) -> &str {
        self.to.rsplit(' ').next().unwrap()
    }
}

/// Cuts the corners of a way twice.
pub fn smooth(points: &[DVec3]) -> Vec<DVec3> {
    let mut p = points.to_vec();
    for _ in 0..2 {
        let cut = p
            .windows(2)
            .flat_map(|w| [w[0] * 0.75 + w[1] * 0.25, w[0] * 0.25 + w[1] * 0.75]);
        p = [p[0]]
            .into_iter()
            .chain(cut)
            .chain([p[p.len() - 1]])
            .collect();
    }
    p
}

fn apart(mut p: Vec<DVec3>) -> Vec<DVec3> {
    let far: Vec<_> = p
        .windows(2)
        .map(|w| (w[1] - w[0]).length() > 1e-6)
        .collect();
    let mut far = [true].into_iter().chain(far);
    p.retain(|_| far.next().unwrap());
    p
}

/// The same way without the points that lie on top of the one before or in a straight run.
pub fn lean(points: &[DVec3]) -> Vec<DVec3> {
    let p = apart(points.to_vec());
    if p.len() < 3 {
        return p;
    }
    let way = |a: DVec3, b: DVec3| (b - a) / (b - a).length();
    let turns = p
        .windows(3)
        .filter(|w| (way(w[1], w[2]) - way(w[0], w[1])).length() > 1e-4)
        .map(|w| w[1]);
    [p[0]]
        .into_iter()
        .chain(turns)
        .chain([p[p.len() - 1]])
        .collect()
}

/// Straight runs with round corners of radius r.
pub fn rounded(points: &[DVec3], r: f64) -> Vec<DVec3> {
    let p = lean(points);
    let mut out = vec![p[0]];
    for w in p.windows(3) {
        let (b, u, v) = (w[1], w[0] - w[1], w[2] - w[1]);
        let (n, k) = (u.length(), v.length());
        let turn = (-u.dot(v) / (n * k)).clamp(-1., 1.).acos();
        let cut = (r * (turn.min(2.4) / 2.).tan()).min(n / 2.).min(k / 2.);
        out.extend(linspace(0., 1., 2 + (turn * 8.) as usize).map(|t| {
            (b + u / n * cut) * (1. - t).powi(2)
                + 2. * b * t * (1. - t)
                + (b + v / k * cut) * t.powi(2)
        }));
    }
    out.push(p[p.len() - 1]);
    out
}

/// One bend of a loose wire: it leaves a towards u and comes to b from v.
pub fn bend(a: DVec3, u: DVec3, v: DVec3, b: DVec3) -> Vec<DVec3> {
    let at = |t: f64| {
        let s = 1. - t;
        a * s.powi(3) + 3. * (a + u) * s.powi(2) * t + 3. * (b + v) * s * t.powi(2) + b * t.powi(3)
    };
    linspace(0., 1., 40).map(at).collect()
}

/// A way under the deck, all of it at the height z.
fn flat(points: &[DVec3], z: f64) -> Vec<DVec3> {
    let sink = |p: &DVec3| match p.z {
        h if h < 0.4 => p.with_z(z + (0.4 - z) / 0.8 * (h.max(-0.4) + 0.4)),
        _ => *p,
    };
    apart(points.iter().map(sink).collect())
}

/// The same way with a point at least every half millimetre.
fn dense(p: &[DVec3]) -> Vec<DVec3> {
    let mut out = vec![p[0]];
    for w in p.windows(2) {
        let (a, way) = (w[0], w[1] - w[0]);
        let n = (way.length() / 0.5).ceil().max(1.) as usize;
        out.extend((1..=n).map(|i| a + way * i as f64 / n as f64));
    }
    out
}

/// What hides the wires from a reader who looks straight from below: the deck and the holders of one half.
pub struct Cover(Vec<Facet>);
struct Facet {
    a: DVec3,
    u: DVec3,
    v: DVec3,
    area: f64,
    low: [f64; 2],
    high: [f64; 2],
}

impl Cover {
    pub fn new(parts: &Meshes, r: usize) -> Self {
        let s = ["L", "R"][r];
        let names = [
            format!("{s}/Deck"),
            format!("{s}/Holder/1/Body"),
            format!("{s}/Holder/2/Body"),
        ];
        let facets = names.iter().flat_map(|n| {
            let mesh = &parts[n];
            let point =
                |i: u32| DVec3::from(mesh.points[i as usize]) - dvec3([0., RIGHT][r], 0., 0.);
            mesh.faces.iter().filter_map(move |f| {
                let [a, b, c] = f.map(point);
                let (u, v) = (b - a, c - a);
                let area = u.x * v.y - u.y * v.x;
                let (low, high) = (a.min(b).min(c), a.max(b).max(c));
                (area.abs() > 1e-9).then_some(Facet {
                    a,
                    u,
                    v,
                    area,
                    low: [low.x, low.y],
                    high: [high.x, high.y],
                })
            })
        });
        Self(facets.collect())
    }

    /// Is this point of the floor frame behind one of them?
    fn hides(&self, q: DVec3) -> bool {
        self.0.iter().any(|f| {
            if q.x < f.low[0] || q.x > f.high[0] || q.y < f.low[1] || q.y > f.high[1] {
                return false;
            }
            let d = q - f.a;
            let i = (d.x * f.v.y - d.y * f.v.x) / f.area;
            let k = (f.u.x * d.y - f.u.y * d.x) / f.area;
            i >= 0. && k >= 0. && i + k <= 1. && f.a.z + i * f.u.z + k * f.v.z < q.z - 0.35
        })
    }
}

/// The parts of a way that are hidden and those that are not, each with the first point of the next.
fn runs(p: &[DVec3], under: &[bool]) -> Vec<(bool, Vec<DVec3>)> {
    let mut found: Vec<(bool, usize)> = vec![];
    for some in under.chunk_by(|a, b| a == b) {
        found.push((some[0], some.len()));
    }
    for k in 1..found.len().max(2) - 1 {
        // Not for a rib as narrow as a dash.
        if found[k].1 < 5 {
            found[k].0 = false;
        }
    }
    let mut start = 0;
    found
        .chunk_by(|a, b| a.0 == b.0)
        .map(|some| {
            let from = start;
            start += some.iter().map(|q| q.1).sum::<usize>();
            (some[0].0, p[from..(start + 1).min(p.len())].to_vec())
        })
        .collect()
}

/// A wire as seen straight from below, in front of everything: thin where a part hides it. Then the same wire
/// as a thin one behind the others, for the pictures of those that come after it.
fn plan(line: &[DVec3], cover: &Cover) -> [Mesh; 2] {
    let mut p = dense(&rounded(line, 1.5));
    let under: Vec<_> = p.iter().map(|&q| cover.hides(on_floor(q))).collect();
    let skins: Vec<_> = runs(&p, &under)
        .into_iter()
        .filter(|(_, way)| way.len() > 1)
        .map(|(behind, mut way)| {
            way.iter_mut().for_each(|q| q.z = -7.7);
            tube(&lean(&way), if behind { FINE } else { BOLD })
        })
        .collect();
    p.iter_mut().for_each(|q| q.z = -6.3);
    [Mesh::joined(skins), tube(&lean(&p), FINE)]
}

/// What one row of wires.csv gives: its parts in the key frame and its centre line in the floor frame.
pub struct Drawn {
    pub parts: Vec<(String, Mesh)>,
    pub course: (String, Vec<DVec3>, f64),
}

pub fn drawn(w: &Wire, cover: &Cover) -> Result<Drawn> {
    let side = &w.half;
    let floor = |p: &[DVec3]| p.iter().map(|&p| on_floor(p)).collect::<Vec<_>>();
    if let Some(pad) = w.name.strip_prefix("outlet ") {
        let (u, v) = match pad {
            "B5" => (dvec3(0., 0., 9.), dvec3(0., 0., 10.)),
            "G" => (dvec3(0., -5., 5.), dvec3(0., -4., 4.)),
            "A5" => (dvec3(0., -6., 4.), dvec3(0., -4., -2.)),
            "V" => (dvec3(0., -14., 4.), dvec3(0., -9., -2.)),
            _ => anyhow::bail!("no pad {pad} on the outlet"),
        };
        let way = rounded(&bend(w.route[0], u, v, w.route[w.route.len() - 1]), 1.5);
        let name = format!("Port/Wire/4396 {pad}/1");
        return Ok(Drawn {
            course: (name.clone(), floor(&way), WIRE),
            parts: vec![(name, tube(&way, WIRE))],
        });
    }
    let holder = w.from.starts_with("holder ");
    let (mut name, mut route) = (w.name.as_str(), w.route.clone());
    if holder {
        (name, _) = (w.end(), route.reverse());
    } else if w.to.starts_with("board ") {
        let tag = format!("{side}/Base wire/{name}");
        let way = lean(&route);
        return Ok(Drawn {
            course: (tag.clone(), floor(&route), WIRE),
            parts: vec![
                (tag, tube(&way, WIRE)),
                (format!("{side}/Before/{name}/1"), tube(&way, FINE)),
            ],
        });
    }
    // On the open bench every lead starts in the base.
    let contact = w.bench.last().copied();
    let line = match contact {
        Some(contact) => {
            let at = route.iter().position(|p| *p == contact);
            let at = at.with_context(|| format!("{name}: the bench leaves the route"))?;
            [&w.bench, &route[at + 1..]].concat()
        }
        None => route.clone(),
    };
    let step = w.step;
    let [wire, before] = plan(&line, cover);
    let mut parts = vec![
        (format!("{side}/Wire/{name}/{step}"), wire),
        (format!("{side}/Before/{name}/{step}"), before),
    ];
    let course = (
        format!("{side}/Wire/{name}/{step}"),
        floor(&rounded(&line, 1.5)),
        BOLD,
    );
    if let Some(contact) = contact {
        let way = dense(&if holder {
            route.clone()
        } else {
            flat(&route, -5.)
        });
        let far = |i: &usize| (way[*i] - contact).truncate().length();
        let near = (0..way.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
        let i = near.unwrap().min(way.len() - 5);
        // Turned up with the deck round its rear edge.
        let lid = dvec3(0., keyboard::D - 2.05, 0.42);
        let (s, c) = OPEN.to_radians().sin_cos();
        let up: Vec<_> = way
            .iter()
            .map(|&p| {
                let p = p - lid;
                dvec3(p.x, p.y * c + p.z * s, -p.y * s + p.z * c) + lid
            })
            .collect();
        let on = up[i + 4] - up[i];
        let mut curve = bend(
            route[0],
            dvec3(0., -4., 14.),
            -on / on.length() * 14.,
            up[i],
        );
        curve.extend(&up[i + 1..]);
        parts.push((format!("{side}/Open/{name}"), tube(&lean(&curve), WIRE)));
    }
    Ok(Drawn { parts, course })
}

/// The holders from their solder side, each with its wires. A bare end lies on the tab, under a drop of solder.
/// A wire points to where its way in the case is 21 mm from the middle of the holder.
pub fn tabs(g: &mut Guide, kit: &Kit, wires: &[Wire]) {
    for (n, name) in ["R1", "R2", "L1", "L2"].into_iter().enumerate() {
        let at = dvec3(0., -60. - 40. * n as f64, 0.);
        let turned = name == "L1";
        let s = if turned { -1. } else { 1. };
        for (part, q) in &kit.holder {
            g.floor(
                format!("Tab/{name}/{part}"),
                super::placed(q, at, if turned { 180. } else { 0. }),
            );
        }
        let (half, number) = name.split_at(1);
        let mut leads: Vec<_> = wires
            .iter()
            .filter(|w| w.half == half && w.from.starts_with(&format!("holder {number} ")))
            .collect();
        let sum: DVec3 = leads.iter().map(|w| w.route[0]).sum();
        let middle = sum.truncate() / leads.len() as f64 - glam::dvec2(1.3 * s, 0.);
        leads.sort_by(|a, b| a.from.cmp(&b.from));
        let mut feet: IndexMap<char, Vec<DVec3>> = IndexMap::new();
        for (lift, w) in leads.into_iter().enumerate() {
            let way: Vec<_> = w.route.iter().map(|p| p.truncate() - middle).collect();
            let way: Vec<_> = way
                .windows(2)
                .flat_map(|p| linspace(0., 1., 50).map(|t| p[0] + (p[1] - p[0]) * t))
                .collect();
            let out = way.iter().find(|p| p.length() > 21.).unwrap_or(&way[0]);
            let pole = w.from.chars().last().unwrap();
            let key = format!("{pole} {}", w.name);
            let foot = dvec3(s * if pole == '+' { 13.3 } else { -10.7 }, 0., 0.13);
            let to = out.extend(0.) - foot.with_z(0.);
            let to = to / to.length();
            feet.entry(pole).or_default().push(foot);
            let core = [foot - to * 0.5 + at, foot + to * 2.1 + at];
            g.floor(format!("Tab/{name}/Core/{key}"), skin(&core, 0.25, 16));
            // One over the other where they cross.
            let high = 0.3 + 0.6 * lift as f64;
            let line = [foot + to * 2., foot + to * 2.6, out.extend(high)];
            g.wire(format!("Tab/{name}/Wire/{key}"), &line.map(|p| p + at));
        }
        for (pole, spots) in feet {
            let [x, y, _] = (spots.iter().sum::<DVec3>() / spots.len() as f64 + at).to_array();
            let drop = M::sphere(1., 64)
                .scale(1.1, 0.55 + 0.2 * spots.len() as f64, 0.45)
                .translate(x, y, 0.);
            let half = &drop ^ &block(-1e3, 1e3, -1e3, 1e3, 0., 9.);
            g.floor(format!("Tab/{name}/Solder/{pole}"), &half);
        }
    }
}

/// Moves the ends of every wire onto the middle of its solder joints.
pub fn join(g: &mut Guide, wires: &[Wire]) -> Result<()> {
    for w in wires {
        let (side, step) = (&w.half, w.step);
        if w.from.starts_with("holder ") {
            let name = w.end();
            let leg = match name {
                "B1" => "J3 1",
                "B2" => "J3 2",
                "G2" => "J4 3",
                "G3" => "J4 4",
                _ => anyhow::bail!("no hole {name} for a holder"),
            };
            let ends = [
                g.joint(&format!("{side}/Back/Port/Joint/{leg}"))?,
                g.joint(&format!("{side}/Joint/holder/{}", &w.from[7..]))?,
            ];
            g.ends(&format!("{side}/Wire/{name}/1"), ends)?;
            continue;
        }
        let key = format!("{side}/Wire/{}/{step}", w.name);
        let Some(route) = g.routes.get(&key) else {
            continue;
        };
        let old = [route.points[0], route.points[route.points.len() - 1]];
        let mut ends = old;
        for (i, pad) in [&w.from, &w.to].into_iter().enumerate() {
            let name = match pad.strip_prefix("XIAO ") {
                Some(pin) => format!("{side}/Back/Joint/XIAO/{pin}"),
                None => format!("{side}/Joint/{}/{}", w.name, step + i - 1),
            };
            ends[i] = g.joint(&name)?;
            let off = DVec3::from(ends[i]).distance(old[i].into());
            ensure!(off < 0.01, "{key} ends {off:.3} from {name}");
        }
        g.ends(&key, ends)?;
    }
    Ok(())
}
