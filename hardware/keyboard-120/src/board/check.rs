//! What KiCad cannot know: the posts of the case under the domes, the iron, the seats, and files that are current.
use super::{Board, POST, Part, foot::field::*, names, pcb::VIA, router};
use crate::P;
use anyhow::{Result, ensure};
use keyboard_pro::board::router::Tracks;
use std::fs;

/// The iron needs this much between a pad soldered by hand and a part fitted before.
const IRON: f64 = 2.0;

pub fn far(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// The point of a rectangle x, x, y, y next to p.
pub fn near(p: P, [a, b, c, d]: [f64; 4]) -> P {
    [p[0].clamp(a, b), p[1].clamp(c, d)]
}
/// The point of a line next to p.
pub fn beside(p: P, [a, b]: [P; 2]) -> P {
    let d = [b[0] - a[0], b[1] - a[1]];
    let u = (p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1];
    let u = (u / (d[0] * d[0] + d[1] * d[1]).max(1e-9)).clamp(0., 1.);
    [a[0] + u * d[0], a[1] + u * d[1]]
}

/// Parts and vias over the posts.
fn posts(b: &Board, vias: &[(String, P)]) -> Vec<String> {
    let mut out = vec![];
    for k in &b.keys {
        if b.design.wired().is_some() {
            let near = |p: P| (p[1] - k.at[1]).abs() < router::RIB - 0.01;
            let hit = vias.iter().filter(|v| near(v.1));
            out.extend(hit.map(|v| format!("a via of {} over the rib of {}", v.0, k.id)));
            continue;
        }
        // The flat module has its own room in the posts beside it.
        for p in b.parts.iter().filter(|p| p.id != "A1") {
            if p.body().is_some_and(|r| far(near(k.at, r), k.at) < POST) {
                out.push(format!("{} over the post of {}", p.id, k.id));
            }
        }
        let hit = vias.iter().any(|v| far(v.1, k.at) < POST + VIA[0] / 2.);
        if hit {
            out.push(format!("a via over the post of {}", k.id));
        }
    }
    out
}

/// The data lines of the computer stay beside each other over the ground, without a via.
fn pair(b: &Board, t: &Tracks) -> Vec<String> {
    if b.design.wired().is_none() {
        return vec![];
    }
    let host = |net: &str| net.starts_with("USB_");
    let vias = t.vias.iter().filter(|v| host(&v.0)).map(|v| &v.0);
    let over = t.wires.iter().filter(|w| host(&w.net) && w.layer != "B.Cu");
    let over = over.map(|w| &w.net);
    let all = vias.chain(over);
    all.map(|n| format!("{n} leaves the underside")).collect()
}

/// Parts on the underside of a wired board that lie on each other, on a hole or over the edge. Sizes with their pads.
pub fn crowded(b: &Board) -> Vec<String> {
    const AIR: f64 = 0.10;
    let about = |p: &Part, [x, y]: P, [w, h]: P| {
        let [x, y] = p.place([x, y]);
        [x - w / 2., x + w / 2., y - h / 2., y + h / 2.]
    };
    let mut all: Vec<(&str, [f64; 4])> = vec![];
    for p in b.parts.iter() {
        let f = &p.foot;
        let pads = f.pads.iter().map(|q| about(p, q.at, q.size));
        let slots = f.slots.iter().map(|q| about(p, q.at, q.size));
        let holes = f.holes.iter().map(|h| about(p, [h[0], h[1]], [h[2], h[3]]));
        all.extend(
            pads.chain(slots)
                .chain(holes)
                .chain(p.body())
                .map(|q| (&p.id[..], q)),
        );
    }
    let pairs = all
        .iter()
        .enumerate()
        .flat_map(|(i, a)| all[..i].iter().map(move |c| (a, c)));
    let near = pairs
        .filter(|(a, c)| a.0 != c.0)
        .filter_map(|((n, a), (m, c))| {
            let gap = (a[0] - c[1])
                .max(c[0] - a[1])
                .max(a[2] - c[3])
                .max(c[2] - a[3]);
            (gap < AIR).then(|| format!("{n} and {m}: {gap:.2} between them"))
        });
    let mut out: Vec<_> = near.collect();
    // The shells of the sockets pass the edge at the rear; their pads do not.
    for (n, [x, x2, y, y2]) in all.iter().filter(|q| !q.0.starts_with(['J', 'H'])) {
        let corners = [
            [x - 0.3, y - 0.3],
            [x2 + 0.3, y - 0.3],
            [x - 0.3, y2 + 0.3],
            [x2 + 0.3, y2 + 0.3],
        ];
        if corners.iter().any(|c| !b.inside(*c)) {
            out.push(format!("{n} over the edge"));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Room round the pads for the iron.
fn iron(b: &Board) -> Vec<String> {
    let mut out = vec![];
    let placed: Vec<&Part> = b.parts.iter().filter(|p| !p.lcsc.is_empty()).collect();
    for p in b.parts.iter().filter(|p| p.foot.hand) {
        for q in &p.foot.pads {
            let ([x, y], [w, h]) = (p.place(q.at), q.size.map(|v| v / 2.));
            for (o, [a, b, c, d]) in placed.iter().filter_map(|o| Some((o, o.body()?))) {
                let gap = [(a - x - w).max(x - w - b), (c - y - h).max(y - h - d)];
                let gap = gap[0].max(0.).hypot(gap[1].max(0.));
                if gap < IRON {
                    out.push(format!("{gap:.2} between {} {} and {}", p.id, q.n, o.id));
                }
            }
        }
    }
    out
}

pub fn board(b: &Board) -> Result<()> {
    let (name, tracks) = (b.design.name, b.tracks()?);
    for (path, text) in b.files(&tracks)? {
        let same = fs::read_to_string(&path).is_ok_and(|old| old == text);
        ensure!(same, "{} is not current", path.display());
    }
    let mut faults = [
        posts(b, &tracks.vias),
        pair(b, &tracks),
        iron(b),
        names::check(b),
    ]
    .concat();
    let outside = b.parts.iter().filter(|p| !b.inside(p.at));
    faults.extend(outside.map(|p| format!("{} lies outside the board", p.id)));
    // A track comes to a field only at the end of a lead.
    for k in b.parts.iter() {
        let Some(f) = &k.foot.field else { continue };
        for w in tracks.wires.iter().filter(|w| w.layer == "F.Cu") {
            let lead = |p: &P| {
                let y = (p[1] - k.at[1]).abs();
                (p[0] - k.at[0]).abs() < 0.01
                    && [LEAD, LEAD_SHORT].iter().any(|l| (y - l).abs() < 0.01)
            };
            let ends = [w.from, w.to];
            let gap = far(beside(k.at, ends), k.at) - w.width / 2.;
            if gap < f.seat - 0.01 && !ends.iter().any(lead) {
                faults.push(format!("a track of {} in the field of {}", w.net, k.value));
            }
        }
    }
    ensure!(faults.is_empty(), "{name}: {}", faults.join("\n"));
    let placed = b.parts.iter().filter(|p| !p.lcsc.is_empty()).count();
    println!(
        "{name}: {placed} placed parts, {} fields, {} vias, all with their room",
        b.keys.len(),
        tracks.vias.len()
    );
    Ok(())
}
