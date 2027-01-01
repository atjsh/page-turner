//! The electronics of the wired keyboards on a board of this line.
#[path = "../../../keyboard-se/foot.rs"]
#[allow(dead_code)]
pub mod land;
#[path = "../../../keyboard-se/core.rs"]
pub mod se;
#[path = "../../../keyboard-se/sheet.rs"]
#[allow(clippy::duplicate_mod)]
pub mod sheet;
use super::{Foot, Part as Placed, foot, pcb::PAIR};
use crate::Wired;
use keyboard_pro::board::router::{Tracks, Wire};
use se::{P, Part};
use std::collections::BTreeMap;

/// Small parts to the right of the controller, turned so that their first pad is next to it.
const TURNED: [&str; 9] = ["R4", "R5", "C8", "C10", "C11", "C12", "C13", "C14", "C17"];

/// Parts beside their usual place, from the middle of the controller: the lines of the memory then run straight to it,
/// and the pads for the probes stand in the order of its pins.
const PLACES: [(&str, P); 9] = [
    ("U2", [9.6, -2.3]),
    ("R2", [9.6, -4.9]),
    ("C10", [5.2, -0.05]),
    ("C17", [4.7, -3.6]),
    ("C8", [4.7, -4.4]),
    ("TP3", [-6.6, 4.6]),
    ("TP4", [-8.4, 4.6]),
    ("TP5", [-10.2, 4.6]),
    ("TP6", [-12.0, 4.6]),
];

/// Pads that go through the board.
fn slots(p: &Part) -> impl Iterator<Item = (&se::Pad, P)> {
    p.pads.iter().filter_map(|q| Some((q, q.drill?)))
}

fn footprint(p: &Part) -> Foot {
    let [w, d, high] = p.body;
    let flat = p.pads.iter().filter(|q| q.drill.is_none());
    Foot {
        name: p.foot.into(),
        library: land::LIB,
        text: p.mpn,
        pads: flat
            .map(|q| foot::Pad {
                n: q.n,
                at: q.at,
                size: q.size,
            })
            .collect(),
        slots: slots(p)
            .filter(|(q, _)| !q.n.is_empty())
            .map(|(q, _)| foot::Slot {
                n: q.n,
                at: q.at,
                size: q.size,
            })
            .collect(),
        holes: slots(p)
            .filter(|(q, _)| q.n.is_empty())
            .map(|(q, [w, d])| [q.at[0], q.at[1], w, d])
            .collect(),
        body: (high > 0.).then_some(([-w / 2., w / 2., -d / 2., d / 2.], high)),
        turn: turn(p),
        // The factory picks the round jack at the middle of its contacts.
        middle: if p.foot == "PJ3585" { -0.6 } else { 0. },
        ..Foot::default()
    }
}

/// The turn of a part at JLCPCB, seen from below, as `interface.md` of the wired keyboards gives it.
fn turn(p: &Part) -> i32 {
    match (p.foot, &p.id[..]) {
        ("PJ3585", _) | (_, "U2" | "U3" | "U5" | "U6" | "U7" | "U9") => 270,
        ("HRO16", _) | (_, "U4" | "U8" | "Q1") => 180,
        (_, "U1") => 90,
        _ => 0,
    }
}

/// The electronics as the schematic and the board file take them.
pub fn bought(design: &Wired) -> Vec<Part> {
    let mouth = |x: f64| [x, foot::jack::MOUTH];
    let link = [design.link, foot::round::MOUTH];
    // The half with the computer is the one in the middle.
    let mut all = match design.computer {
        Some(x) => se::parts(design.chip, mouth(x), Some(link)),
        None => se::parts(design.chip, link, None),
    };
    for p in &mut all {
        if TURNED.contains(&&p.id[..]) {
            let [a, b] = [0, 1].map(|i| p.pads[i].net);
            (p.pads[0].net, p.pads[1].net) = (b, a);
        }
        let [x0, y0] = design.chip;
        if let Some((_, [x, y])) = PLACES.iter().find(|m| m.0 == p.id) {
            p.at = [x0 + x, y0 + y];
        }
        if let Some((_, [x, y])) = design.moved.iter().find(|m| m.0 == p.id) {
            p.at = [*x, *y];
        }
    }
    all
}

/// All parts of a half besides its matrix.
pub fn parts(design: &Wired) -> Vec<Placed> {
    let one = |p: Part| {
        let named = p.pads.iter().filter(|q| !q.net.is_empty());
        let nets: BTreeMap<_, _> = named.map(|q| (q.n, q.net.to_owned())).collect();
        Placed {
            foot: footprint(&p),
            id: p.id,
            value: p.value.to_owned(),
            at: p.at,
            label: None,
            nets,
            mpn: p.mpn,
            lcsc: p.lcsc,
        }
    };
    bought(design).into_iter().map(one).collect()
}

