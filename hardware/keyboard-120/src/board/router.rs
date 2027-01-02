//! The file for the router Freerouting, and its answer. Micrometres, y to the rear.
use super::{
    Board, POST,
    foot::socket,
    pcb::{GAP, POWER, SIGNAL, VIA},
};
use crate::P;
use anyhow::Result;
use keyboard_pro::board::router::{Tracks, session};
use std::{collections::BTreeMap, fmt::Write};

/// Nets with wide tracks.
const WIDE: [&str; 10] = [
    "3V3", "5V", "B1", "B2", "BUF", "CELL+", "FUSED", "GND", "OUT", "VSW",
];
/// Width that marks the outer end of a lead, which belongs to its footprint.
const LEAD: f64 = 0.24;
/// The router keeps 0.10 more than its boundary.
const INSET: f64 = 0.25;
/// Radius without copper round a screw.
const SCREW: f64 = 3.5;
const SIDES: [&str; 2] = ["F.Cu", "B.Cu"];

/// Those of a board.
pub fn power<'b>(b: &'b Board) -> impl Iterator<Item = &'static str> + use<'b> {
    let has = |n: &&str| b.parts.iter().any(|p| p.nets.values().any(|v| v == n));
    WIDE.into_iter().filter(has)
}

fn um(v: f64) -> i64 {
    (v * 1000.).round() as i64
}
fn path(points: &[P]) -> String {
    let points = points.iter().map(|p| format!(" {} {}", um(p[0]), um(p[1])));
    points.collect()
}

/// The outline moved inwards. All its sides lie along x or y, the inside to their left.
fn boundary(edge: &[P]) -> Vec<P> {
    let k = edge.len();
    let normal = |a: P, b: P| {
        let sign = |v: f64| if v.abs() > 1e-9 { v.signum() } else { 0. };
        [-sign(b[1] - a[1]), sign(b[0] - a[0])]
    };
    let corner = |i: usize| {
        let (a, c, d) = (edge[(i + k - 1) % k], edge[i % k], edge[(i + 1) % k]);
        let (m, n) = (normal(a, c), normal(c, d));
        [c[0] + INSET * (m[0] + n[0]), c[1] + INSET * (m[1] + n[1])]
    };
    (0..=k).map(corner).collect()
}

/// Areas without tracks: antenna, XIAO, holes, posts and the seats of the domes.
fn keepouts(b: &Board) -> Result<String> {
    let mut s = String::new();
    for (name, layer, [x, x2, y, y2]) in [("a", "F.Cu", b.antenna), ("m", "B.Cu", b.under)] {
        let [x, y, x2, y2] = [x, y, x2, y2].map(um);
        writeln!(s, "  (keepout {name} (rect {layer} {x} {y} {x2} {y2}))")?;
    }
    let holes = b.parts.iter().flat_map(|p| {
        let screw = p.id.starts_with('H');
        p.foot.holes.iter().map(move |h| {
            let r = if screw {
                (SCREW - GAP).max(h[2] / 2. + 0.4)
            } else {
                h[2] / 2. + 0.1
            };
            (p.place([h[0], h[1]]), r)
        })
    });
    let circle = |[x, y]: P, r: f64| format!("{} {} {}", um(2. * r), um(x), um(y));
    for (i, (p, r)) in holes.enumerate() {
        for l in SIDES {
            writeln!(s, "  (keepout h{i}{l} (circle {l} {}))", circle(p, r))?;
        }
    }
    for (i, k) in b.keys.iter().enumerate() {
        let post = circle(k.at, POST);
        writeln!(s, "  (via_keepout p{i} (circle B.Cu {post}))")?;
    }
    for (i, p) in b.parts.iter().enumerate() {
        if let Some(f) = &p.foot.field {
            let seat = circle(p.at, f.seat - GAP);
            writeln!(s, "  (keepout f{i} (circle F.Cu {seat}))")?;
        }
    }
    Ok(s)
}

