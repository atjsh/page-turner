//! Parts of the guide in the same floor frame as the Air keyboards. Run the product's CAD command with `guide`.
mod bench;
mod bend;
mod board;
mod track;
use crate::{
    Design,
    caps::wire::Wire,
    case::{self, Site, Unit, cell, rear},
    cut::{self, SQUARE},
    measured::FOIL,
    prints,
    stack::*,
    web::{self, tag},
};
use anyhow::Result;
use cad::{
    Shape, block,
    glb::{self, Meshes},
    leaded, rod,
};
use glam::dvec3;
use keyboard::guide::{Guide, desk, folder, placed};
use std::{collections::BTreeMap, fs, path::Path};

/// The spare dome with its foil and spacer on the contact of D.
fn first(g: &mut Guide, site: &Site) {
    let [x, y] = site.board.keys.iter().find(|k| k.id == "L23").unwrap().at;
    let layer = |a, b| block(x - 8., x + 8., y - 8., y + 8., a, b);
    let mid = BOARD_TOP + FOIL.mm / 2.;
    let spacer = &layer(BOARD_TOP, mid) - &rod(x, y, 5.1, BOARD_LOW, SHEET_TOP);
    g.key("First/Spacer", &spacer);
    g.key("First/Foil", &layer(mid, BOARD_TOP + FOIL.mm));
    g.key("First/Dot", &rod(x, y, 3., mid - 0.015, mid));
    let sheet = &layer(BOARD_TOP + FOIL.mm, SHEET_TOP) - &rod(x, y, case::HOLE, BOARD_LOW, 9.);
    g.key("First/Sheet", &sheet);
    g.key("First/Dome", &web::dome().translate(x, y, SHEET_TOP));
}

/// The single piece for Control, with the contact field below it. The spacer lies against the copper.
fn contact(g: &mut Guide, site: &Site) {
    let [x, y] = site.board.keys.iter().find(|k| k.id == "L20").unwrap().at;
    let h = SQUARE;
    let layer = |a, b| block(x - h, x + h, y - h, y + h, a, b);
    let mid = BOARD_TOP + FOIL.mm / 2.;
    g.key("Pair/Foil", &layer(mid, BOARD_TOP + FOIL.mm));
    g.key("Pair/Dot", &rod(x, y, 3., mid - 0.015, mid));
    let spacer = &layer(BOARD_TOP, mid) - &rod(x, y, 5.1, BOARD_LOW, SHEET_TOP);
    g.key("Pair/Spacer", &spacer);
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let a = x + s * h;
        let b = a - s * 1.8;
        let wrap = block(
            a.min(b) - 0.04,
            a.max(b) + 0.04,
            y - 4.,
            y + 4.,
            BOARD_TOP - 0.04,
            BOARD_TOP + FOIL.mm + 0.04,
        );
        let open = block(x - h, x + h, y - 5., y + 5., BOARD_TOP, BOARD_TOP + FOIL.mm);
        g.key(format!("Pair/Tape/{i}"), &(&wrap - &open));
    }
    g.key(
        "Example/Board",
        &site.board.solid(BOARD_LOW, BOARD_TOP - 0.04),
    );
    let mut gold = web::contacts(site);
    gold.shift([0., 0., -0.03]);
    g.key("Example/Gold", gold);
}

