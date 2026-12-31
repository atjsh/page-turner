//! The shared board with its parts and wires, and the USB-C outlet. In the frame of the floor.
use super::RIGHT;
use crate::{case::*, outlet::breakout};
use anyhow::{Context, Result, ensure};
use cad::{leaded::tube, *};
use glam::{DVec3, dvec3};
use keyboard::{
    board::{PCB, top, used},
    cyl,
    guide::{
        Guide, Kit, blob,
        board::{self, holes},
        controller, placed,
        wires::*,
    },
};

/// The wires of J1 and J2 by pad.
pub const J1: [&str; 5] = ["D12", "D4", "D5", "5V", "G"];
const J2: [&str; 4] = ["A5", "V", "B5", "G"];

/// The XIAO behind J1 on the bench.
fn reach() -> [f64; 2] {
    let pads = &PCB.parts["J1"].pads;
    [pads[pads.len() - 1].x, 134.]
}

pub fn port(g: &mut Guide, kit: &Kit, wires: &[Wire]) -> Result<()> {
    let top = top();
    board::board(g, kit);
    // Routes use hundredths of a mm in the tilted frame and end 0.40 above each hole.
    for (id, prefix, names) in [("J1", "board", &J1[..]), ("J2", "outlet", &J2)] {
        for (p, n) in holes(id, names) {
            let name = format!("{prefix} {n}");
            let w = wires.iter().find(|w| w.half == "R" && w.name == name);
            let route = &w.with_context(|| format!("no wire {name}"))?.route;
            let end = route[if id == "J1" { route.len() - 1 } else { 0 }];
            let off = g.frame.level(end).distance(dvec3(p.x, p.y, top + 0.40));
            ensure!(off < 0.01, "{name} ends {off:.3} from its hole");
        }
    }
    // Reach/: the XIAO behind the board, and the same wires all the way.
    let [rx, ry] = reach();
    for (p, n) in holes("J1", &J1) {
        let (x, y) = (p.x, p.y);
        let way = [
            dvec3(x, y, top),
            dvec3(x, y, top + 2.),
            dvec3(x + 1., y + 5., top + 3.),
            dvec3(x + 4., y + 14., top + 3.),
        ];
        g.wire(format!("Port/End/{n}"), &way);
        // 5V and G have to cross. They do so close to the XIAO and at a right angle.
        let (side, up, out) = match n {
            "D12" => (-1.09, 3.81, 14.),
            "D4" => (-1., -2.54, 14.),
            "D5" => (-1., -5.08, 14.),
            "5V" => (1., 7.62, 5.),
            _ => (1., 5.08, 20.),
        };
        let a = dvec3(rx + 8.2 * side, ry - 10.475 + up, 3.);
        let end = dvec3(x, y, top + 0.4);
        let way = bend(a, dvec3(side * out, -4., 6.), dvec3(0., 14., 12.), end);
        g.long_wire(
            format!("Reach/Wire/{n}"),
            &way,
            &format!("Port/Joint/J1 {}", p.number),
        )?;
        let d = if side.abs() == 1. { 1.5 } else { 0.9 };
        g.floor(format!("Reach/Joint/{n}"), &blob(a, d));
    }
    controller(g, "Reach/XIAO", &kit.xiao, dvec3(rx, ry, 2.72), true);
    board::parts(g);
    outlet(g, wires)?;
    board::letters(g)?;
    board::populated(g, shift(0));
    Ok(())
}

/// The way of a wire from the outlet to the board.
fn outlet_wire(g: &mut Guide, w: &Wire, pad: &str) -> Result<()> {
    let (u, v) = match pad {
        "B5" => (dvec3(0., 0., 9.), dvec3(0., 0., 10.)),
        "G" => (dvec3(0., -5., 5.), dvec3(0., -4., 4.)),
        "A5" => (dvec3(0., -6., 4.), dvec3(0., -4., -2.)),
        "V" => (dvec3(0., -14., 4.), dvec3(0., -9., -2.)),
        _ => anyhow::bail!("no pad {pad} on the outlet"),
    };
    let way = rounded(&bend(w.route[0], u, v, w.route[w.route.len() - 1]), 1.5);
    let name = format!("Port/Wire/4396 {pad}/1");
    let floor: Vec<_> = way.iter().map(|&p| g.frame.level(p)).collect();
    g.course(&name, &floor, WIRE);
    g.key(name, tube(&way, WIRE));
    Ok(())
}

