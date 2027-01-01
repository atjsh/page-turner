//! Part list and positions for JLCPCB, and their check against the paste layer of the gerber files.
use super::{
    Board, Part,
    foot::{Kind, Pad},
    turned,
};
use crate::P;
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, f64::consts::TAU, fs};

/// The board lies at x + 10, y - 110 in the gerber files.
fn file(p: P) -> P {
    [p[0] + 10., p[1] - 110.]
}

/// Turn at JLCPCB: anticlockwise, seen on the upper side of the part, here from below. Found from the pins by number,
/// so that polarity counts. Returns the turn and the largest distance of a pin from its pad.
fn turn(p: &Part) -> (f64, f64) {
    let mid = p.place(p.foot.middle);
    nearest(p.foot.zero, |n| {
        let pad = p.foot.pads.iter().find(|q| q.n == n).expect("a pad");
        let at = p.place([pad.x, pad.y]);
        [mid[0] - at[0], at[1] - mid[1]]
    })
}
/// The turn that brings the pins of the library to their pads, given from the middle of the part.
pub fn nearest(zero: &[(&str, f64, f64)], pad: impl Fn(&str) -> P) -> (f64, f64) {
    let far = |r: f64| {
        let far = zero.iter().map(|&(n, x, y)| {
            let (real, lib) = (pad(n), turned([x, y], r));
            // Chips have a unit pitch in the table, only their direction counts.
            let k = match zero.len() {
                2 => real[0].hypot(real[1]) / x.hypot(y),
                _ => 1.,
            };
            (real[0] - k * lib[0]).hypot(real[1] - k * lib[1])
        });
        far.fold(0., f64::max)
    };
    let turns = [0., 90., 180., 270.].map(|r| (r, far(r)));
    let best = turns.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
    best.expect("four turns")
}

fn placed<'a>(b: &'a Board) -> impl Iterator<Item = &'a Part> {
    b.parts.iter().filter(|p| !p.lcsc.is_empty())
}

pub fn bom(b: &Board) -> String {
    let foot = |p: &Part| p.foot.name.trim_end_matches("_under");
    list(placed(b).map(|p| [&p.id, p.mpn, foot(p), p.lcsc]))
}

/// A part list out of name, part, footprint and number at LCSC of each part.
pub fn list<'a>(parts: impl Iterator<Item = [&'a str; 4]>) -> String {
    let mut kinds: BTreeMap<&str, Vec<[&str; 4]>> = BTreeMap::new();
    parts.for_each(|p| kinds.entry(p[3]).or_default().push(p));
    let mut s = String::from("Comment,Designator,Footprint,JLCPCB Part #\n");
    for (lcsc, parts) in &kinds {
        let names: Vec<_> = parts.iter().map(|p| p[0]).collect();
        let [_, mpn, foot, _] = parts[0];
        s += &format!("{mpn},\"{}\",{foot},{lcsc}\n", names.join(","));
    }
    s
}

pub fn positions(b: &Board) -> String {
    let mut s = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
    for p in placed(b) {
        let [x, y] = file(p.place(p.foot.middle));
        s += &format!("{},{x:.3}mm,{y:.3}mm,Bottom,{:.0}\n", p.id, turn(p).0);
    }
    s
}

/// Middles of the paste openings of a gerber file, with half their size.
fn paste(text: &str) -> Vec<(P, P)> {
    let mut tools: BTreeMap<&str, P> = BTreeMap::new();
    let (mut out, mut tool, mut at) = (vec![], [0.; 2], [0.; 2]);
    for l in text.lines() {
        if let Some(d) = l.strip_prefix("%ADD") {
            let end = d.find(|c: char| !c.is_ascii_digit()).unwrap_or(0);
            let size = d.split(',').nth(1).unwrap_or("0").trim_end_matches("*%");
            let size: Vec<f64> = size.split('X').filter_map(|v| v.parse().ok()).collect();
            if let [w, rest @ ..] = &size[..] {
                tools.insert(&d[..end], [w / 2., rest.first().unwrap_or(w) / 2.]);
            }
        } else if let Some(d) = l.strip_prefix('D') {
            tool = tools.get(d.trim_end_matches('*')).copied().unwrap_or(tool);
        } else if let (true, Some((place, code))) = (l.starts_with(['X', 'Y']), l.split_once('D')) {
            for (axis, value) in ['X', 'Y'].into_iter().zip(&mut at) {
                if let Some((_, v)) = place.split_once(axis) {
                    let end = v.find(|c: char| !c.is_ascii_digit() && c != '-');
                    let v = v[..end.unwrap_or(v.len())].parse::<f64>();
                    *value = v.map_or(*value, |v| v / 1e6);
                }
            }
            if code.starts_with("03") {
                out.push((at, tool));
            }
        }
    }
    out
}