/// Tracks that are not left to the router: all on the underside without a change of the layer, over the ground.
pub fn fixed(design: &Wired) -> Tracks {
    let parts = bought(design);
    let part = |id: &str| parts.iter().find(|p| p.id == id).expect("a part");
    let pad = |id: &str, n: &str| -> P {
        let (part, n) = (part(id), n.to_owned());
        let pad = part.pads.iter().find(|q| q.n == n).expect("a pad");
        [part.at[0] + pad.at[0], part.at[1] + pad.at[1]]
    };
    let mut lines: Vec<(&str, Vec<P>)> = vec![];
    // The memory: three lines straight into its near side, three round it into the far one.
    let chip = |x: f64, y: f64| [design.chip[0] + x, design.chip[1] + y];
    for (net, pin, y, x, to) in [
        ("IO3", "7", -0.6, 6.0, -2.05),
        ("CLK", "6", -1.0, 5.9, -2.55),
        ("IO0", "5", -1.4, 5.8, -3.05),
    ] {
        let line = vec![
            chip(3.5, y),
            chip(x, y),
            chip(x + y - to, to),
            pad("U2", pin),
        ];
        lines.push((net, line));
    }
    for (net, pin, y, x, low, far) in [
        ("IO2", "3", -1.8, 5.7, -3.42, 11.72),
        ("IO1", "2", -2.2, 5.6, -3.72, 12.02),
        ("CS", "1", -2.6, 5.5, -4.02, 12.32),
    ] {
        let mut line = vec![chip(3.5, y), chip(x, y), chip(x + y - low, low)];
        let end = pad("U2", pin);
        line.extend([chip(far, low), [chip(far, 0.)[0], end[1]], end]);
        lines.push((net, line));
    }
    let bias = pad("R2", "1");
    lines.push(("CS", vec![[bias[0], chip(0., -4.02)[1]], bias]));
    // The clock of the probe leaves its pin inwards: the parts beside the controller close the way out.
    let inside = chip(-2.55, 1.0);
    lines.push(("SWCLK", vec![pad("U1", "24"), inside]));
    let mut vias = vec![("SWCLK".to_owned(), inside)];
    if let (Some(x), Some(&first)) = (design.computer, design.pair.first()) {
        let at = |dx: f64, y: f64| [x + dx, foot::jack::MOUTH + y];
        // The contacts of the socket alternate: one line joins its two round the front, the other round the rear.
        let front = [at(-0.25, -6.6), at(0.75, -6.6)];
        lines.push((
            "USB_P",
            vec![pad("J1", "A6"), front[0], front[1], pad("J1", "B6")],
        ));
        let rear = [at(0.25, -8.78), at(-0.75, -8.78)];
        lines.push((
            "USB_M",
            vec![pad("J1", "A7"), rear[0], rear[1], pad("J1", "B7")],
        ));
        // Through the protection, then both side by side along `design.pair` to the two resistors at the controller.
        let by = (PAIR[0] + PAIR[1]) / 2.;
        let [minus, plus] = [by, -by].map(|by| beside(design.pair, by));
        let mut line = vec![
            pad("J1", "B6"),
            at(0.75, -11.36),
            pad("U5", "1"),
            at(1.64, -11.75),
        ];
        line.extend([
            at(2.05, -12.16),
            at(2.05, -14.0),
            [plus[0][0], first[1] - 0.15],
        ]);
        line.extend(&plus[1..]);
        line.push(pad("R5", "1"));
        lines.push(("USB_P", line));
        lines.push(("USB_P", vec![pad("U5", "1"), pad("U5", "6")]));
        let line = [rear[1], at(-0.75, -9.6), at(-2.05, -10.9), at(-2.05, -12.9)];
        lines.push(("USB_M", line.into_iter().chain([pad("U5", "4")]).collect()));
        let mut line = vec![pad("U5", "4"), pad("U5", "3")];
        line.extend(&minus[1..]);
        line.push(pad("R4", "1"));
        lines.push(("USB_M", line));
        // Both lines go round the protection, so its supply and ground leave through the board.
        for (net, pin, via) in [
            ("VBUS1", "5", at(-0.3, -12.35)),
            ("GND", "2", at(0.3, -13.05)),
        ] {
            lines.push((net, vec![pad("U5", pin), via]));
            vias.push((net.to_owned(), via));
        }
    }
    let wires = lines.iter().flat_map(|(net, line)| {
        line.windows(2).map(|w| Wire {
            net: (*net).into(),
            layer: "B.Cu".into(),
            width: PAIR[0],
            from: w[0],
            to: w[1],
        })
    });
    Tracks {
        wires: wires.collect(),
        vias,
    }
}

/// A line to the right of another one, seen along it, at a distance.
fn beside(line: &[P], by: f64) -> Vec<P> {
    let normal = |i: usize| {
        let (a, b) = (line[i], line[i + 1]);
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let l = x.hypot(y);
        [y / l, -x / l]
    };
    let last = line.len().saturating_sub(1);
    let corner = |i: usize| {
        let (m, n) = (normal(i.max(1) - 1), normal(i.min(last - 1)));
        let f = by / (1. + m[0] * n[0] + m[1] * n[1]);
        [
            line[i][0] + f * (m[0] + n[0]),
            line[i][1] + f * (m[1] + n[1]),
        ]
    };
    if line.is_empty() {
        vec![]
    } else {
        (0..line.len()).map(corner).collect()
    }
}
