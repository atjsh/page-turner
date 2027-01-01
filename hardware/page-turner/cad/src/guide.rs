//! Parts of Prod2-TH for the drawings of the assembly guide and for the website. Everything on the
//! loose board is called "Board/...", with "Board/fine/..." for small detail.
use crate::{case::*, check};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::{Mesh, Meshes},
    leaded::{between, can, cylinder, tapered, wire},
    *,
};
use glam::{DVec3, dvec3};
use std::path::PathBuf;

/// Where the guides look for their parts.
pub fn folder() -> PathBuf {
    here().ancestors().nth(3).unwrap().join("var/manual")
}

/// From a part that stands on z = 0 to one below the board.
fn under(q: &M) -> M {
    q.mirror([0., 0., 1.]).translate(0., 0., board())
}
/// A thin plate with round corners on a pad.
fn plate([x, y, w, d, turn]: [f64; 5], h: f64) -> M {
    let r = (w.min(d) / 2. - 0.01).min(0.12);
    prism(&rect(w, d, 0., 0., r), 0., h)
        .rotate(0., 0., turn)
        .translate(x, y, 0.)
}
/// Solder on a flat pad.
fn drop([x, y, w, d, turn]: [f64; 5], h: f64) -> M {
    let top = plate([x, y, w * 0.55, d * 0.55, turn], 0.02).translate(0., 0., h);
    (&plate([x, y, w, d, turn], 0.02) + &top).hull()
}

/// Copper and joints. A joint is called by its part and pad, as on the board.
fn joints(id: &str, f: &Part, solids: &mut Parts) -> Result<()> {
    for p in f.pads.iter().filter(|p| p.kind != "np_thru_hole") {
        let (x, y) = (p.x, p.y);
        let name = if p.number.is_empty() {
            format!("{id} tab {x:.0} {y:.0}")
        } else {
            format!("{id} {}", p.number)
        };
        let joint = if ["SW2", "SW3"].contains(&id) {
            "Key joint"
        } else {
            "Board/Joint"
        };
        let mut add = |kind: &str, q: M| solids.insert(format!("{kind} {name}"), q);
        if p.kind == "thru_hole" {
            let &[hole] = &p.drill[..] else {
                anyhow::bail!("{name}: expected a round hole")
            };
            let ring = &cylinder(0.03, p.w, 40) - &cylinder(1., hole, 40).translate(0., 0., -0.5);
            let ring = ring.translate(x, y, 0.);
            add(
                "Board/fine/Pad",
                &under(&ring) + &ring.translate(0., 0., BOARD_TOP),
            );
            let (lead, h) = if id == "R1" { (0.6, 0.9) } else { (0.9, 1.0) };
            let cone = M::cylinder(h, p.w / 2., lead / 2. + 0.12, 40, false);
            add(joint, under(&cone.translate(x, y, 0.)));
            continue;
        }
        let at = |s: f64| [x, y, p.w * s, p.d * s, p.turn];
        add("Board/fine/Pad", under(&plate(at(1.), 0.03)));
        if id == "A1" {
            let side = (x - f.x).signum();
            let (a, b) = (f.x + side * f.fab[0][1], x + side * p.w / 2.);
            let mut wedge = [[a, 0.], [b, 0.], [b, 0.05], [a, 1.1]];
            if side < 0. {
                wedge.reverse()
            }
            add(joint, under(&along_y(&wedge, y - 0.85, y + 0.85)));
        } else if id == "SW1" {
            add(joint, under(&drop(at(0.9), 0.35)));
        } else if !id.starts_with("TP") && !id.starts_with("BT") {
            add(joint, under(&drop(at(1.), 0.75)));
        }
    }
    Ok(())
}