/// Every pin of a placed part meets a paste opening of its own as its position says, and none is left.
pub fn check(b: &Board) -> Result<()> {
    let name = b.design.name;
    let path = b.design.file(&format!("gerber/{name}-B_Paste.gbp"));
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let flashes = paste(&text);
    let mut used = vec![false; flashes.len()];
    for p in placed(b) {
        let pasted = |q: &&Pad| matches!(q.kind, Kind::Smd | Kind::Slot(..));
        for q in p.foot.pads.iter().filter(pasted) {
            let pad = file(p.place([q.x, q.y]));
            let near = |f: &(P, P)| (f.0[0] - pad[0]).hypot(f.0[1] - pad[1]) < 0.01;
            let found = flashes.iter().position(near);
            let i = found.with_context(|| format!("{} {}: no paste", p.id, q.n))?;
            ensure!(!used[i], "{}: paste used twice", p.id);
            used[i] = true;
        }
        let (r, far) = turn(p);
        ensure!(far < 1.0, "{}: a pin {far:.2} from its pad", p.id);
        // Chips have only a direction in the table.
        if p.foot.zero.len() == 2 && p.foot.top.is_none() {
            continue;
        }
        let mid = file(p.place(p.foot.middle));
        for &(n, x, y) in p.foot.zero {
            let v = turned([x, y], r);
            let pin = [mid[0] - v[0], mid[1] + v[1]];
            let on = flashes.iter().any(|(c, s)| {
                let half = s[0].max(s[1]);
                (c[0] - pin[0]).abs() < half && (c[1] - pin[1]).abs() < half
            });
            ensure!(on, "{} pin {n} beside its pad", p.id);
        }
    }
    let rest = used.iter().filter(|u| !**u).count();
    ensure!(rest == 0, "{rest} paste openings without a part");
    println!(
        "{name}: {} placed parts on {} paste openings",
        placed(b).count(),
        flashes.len()
    );
    Ok(())
}

/// Joints by hand between the placed parts need a free way for the iron from some side: 4 of 16 directions.
pub fn reach(b: &Board) -> Vec<String> {
    let bodies: Vec<_> = placed(b)
        .flat_map(|p| {
            p.foot
                .under
                .iter()
                .map(|&[a, b, c, d, _]| p.rect([a, b, c, d]))
        })
        .collect();
    let mut out = vec![];
    for p in b.parts.iter().filter(|p| p.lcsc.is_empty()) {
        for q in p.foot.pads.iter().filter(|q| p.nets.contains_key(q.n)) {
            let at = p.place([q.x, q.y]);
            let free = (0..16).filter(|&i| {
                let (s, c) = (TAU * f64::from(i) / 16.).sin_cos();
                // From the joint outwards, a tip 0.8 wide at first and 2.0 further out.
                (0..=24).all(|k| {
                    let d = f64::from(k) * 0.25;
                    let half = if d < 2. { 0.4 } else { 1.0 };
                    let tip = [at[0] + (d + 0.3) * c, at[1] + (d + 0.3) * s];
                    bodies.iter().all(|t| super::far(t, tip) >= half)
                })
            });
            let free = free.count();
            if free < 4 {
                out.push(format!(
                    "{} {}: iron from {free} of 16 directions",
                    p.id, q.n
                ));
            }
        }
    }
    out
}