#[derive(Default)]
struct Library<'a> {
    images: String,
    stacks: BTreeMap<String, String>,
    nets: BTreeMap<&'a str, String>,
    leads: String,
}
impl<'a> Library<'a> {
    fn part(&mut self, p: &'a super::Part) -> Result<()> {
        let mut pins = String::new();
        let mut count = 0;
        let mut pin = |stack: String, shape: String, n: &str, at: P| {
            pins += &format!(" (pin {stack} {count} {} {})", um(at[0]), um(at[1]));
            self.stacks.insert(stack, shape);
            if let Some(net) = p.nets.get(n) {
                *self.nets.entry(net).or_default() += &format!(" {}-{count}", p.id);
            }
            count += 1;
        };
        for q in &p.foot.pads {
            let [w, h] = q.size.map(|v| um(v / 2.));
            let shape = format!("(shape (rect B.Cu -{w} -{h} {w} {h}))");
            pin(format!("R{w}x{h}"), shape, q.n, q.at);
        }
        for &(n, at, long) in &p.foot.legs {
            let [w, h] = socket::ring(long).map(|v| um(v / 2.));
            let shape = SIDES.map(|l| format!("(shape (rect {l} -{w} -{h} {w} {h}))"));
            pin(format!("Leg{h}"), shape.join(" "), n, at);
        }
        for (n, comb) in ["1", "2"]
            .into_iter()
            .zip(p.foot.field.iter().flat_map(|f| &f.combs))
        {
            let f = p.foot.field.as_ref().expect("a field");
            let a = *comb[0].path.last().expect("a lead");
            let round = |l: &str, d: f64| format!("(shape (circle {l} {}))", um(d));
            if f.vias.iter().any(|v| v.1 == a) {
                let shape = SIDES.map(|l| round(l, VIA[0]));
                pin("LeadVia".into(), shape.join(" "), n, a);
            } else {
                pin("Lead".into(), round("F.Cu", comb[0].width), n, a);
            }
            if a[1].abs() > f.seat {
                // What stands out of the closed seat.
                let from = p.place([0., a[1].signum() * (f.seat - GAP)]);
                writeln!(
                    self.leads,
                    "  (wire (path F.Cu {}{}) (net \"{}\") (type protect))",
                    um(LEAD),
                    path(&[from, p.place(a)]),
                    p.nets[n]
                )?;
            }
        }
        writeln!(self.images, "  (image I{}{pins})", p.id)?;
        Ok(())
    }
}

pub fn dsn(b: &Board) -> Result<String> {
    let gap = um(GAP) + 5;
    let mut lib = Library::default();
    let mut place = String::new();
    for p in b.parts.iter().filter(|p| !p.nets.is_empty()) {
        lib.part(p)?;
        let [x, y] = p.at.map(um);
        writeln!(
            place,
            "  (component I{0} (place {0} {x} {y} front 0))",
            p.id
        )?;
    }
    let mut s = format!(
        "(pcb {}\n (parser (string_quote \") (space_in_quoted_tokens on) (host_cad gen) (host_version 1))\n (resolution um 10)\n (unit um)\n (structure\n  (layer F.Cu (type signal))\n  (layer B.Cu (type signal))\n",
        b.design.name
    );
    writeln!(s, "  (boundary (path pcb 0{}))", path(&boundary(&b.edge)))?;
    s += &keepouts(b)?;
    writeln!(
        s,
        "  (via Via)\n  (rule (width {}) (clearance {gap}))\n )",
        um(SIGNAL)
    )?;
    write!(s, " (placement\n{place} )\n (library\n{}", lib.images)?;
    for (name, shape) in &lib.stacks {
        writeln!(s, "  (padstack {name} {shape} (attach off))")?;
    }
    let via = SIDES.map(|l| format!("(shape (circle {l} {}))", um(VIA[0])));
    writeln!(
        s,
        "  (padstack Via {} (attach off))\n )\n (network",
        via.join(" ")
    )?;
    for (net, pins) in &lib.nets {
        writeln!(s, "  (net \"{net}\" (pins{pins}))")?;
    }
    for (class, width, wide) in [("signal", SIGNAL, false), ("power", POWER, true)] {
        let list = lib.nets.keys().filter(|n| WIDE.contains(n) == wide);
        let list: String = list.map(|n| format!(" \"{n}\"")).collect();
        writeln!(
            s,
            "  (class {class}{list} (circuit (use_via Via)) (rule (width {}) (clearance {gap})))",
            um(width)
        )?;
    }
    Ok(s + " )\n (wiring\n" + &lib.leads + " )\n)\n")
}

/// The tracks of a session file, without the leads.
pub fn read(text: &str) -> Tracks {
    let mut t = session(text);
    t.wires.retain(|w| (w.width - LEAD).abs() > 0.005);
    t
}