/// Resistor, capacitors and transistor with their bent leads, each in the frame of its footprint.
fn leaded_parts(parts: &indexmap::IndexMap<String, Part>, solids: &mut Parts) -> Result<()> {
    let mut add = |id: &str, name: &str, q: M| {
        solids.insert(format!("Board/{name}"), under(&parts[id].place(q)))
    };
    // Resistor: its leads are cut first and end inside the board.
    let [a, b] = [0, 1]
        .map(|i| &parts["R1"].pads[i])
        .map(|p| dvec3(p.u, p.v, 0.));
    let [leads, body] = leaded::axial(a, b, [6.3, 2.4], 0.55, 1.0);
    add("R1", "R1 leads", leads);
    add("R1", "R1 body", body);
    let band = |x| between(dvec3(x, a.y, 1.2), dvec3(x + 0.5, a.y, 1.2), 2.44, 32);
    add(
        "R1",
        "fine/R1 bands",
        union(&[-1.95, -1.05, -0.15, 0.75, 1.95].map(band)),
    );

    // Large capacitor, with the pale stripe of its minus side.
    let foot = dvec3(-6., 0., 0.);
    let x = foot.x;
    let pad = |n: &str| {
        parts["C1"]
            .pads
            .iter()
            .find(|p| p.number == n)
            .context("C1 pad")
    };
    let (plus, minus) = (pad("1")?, pad("2")?);
    let side = minus.v.signum();
    let core = between(dvec3(x - 1., 0., 2.5), dvec3(x + 12., 0., 2.5), 5.0, 48);
    let stripe = &can(foot, glam::DVec3::X, 5.06, 11.0) - &core;
    let (low, high) = if side < 0. { (-4., -1.3) } else { (1.3, 4.) };
    add("C1", "C1 body", can(foot, glam::DVec3::X, 5.0, 11.0));
    add(
        "C1",
        "C1 stripe",
        &stripe ^ &block(x + 1.7, x + 10.8, low, high, 2.0, 4.6),
    );
    let legs = [(plus, -side), (minus, side)].map(|(p, s)| {
        let way = [
            dvec3(x + 0.3, s, 2.5),
            dvec3(x - 0.9, s, 2.5),
            dvec3(p.u + p.w / 2. - 0.2, p.v, 0.27),
            dvec3(p.u - p.w / 2. + 0.3, p.v, 0.27),
        ];
        wire(&way, 0.5)
    });
    add("C1", "C1 leads", union(&legs));

    // Small capacitor, lying on its face.
    let lens = &M::sphere(1., 48).scale(2.45, 2.75, 1.5) ^ &block(-3., 3., -3., 3., -1.25, 1.25);
    add("C2", "C2 body", lens.translate(-0.2, 0., 1.25));
    let legs = parts["C2"].pads.iter().map(|p| {
        let (x, y, w, s) = (p.u, p.v, p.w, p.v.signum());
        let way = [
            dvec3(1.6, s, 1.25),
            dvec3(2.9, s * 1.1, 1.25),
            dvec3(x - w / 2. - 0.2, y, 1.0),
            dvec3(x - w / 2. + 0.5, y, 0.27),
            dvec3(x + w / 2. - 0.3, y, 0.27),
        ];
        wire(&way, 0.5)
    });
    add("C2", "C2 leads", union(&legs.collect::<Vec<_>>()));

    // Transistor on its round back, legs bent down to the pads.
    add(
        "Q1",
        "Q1 body",
        leaded::to92().rotate(-90., 0., 0.).translate(0., -2.4, 2.3),
    );
    let legs = parts["Q1"].pads.iter().map(|p| {
        let way = [
            dvec3(p.u / 2., -2.2, 2.2),
            dvec3(p.u / 2., -3.1, 2.2),
            dvec3(p.u, p.v + p.d / 2. - 0.1, 0.27),
            dvec3(p.u, p.v - p.d / 2. + 0.3, 0.27),
        ];
        wire(&way, 0.48)
    });
    let legs: Vec<_> = legs.collect();
    let leads = union(&legs);
    let _ = leads.num_tri(); // Calculated while its legs exist, for the triangles of the published model.
    add("Q1", "Q1 leads", leads);

    // Battery holder, its wide + tab on pad 1, with solder over the ends of the tabs that stand
    // out of the housing.
    for (part, q) in cell::holder() {
        let name = match part {
            "Body" => "Holder".into(),
            _ => format!("fine/Holder {}", part.to_lowercase()),
        };
        add("BT1", &name, q);
    }
    for (n, shift, width) in [("1", 0.45, 3.3), ("2", -2.25, 1.7)] {
        let p = parts["BT1"]
            .pads
            .iter()
            .find(|p| p.number == n)
            .context("BT1 pad")?;
        let tab = [p.u + shift, p.v, width, p.d - 0.3, 0.];
        add("BT1", &format!("Joint BT1 {n}"), drop(tab, 0.5));
    }
    Ok(())
}