/// The outlet with its four wires, also turned over.
fn outlet(g: &mut Guide, wires: &[Wire]) -> Result<()> {
    for w in wires {
        if let Some(pad) = w.name.strip_prefix("outlet ") {
            outlet_wire(g, w, pad)?;
        }
    }
    let case = case(1);
    let frame = &case.frame;
    let all = breakout(&case);
    let mouth = frame.axis(PORT, 8.30, 2.52, -5.5, 1.0, 1.2);
    g.floor("Outlet/Shell", &(&all.shell - &frame.to_floor(&mouth)));
    g.floor("Outlet/Anchors", &all.anchors);
    g.key(
        "Outlet/Tongue",
        &frame.axis(PORT, 6.55, 0.68, -5.5, -0.65, 0.32),
    );
    // The lands of both faces, from the pictures of the maker: name, middle, width.
    let below = [
        ("G2", -6.55, 1.6),
        ("A2", -5., 0.7),
        ("A3", -3.85, 0.7),
        ("V", -2.2, 1.6),
        ("A5", -0.61, 0.7),
        ("A6", 0.8, 0.85),
        ("A7", 2.3, 0.85),
        ("A8", 3.85, 0.8),
        ("A10", 5.35, 0.8),
        ("A11", 6.95, 0.8),
    ];
    let above = [
        ("B11", -6.95, 0.85),
        ("B10", -5.4, 0.85),
        ("B8", -3.85, 0.85),
        ("B7", -2.3, 0.85),
        ("B6", -0.75, 0.85),
        ("B5", 0.83, 0.85),
        ("B3", 2.25, 0.85),
        ("B2", 3.7, 0.85),
        ("G", 6.1, 2.7),
    ];
    let edge = frame.rear() - 17.;
    // The finished board thickness includes the lands that rest on the ledge.
    let mut wings = all.wings;
    let b = wings.bounding_box().context("no outlet")?;
    let (underside, face) = (b.min()[2], b.max()[2]);
    for (lands, z) in [(&below[..], underside), (&above, face - 0.04)] {
        for (n, x, wide) in lands {
            let (x, d) = (PORT + x, wide / 2.);
            let pad = block(x - d, x + d, edge + 0.4, edge + 2.1, z, z + 0.04);
            wings = &wings - &pad;
            g.floor(format!("Outlet/fine/Pad {n}"), &pad);
        }
    }
    g.floor("Outlet/Wings", &wings);
    for (n, x, z) in [
        ("A5", 10.24, 3.525),
        ("V", 8.65, 3.525),
        ("B5", 11.68, 5.125),
        ("G", 16.12, 5.125),
    ] {
        let drop = M::sphere(0.5, 20).scale(1., 1.3, 0.6);
        g.floor(
            format!("Outlet/Joint/{n}"),
            placed(&drop, dvec3(x, edge + 0.8, z), 0.),
        );
    }

    // For A5 and V turn only the outlet over. All nine wires meet the front of the shared board.
    for (name, mut mesh) in g.parts.clone() {
        if let Some(rest) = name.strip_prefix("Outlet/") {
            for p in &mut mesh.points {
                *p = [2. * (RIGHT + PORT) - p[0], p[1], underside + face - p[2]];
            }
            g.insert(format!("Under/{rest}"), mesh);
        }
    }

    for (p, n) in holes("J2", &J2) {
        let ends = [
            g.joint(&format!("Outlet/Joint/{n}"))?,
            g.joint(&format!("Port/Joint/J2 {}", p.number))?,
        ];
        let route = g.routes.get_mut(&format!("Port/Wire/4396 {n}/1"));
        let way = &mut route.with_context(|| format!("no wire to {n}"))?.points;
        way.reverse();
        way.insert(0, ends[0]);
        way.push(ends[1]);
        if ["A5", "V"].contains(&n) {
            let start = g.joint(&format!("Under/Joint/{n}"))?;
            let [a, b] = [start, ends[1]].map(|p| DVec3::from(p) - dvec3(RIGHT, 0., 0.));
            let out = if n == "A5" {
                dvec3(0., 0., 9.)
            } else {
                dvec3(0., -13., 2.)
            };
            let way = rounded(&bend(a, out, dvec3(0., -6., 4.), b), 1.5);
            let name = format!("Under/Wire/4396 {n}/1");
            g.course(&name, &way, WIRE);
            g.floor(name, tube(&way, WIRE));
        }
    }
    Ok(())
}

