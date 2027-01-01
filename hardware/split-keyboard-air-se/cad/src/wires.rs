//! Wires and diodes under the deck. Between the keys they are those of the Split Keyboard Air. The wires to the small
//! board are in wires.csv of this product, with the legs that take another way here, and diodes.csv holds its diodes.
//! Both in the key frame, as in the Air.
use crate::{case::Half, places::*, plan};
use anyhow::{Context, Result, ensure};
use cad::{sweep::*, *};
use glam::DVec3;
use key_table::Diode;
use keyboard::{
    guide::wires::{self, WIRE, Wire},
    leads,
    moves::gap,
};

/// What the holes of the board are for, outer column first, each from the rear wall. One is free on the left.
pub const NETS: [[&str; 12]; 2] = [
    [
        "C0", "C1", "C2", "C3", "C4", "S3", "S5", "C5", "S0", "S4", "S1", "S2",
    ],
    [
        "S4", "C4", "C3", "S3", "C2", "C5", "S0", "C1", "C0", "S1", "S5", "S2",
    ],
];

/// All wires of a half.
pub fn all(r: usize) -> Result<Vec<Wire>> {
    let half = ["L", "R"][r];
    let own = wires::read(&root().join("manual/wires.csv"))?;
    let mut all = wires::read(&air().join("manual/wires.csv"))?;
    let matrix = |w: &Wire| w.name.len() == 2 && w.name.starts_with(['C', 'S']);
    all.retain(|w| matrix(w) && !own.iter().any(|o| same(o, w)));
    all.extend(own);
    all.retain(|w| w.half == half);
    Ok(all)
}
fn same(a: &Wire, b: &Wire) -> bool {
    (&a.half, &a.name, a.step) == (&b.half, &b.name, b.step)
}

/// The diodes of a half.
pub fn diodes(r: usize) -> Result<Vec<Diode>> {
    let mut table = csv::Reader::from_path(root().join("manual/diodes.csv"))?;
    let mut all: Vec<Diode> = table.deserialize().collect::<Result<_, _>>()?;
    all.retain(|d| d.key.starts_with(["L", "R"][r]));
    ensure!(all.len() == real(r).count(), "a diode for each key");
    Ok(all)
}

pub fn wire_solid(all: &[Wire]) -> M {
    union(
        &all.iter()
            .map(|w| leaded::wire(&w.route, WIRE))
            .collect::<Vec<_>>(),
    )
}
pub fn diode_solid(all: &[Diode]) -> M {
    union(&all.iter().flat_map(leads::diode).collect::<Vec<_>>())
}

/// A wire without its joints: the last 2.2 at each end stay out.
pub fn free(route: &[DVec3], from: f64, to: f64) -> Option<M> {
    let length: f64 = route.windows(2).map(|p| p[0].distance(p[1])).sum();
    let (from, to) = (from, length - to);
    let (mut at, mut out) = (0., vec![]);
    for p in route.windows(2) {
        let l = p[0].distance(p[1]);
        let (a, b) = ((from - at) / l, (to - at) / l);
        if a < 1. && b > 0. {
            out.extend([a.max(0.), b.min(1.)].map(|t| p[0] + (p[1] - p[0]) * t));
        }
        at += l;
    }
    out.dedup_by(|a, b| a.distance(*b) < 1e-6);
    (out.len() > 1).then(|| leaded::wire(&out, WIRE))
}

/// Every wire ends in its hole and follows its chain from key to key, and none touches the case, the board or a socket.
pub fn check(r: usize, h: &Half) -> Result<Vec<Report>> {
    let (wires, diodes) = (all(r)?, diodes(r)?);
    let frame = &h.case.frame;
    let mut report = Report::new(format!("{} wires and {} diodes", wires.len(), diodes.len()));
    let out = &mut report;
    let holes = plan::holes(r);
    let mut lengths = vec![];
    for w in wires.iter().filter(|w| w.step == 1) {
        let number: usize = w.from.strip_prefix("J3 ").context("a hole")?.parse()?;
        out.expect(
            NETS[r][number - 1] == w.name,
            format!("{} in {}", w.name, w.from),
        );
        let (p, [x, y]) = (frame.level(w.route[0]), holes[number - 1]);
        out.expect(
            (p.x - x).hypot(p.y - y) < 0.02,
            format!("{} misses its hole", w.name),
        );
        let chain: Vec<_> = wires
            .iter()
            .filter(|o| o.name == w.name && o.step > 1)
            .collect();
        let end = *w.route.last().context("its end")?;
        let ends = chain
            .iter()
            .flat_map(|o| [o.route[0], o.route[o.route.len() - 1]]);
        let met = ends.filter(|q| q.distance(end) < 0.1).count();
        out.expect(
            met == 1,
            format!("{} meets {met} wires at {}", w.name, w.to),
        );
        let long: f64 = w.route.windows(2).map(|p| p[0].distance(p[1])).sum();
        lengths.push(format!("{} {} {long:.0}", w.from, w.name));
    }
    out.expect(
        lengths.len() == [11, 12][r],
        format!("{} wires to the board", lengths.len()),
    );
    let parts: Vec<M> = wires
        .iter()
        .filter_map(|w| free(&w.route, if w.step == 1 { 2.6 } else { 2.2 }, 2.2))
        .collect();
    let (q, d) = (union(&parts), diode_solid(&diodes));
    let of = |name: &str| &h.parts[name];
    gap(out, "wires to base", &q, &h.base, 0.25);
    gap(out, "wires to small parts", &q, of("electronics"), 0.20);
    gap(out, "wires to board", &q, of("board"), 0.30);
    gap(out, "wires to deck", &q, &h.deck, 0.);
    gap(out, "wires to sockets", &q, of("sockets"), 0.);
    gap(out, "wires to stabilisers", &q, of("stabilisers"), 0.15);
    gap(out, "wires to screws", &q, of("screws"), 0.30);
    gap(out, "diodes to base", &d, &h.base, 0.30);
    gap(out, "diodes to small parts", &d, of("electronics"), 0.30);
    gap(out, "diodes to deck", &d, &h.deck, 0.);
    for (i, a) in parts.iter().enumerate() {
        // Their insulation may touch.
        for (j, b) in parts[..i].iter().enumerate() {
            let common = overlap(a, b);
            out.expect(
                common < 0.05,
                format!("wires {j} and {i} share {common:.3} mm³"),
            );
        }
    }
    out.notes
        .push(format!("length in the closed case: {}", lengths.join(", ")));
    let keys: Vec<_> = real(r).collect();
    Ok(vec![leads::diodes(&keys, lift, &diodes, 0.40)?, report])
}