/// The bought parts out of page-turner.blend, under the names of the guide and at the footprints.
fn bought() -> Result<Meshes> {
    let path = folder().join("page-turner-blend.glb");
    let source = glb::read(&path)
        .context("Run blender -b -P hardware/page-turner/manual/bought.py first")?;
    let rename = |n: &str| match n {
        "SW1" | "SW1 lever" => Some(format!("Board/fine/{n}")),
        "M1.6 nut" => Some("Nut".into()),
        "M1.6 x 6 screw" => Some("Screw".into()),
        "XIAO board" | "XIAO shield" => Some(format!("Board/{n}")),
        "USB-C" => Some("Board/XIAO USB-C".into()),
        "USB-C tongue" | "USB-C contacts" => Some(format!("Board/fine/XIAO {n}")),
        _ if leaded::XIAO.contains(&n) => Some(format!("Board/fine/{n}")),
        _ => [
            "CR2032 ",
            "Left keycap",
            "Right keycap",
            "Left foot",
            "Right foot",
        ]
        .iter()
        .any(|k| n.starts_with(k))
        .then(|| n.into()),
    };
    let single = ["SW1", "SW1 lever", "M1.6 nut", "M1.6 x 6 screw"];
    for name in leaded::XIAO.iter().chain(&single) {
        ensure!(
            source.contains_key(*name),
            "page-turner.blend has no {name}"
        );
    }
    // Each group by one of its parts. SW1's body with tabs is 0.12 forward of the origin.
    let groups = [
        ("A1", &["XIAO ", "USB-C"][..], "XIAO board", 0.),
        ("SW1", &["SW1"], "SW1", 0.12),
        ("BT1", &["CR2032"], "CR2032 positive case", 0.),
    ];
    let mut out = Meshes::new();
    for (name, mesh) in &source {
        let Some(new) = rename(name) else { continue };
        let mut mesh = mesh.clone();
        let of = |g: &&(&str, &[&str], &str, f64)| g.1.iter().any(|k| name.starts_with(k));
        if let Some((id, _, anchor, forward)) = groups.iter().find(of) {
            let ([x, y, _], f) = (source[*anchor].centre(), &BOARDS["prod2-th"].parts[*id]);
            mesh.shift([-x, -y, 0.]);
            mesh.shift([f.x, f.y - forward, 0.]);
        }
        out.insert(new, mesh);
    }
    Ok(out)
}

/// The fitted board, purchased parts and prints for both the guide and the product page.
pub fn assembly() -> Result<Meshes> {
    let pcb = &BOARDS["prod2-th"];
    let mut solids = Parts::new();
    solids.insert("Board/PCB".into(), pcb.solid(board()));
    for (id, f) in &pcb.parts {
        joints(id, f, &mut solids)?;
    }
    leaded_parts(&pcb.parts, &mut solids)?;
    for (side, id) in [("Left", "SW2"), ("Right", "SW3")] {
        for (name, q) in switch::on_board(&pcb.parts[id], BOARD_TOP + DECK)? {
            solids.insert(format!("{side} switch {}", name.to_lowercase()), q);
        }
    }
    for (name, file) in [
        ("Frame", "prod2-th-frame"),
        ("Base", "base"),
        ("Slider 1", "slider-1"),
        ("Slider 2", "slider-2"),
        ("Slider 3", "slider-3"),
    ] {
        solids.insert(name.into(), read(here().join(format!("stl/{file}.stl")))?);
    }
    // A toothpick at the gap between the nut and the wall of its slot.
    let (tip, way) = (dvec3(1.7, 16.9, -5.2), dvec3(0.5, -0.35, 0.79));
    let stick = &tapered(tip, tip + way * 5., 0.3, 1.8, 24)
        + &between(tip + way * 5., tip + way * 55., 1.8, 20);
    solids.insert("Toothpick".into(), stick);

    let mut parts = bought()?;
    parts.extend(solids.iter().map(|(name, q)| (name.clone(), Mesh::from(q))));
    // The nut and the screw where the case has them.
    let fitted = check::assemble("prod2-th", bought::XIAO_BOARDS[0])?;
    for name in ["Nut", "Screw"] {
        let rear = fitted[name].bounding_box().context("Empty screw")?.max()[1];
        let mesh = &mut parts[name];
        let shift = rear as f32 - mesh.bounds()[1][1] as f32;
        mesh.shift([0., shift as f64, 0.]);
    }
    // The guide draws the underside. The web viewer can turn the board over.
    let [top, bottom] = artwork(pcb, board(), "silkscreen")?;
    parts.insert("Board/fine/Letters".into(), bottom);
    parts.insert("Board/Letters".into(), top);
    Ok(parts)
}

/// A lanyard as one closed cord. Each point is the middle between its two strands, then the way from
/// there to one of them. It starts with the small loop beside the case and ends with the large one.
fn lanyard(way: &[[f64; 6]]) -> Mesh {
    let strand = |k: f64| {
        way.iter()
            .map(move |p| dvec3(-p[0] - k * p[3], p[1] + k * p[4], p[2] + k * p[5]))
    };
    // Both loops end in one point.
    let back = strand(-1.).rev().skip(1).take(way.len() - 2);
    let mut points: Vec<_> = strand(1.).chain(back).collect();
    points.rotate_left(6); // The seam lies in the tunnel.
    leaded::tube(&smooth(&points, 0.3), 1.2)
}

