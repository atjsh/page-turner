//! Tracks: from the board file, from a session file of the router Freerouting, and the file for it.
use super::{Board, foot::Kind};
use crate::P;
use anyhow::{Result, ensure};
use lexpr::Value;
use pcb_check::{all, field, text};
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

#[derive(Default)]
pub struct Tracks {
    pub wires: Vec<Wire>,
    pub vias: Vec<(String, P)>,
}
pub struct Wire {
    pub net: String,
    pub layer: String,
    pub width: f64,
    pub from: P,
    pub to: P,
}

/// Nets with wide tracks.
const POWER: [&str; 12] = [
    "BUF", "GND", "3V3", "5V", "VSW", "CELL+", "B1", "B2", "OUT", "FUSED", "A", "D12",
];

/// The tracks of a board file. `frame` leads from the sheet to the board.
pub fn stored(path: &Path, frame: fn(P) -> P) -> Result<Tracks> {
    let doc = lexpr::from_str(&fs::read_to_string(path)?)?;
    let point = |v: &Value, key: &'static str| -> Result<P> {
        let p = field(v, key)?;
        let [x, y] = [1, 2].map(|i| p.get(i).and_then(Value::as_f64));
        ensure!(x.is_some() && y.is_some(), "a track without its place");
        Ok(frame([x.unwrap_or(0.), y.unwrap_or(0.)]))
    };
    let net = |v: &Value| -> Result<String> {
        Ok(text(field(v, "net")?, 1)?.trim_start_matches('/').into())
    };
    let wire = |v: &Value| {
        Ok(Wire {
            net: net(v)?,
            layer: text(field(v, "layer")?, 1)?.into(),
            width: field(v, "width")?
                .get(1)
                .and_then(Value::as_f64)
                .unwrap_or(0.),
            from: point(v, "start")?,
            to: point(v, "end")?,
        })
    };
    Ok(Tracks {
        wires: all(&doc, "segment").map(wire).collect::<Result<_>>()?,
        vias: all(&doc, "via")
            .map(|v| Ok((net(v)?, point(v, "at")?)))
            .collect::<Result<_>>()?,
    })
}

fn um(v: f64) -> String {
    format!("{:.0}", v * 1000.)
}

/// The outline moved inwards, as the router keeps only its usual clearance there.
fn inset(edge: &[P], d: f64) -> Vec<P> {
    // Drop doubled points first.
    let mut p: Vec<P> = vec![];
    for q in edge {
        if p.last()
            .is_none_or(|l: &P| (l[0] - q[0]).hypot(l[1] - q[1]) > 0.01)
        {
            p.push(*q);
        }
    }
    let k = p.len();
    // Clockwise: the inside is on the right.
    let normal = |a: P, b: P| {
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let l = x.hypot(y);
        [y / l, -x / l]
    };
    let corner = |i: usize| {
        let (a, b, c) = (p[(i + k - 1) % k], p[i], p[(i + 1) % k]);
        let (m, n) = (normal(a, b), normal(b, c));
        let f = d / (1. + m[0] * n[0] + m[1] * n[1]).max(0.3);
        [b[0] + f * (m[0] + n[0]), b[1] + f * (m[1] + n[1])]
    };
    (0..k).map(corner).collect()
}

