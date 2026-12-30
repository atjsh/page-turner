//! Bought parts with their solder as large as their datasheets allow, for the checks of a case.
//! The parts hang under a board whose lower side is at z.
use crate::{
    C, M, Part, Parts, Place, along_y, block, port, prism, rect, rod,
    sweep::{between, starts},
    union,
};
use anyhow::{Context, Result};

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

/// Thickness of the module's own board. Seeed's STEP file and KiCad file differ.
pub const XIAO_BOARDS: [f64; 2] = [1.25, 1.60];
/// Solder between the two boards.
pub const XIAO_SOLDER: f64 = 0.10;
/// Middle of the USB port above the module's board.
pub const XIAO_USB: f64 = 1.605;

/// Seeed XIAO nRF52840 (Sense). A footprint turned by 180 degrees has the USB port at +y.
///
/// Sizes from Seeed's STEP file of 2023-06-02 and its KiCad board v1.2 of 2026-08-28;
/// where they differ, the larger one. Module coordinates: +y to the USB port.
pub fn xiao(part: &Part, z: f64, thick: f64) -> Parts {
    let [a, a2, b, b2] = part.fab[0];
    let rear = -part.fab.iter().map(|r| r[2]).fold(f64::INFINITY, f64::min);
    let on = |x, x2, y, y2, h| block(x, x2, y, y2, thick, thick + h);
    let usb = port(0., thick + XIAO_USB, 9.0, 3.21, 4.64, rear, 1.25);
    let usb = &usb - &port(0., thick + XIAO_USB, 8.34, 2.59, 6.70, 13., 1.0);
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
            .rotate(0., 180., part.turn - 180.)
            .translate(part.x, part.y, z - XIAO_SOLDER);
        (format!("XIAO.{name}"), down)
    })
    .into()
}

/// Solder from the edge of the module down to the end of each pad.
pub fn xiao_solder(part: &Part, z: f64) -> M {
    let fillet = |p: &crate::Pad| {
        let side = p.u.signum();
        let (a, b) = (side * part.fab[0][1], p.u + side * p.w / 2.);
        let mut points = [[a, z], [b, z], [b, z - 0.05], [a, z - 1.2]];
        if side > 0. {
            points.reverse();
        }
        along_y(&points, p.v - 0.9, p.v + 0.9)
    };
    part.place(union(&part.pads.iter().map(fillet).collect::<Vec<_>>()))
}

/// The CR2032 holder MYOUNG BS-08-B2AA016 after its drawing MY-CP-0076, the middle of the cell at
/// x = y = 0 and the wide tab at +x. Its drawing for the guides is `leaded::cell_holder`.
pub mod holder {
    pub const RADIUS: f64 = 11.15; // round the minus end
    pub const DEPTH: f64 = 15.7;
    pub const END: f64 = 12.95; // of the shelf at the plus end
    pub const SHELF: f64 = 13.0; // its depth
    pub const HEIGHT: f64 = 5.30;
    pub const SEAT: f64 = 20.3; // diameter of the room for the cell
}

pub fn holder_plan() -> C {
    use holder::*;
    let half = &C::circle(RADIUS, 96) ^ &rect(12., DEPTH, -6., 0., 0.);
    &(&half + &rect(9.2, DEPTH, 4.6, 0., 0.)) + &rect(END, SHELF, END / 2., 0., 0.)
}

/// The holder; its floor carries the cell.
pub fn cell_holder(z: f64) -> M {
    let (low, plan) = (z - holder::HEIGHT, holder_plan());
    let q = union(&[
        prism(&plan, z - 0.9, z),
        prism(&(&plan ^ &rect(5., 16., -8.95, 0., 0.)), low, z),
        prism(&(&plan ^ &rect(7., 16., 9.86, 0., 0.)), low + 0.6, z),
    ]);
    &q - &rod(0., 0., holder::SEAT, z - 6., z - 0.9)
}

/// The slide switch Alps SSSS811101 at ON: its body and its lever, which moves 1.5 to -x.
pub fn slide_switch(z: f64) -> [M; 2] {
    let y = 0.33;
    let body = [
        block(-3.35, 3.35, y - 1.3, y + 1.3, z - 1.4, z),
        block(-3.85, 3.85, y - 1.3, y + 1.3, z - 0.2, z),
        block(-2.75, 2.75, y - 2.2, y, z - 0.15, z),
    ];
    let lever = block(0.10, 1.40, y + 1.3, y + 2.8, z - 1.2, z - 0.1);
    [union(&body), lever]
}

/// The body of a small part, and its solder joints and leads, at its place on the board.
pub fn soldered(part: &Part, z: f64) -> Result<[M; 2]> {
    let body = BODIES.iter().find(|(kind, _)| part.kind.starts_with(kind));
    let size = body
        .with_context(|| format!("no size for {}", part.kind))?
        .1;
    let [w, d, h] = size;
    let q = block(-w / 2., w / 2., -d / 2., d / 2., z - h, z);
    Ok([q, joints(part, size, z)].map(|q| part.place(q)))
}

/// In the frame of the footprint.
fn joints(part: &Part, [w, d, h]: [f64; 3], z: f64) -> M {
    let mid = z - h / 2.;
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