/// The lanyard pushed through the tunnel, and with its large loop put through the small one.
fn lanyards() -> [(String, Mesh); 2] {
    let ([x, y, r, z], h) = (POST, 0.63);
    let r = r + OPENING[0] / 2.;
    let c = r * 0.5f64.sqrt();
    let round = [
        [x + 1.5, y - r, z, 0., 0., h],
        [x, y - r, z, 0., 0., h],
        [x - c, y - c, z, 0., 0., h],
        [x - r, y, z, 0., 0., h],
        [x - r, y + 2., z, 0., 0., h],
    ];
    let small = [
        [x + 10., y - r, z, 0., 0., 0.],
        [x + 9.4, y - r, z, 0., 0., 1.4],
        [x + 8., y - r, z, 0., 0., 2.],
        [x + 5.5, y - r, z, 0., 0., 1.9],
    ];
    // Out at the rear, side by side and down to the desk.
    let away = [
        [x - r, y + 8., z - 0.3, 0.6, 0., 0.7],
        [x - r - 1., y + 15., z - 1.5, 2.6, 0., 0.3],
        [x - r - 3., y + 25., z - 3., 5., 0., 0.],
        [x - r - 4.5, y + 34., z - 3., 5., 0., 0.],
        [x - r - 5., y + 38., z - 3., 3.5, 0., 0.],
        [x - r - 5.2, y + 39.5, z - 3., 0., 0., 0.],
    ];
    // Round the corner outside, through the small loop and away from the case.
    let through = [
        [x - r + 0.5, y + 5.2, z, 0., 0., h],
        [x + 2.2, y + 6.0, z, 0.1, 0.1, h],
        [x + 5.3, y + 3.4, z, 0.45, 0.2, 0.4],
        [x + 6.2, y - r, z, 0.63, 0., 0.],
        [x + 7.2, y - 7., z - 0.5, 0.8, 0.2, 0.],
        [x + 11., y - 13., z - 2., 2.2, 1.5, 0.],
        [x + 17., y - 20., z - 3., 4., 3.4, 0.],
        [x + 23., y - 27., z - 3., 3.8, 3.2, 0.],
        [x + 25.6, y - 30.1, z - 3., 2.7, 2.3, 0.],
        [x + 26.6, y - 31.3, z - 3., 0., 0., 0.],
    ];
    [("in", &away[..]), ("on", &through[..])].map(|(name, end)| {
        let way = [&small[..], &round[..], end].concat();
        (format!("Lanyard {name}"), lanyard(&way))
    })
}

/// A closed curve through the points, without swinging out where they are unevenly spaced.
fn smooth(points: &[DVec3], step: f64) -> Vec<DVec3> {
    let n = points.len();
    let mut out = vec![];
    for i in 0..n {
        let p: [_; 4] = std::array::from_fn(|k| points[(i + n + k - 1) % n]);
        let t = [0, 1, 2].map(|k| p[k].distance(p[k + 1]).sqrt());
        let slope = |a: DVec3, b: DVec3, c: DVec3, s: f64, t: f64| {
            (b - a) / s - (c - a) / (s + t) + (c - b) / t
        };
        let from = slope(p[0], p[1], p[2], t[0], t[1]) * t[1];
        let to = slope(p[1], p[2], p[3], t[1], t[2]) * t[1];
        let pieces = (p[1].distance(p[2]) / step).ceil() as usize;
        out.extend((0..pieces).map(|k| {
            let u = k as f64 / pieces as f64;
            let (v, w) = (u * u, u * u * u);
            p[1] * (2. * w - 3. * v + 1.)
                + from * (w - 2. * v + u)
                + p[2] * (3. * v - 2. * w)
                + to * (w - v)
        }));
    }
    out.push(out[0]);
    out
}

pub fn write() -> Result<()> {
    glb::write(&folder().join("common.glb"), &tools::parts())?;
    let mut parts = assembly()?;
    parts.shift_remove("Board/Letters");
    parts.extend(lanyards());
    glb::write(&folder().join("page-turner.glb"), &parts)?;
    for (name, mesh) in &parts {
        let [low, high] = mesh.bounds();
        println!("{name:28} {low:7.2?} {high:7.2?}");
    }
    Ok(())
}