fn unit(
    g: &mut Guide,
    u: &Unit,
    bought: &Meshes,
    files: &mut csv::Writer<fs::File>,
    counts: &mut BTreeMap<String, usize>,
) -> Result<()> {
    let site = &u.site;
    let d = site.design;
    let s = tag(d);
    if s == "S" {
        contact(g, site);
        first(g, site);
        bench::pieces(g, site)?;
        bend::wire(g, 2. * Wire::of(1.75).expect("the wire of Control").half);
        track::write(g);
    }
    g.key(format!("{s}/Deck"), &rear::pressed(&u.site, &u.deck));
    g.key(format!("{s}/Base"), &u.base);
    *counts.entry("power-slider".into()).or_default() += 1;
    g.key(format!("{s}/Knob"), &u.others["slider"]);
    for (i, _) in d.screws.iter().enumerate() {
        g.key(format!("{s}/Screw/{i}"), &u.others[&format!("screw {i}")]);
        g.key(format!("{s}/Nut/{i}"), &u.others[&format!("nut {i}")]);
    }
    let seat = cell::YC + g.frame.height() * keyboard::slope().1 / keyboard::slope().0;
    let [x, y, _] = bought["CR2032 positive case"].centre();
    for (i, c) in d.cells.iter().enumerate() {
        let side = if c.side < 0. { "left" } else { "right" };
        *counts.entry(format!("door-{side}")).or_default() += 1;
        g.key(format!("{s}/Door/{i}"), &u.doors[i]);
        for part in ["door nut", "door screw"] {
            g.key(format!("{s}/{part}/{i}"), &u.others[&format!("{part} {i}")]);
        }
        let at = dvec3(c.x, seat, 6.86);
        for (part, q) in cad::cell::holder() {
            let q = q.rotate(180., 0., 0.);
            g.floor(
                format!("{s}/Holder/{i}/{part}"),
                placed(&q, at, if c.side > 0. { 180. } else { 0. }),
            );
        }
        for (name, q) in bought {
            if let Some(name) = name.strip_prefix("CR2032 ") {
                g.floor(
                    format!("{s}/Cell/{i}/{name}"),
                    placed(q.clone(), at + dvec3(x, y, 3.61), 180.),
                );
            }
        }
    }
    for (k, (id, cap, own)) in site.real().zip(&u.caps) {
        let spec = site.cap(k);
        let file = prints::cap(&spec)
            .filter(|_| !own)
            .inspect(|file| *counts.entry(file.clone()).or_default() += 1)
            .unwrap_or_else(|| format!("{}cap-{id}", d.prefix));
        let width = spec.wire.map(|w| 2. * w.half);
        files.serialize((id, &file, width))?;
        g.key(format!("{s}/Cap/{id}"), &cap.light(0.02));
        if let Some(q) = u.others.get(&format!("wire {id}")) {
            g.key(format!("{s}/Bar/{id}"), q);
        }
        if matches!(k.name.as_str(), "B" | "N" | "Fn") {
            g.key(
                format!("{s}/Name/{}", k.name),
                &rod(k.x, k.y, 0.02, 10., 10.1),
            );
        }
    }

    board::parts(g, u, bought)?;
    let [a, b] = g.parts[&format!("{s}/Base")].bounds();
    let offset = g.place(&format!("{s}/"));
    desk::gaps(g, s, [a[0] - offset, b[0] - offset]);
    Ok(())
}

pub fn write(designs: &[Design]) -> Result<()> {
    let mut g = Guide::new(crate::frame(), |name| {
        if name.starts_with("R/") { 144. } else { 0. }
    });
    let product = Path::new(designs[0].root).canonicalize()?;
    let bought = glb::read(&folder().join("page-turner-blend.glb"))?;
    let folder = product.join("manual");
    fs::create_dir_all(&folder)?;
    let mut files = csv::Writer::from_path(folder.join("caps.csv"))?;
    files.write_record(["id", "file", "wire_mm"])?;
    let mut wires = csv::Writer::from_path(folder.join("wires.csv"))?;
    wires.write_record(["side", "holder", "tab", "mm"])?;
    let mut counts = BTreeMap::new();
    cut::guide::layers(&mut g, designs)?;
    bench::whole(&mut g, &designs[0])?;
    for d in designs {
        let u = case::build(d)?;
        unit(&mut g, &u, &bought, &mut files, &mut counts)?;
        board::wires(&mut g, &u, &mut wires)?;
    }
    let shared = counts
        .into_iter()
        .map(|(file, count)| {
            let name = if count == 1 {
                file.clone()
            } else {
                format!("{file}-x{count}")
            };
            let file = format!("hardware/keyboard-120/stl/{file}");
            serde_json::json!({ "name": name, "file": file, "fits": [] }).to_string()
        })
        .collect::<Vec<_>>();
    fs::write(
        folder.join("prints.json"),
        format!("[\n  {}\n]\n", shared.join(",\n  ")),
    )?;
    files.flush()?;
    wires.flush()?;
    // Tilt the assembled parts and their wire paths together, leaving the donor and bench level.
    let assembled = |s: &str| s.starts_with("S/") || s.starts_with("L/") || s.starts_with("R/");
    for (name, mesh) in &mut g.parts {
        if assembled(name) {
            for p in &mut mesh.points {
                *p = crate::desk((*p).into()).to_array();
            }
        }
    }
    for (name, route) in &mut g.routes {
        if assembled(name) {
            for p in &mut route.points {
                *p = crate::desk((*p).into()).to_array();
            }
        }
    }
    let port = |d: &Design, x: f64, y: f64, depth: f64| {
        let p = dvec3(x + g.place(&format!("{}/", tag(d))), y, BOARD_LOW - depth);
        crate::desk(g.frame.level(p))
    };
    let last = designs.last().unwrap();
    let xiao = |d: &Design| port(d, d.module, case::MOUTH, case::THIN + case::AXIS);
    let computer = xiao(last);
    if let Some(x) = last.outlet {
        use crate::board::foot::socket;
        let a = xiao(&designs[0]);
        let b = port(last, x, socket::MOUTH, socket::SOCKET);
        desk::cable(
            &mut g,
            "Use/Link",
            vec![a, dvec3(a.x, 138., 1.8), dvec3(b.x, 138., 1.8), b],
            [0., 0.],
        );
    }
    desk::computer(&mut g, computer);
    g.write(product.file_name().unwrap().to_str().unwrap())
}
