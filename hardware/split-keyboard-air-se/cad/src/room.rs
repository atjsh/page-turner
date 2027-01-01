//! The room of the parts on a board, and the checks of its files.
use crate::se::Part;
use crate::{board::*, places::*, plan};
use anyhow::{Result, ensure};
use keyboard_pro::board::router::Tracks;
use pcb_check::kicad;
use std::{collections::BTreeSet, fs};

/// Room of every part on the underside with its pads, and the holes: x from, x to, y from, y to, and whether it is round.
fn rooms(b: &Board) -> Vec<(String, plan::Rect, bool)> {
    let mut out = vec![];
    for p in &b.parts {
        let ([x, y], [w, d, _]) = (p.at, p.body);
        let mut at = [x - w / 2., x + w / 2., y - d / 2., y + d / 2.];
        for q in &p.pads {
            let (u, v) = (x + q.at[0], y + q.at[1]);
            let one = [
                u - q.size[0] / 2.,
                u + q.size[0] / 2.,
                v - q.size[1] / 2.,
                v + q.size[1] / 2.,
            ];
            if q.drill.is_some() || p.id.starts_with(['S', 'J']) {
                out.push((p.id.clone(), one, q.drill.is_some()));
            } else {
                at = [
                    at[0].min(one[0]),
                    at[1].max(one[1]),
                    at[2].min(one[2]),
                    at[3].max(one[3]),
                ];
            }
        }
        if w > 0. {
            out.push((p.id.clone(), at, false));
        }
    }
    out
}

/// Parts that lie on each other or on a hole.
fn crowded(b: &Board) -> Vec<String> {
    let all = rooms(b);
    let apart = |(a, round): (&plan::Rect, bool), (b, other): (&plan::Rect, bool)| {
        let (x, y, radius) = ((a[0] + a[1]) / 2., (a[2] + a[3]) / 2., (a[1] - a[0]) / 2.);
        match (round, other) {
            (true, true) => {
                (x - (b[0] + b[1]) / 2.).hypot(y - (b[2] + b[3]) / 2.) - radius - (b[1] - b[0]) / 2.
            }
            (true, false) => {
                (b[0] - x)
                    .max(x - b[1])
                    .max(0.)
                    .hypot((b[2] - y).max(y - b[3]).max(0.))
                    - radius
            }
            _ => (a[0] - b[1])
                .max(b[0] - a[1])
                .max(a[2] - b[3])
                .max(b[2] - a[3]),
        }
    };
    let pairs = all
        .iter()
        .enumerate()
        .flat_map(|(i, a)| all[..i].iter().map(move |b| (a, b)));
    let near = pairs.filter(|(a, b)| a.0 != b.0).filter_map(|(a, b)| {
        let (p, q) = if a.2 { (a, b) } else { (b, a) };
        let d = apart((&p.1, p.2), (&q.1, q.2));
        (d < 0.04).then(|| format!("{} on {} by {:.2}", a.0, b.0, -d))
    });
    near.collect()
}

/// Radius of the hole of a via.
const DRILL: f64 = 0.10;

/// Vias with their hole in a pad or at its edge: solder would run away. Only the pad under the processor has some.
fn leaking(b: &Board, t: &Tracks) -> Vec<String> {
    let flat = |p: &'_ Part| {
        let pads = p.pads.iter().filter(|q| q.drill.is_none() && q.n != "57");
        pads.map(|q| {
            (
                [p.at[0] + q.at[0], p.at[1] + q.at[1]],
                q.size,
                format!("{}.{}", p.id, q.n),
            )
        })
        .collect::<Vec<_>>()
    };
    let pads: Vec<_> = b.parts.iter().flat_map(flat).collect();
    let near = |v: P| {
        pads.iter().filter(move |(at, size, _)| {
            let [u, w] = [0, 1].map(|k| ((v[k] - at[k]).abs() - size[k] / 2.).max(0.));
            u.hypot(w) < DRILL + 0.005
        })
    };
    let found = t.vias.iter().flat_map(|(_, v)| near(*v));
    found.map(|(_, _, name)| name.clone()).collect()
}

