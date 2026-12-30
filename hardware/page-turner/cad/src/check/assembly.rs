//! The soldered boards with screw and nut, as large as their datasheets allow.
//! In the frame of the finished keyboard, parts toward the floor.

use anyhow::{Context, Result, ensure};

use super::{between, starts};
use crate::case::*;
use cad::*;

/// Body width, depth and height by footprint, from the datasheets.
const BODIES: [(&str, [f64; 3]); 7] = [
    ("C_1206", [3.2, 1.6, 1.9]),
    ("C_1210", [3.2, 2.5, 3.0]),
    ("SOT-23-5", [1.7, 3.05, 1.45]),
    ("TWL", [12.5, 5.6, 5.6]),          // Rubycon, lying down
    ("FG24_FG26", [6.0, 5.5, 3.5]),     // TDK FG26 covers the smaller FG24
    ("R_Axial_MFR25", [6.8, 2.6, 2.6]), // Yageo MFR-25, maximum body
    ("TO92", [5.2, 5.2, 4.2]),
];
const LEADED: [&str; 3] = ["TWL", "FG24_FG26", "TO92"];

/// Seeed XIAO nRF52840 (Sense), parts toward the floor, on 0.10 of solder.
///
/// Sizes from Seeed's STEP file of 2023-06-02 and its KiCad board v1.2 of 2026-08-28;
/// where they differ, the larger one. Module coordinates: +y to the USB port.
fn xiao(part: &Part, thick: f64) -> Parts {
    let [a, a2, b, b2] = part.fab[0];
    let rear = -part.fab.iter().map(|r| r[2]).fold(f64::INFINITY, f64::min);
    let on = |x, x2, y, y2, h| block(x, x2, y, y2, thick, thick + h);
    let usb = port(0., thick + 1.605, 9.0, 3.21, 4.64, rear, 1.25);
    let usb = &usb - &port(0., thick + 1.605, 8.34, 2.59, 6.70, 13., 1.0);
    let small = [
        on(-6.52, -4.92, 7.0, 10.17, 0.73),
        on(-6.35, 6.35, 3.6, 5.1, 0.55),
        on(4.90, 6.40, 7.1, 10.3, 0.55),
        on(-7.4, -4.4, -9.9, -7.2, 0.55),
        on(0.2, 7.4, -9.9, -7.2, 0.55),
        on(2.84, 6.48, -10.68, -7.56, 0.94),
    ];
    let outline = rect(a2 - a, b2 - b, 0., 0., 1.905);
    [
        ("board", prism(&outline, 0., thick)),
        ("shield", on(-6.30, 6.30, -7.06, 3.54, 2.0)),
        ("antenna", on(-3.45, -0.15, -10.21, -8.60, 1.04)),
        ("usb", &usb + &on(-3.36, 3.36, 6.60, 11.30, 1.95)),
        ("small parts", union(&small)),
    ]
    .map(|(name, q)| {
        let down = q
            .rotate(0., 180., 0.)
            .translate(part.x, part.y, board() - 0.10);
        (format!("XIAO.{name}"), down)
    })
    .into()
}

/// Solder from the edge of the module down to the end of each pad.
fn xiao_solder(part: &Part) -> M {
    let z = board();
    let fillet = |p: &Pad| {
        let side = if p.x > part.x { 1. } else { -1. };
        let (a, b) = (part.x + side * part.fab[0][1], p.x + side * p.w / 2.);
        let mut points = [[a, z], [b, z], [b, z - 0.05], [a, z - 1.2]];
        if side > 0. {
            points.reverse();
        }
        along_y(&points, p.y - 0.9, p.y + 0.9)
    };
    union(&part.pads.iter().map(fillet).collect::<Vec<_>>())
}

/// MYOUNG BS-08-B2AA016; its floor carries the cell.
fn holder() -> M {
    let (z, low, plan) = (board(), board() - 5.30, holder_plan());
    let q = union(&[
        prism(&plan, z - 0.9, z),
        prism(&(&plan ^ &rect(5., 16., -8.95, 0., 0.)), low, z),
        prism(&(&plan ^ &rect(7., 16., 9.86, 0., 0.)), low + 0.6, z),
    ]);
    &q - &rod(0., 0., 20.3, z - 6., z - 0.9)
}

