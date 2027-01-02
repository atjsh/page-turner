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
const PLACES: [(&str, P); 13] = [
    ("U2", [9.6, -2.3]),
    ("R2", [9.6, -4.9]),
    ("C10", [5.2, -0.05]),
    ("C17", [4.7, -3.6]),
    ("C8", [4.7, -4.4]),
    ("U3", [13.4, 1.3]),
    ("C15", [13.4, -1.0]),
    ("C16", [10.2, 2.3]),
    ("TP1", [-13.8, -4.6]),
    ("TP2", [-12.0, -4.6]),
    ("TP3", [-6.1, 4.7]),
    ("TP4", [-12.0, -2.8]),
    ("TP5", [-13.8, -2.8]),
];

/// The BOOT button and its resistor, clear of the rows of domes and of the pads for the probes.
const BOOT: [P; 2] = [[-14.5, 0.6], [-16.3, -2.8]];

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
        words: match p.id == se::BUTTON {
            true => vec![([0., 3.2], "BOOT")],
            false => vec![],
        },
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
    let link = design.link.map(|x| [x, foot::round::MOUTH]);
    let host = design.computer.map(|x| [x, foot::jack::MOUTH]);
    // The half with the computer is the one in the middle.
    let mut all = match (host, link) {
        (Some(host), None) => se::solid(design.chip, host),
        (Some(host), link) => se::parts(design.chip, host, link),
        (None, Some(link)) => se::parts(design.chip, link, None),
        (None, None) => unreachable!("a board without a port"),
    };
    if let Some(x) = design.service {
        service(&mut all, design.chip, [x, foot::jack::INSIDE]);
    }
    let [button, resistor] = BOOT.map(|[x, y]| [design.chip[0] + x, design.chip[1] + y]);
    se::bootsel(&mut all, button, resistor);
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

/// The port for the firmware of the half without the computer. It feeds the board through a resistor and a diode, as in
/// the other wired keyboards.
fn service(all: &mut Vec<Part>, chip: P, mouth: P) {
    let right = se::parts(chip, mouth, Some([0.; 2]));
    let of = |id: &str| right.iter().find(|p| p.id == id).expect("a part").clone();
    let u1 = all.iter_mut().find(|p| p.id == "U1").expect("a processor");
    for (n, net) in [("46", "DM"), ("47", "DP")] {
        u1.pads.iter_mut().find(|q| q.n == n).expect("a pad").net = net;
    }
    let named = |mut p: Part, id: &str, nets: &[&'static str]| {
        p.id = id.into();
        for (q, net) in p.pads.iter_mut().zip(nets) {
            q.net = net;
        }
        p
    };
    let diode = all.iter().find(|p| p.id == "D93").expect("a diode").clone();
    all.extend(["R4", "R5", "R6", "R7"].map(of));
    all.push(named(of("J1"), "J2", &[]));
    all.push(named(of("R22"), "R22", &["VBUS1", "SERVICE"]));
    all.push(named(diode, "D94", &["5V", "SERVICE"]));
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
    // The crystal with its capacitors.
    for (net, line) in [
        (
            "XIN",
            vec![
                pad("U1", "20"),
                chip(-4.4, -0.6),
                chip(-4.6, -0.8),
                chip(-5.0, -0.8),
                chip(-6.05, -1.85),
                chip(-7.3, -1.85),
                chip(-7.3, -2.8),
                pad("C1", "1"),
            ],
        ),
        ("XOUT", vec![pad("U1", "21"), pad("R1", "1")]),
        (
            "XTAL",
            vec![
                pad("R1", "2"),
                chip(-5.9, -1.0),
                chip(-9.5, -1.0),
                chip(-9.5, 0.8),
                pad("C2", "1"),
            ],
        ),
    ] {
        lines.push((net, line));
    }
    // The clock of the probe leaves its pin inwards: the parts beside the controller close the way out.
    let inside = chip(-2.55, 1.0);
    lines.push(("SWCLK", vec![pad("U1", "24"), inside]));
    let mut vias = vec![("SWCLK".to_owned(), inside)];
    // The two lines of the computer: past the diodes of the rear row, then between the small parts to the two resistors at
    // the controller.
    let by = (PAIR[0] + PAIR[1]) / 2.;
    let run = |x: f64, y: f64| {
        let line = [[x, y], [x, chip(0., 3.95)[1]], [x - 0.8, chip(0., 3.15)[1]]];
        let end = [chip(8.88, 3.15), chip(7., 1.27), chip(6.4, 1.27)];
        let line = [&line[..], &end].concat();
        [by, -by].map(|by| beside(&line, by))
    };
    // The contacts of the socket alternate: one line joins its two round the front, the other round the rear.
    let mut socket = |id: &str, x: f64, mouth: f64| {
        let at = |dx: f64, y: f64| [x + dx, mouth + y];
        let front = vec![
            pad(id, "A6"),
            at(-0.25, -6.6),
            at(0.75, -6.6),
            pad(id, "B6"),
        ];
        lines.push(("USB_P", front));
        let rear = vec![
            pad(id, "A7"),
            at(0.25, -8.78),
            at(-0.75, -8.78),
            pad(id, "B7"),
        ];
        lines.push(("USB_M", rear));
    };
    let (mut minus, mut plus);
    if let Some(x) = design.computer {
        let mouth = foot::jack::MOUTH;
        socket("J1", x, mouth);
        let at = |dx: f64, y: f64| [x + dx, mouth + y];
        // Through the protection first.
        let [m, p] = run(x + 1.3, mouth - 14.45);
        plus = vec![
            pad("J1", "B6"),
            at(0.75, -11.36),
            pad("U5", "1"),
            at(1.64, -11.75),
            at(2.05, -12.16),
            at(2.05, -14.0),
            [p[0][0], mouth - 14.6],
        ];
        plus.extend(&p[1..]);
        lines.push(("USB_P", vec![pad("U5", "1"), pad("U5", "6")]));
        minus = vec![
            at(-0.75, -8.78),
            at(-0.75, -9.6),
            at(-2.05, -10.9),
            at(-2.05, -12.9),
            pad("U5", "4"),
            pad("U5", "3"),
        ];
        minus.extend(&m[1..]);
        // Both lines go round the protection, so its supply and ground leave through the board.
        for (net, pin, via) in [
            ("VBUS1", "5", at(-0.3, -12.35)),
            ("GND", "2", at(0.3, -13.05)),
        ] {
            lines.push((net, vec![pad("U5", pin), via]));
            vias.push((net.to_owned(), via));
        }
    } else {
        let (x, mouth) = (design.service.expect("a port"), foot::jack::INSIDE);
        socket("J2", x, mouth);
        let at = |dx: f64, y: f64| [x + dx, mouth + y];
        [minus, plus] = run(x, mouth - 9.9);
        minus.splice(0..0, [at(-0.75, -8.78), at(-0.75, -9.31)]);
        plus.splice(0..0, [pad("J2", "B6"), at(0.75, -9.31)]);
    }
    for (net, mut line, resistor, inner, pin) in [
        ("USB_M", minus, "R4", "DM", "46"),
        ("USB_P", plus, "R5", "DP", "47"),
    ] {
        line.push(pad(resistor, "1"));
        lines.push((net, line));
        let ([x, y], end) = (pad("U1", pin), pad(resistor, "2"));
        let turn = x + 0.6;
        let knee = [turn + (end[1] - y).abs(), end[1]];
        lines.push((inner, vec![[x, y], [turn, y], knee, end]));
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
