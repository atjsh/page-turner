//! The data lines of the USB ports and the edges of a board.
use crate::{board::*, places::*, plan, se::Part};
use keyboard_pro::board::router::{Tracks, Wire};

/// Width and distance of the two data lines of the computer: 90 ohms over the ground.
const PAIR: [f64; 2] = [0.15, 0.17];

/// Tracks that are not left to the router: all on the side of the parts without a change of the layer.
pub fn pair(r: usize, parts: &[Part]) -> Tracks {
    let pad = |id: &str, n: &str| -> P {
        let p = parts.iter().find(|p| p.id == id).expect("a part");
        let q = p
            .pads
            .iter()
            .find(|q| [q.n, q.net].contains(&n))
            .expect("a pad");
        [p.at[0] + q.at[0], p.at[1] + q.at[1]]
    };
    let chip = |x: f64, y: f64| [CPU[r][0] - x, CPU[r][1] - y];
    let mut lines: Vec<(&str, Vec<P>)> = vec![];
    // The memory: three lines straight into its near side, three round it into the far one.
    for (net, pin, y, x, to) in [
        ("IO3", "7", -0.6, 6.0, -2.05),
        ("CLK", "6", -1.0, 5.9, -2.55),
        ("IO0", "5", -1.4, 5.8, -3.05),
    ] {
        let way = [chip(3.5, y), chip(x, y), chip(x + y - to, to)];
        lines.push((net, way.into_iter().chain([pad("U2", pin)]).collect()));
    }
    for (net, pin, y, x, low, far) in [
        ("IO2", "3", -1.8, 5.7, -3.42, 11.72),
        ("IO1", "2", -2.2, 5.6, -3.72, 12.02),
        ("CS", "1", -2.6, 5.5, -4.02, 12.32),
    ] {
        let end = pad("U2", pin);
        let way = [
            chip(3.5, y),
            chip(x, y),
            chip(x + y - low, low),
            chip(far, low),
            [chip(far, 0.)[0], end[1]],
            end,
        ];
        lines.push((net, way.into()));
    }
    let bias = pad("R2", "CS");
    lines.push(("CS", vec![[bias[0], chip(0., -4.02)[1]], bias]));
    // The keys, the clock of the probe and the inner supply go through the board beside their pins, by turns inwards
    // and outwards.
    let mut vias = vec![];
    for (n, at) in [
        ("4", [1.4, -2.6]),
        ("5", [1.0, -4.15]),
        ("6", [0.6, -2.6]),
        ("7", [0.2, -4.15]),
        ("8", [-0.2, -2.6]),
        ("9", [-0.6, -4.15]),
        ("11", [-1.4, -4.15]),
        ("12", [-1.8, -2.6]),
        ("13", [-2.2, -4.15]),
        ("14", [-3.0, -4.15]),
        ("15", [-4.2, -2.6]),
        ("16", [-2.65, -2.2]),
        ("23", [-2.1, 0.6]),
        ("24", [-2.6, 1.1]),
    ] {
        let chips = parts.iter().find(|p| p.id == "U1").expect("the processor");
        let net = chips.pads.iter().find(|q| q.n == n).expect("a pad").net;
        if !net.is_empty() {
            let via = chip(at[0], at[1]);
            lines.push((net, vec![pad("U1", n), via]));
            vias.push((net.to_owned(), via));
        }
    }
    // The contacts of the socket alternate: one line joins its two towards the mouth, the other behind.
    let (socket, turned) = [("J2", -1.), ("J1", 1.)][r];
    for (net, [a, b], by) in [
        ("USB_P", ["A6", "B6"], 1.15),
        ("USB_M", ["A7", "B7"], -1.03),
    ] {
        let (a, b) = (pad(socket, a), pad(socket, b));
        let y = a[1] + turned * by;
        lines.push((net, vec![a, [a[0], y], [b[0], y], b]));
    }
    if r == 1 {
        // Right of the slot, through the protection, and on to the two resistors at the processor.
        let by = (PAIR[0] + PAIR[1]) / 2.;
        let down = [[38.0, 21.85], [40.6, 21.85], [40.95, 21.5], [40.95, 13.0]];
        let on = [
            [34.2, 11.5],
            [34.2, 4.22],
            [33.85, 3.87],
            [10.95, 3.87],
            [10.6, 4.22],
            [10.6, 7.0],
        ];
        for (net, by, start, guard, end) in [
            ("USB_M", by, "B7", ["4", "3"], "R4"),
            ("USB_P", -by, "B6", ["6", "1"], "R5"),
        ] {
            let (first, last) = (pad("J1", start), pad(end, net));
            let [near, far] = guard.map(|n| pad("U5", n));
            let (d, o) = (beside(&down, by), beside(&on, by));
            let mut way = vec![first, [first[0], d[0][1]]];
            way.extend(&d[1..3]);
            way.extend([[d[3][0], near[1]], near, far, [o[0][0], far[1]]]);
            way.extend(&o[1..5]);
            way.extend([[o[5][0], last[1]], last]);
            lines.push((net, way));
        }
        // Both go round the protection, so its supply leaves through the board.
        let via = [GUARD[0] + 0.5, GUARD[1]];
        lines.push(("VBUS1", vec![pad("U5", "5"), via]));
        vias.push(("VBUS1".to_owned(), via));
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

/// A line to the right of another one, seen along it.
fn beside(line: &[P], by: f64) -> Vec<P> {
    let normal = |i: usize| {
        let (a, b) = (line[i], line[i + 1]);
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        [y / x.hypot(y), -x / x.hypot(y)]
    };
    let last = line.len() - 1;
    let corner = |i: usize| {
        let (m, n) = (normal(i.max(1) - 1), normal(i.min(last - 1)));
        let f = by / (1. + m[0] * n[0] + m[1] * n[1]);
        [
            line[i][0] + f * (m[0] + n[0]),
            line[i][1] + f * (m[1] + n[1]),
        ]
    };
    (0..=last).map(corner).collect()
}

/// Edge of a board and of its slot, this much closer to the copper.
pub fn edges(r: usize, narrower: f64) -> (Vec<P>, Vec<Vec<P>>) {
    let mut plan = plan::outline(r);
    if narrower > 0. {
        plan = cad::offset(&plan, -narrower, 32);
    }
    let mut lines: Vec<Vec<P>> = plan.to_polygons();
    for line in &mut lines {
        for p in line.iter_mut() {
            *p = place(r, *p).map(|v| (v * 1e4).round() / 1e4);
        }
        line.dedup();
    }
    let area = |l: &Vec<P>| {
        let turn = l.iter().zip(l.iter().cycle().skip(1));
        turn.map(|(a, b)| a[0] * b[1] - a[1] * b[0])
            .sum::<f64>()
            .abs()
    };
    lines.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let cuts = lines.split_off(1);
    (lines.remove(0), cuts)
}