/// Solder joints and leads of a part, in the frame of its footprint.
fn joints(part: &Part, [w, d, h]: [f64; 3]) -> M {
    let (z, mid) = (board(), board() - h / 2.);
    let mut out = vec![];
    for p in &part.pads {
        let (x, y) = (p.u, p.v);
        let ball = |r, n, [x, y, z]: [f64; 3]| M::sphere(r, n).translate(x, y, z);
        if part.kind.starts_with("R_Axial_MFR25") {
            // Body-side fillet and 0.60 wire, pre-cut 1 mm into the barrel.
            out.push(rod(x, y, p.w, z - 0.6, z));
            out.push(rod(x, y, 0.6, mid - 0.3, z + 1.0));
            out.push((&ball(0.3, 24, [0., 0., mid]) + &ball(0.3, 24, [x, y, mid])).hull());
            continue;
        }
        let q = block(-p.w / 2., p.w / 2., -p.d / 2., p.d / 2., z - 0.6, z);
        out.push(q.rotate(0., 0., p.turn - part.turn).translate(x, y, 0.));
        if starts(&part.kind, &LEADED) {
            // Leaves the body, spreads and bends down.
            let mut a = [x.clamp(-w / 2., w / 2.), y.clamp(-d / 2., d / 2.)];
            if part.kind.starts_with("TO92") {
                a[0] = x / 2.;
            }
            let b = between(a, [x, y], 0.6);
            let ends = [[a[0], a[1], mid], [b[0], b[1], mid], [x, y, z - 0.36]];
            let ends = ends.map(|e| ball(0.35, 16, e));
            out.extend(ends.windows(2).map(|e| (&e[0] + &e[1]).hull()));
        }
    }
    union(&out)
}

/// The soldered board `name` with its screw and nut; `thick` is the board of the XIAO.
pub fn assemble(name: &str, thick: f64) -> Result<Parts> {
    let pcb = BOARDS
        .get(name)
        .with_context(|| format!("no board {name}"))?;
    let z = board();
    let mut out = Parts::new();
    out.insert("PCB".into(), pcb.solid(z));
    for (id, part) in &pcb.parts {
        let (x, y) = (part.x, part.y);
        let mut add = |name: String, q: M| out.insert(name, q);
        match id.as_str() {
            "A1" => {
                for (name, q) in xiao(part, thick) {
                    add(name, q);
                }
                add("XIAO.solder".into(), xiao_solder(part));
            }
            "BT1" => {
                add("Holder".into(), part.place(holder()));
                add("Cell".into(), rod(x, y, 20., z - 4.35, z - 1.15));
            }
            "SW1" => {
                // Alps SSSS811101, drawn at ON
                let y = y + 0.33;
                let body = [
                    block(x - 3.35, x + 3.35, y - 1.3, y + 1.3, z - 1.4, z),
                    block(x - 3.85, x + 3.85, y - 1.3, y + 1.3, z - 0.2, z),
                    block(x - 2.75, x + 2.75, y - 2.2, y, z - 0.15, z),
                ];
                add("SW1.body".into(), union(&body));
                let lever = block(x + 0.10, x + 1.40, y + 1.3, y + 2.8, z - 1.2, z - 0.1);
                add("SW1.lever".into(), lever);
            }
            "SW2" | "SW3" => {
                let key = if id == "SW2" { "Left" } else { "Right" };
                let mut fitted = switch::on_board(part, BOARD_TOP + DECK)?;
                let stem = fitted
                    .shift_remove("Stem")
                    .context("switch without a stem")?;
                add(format!("{key}.stem"), stem);
                let rest: Vec<_> = fitted.into_values().collect();
                add(format!("{key}.switch"), union(&rest));
                // The pins end inside the board. Allow 1 mm of solder over each round pad.
                for p in part.pads.iter().filter(|p| p.kind == "thru_hole") {
                    ensure!(p.w == p.d, "{id}: pad {} is not round", p.number);
                    add(format!("{id}.{}", p.number), rod(p.x, p.y, p.w, z - 1.0, z));
                }
            }
            _ if starts(&part.kind, &["TestPoint", "Tooling"]) => {}
            _ => {
                ensure!(part.side == "B.Cu", "{id} is on the wrong side");
                let body = BODIES.iter().find(|(kind, _)| part.kind.starts_with(kind));
                let size = body
                    .with_context(|| format!("{id}: no size for {}", part.kind))?
                    .1;
                let [w, d, h] = size;
                let q = block(-w / 2., w / 2., -d / 2., d / 2., z - h, z);
                add(format!("{id}.body"), part.place(q));
                add(format!("{id}.joints"), part.place(joints(part, size)));
            }
        }
    }
    let screw = union(&[
        bar(1.6, HALF - 6.26, HALF - 1.0),
        bar(3.0, HALF - 0.36, HALF - 0.26),
        taper(1.6, HALF - 1.06, HALF - 0.36, 3.0),
    ]);
    out.insert("Screw".into(), real(screw));
    let nut = &nut(NUT_FACE - 1.30, NUT_FACE, 3.20) - &bar(1.63, 15., HALF);
    out.insert("Nut".into(), real(nut));
    Ok(out)
}
