//! The shared board with its parts, in the frame of the floor.
use super::{Guide, Kit};
use crate::{
    board::{BOARD, BOTTOM, PCB, power_part, top, used, wire_joint},
    cyl,
};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::Mesh,
    leaded::{between, wire},
    *,
};
use glam::{DVec3, dvec3};
use pcb_check as kicad;

/// The holes of a connector with their names.
pub fn holes(id: &str, names: &[&'static str]) -> Vec<(&'static Pad, &'static str)> {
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

/// Draws it under Port/ with its pads, their solder and the power switch.
pub fn board(g: &mut Guide, kit: &Kit) {
    let top = top();
    g.floor("Port/Board", &PCB.drilled(BOTTOM, 12));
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
}

/// Another copy under Power/, without what belongs to the outlet, `by` from the origin of the floor frame.
pub fn populated(g: &mut Guide, [x, y]: [f64; 2]) {
    let from = g.place("Port/");
    for (key, mut mesh) in g.parts.clone() {
        let Some(rest) = key.strip_prefix("Port/") else {
            continue;
        };
        let part = rest.split('/').next().unwrap();
        if ["Board", "fine"].contains(&part) || both(part) {
            mesh.shift([x - from, y, 0.]);
            g.floor(format!("Power/{rest}"), mesh);
        }
    }
    for (id, f) in &PCB.parts {
        for p in f.pads.iter().filter(|p| p.kind != "np_thru_hole") {
            if used(id, p, false) {
                let mut mesh = Mesh::from(&solder(id, p));
                mesh.shift([x, y, 0.]);
                g.floor(format!("Power/Joint/{}", pad_name(id, p)), mesh);
            }
        }
    }
}

/// The parts with leads.
pub fn parts(g: &mut Guide) {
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
    let body = fuse().rotate(90., 0., 0.).rotate(0., 0., 90.).translate(
        end - 3.7,
        (y + rear) / 2.,
        top + 1.5,
    );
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

/// PTR060V0010 upright: a dipped disc whose skin runs down onto the leads. The middle of the disc is at 0.
pub fn fuse() -> M {
    let ball = M::sphere(1.5, 48);
    let ring: Vec<_> = linspace(0., 2. * std::f64::consts::PI, 72)
        .map(|t| ball.translate(2.2 * t.cos(), 0., 2.2 * t.sin()))
        .collect();
    let ends = [-1., 1.].map(|s| {
        (&M::sphere(1.35, 48).translate(s * 2.1, 0., -1.2)
            + &M::sphere(0.5, 48).translate(s * 2.5, 0., -8.5))
            .hull()
    });
    &M::batch_hull(&ring) + &union(&ends)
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
pub fn letters(g: &mut Guide) -> Result<()> {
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
