//! The shared board with its parts and wires, and the USB-C outlet. In the frame of the floor.
use super::{Guide, Kit, RIGHT, blob, controller, on_floor, placed, wires::*};
use crate::{case::*, outlet::breakout};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::Mesh,
    leaded::{between, tube, wire},
    *,
};
use glam::{DVec3, dvec3};
use keyboard::{
    board::{BOARD, BOTTOM, PCB, power_part, top, used, wire_joint},
    cyl,
};
use pcb_check as kicad;

/// The wires of J1 and J2 by pad.
pub const J1: [&str; 5] = ["D12", "D4", "D5", "5V", "G"];
const J2: [&str; 4] = ["A5", "V", "B5", "G"];

/// The XIAO behind J1 on the bench.
fn reach() -> [f64; 2] {
    let pads = &PCB.parts["J1"].pads;
    [pads[pads.len() - 1].x, 134.]
}

/// The holes of a connector with their names.
fn holes(id: &str, names: &[&'static str]) -> Vec<(&'static Pad, &'static str)> {
    let pads = &PCB.parts[id].pads;
    assert_eq!(pads.len(), names.len(), "holes of {id}");
    pads.iter().zip(names.iter().copied()).collect()
}

fn pad_name(id: &str, p: &Pad) -> String {
    if p.number.is_empty() {
        format!("{id} tab {:.0} {:.0}", p.u, p.v)
    } else {
        format!("{id} {}", p.number)
    }
}

/// On the front for the wires and the flat power switch, else on the back.
fn solder(id: &str, p: &Pad) -> M {
    if id.starts_with('J') {
        return wire_joint(p);
    }
    if p.kind == "smd" {
        let [low, high] = [(0.45, 0.), (0.25, 0.35)]
            .map(|(s, z)| block(-p.w * s, p.w * s, -p.d * s, p.d * s, z, z + 0.02));
        return (&low + &high).hull().translate(p.x, p.y, top());
    }
    M::cylinder(0.27, 0.45, p.w / 2. - 0.08, 32, false).translate(p.x, p.y, BOTTOM - 0.30)
}

/// Is this part on the board of the left half too?
fn both(id: &str) -> bool {
    PCB.parts.get(id).is_some_and(|f| f.props["Fit"] == "Both")
}

pub fn port(g: &mut Guide, kit: &Kit, wires: &[Wire]) -> Result<()> {
    let top = top();
    g.floor("Port/Board", &PCB.drilled(BOTTOM, 12));
    // Routes use hundredths of a mm in the tilted frame and end 0.40 above each hole.
    for (id, prefix, names) in [("J1", "board", &J1[..]), ("J2", "outlet", &J2)] {
        for (p, n) in holes(id, names) {
            let name = format!("{prefix} {n}");
            let w = wires.iter().find(|w| w.half == "R" && w.name == name);
            let route = &w.with_context(|| format!("no wire {name}"))?.route;
            let end = route[if id == "J1" { route.len() - 1 } else { 0 }];
            let off = on_floor(end).distance(dvec3(p.x, p.y, top + 0.40));
            ensure!(off < 0.01, "{name} ends {off:.3} from its hole");
        }
    }
    for (id, f) in &PCB.parts {
        for p in f.pads.iter().filter(|p| p.kind != "np_thru_hole") {
            let name = pad_name(id, p);
            let mut ring = if p.shape == "rect" {
                block(-p.w / 2., p.w / 2., -p.d / 2., p.d / 2., 0., 0.03)
            } else {
                cyl(0., 0., p.w / 2., 0., 0.03)
            };
            let mut land = ring.translate(p.x, p.y, top);
            if let Some(hole) = p.drill.first() {
                ring = &ring.rotate(0., 0., p.turn) - &cyl(0., 0., hole / 2., -1., 1.);
                land = &ring.translate(p.x, p.y, top) + &ring.translate(p.x, p.y, BOTTOM - 0.03);
            }
            g.floor(format!("Port/fine/Pad {name}"), &land);
            if used(id, p, true) {
                g.floor(format!("Port/Joint/{name}"), &solder(id, p));
            }
        }
    }
    for (name, mesh) in &kit.power {
        g.floor(format!("Port/SW1/{name}"), mesh.clone());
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
    parts(g);
    outlet(g)?;
    letters(g)?;

    // The other copy of the same board. Only the population and its place differ.
    for (key, mesh) in g.parts.clone() {
        let Some(rest) = key.strip_prefix("Port/") else {
            continue;
        };
        let part = rest.split('/').next().unwrap();
        if ["Board", "fine"].contains(&part) || both(part) {
            g.floor(
                format!("Power/{rest}"),
                mesh_moved(mesh, shift(0)[0] - RIGHT),
            );
        }
    }
    for (id, f) in &PCB.parts {
        for p in f.pads.iter().filter(|p| p.kind != "np_thru_hole") {
            if used(id, p, false) {
                let q = mesh_moved((&solder(id, p)).into(), shift(0)[0]);
                g.floor(format!("Power/Joint/{}", pad_name(id, p)), q);
            }
        }
    }
    Ok(())
}

fn mesh_moved(mut mesh: Mesh, x: f64) -> Mesh {
    mesh.shift([x, 0., 0.]);
    mesh
}

/// The parts with leads.
fn parts(g: &mut Guide) {
    let top = top();
    let mut add = |id: &str, name: &str, q: &M| {
        g.floor(format!("Port/{id}/{name}"), &PCB.parts[id].place(q.clone()));
    };
    for id in ["D21", "D22", "R3", "R2", "D1", "D2", "R1"] {
        let f = &PCB.parts[id];
        let [a, b] = [0, 1].map(|i| dvec3(f.pads[i].u, f.pads[i].v, top));
        let [x, end, y, rear] = f.fab[0];
        let size = [end - x, rear - y];
        let [leads, mut body] = leaded::axial(a, b, size, 0.5, 3.4);
        let ring = if id.starts_with('D') {
            let ring = leaded::ring(a, b, size, 0.5);
            body = &body - &ring;
            ring
        } else {
            let z = top + size[1] / 2.;
            let bands = [0.5, 1.1, 1.7, 2.3, 3.0].map(|v| {
                let p = dvec3(x + v, a.y, z);
                between(p, p.with_x(p.x + 0.3), size[1] + 0.06, 32)
            });
            union(&bands)
        };
        add(id, "Body", &body);
        add(id, "Leads", &leads);
        add(id, "Ring", &ring);
    }

    let f = &PCB.parts["K1"];
    let [x, end, y, rear] = f.fab[0];
    let high = top + f.props["Height"].parse::<f64>().expect("height of K1");
    let mut legs = vec![];
    for p in &f.pads {
        let (a, b) = (p.u, p.v);
        let (s, edge) = if a > (x + end) / 2. {
            (1., end)
        } else {
            (-1., x)
        };
        let (u, v): (f64, f64) = (edge - s * 0.1, a + s * 0.12);
        legs.push(block(
            u.min(v),
            u.max(v),
            b - 0.55,
            b + 0.55,
            top + 1.55,
            top + 1.8,
        ));
        legs.push(
            &block(a - 0.12, a + 0.12, b - 0.55, b + 0.55, top + 0.6, top + 1.8)
                + &block(a - 0.12, a + 0.12, b - 0.25, b + 0.25, top - 3., top + 0.7),
        );
    }
    let mark = if f.pads[0].v < (y + rear) / 2. {
        y + 1.
    } else {
        rear - 1.
    };
    let ring = |inset: f64, z: f64| {
        (
            rr(x + inset, end - inset, y + inset, rear - inset, [0.1; 4]),
            z,
        )
    };
    let body = loft(&[ring(0., top + 0.3), ring(0., top + 1.7), ring(0.3, high)]);
    let relay = [
        body,
        union(&legs),
        cyl(end - 1., mark, 0.45, high, high + 0.03),
    ];

    let f = &PCB.parts["F1"];
    let [x, end, y, rear] = f.fab[0];
    let leads = [0, 1].map(|i| {
        let (u, v) = (f.pads[i].u, f.pads[i].v);
        let way = [
            dvec3(u, v, top - 3.),
            dvec3(u, v, top + 1.5),
            dvec3(x + 0.3, v, top + 1.5),
        ];
        wire(&way, 0.5)
    });
    let body = super::loose::fuse()
        .rotate(90., 0., 0.)
        .rotate(0., 0., 90.)
        .translate(end - 3.7, (y + rear) / 2., top + 1.5);
    let fuse = [body, union(&leads)];

    for id in ["Q1", "C1", "C2"] {
        let [mut body, leads] = power_part(id, 3.4);
        if id == "C1" {
            // The pale stripe of its minus side. With the block in second place the triangles would be others.
            let b = body.bounding_box().expect("C1");
            let ([x, _, z], [end, rear, high]) = (b.min(), b.max());
            let stripe = &block(x, end, rear - 1.2, rear, z, high) ^ &body;
            g.floor("Port/C1/Ring", &stripe);
            body = &body - &stripe;
        }
        g.floor(format!("Port/{id}/Body"), &body);
        g.floor(format!("Port/{id}/Leads"), &leads);
    }
    for (id, solids) in [("K1", &relay[..]), ("F1", &fuse)] {
        for (name, q) in ["Body", "Leads", "Ring"].iter().zip(solids) {
            g.floor(format!("Port/{id}/{name}"), &PCB.parts[id].place(q.clone()));
        }
    }
}

/// The outlet with its four wires, also turned over.
fn outlet(g: &mut Guide) -> Result<()> {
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

/// The printed text nearest to each wire hole of the board and to the outer pins of the power switch: its middle
/// and its width.
fn hole_names() -> Result<Vec<(String, [f64; 3])>> {
    let doc = lexpr::from_str(&std::fs::read_to_string(BOARD)?)?;
    let [ox, oy] = PCB.origin;
    let mut texts = vec![];
    let mut add = |[x, y]: [f64; 2], text: &str, node| -> Result<()> {
        if kicad::text(kicad::field(node, "layer")?, 1)? == "F.SilkS" {
            let [u, v, _] = kicad::at(node)?;
            texts.push([x + u - ox, oy - y - v, text.chars().count() as f64 + 0.4]);
        }
        Ok(())
    };
    for t in kicad::all(&doc, "gr_text") {
        add([0., 0.], kicad::text(t, 1)?, t)?;
    }
    for f in kicad::all(&doc, "footprint") {
        let [x, y, _] = kicad::at(f)?;
        for t in kicad::all(f, "fp_text") {
            add([x, y], kicad::text(t, 2)?, t)?;
        }
    }
    let mut found = vec![];
    for (id, f) in &PCB.parts {
        for p in &f.pads {
            if f.props["Fit"] == "Wire" || id == "SW1" && ["1", "3"].contains(&p.number.as_str()) {
                let far = |q: &&[f64; 3]| (q[0] - p.x).hypot(q[1] - p.y);
                let near = texts.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
                found.push((
                    format!("{id} {}", p.number),
                    *near.context("no text on the board")?,
                ));
            }
        }
    }
    Ok(found)
}

/// Letters of both sides. The name of each wire hole is a part of its own, so that a drawing can pick it out.
fn letters(g: &mut Guide) -> Result<()> {
    let [front, back] = artwork(&PCB, BOTTOM, "silkscreen")?;
    g.floor("Port/fine/Letters back", back);
    let skin = |faces: Vec<[DVec3; 3]>| Mesh {
        faces: (0..faces.len() as u32)
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect(),
        points: faces.into_iter().flatten().map(|p| p.to_array()).collect(),
    };
    let point = |i: u32| DVec3::from(front.points[i as usize]);
    let mut rest: Vec<_> = front.faces.iter().map(|f| f.map(point)).collect();
    for (hole, [x, y, wide]) in hole_names()? {
        let name = |f: &[DVec3; 3]| {
            let middle = (f[0] + f[1] + f[2]) / 3.;
            (middle.x - x).abs() < wide / 2. && (middle.y - y).abs() < 0.8
        };
        let (own, others) = rest.into_iter().partition(name);
        rest = others;
        ensure!(!Vec::is_empty(&own), "{hole} has no name on the board");
        g.floor(format!("Port/fine/Letters {hole} front"), skin(own));
    }
    g.floor("Port/fine/Letters front", skin(rest));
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
                let path: Vec<_> = row.route.iter().rev().map(|&p| on_floor(p)).collect();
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