/// Every lead into the board, and on the bench the three wires that come from the XIAO behind it.
pub fn power_wires(g: &mut Guide, kit: &Kit, wires: &[Wire]) -> Result<()> {
    let top = top();
    for (r, group, bench) in [(0, "Power", "Reach left"), (1, "Port", "Reach")] {
        let half = ["L", "R"][r];
        for (id, names) in [
            ("J3", &["B1", "B2", "3V3"][..]),
            ("J4", &["5V", "G", "G2", "G3"]),
        ] {
            for (p, name) in holes(id, names) {
                if !used(id, p, r == 1) {
                    continue;
                }
                let (x, y) = (p.x + shift(r)[0], p.y);
                let to = format!("board {name}");
                let row = wires.iter().find(|w| w.half == half && w.to == to);
                let row = row.with_context(|| format!("no wire to {to}"))?;
                let path: Vec<_> = row.route.iter().rev().map(|&p| g.frame.level(p)).collect();
                let end = dvec3(x, y, top + 0.4);
                ensure!(path[0].distance(end) < 0.01, "{half} {to} misses its hole");
                let way = path.iter().map(|q| (q - path[0]).truncate());
                let way = way
                    .into_iter()
                    .find(|v| v.length() > 0.25)
                    .context("short wire")?;
                let way = way / way.length();
                // One drawing shows how these two go in.
                if group == "Power" && ["B1", "G2"].contains(&name) {
                    g.floor(
                        format!("{group}/Stub/{name}/Copper"),
                        &cyl(x, y, 0.13, top - 1.5, top + 0.4),
                    );
                    let bent = dvec3(x + 13. * way.x, y + 13. * way.y, top + 70.);
                    g.wire(
                        format!("{group}/Stub/{name}/Insulation"),
                        &[end, dvec3(x, y, top + 5.), bent],
                    );
                }
                if let Some(i) = ["5V", "G", "3V3"].iter().position(|n| *n == name) {
                    let [rx, ry] = reach();
                    let rx = if r == 1 { rx } else { 37. };
                    let a = dvec3(rx + 8.2, ry - 10.475 + 7.62 - i as f64 * 2.54, 3.);
                    let way = bend(a, dvec3(10., -18., 13.), dvec3(0., 10., 18.), path[0]);
                    let joint = format!("{group}/Joint/{id} {}", p.number);
                    g.long_wire(format!("{bench}/Wire/{name}"), &way, &joint)?;
                    g.floor(format!("{bench}/Joint/{name}"), &blob(a, 1.5));
                }
            }
        }
    }
    controller(
        g,
        "Reach left/XIAO",
        &kit.xiao,
        dvec3(37., reach()[1], 2.72),
        false,
    );
    Ok(())
}

/// The two battery holders of the left half behind its board, solder side up, with their wires into the board.
pub fn bench(g: &mut Guide, kit: &Kit) -> Result<()> {
    for (i, x) in [(1, 40.), (2, 80.)] {
        let at = dvec3(x, 116., 6.);
        for (part, q) in &kit.holder {
            g.floor(format!("Bench/Holder/{i}/{part}"), placed(q, at, 180.));
        }
        for (name, foot, id, pad) in [
            (format!("B{i}"), -13.3, "J3", i - 1),
            (format!("G{}", i + 1), 10.7, "J4", i + 1),
        ] {
            let tab = at + dvec3(foot, 0., 0.13);
            let joint = M::sphere(1., 64).scale(1.1, 0.75, 0.45);
            g.floor(
                format!("Bench/Solder/{name}"),
                &joint.translate(tab.x, tab.y, tab.z),
            );
            let p = &PCB.parts[id].pads[pad];
            let hole = dvec3(p.x + shift(0)[0], p.y, top() + 0.4);
            // From the left to B1, not over B2.
            let side = if name == "B1" { -13. } else { 0. };
            let way = bend(tab, dvec3(0., -14., 9.), dvec3(side, 12., 16.), hole);
            let joint = format!("Power/Joint/{id} {}", p.number);
            g.long_wire(format!("Bench/Wire/{name}"), &way, &joint)?;
        }
    }
    Ok(())
}