/// The board for the router.
pub fn dsn(b: &Board) -> Result<String> {
    let mut s = String::new();
    writeln!(
        s,
        "(pcb {}\n (parser (string_quote \") (space_in_quoted_tokens on) (host_cad gen) (host_version 1))",
        b.design.name
    )?;
    s += " (resolution um 10)\n (unit um)\n (structure\n  (layer F.Cu (type signal) (property (index 0)))\n  (layer B.Cu (type signal) (property (index 1)))\n";
    let mut edge = inset(&b.edge, 0.14);
    edge.push(edge[0]);
    let points = edge.iter().map(|q| format!("{} {} ", um(q[0]), um(q[1])));
    writeln!(
        s,
        "  (boundary (path pcb 0 {}))",
        points.collect::<String>()
    )?;
    const SIDES: [&str; 2] = ["F.Cu", "B.Cu"];
    for (i, [x, x2, y, y2]) in b.empty.iter().enumerate() {
        for l in SIDES {
            writeln!(
                s,
                "  (keepout \"antenna{i}{l}\" (rect {l} {} {} {} {}))",
                um(*x),
                um(*y),
                um(*x2),
                um(*y2)
            )?;
        }
    }
    for p in &b.parts {
        let bare = p.foot.pads.iter().filter(|q| q.kind == Kind::Bare);
        let bare = bare.map(|q| [q.x, q.y, q.w / 2. + 0.13]);
        for (i, [x, y, r]) in bare.chain(p.foot.free.iter().copied()).enumerate() {
            let [x, y] = p.place([x, y]).map(um);
            for l in SIDES {
                writeln!(
                    s,
                    "  (keepout \"{}h{i}{l}\" (circle {l} {} {x} {y}))",
                    p.id,
                    um(2. * r)
                )?;
            }
        }
    }
    s += "  (via Via)\n  (rule (width 250) (clearance 190) (clearance 190 (type default_smd)) (clearance 50 (type smd_smd)))\n )\n";

    // Every pad gets a shape of its own in the frame of its footprint, turned with it.
    let mut images = BTreeMap::new();
    let mut stacks = BTreeMap::new();
    for p in &b.parts {
        let mut pins = String::new();
        for (i, q) in p.foot.pads.iter().enumerate() {
            let (round, layers) = match q.kind {
                Kind::Bare => continue,
                Kind::Hole(_, square) => (!square, &SIDES[..]),
                Kind::Slot(..) => (false, &SIDES[..]),
                Kind::Under(_) => (true, &SIDES[..]),
                Kind::Smd => (false, &SIDES[1..]),
            };
            let word = if round {
                "Round"
            } else if layers.len() == 2 {
                "Square"
            } else {
                "Rect"
            };
            let name = format!("{word}{}x{}", um(q.w), um(q.h));
            let (w, h) = (um(q.w / 2.), um(q.h / 2.));
            let shape = |l: &&str| match round {
                true => format!("(shape (circle {l} {}))", um(q.w)),
                false => format!("(shape (rect {l} -{w} -{h} {w} {h}))"),
            };
            stacks.insert(name.clone(), layers.iter().map(shape).collect::<String>());
            write!(pins, " (pin {name} {i} {} {})", um(q.x), um(q.y))?;
        }
        if !pins.is_empty() {
            images.insert(p.foot.name, pins);
        }
    }
    s += " (placement\n";
    for p in b.parts.iter().filter(|p| images.contains_key(p.foot.name)) {
        let [x, y] = p.at.map(um);
        writeln!(
            s,
            "  (component {} (place {} {x} {y} front {:.0}))",
            p.foot.name, p.id, p.turn
        )?;
    }
    s += " )\n (library\n";
    for (name, pins) in &images {
        writeln!(s, "  (image {name}{pins})")?;
    }
    for (name, shapes) in &stacks {
        writeln!(s, "  (padstack {name} {shapes} (attach off))")?;
    }
    s += "  (padstack Via (shape (circle F.Cu 600)) (shape (circle B.Cu 600)) (attach off))\n )\n (network\n";
    let mut nets: BTreeMap<&str, String> = BTreeMap::new();
    for p in &b.parts {
        for (i, q) in p.foot.pads.iter().enumerate() {
            if let Some(net) = p.nets.get(q.n) {
                *nets.entry(net).or_default() += &format!(" {}-{i}", p.id);
            }
        }
    }
    for (name, pins) in &nets {
        writeln!(s, "  (net \"{name}\" (pins{pins}))")?;
    }
    for (name, width, power) in [("signal", 250, false), ("power", 500, true)] {
        let list = nets.keys().filter(|n| POWER.contains(n) == power);
        let list: String = list.map(|n| format!("\"{n}\" ")).collect();
        writeln!(
            s,
            "  (class {name} {list}(circuit (use_via Via)) (rule (width {width}) (clearance 190)))"
        )?;
    }
    Ok(s + " )\n (wiring)\n)\n")
}

/// The tracks of a session file.
pub fn session(text: &str) -> Tracks {
    let mut out = Tracks::default();
    let clean = text.replace('(', " ( ").replace(')', " ) ");
    let words: Vec<&str> = clean.split_whitespace().collect();
    let Some(start) = words.iter().position(|w| *w == "network_out") else {
        return out;
    };
    // The resolution of the wires is the last one before them: units in a micrometre.
    let scale = words[..start].windows(3).rfind(|w| w[0] == "resolution");
    let scale = scale.and_then(|w| w[2].parse().ok()).unwrap_or(10.) * 1000.;
    let num = |w: &str| w.parse::<f64>().ok().map(|v| v / scale);
    let mut net = String::new();
    for i in start..words.len() {
        match words[i] {
            "net" => net = words[i + 1].trim_matches('"').into(),
            "path" => {
                let layer = words[i + 1].to_owned();
                let v: Vec<f64> = words[i + 2..].iter().map_while(|w| num(w)).collect();
                let [width, points @ ..] = &v[..] else {
                    continue;
                };
                let p: Vec<P> = points.chunks_exact(2).map(|c| [c[0], c[1]]).collect();
                let pieces = p.windows(2).map(|w| (w[0], w[1]));
                let pieces = pieces.filter(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) > 0.002);
                out.wires.extend(pieces.map(|(from, to)| Wire {
                    net: net.clone(),
                    layer: layer.clone(),
                    width: width.max(0.15),
                    from,
                    to,
                }));
            }
            "via" => {
                if let (Some(x), Some(y)) = (num(words[i + 2]), num(words[i + 3])) {
                    out.vias.push((net.clone(), [x, y]));
                }
            }
            _ => {}
        }
    }
    drop_hops(&mut out);
    out
}

/// A piece under 0.6 mm between two holes of its own net, with nothing else on its layer, moves to the other layer.
fn drop_hops(t: &mut Tracks) {
    let near = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.005;
    for i in 0..t.wires.len() {
        let w = &t.wires[i];
        let (net, layer, ends) = (w.net.clone(), w.layer.clone(), [w.from, w.to]);
        let short = (ends[0][0] - ends[1][0]).hypot(ends[0][1] - ends[1][1]) < 0.6;
        let hole = |e: &P| t.vias.iter().any(|(n, p)| *n == net && near(*p, *e));
        let alone = !t.wires.iter().enumerate().any(|(j, o)| {
            let meets = |e: &P| near(o.from, *e) || near(o.to, *e);
            j != i && o.net == net && o.layer == layer && ends.iter().any(meets)
        });
        if short && ends.iter().all(hole) && alone {
            t.wires[i].layer = if layer == "F.Cu" { "B.Cu" } else { "F.Cu" }.into();
            t.vias
                .retain(|(n, p)| *n != net || !ends.iter().any(|e| near(*p, *e)));
        }
    }
}