/// Every small part with its pads as a block in the case.
pub fn blocks(r: usize) -> Vec<cad::M> {
    let b = Board::new(r);
    let zero = place(r, [0., 0.]);
    let back = |k: usize, v: f64| (v - zero[k]) * (place(r, [1., 1.])[k] - zero[k]);
    let all = rooms(&b)
        .into_iter()
        .filter(|(id, ..)| !id.starts_with('J'));
    let solid = all.map(|(_, [x0, x1, y0, y1], _)| {
        let [[a, b], [c, d]] = [[back(0, x0), back(0, x1)], [back(1, y0), back(1, y1)]];
        cad::block(
            a.min(b),
            a.max(b),
            c.min(d),
            c.max(d),
            TOP,
            TOP + plan::PARTS,
        )
    });
    solid.collect()
}

/// The bodies of the small parts, for pictures.
pub fn bodies(r: usize) -> Vec<cad::M> {
    let zero = place(r, [0., 0.]);
    let small = electronics(r)
        .into_iter()
        .filter(|p| !p.id.starts_with('J') && p.body[2] > 0.);
    let solid = small.map(|p| {
        let [x, y] = [0, 1].map(|k| (p.at[k] - zero[k]) * (place(r, [1., 1.])[k] - zero[k]));
        let [w, d, h] = p.body;
        cad::block(x - w / 2., x + w / 2., y - d / 2., y + d / 2., TOP, TOP + h)
    });
    solid.collect()
}

/// The files are current, KiCad finds nothing, and the net list of the drawing has every pad of the board.
pub fn check(r: usize) -> Result<()> {
    let b = Board::new(r);
    let name = b.name();
    let crowded = crowded(&b);
    ensure!(crowded.is_empty(), "{name}: {crowded:?}");
    let [pcb, sch] = ["pcb", "sch"].map(|end| b.file(&format!("{name}.kicad_{end}")));
    let tracks = b.tracks()?;
    let leaking = leaking(&b, &tracks);
    ensure!(leaking.is_empty(), "{name}: a via in the pads {leaking:?}");
    for (path, text) in b.files(&tracks, &fills(&fs::read_to_string(&pcb)?)) {
        let same = fs::read_to_string(&path).is_ok_and(|old| old == text);
        ensure!(same, "{} is not current", path.display());
    }
    let dir = tempfile::tempdir()?;
    let out = |file: &str| dir.path().join(file);
    kicad(
        &["sch", "erc", "--severity-all", "--exit-code-violations"],
        &sch,
        &out("erc"),
    )?;
    let rules = [
        "pcb",
        "drc",
        "--severity-all",
        "--all-track-errors",
        "--schematic-parity",
        "--exit-code-violations",
    ];
    kicad(&rules, &pcb, &out("drc"))?;
    kicad(
        &["sch", "export", "netlist", "--format", "kicadxml"],
        &sch,
        &out("net"),
    )?;
    let text = fs::read_to_string(out("net"))?;
    let doc = roxmltree::Document::parse(&text)?;
    let nets = doc.descendants().filter(|n| n.has_tag_name("net"));
    let drawn: BTreeSet<String> = nets
        .flat_map(|n| {
            let net = n
                .attribute("name")
                .unwrap_or_default()
                .trim_start_matches('/');
            let nodes = n.children().filter(|q| q.has_tag_name("node"));
            let pins = nodes.map(move |q| {
                let of = |key| q.attribute(key).unwrap_or_default();
                format!("{}.{} {net}", of("ref"), of("pin"))
            });
            pins.filter(|_| !net.starts_with("unconnected-"))
                .collect::<Vec<_>>()
        })
        .collect();
    let pads = b.parts.iter().flat_map(|p| {
        let pads = p.pads.iter().filter(|q| !q.net.is_empty());
        pads.map(|q| format!("{}.{} {}", p.id, q.n, q.net))
    });
    let pads: BTreeSet<String> = pads.collect();
    ensure!(
        drawn == pads,
        "drawing and board differ: {:?}",
        drawn.symmetric_difference(&pads)
    );
    // The data lines to the sockets stay on one side, over the ground.
    let host = |net: &str| net.starts_with("USB_");
    let under = tracks
        .wires
        .iter()
        .filter(|w| host(&w.net))
        .all(|w| w.layer == "B.Cu");
    ensure!(
        under && !tracks.vias.iter().any(|v| host(&v.0)),
        "{name}: a data line leaves the underside"
    );
    println!(
        "{name}: files, ERC, DRC, parity and {} connections OK",
        pads.len()
    );
    Ok(())
}
