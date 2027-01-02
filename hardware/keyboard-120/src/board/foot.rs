//! Footprints. Drawn as one looks at the part, y to the rear; those of the underside are mirrored here, once.
pub mod field;
pub mod jack;
pub mod round;
pub mod socket;
use crate::{P, Pass};
use field::Field;
pub use field::field;
use keyboard_pro::board::{circuit::Nets, foot as pro, jlc};
pub use socket::socket;

pub struct Pad {
    pub n: &'static str,
    pub at: P,
    pub size: P,
}
/// A leg through a plated slot, with the copper round it.
pub struct Slot {
    pub n: &'static str,
    pub at: P,
    pub size: P,
}
#[derive(Default)]
pub struct Foot {
    pub name: String,
    /// Its library, if not that of this line.
    pub library: &'static str,
    pub text: &'static str,
    /// Pads on the underside.
    pub pads: Vec<Pad>,
    /// Legs soldered into slots through the board, and the length of these, see `socket`.
    pub legs: Vec<(&'static str, P, f64)>,
    /// The same with a size of its own for each.
    pub slots: Vec<Slot>,
    /// Bare holes: x, y, width, depth.
    pub holes: Vec<[f64; 4]>,
    /// Lines of printing on the underside, and words.
    pub ink: Vec<[P; 2]>,
    pub words: Vec<(P, &'static str)>,
    /// Place of the printed name.
    pub label: P,
    /// Body under the board: x, x, y, y and its height.
    pub body: Option<([f64; 4], f64)>,
    /// Fitted with the iron: no paste.
    pub hand: bool,
    /// A contact field on the upper side.
    pub field: Option<Field>,
    /// Turn at JLCPCB: anticlockwise, seen on the upper side of the part. And its middle there, in y.
    pub turn: i32,
    pub middle: f64,
    /// 3D model and its turn.
    pub model: Option<(String, f64)>,
}

/// Name and mask of the holes for the placing machine.
pub const TOOLING: &str = "Tooling_hole";
pub const TOOLING_MASK: f64 = 0.148;

/// Print: height of the letters and width of the lines, the least that JLCPCB prints.
pub const TEXT: f64 = 1.0;
pub const LINE: f64 = 0.15;

fn pad(n: &'static str, x: f64, y: f64, w: f64, h: f64) -> Pad {
    Pad {
        n,
        at: [x, y],
        size: [w, h],
    }
}
/// The turn at JLCPCB, found from the pins of its library.
fn turn(pads: &[Pad], zero: &[(&str, f64, f64)], middle: f64) -> i32 {
    let at = |n: &str| pads.iter().find(|p| p.n == n).expect("a pad").at;
    let (r, far) = jlc::nearest(zero, |n| [at(n)[0], at(n)[1] - middle]);
    assert!(far < 0.2, "a pin {far:.2} from its pad");
    r as i32
}
/// Puts a part on the underside.
fn under(mut f: Foot) -> Foot {
    f.pads.iter_mut().for_each(|p| p.at[0] *= -1.);
    f.legs.iter_mut().for_each(|l| l.1[0] *= -1.);
    f.holes.iter_mut().for_each(|h| h[0] *= -1.);
    f.ink.iter_mut().flatten().for_each(|p| p[0] *= -1.);
    f.words.iter_mut().for_each(|w| w.0[0] *= -1.);
    f.label[0] *= -1.;
    if let Some((b, _)) = &mut f.body {
        *b = [-b[1], -b[0], b[2], b[3]];
    }
    f
}
/// A model of KiCad.
fn kicad(file: &str, turn: f64) -> Option<(String, f64)> {
    let file = format!("${{KICAD10_3DMODEL_DIR}}/{file}.step");
    Some((file, turn))
}
/// One of ours in hardware/library.
fn ours(file: &str) -> Option<(String, f64)> {
    let file = format!("${{KIPRJMOD}}/../../../library/models/{file}.wrl");
    Some((file, 180.))
}

/// BAT54W, pin 1 is the cathode.
pub fn diode() -> Foot {
    under(Foot {
        name: "SOD-123".into(),
        text: "SOD-123, cathode at the line",
        pads: vec![
            pad("1", -1.65, 0., 0.95, 1.2),
            pad("2", 1.65, 0., 0.95, 1.2),
        ],
        ink: vec![
            [[-2.4, -0.95], [1.4, -0.95]],
            [[-2.4, 0.95], [1.4, 0.95]],
            [[-2.4, -0.95], [-2.4, 0.95]],
            [[-0.1, -0.4], [-0.1, 0.4]],
        ],
        body: Some(([-1.85, 1.85, -0.8, 0.8], 1.35)),
        label: [0., 1.75],
        model: kicad("Diode_SMD.3dshapes/D_SOD-123", 180.),
        ..Foot::default()
    })
}

/// Lands of KiCad for a chip without polarity.
fn chip(name: &str, large: bool, height: f64, model: &str) -> Foot {
    let (x, size, half) = match large {
        true => (1.475, [1.15, 1.8], [1.7, 0.9]),
        false => (0.95, [1.0, 1.45], [1.05, 0.65]),
    };
    let [w, h] = size;
    let [l, b] = half;
    under(Foot {
        name: name.into(),
        text: "Two lands, no polarity",
        pads: vec![pad("1", -x, 0., w, h), pad("2", x, 0., w, h)],
        body: Some(([-l, l, -b, b], height)),
        label: [0., b + if large { 0.69 } else { 0.95 }],
        model: kicad(model, 0.),
        ..Foot::default()
    })
}
pub fn r0805() -> Foot {
    chip(
        "R_0805",
        false,
        0.65,
        "Resistor_SMD.3dshapes/R_0805_2012Metric",
    )
}
pub fn c0805() -> Foot {
    chip(
        "C_0805",
        false,
        1.4,
        "Capacitor_SMD.3dshapes/C_0805_2012Metric",
    )
}
pub fn c1206() -> Foot {
    chip(
        "C_1206",
        true,
        1.8,
        "Capacitor_SMD.3dshapes/C_1206_3216Metric",
    )
}
pub fn fuse() -> Foot {
    chip("F_1206", true, 0.9, "Fuse.3dshapes/Fuse_1206_3216Metric")
}

pub fn mosfet() -> Foot {
    let pads = vec![
        pad("1", -0.94, 0.95, 1.4, 0.6),
        pad("2", -0.94, -0.95, 1.4, 0.6),
        pad("3", 0.94, 0., 1.4, 0.6),
    ];
    under(Foot {
        name: "SOT-23".into(),
        text: "SI2301CDS: 1 gate, 2 source, 3 drain",
        turn: turn(&pads, pro::mosfet().zero, 0.),
        pads,
        ink: vec![
            [[-0.5, 1.6], [0.6, 1.6]],
            [[-0.5, -1.6], [0.6, -1.6]],
            [[-1.9, 1.6], [-1.6, 1.6]],
        ],
        body: Some(([-1.25, 1.25, -1.5, 1.5], 1.15)),
        label: [0., 2.35],
        model: kicad("Package_TO_SOT_SMD.3dshapes/SOT-23", 0.),
        ..Foot::default()
    })
}
/// AQY211EHAX, lands of its data sheet: 1 rear left, 2 front left, 3 front right, 4 rear right.
pub fn relay() -> Foot {
    let pads = vec![
        pad("1", -4.25, 1.27, 2.0, 1.5),
        pad("2", -4.25, -1.27, 2.0, 1.5),
        pad("3", 4.25, -1.27, 2.0, 1.5),
        pad("4", 4.25, 1.27, 2.0, 1.5),
    ];
    under(Foot {
        name: "SMDIP-4".into(),
        text: "Panasonic AQY211EHAX",
        turn: turn(&pads, pro::relay().zero, 0.),
        pads,
        ink: vec![
            [[-3.2, 2.6], [3.2, 2.6]],
            [[-3.2, -2.6], [3.2, -2.6]],
            [[-5.4, 2.4], [-4.9, 2.4]],
            [[-5.4, 2.4], [-5.4, 1.9]],
        ],
        body: Some(([-4.9, 4.9, -2.45, 2.45], 3.45)),
        label: [0., 3.4],
        model: kicad("Package_DIP.3dshapes/SMDIP-4_W9.53mm", 180.),
        ..Foot::default()
    })
}
/// Alps SSSS811101, lever to the rear. Its pegs end inside the board.
pub fn slide() -> Foot {
    const MIDDLE: f64 = -0.13;
    let foot = |x, y| pad("", x, y, 1.0, 0.8);
    let pads = vec![
        pad("1", 2.25, -1.43, 0.7, 1.5),
        pad("2", -0.75, -1.43, 0.7, 1.5),
        pad("3", -2.25, -1.43, 0.7, 1.5),
        foot(-3.65, -0.78),
        foot(-3.65, 1.43),
        foot(3.65, -0.78),
        foot(3.65, 1.43),
    ];
    under(Foot {
        name: "SSSS811101".into(),
        text: "Alps SSSS811101, lever to the rear",
        turn: turn(&pads, pro::slide().zero, MIDDLE),
        middle: MIDDLE,
        pads,
        holes: vec![[1.5, 0.33, 0.9, 0.9], [-1.5, 0.33, 0.9, 0.9]],
        body: Some(([-3.5, 3.5, -1.3, 1.7], 1.4)),
        label: [0., -3.1],
        words: vec![([5.6, 1.0], "ON")],
        model: ours("slide"),
        ..Foot::default()
    })
}
/// Two wires to a cell holder, the opening over the cell on the right, seen from below, or on the left.
pub fn cell_wires(right: bool) -> Foot {
    let x = if right { 2.1 } else { -2.1 };
    under(Foot {
        name: format!("Cell_wires_{}", if right { "right" } else { "left" }),
        text: "Two wires to a cell holder",
        hand: true,
        pads: vec![pad("1", 0., 1.6, 2.6, 2.0), pad("2", 0., -1.6, 2.6, 2.0)],
        words: vec![([x, 1.6], "+"), ([x, -1.6], "-")],
        label: [0., 3.4],
        ..Foot::default()
    })
}

/// The module lies with its face away from the board, soldered at its edges, port to the rear. Only pins in use have pads.
pub fn xiao(symbol: &str, pins: Nets) -> Foot {
    let used = |n: &str| ["12", "13", "14"].contains(&n) || pins.iter().any(|p| p.0 == n);
    // Edge pads of the module, and those under it that only the Plus has.
    let edge = |n, x: f64, y| pad(n, x * 8.325, y, 2.95, 1.0);
    let deep = |n, x: f64, y| pad(n, x * 9.075, y, 1.45, 0.9);
    let row = |i: usize| 7.62 - 2.54 * i as f64;
    let left = ["1", "2", "3", "4", "5", "6", "7"].into_iter().enumerate();
    let right = ["14", "13", "12", "11", "10", "9", "8"]
        .into_iter()
        .enumerate();
    let sides = left.zip(right).flat_map(|((i, a), (_, b))| {
        // The left pad of a row, then the right one.
        [edge(a, -1., row(i)), edge(b, 1., row(i))]
    });
    let outer = ["D11", "D12", "D13", "D14", "D15", "D16"].into_iter();
    let outer = outer.zip(0..).map(|(n, i)| deep(n, -1., row(i) - 1.27));
    let inner = ["D17", "D18", "D19"].into_iter();
    let inner = inner.zip(0..).map(|(n, i)| deep(n, 1., -row(i) + 1.27));
    let pads = sides.chain(outer).chain(inner).filter(|p| used(p.n));
    under(Foot {
        name: format!("{symbol}_flat"),
        text: "XIAO nRF52840 soldered flat, face away from the board",
        hand: true,
        pads: pads.collect(),
        ink: vec![
            [[-8.89, 9.2], [-8.89, 8.6]],
            [[8.89, 9.2], [8.89, 8.6]],
            [[-8.0, -10.48], [-6.0, -10.48]],
            [[6.0, -10.48], [8.0, -10.48]],
            [[-8.89, -8.6], [-8.89, -9.6]],
            [[8.89, -8.6], [8.89, -9.6]],
        ],
        body: Some(([-8.89, 8.89, -10.4775, 9.4], 4.5)),
        label: [0., 3.],
        words: vec![([0., 8.6], "USB")],
        model: ours("xiao-flat"),
        ..Foot::default()
    })
}

/// From this distance to the hole that places the board, a hole needs more room along the case: from 25 to 0 °C
/// nylon shrinks by 0.23 mm in 100 mm more than the board, and a place may be 0.3 mm off.
pub const FAR: f64 = 100.;
/// Hole for a screw of the case, or for the sleeve round it.
pub fn screw(pass: Pass, far: bool) -> Foot {
    let (name, [w, h]) = match pass {
        Pass::Loose if far => ("Sleeve_wide", [7.0, 6.2]),
        Pass::Post if far => ("Post_wide", [7.0, 6.0]),
        Pass::Round => ("Sleeve", [5.8, 5.8]),
        Pass::Flat => ("Sleeve_slot", [6.4, 5.8]),
        Pass::Loose | Pass::Beside => ("Sleeve_loose", [6.2, 6.2]),
        Pass::Post => ("Post", [6.0, 6.0]),
    };
    Foot {
        name: name.into(),
        text: "Hole for a screw of the case",
        holes: vec![[0., 0., w, h]],
        ..Foot::default()
    }
}
pub fn tooling() -> Foot {
    Foot {
        name: TOOLING.into(),
        text: "Hole for a pin of the placing machine",
        holes: vec![[0., 0., 1.152, 1.152]],
        ..Foot::default()
    }
}
