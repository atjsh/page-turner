//! Footprints. All of them are drawn as seen from above (keys towards the reader), y to the rear,
//! also those whose parts sit on the underside, so nothing has to be mirrored later.
use super::MODULE;
use crate::{Module, P};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Plated hole: drill, square pad.
    Hole(f64, bool),
    /// Plated hole whose upper side is covered by the mask, soldered from below.
    Under(f64),
    /// Copper on the underside with paste.
    Smd,
    /// Hole without copper.
    Bare,
}

#[derive(Clone, Debug)]
pub struct Pad {
    pub n: &'static str,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub kind: Kind,
}

impl Pad {
    pub fn rect(&self) -> [f64; 4] {
        let (w, h) = (self.w / 2., self.h / 2.);
        [self.x - w, self.x + w, self.y - h, self.y + h]
    }
}

/// A part on the underside: x from, x to, y from, y to, height.
pub type Body = [f64; 5];

/// A line of the white print on the underside: its name, ends and width.
#[derive(Clone, Debug)]
pub struct Line(pub &'static str, pub P, pub P, pub f64);

#[derive(Clone, Debug, Default)]
pub struct Foot {
    pub name: &'static str,
    pub text: &'static str,
    pub pads: Vec<Pad>,
    /// Bodies on the underside.
    pub under: Vec<Body>,
    /// Body on top.
    pub top: Option<[f64; 4]>,
    /// Round places without copper on both sides: x, y, radius.
    pub free: Vec<[f64; 3]>,
    /// What a module in the case needs below the board.
    pub room: Option<[f64; 4]>,
    pub silk: Vec<Line>,
    /// 3D model: file, offset, turn.
    pub model: Option<(String, [f64; 3], [f64; 3])>,
    /// Middle of the body for the placing machine.
    pub middle: P,
    /// Pins of this part as it lies at 0 degrees in the library of JLCPCB, seen on its upper side, y up.
    pub zero: &'static [(&'static str, f64, f64)],
}

impl Foot {
    /// One of the small parts under the board.
    pub fn small(&self) -> bool {
        self.under.len() == 1
    }
    /// Pads, body and print together: x, x, y, y.
    pub fn extent(&self) -> [f64; 4] {
        let pads = self.pads.iter().map(Pad::rect);
        let bodies = self.under.iter().map(|u| [u[0], u[1], u[2], u[3]]);
        let point = |p: &P| [p[0], p[0], p[1], p[1]];
        let silk = self.silk.iter().flat_map(|l| [point(&l.1), point(&l.2)]);
        pads.chain(bodies)
            .chain(silk)
            .fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |a, b| {
                [
                    a[0].min(b[0]),
                    a[1].max(b[1]),
                    a[2].min(b[2]),
                    a[3].max(b[3]),
                ]
            })
    }
}

fn hole(n: &'static str, x: f64, y: f64, d: f64, drill: f64) -> Pad {
    let kind = Kind::Hole(drill, false);
    Pad {
        n,
        x,
        y,
        w: d,
        h: d,
        kind,
    }
}
fn square(n: &'static str, x: f64, y: f64, d: f64, drill: f64) -> Pad {
    let kind = Kind::Hole(drill, true);
    Pad {
        kind,
        ..hole(n, x, y, d, drill)
    }
}
fn bare(x: f64, y: f64, d: f64) -> Pad {
    Pad {
        n: "",
        x,
        y,
        w: d,
        h: d,
        kind: Kind::Bare,
    }
}
fn smd(n: &'static str, x: f64, y: f64, w: f64, h: f64) -> Pad {
    Pad {
        n,
        x,
        y,
        w,
        h,
        kind: Kind::Smd,
    }
}

/// Models of KiCad, and ours in hardware/library.
const KICAD: &str = "${KICAD10_3DMODEL_DIR}/";
const OURS: &str = "${KIPRJMOD}/../../../library/models/";
/// Hangs a model under the board, one made for the upper side turned over.
fn model(file: &str) -> Option<(String, [f64; 3], [f64; 3])> {
    let (folder, end, turn) = match file.contains(".3dshapes") {
        true => (KICAD, "step", 180.),
        false => (OURS, "wrl", 0.),
    };
    Some((
        format!("{folder}{file}.{end}"),
        [0., 0., -1.6],
        [turn, 0., 0.],
    ))
}

/// Pads of a socket: usual, beside the pins of the XIAO, beside a cell.
#[derive(Clone, Copy, PartialEq)]
pub enum Socket {
    Usual,
    Xiao,
    Cell,
}

/// MX switch with the socket Kailh CPG151101S11. Contacts to the rear at turn 0.
pub fn mx(kind: Socket) -> Foot {
    let mut one = smd("1", -7.36, 2.54, 2.55, 2.5);
    let mut two = smd("2", 6.06, 5.08, 2.49, 2.5);
    match kind {
        Socket::Usual => {}
        // Pads end 0.3 before the board edge. The tabs are 14.5 to 14.8 over all, 1.68 wide.
        Socket::Xiao => (two.y, two.h) = (4.855, 2.05),
        Socket::Cell => (one.x, one.w) = (-6.665, 2.13),
    }
    Foot {
        name: match kind {
            Socket::Usual => "MX_Kailh",
            Socket::Xiao => "MX_Kailh_beside_XIAO",
            Socket::Cell => "MX_Kailh_beside_cell",
        },
        text: "MX switch, 3 or 5 pins, in socket Kailh CPG151101S11 on the underside",
        pads: vec![
            bare(0., 0., 4.0),
            bare(-5.08, 0., 1.75),
            bare(5.08, 0., 1.75),
            bare(-3.81, 2.54, 3.0),
            bare(2.54, 5.08, 3.0),
            one,
            two,
        ],
        under: vec![
            [-3.6, 4.85, 2.7, 6.75, 1.85],
            [-5.2, -1.5, 0.8, 6.2, 1.85],
            [-6.1, -5.2, 0.8, 5.4, 1.85],
            [-8.03, -5., 1.6, 3.48, 1.85],
            [4., 6.77, 4.14, 6.02, 1.85],
        ],
        top: Some([-7., 7., -7., 7.]),
        model: model("socket"),
        middle: [-0.635, 3.81],
        // As in the recommended layout of the data sheet.
        zero: &[("2", -6.725, 1.27), ("1", 6.725, -1.27)],
        ..Foot::default()
    }
}

/// Two pads on a line, 1 at the left: middle of the pads, their size, half body, height.
fn chip(
    name: &'static str,
    text: &'static str,
    x: f64,
    [w, h]: P,
    [l, d, high]: [f64; 3],
    file: &str,
) -> Foot {
    Foot {
        name,
        text,
        pads: vec![smd("1", -x, 0., w, h), smd("2", x, 0., w, h)],
        under: vec![[-l, l, -d, d, high]],
        model: model(file),
        zero: &[("1", -1., 0.), ("2", 1., 0.)],
        ..Foot::default()
    }
}

/// 1N4148W and BAT54W. 1 is the cathode, at the left also in the library of JLCPCB.
pub fn diode() -> Foot {
    let body = [1.9, 0.9, 1.35];
    let file = "Diode_SMD.3dshapes/D_SOD-123";
    Foot {
        // Open to the anode, a bar at the cathode.
        silk: vec![
            Line("r0", [1.6, 1.0], [-2.4, 1.0], 0.15),
            Line("r1", [-2.4, 1.0], [-2.4, -1.0], 0.25),
            Line("r2", [-2.4, -1.0], [1.6, -1.0], 0.15),
        ],
        ..chip(
            "SOD-123",
            "SOD-123, pad 1 = cathode",
            1.65,
            [0.9, 1.2],
            body,
            file,
        )
    }
}
pub fn r0805() -> Foot {
    let file = "Resistor_SMD.3dshapes/R_0805_2012Metric";
    chip(
        "R_0805",
        "0805",
        0.9125,
        [1.025, 1.4],
        [1.05, 0.65, 0.6],
        file,
    )
}
pub fn c0805() -> Foot {
    let file = "Capacitor_SMD.3dshapes/C_0805_2012Metric";
    chip("C_0805", "0805", 0.95, [1.0, 1.45], [1.05, 0.65, 1.4], file)
}
pub fn c1206() -> Foot {
    let file = "Capacitor_SMD.3dshapes/C_1206_3216Metric";
    chip(
        "C_1206",
        "1206",
        1.475,
        [1.15, 1.8],
        [1.65, 0.85, 1.8],
        file,
    )
}
pub fn fuse() -> Foot {
    let file = "Fuse.3dshapes/Fuse_1206_3216Metric";
    let text = "Resettable fuse 1206";
    chip("F_1206", text, 1.4625, [1.125, 1.75], [1.7, 0.9, 1.5], file)
}
/// SI2301CDS on the underside, seen from above: 1 G, 2 S at the left, 3 D at the right.
pub fn mosfet() -> Foot {
    let pad = |n, x, y| smd(n, x, y, 1.475, 0.6);
    Foot {
        name: "SOT-23_under",
        text: "SOT-23 on the underside, 1 G, 2 S, 3 D",
        pads: vec![
            pad("1", -0.9375, -0.95),
            pad("2", -0.9375, 0.95),
            pad("3", 0.9375, 0.),
        ],
        under: vec![[-1.3, 1.3, -1.5, 1.5, 1.2]],
        silk: vec![
            Line("a", [-1.9, -1.6], [0.6, -1.6], 0.15),
            Line("b", [-0.6, 1.6], [0.6, 1.6], 0.15),
        ],
        model: model("Package_TO_SOT_SMD.3dshapes/SOT-23"),
        zero: &[("1", 1., -0.95), ("2", 1., 0.95), ("3", -1., 0.)],
        ..Foot::default()
    }
}
/// AQY211EHAX, pads of the data sheet, on the underside, so its pins run the other way round when seen from above.
pub fn relay() -> Foot {
    let pad = |n, x, y| smd(n, x, y, 1.9, 1.5);
    let (x, y) = (3.0, 2.55);
    Foot {
        name: "SMD-4P_under",
        text: "Panasonic AQY211EHAX on the underside",
        pads: vec![
            pad("1", -4.15, -1.27),
            pad("2", -4.15, 1.27),
            pad("3", 4.15, 1.27),
            pad("4", 4.15, -1.27),
        ],
        under: vec![[-4.9, 4.9, -2.45, 2.45, 3.0]],
        silk: vec![
            Line("B.SilkS0", [-x, -y], [x, -y], 0.15),
            Line("B.SilkS1", [x, -y], [x, y], 0.15),
            Line("B.SilkS2", [x, y], [-x, y], 0.15),
            Line("B.SilkS3", [-x, y], [-x, -y], 0.15),
            Line("one", [-2.4, -y], [-2.4, y], 0.25),
        ],
        model: model("relay"),
        zero: &[
            ("1", 1.27, 4.15),
            ("2", -1.27, 4.15),
            ("3", -1.27, -4.15),
            ("4", 1.27, -4.15),
        ],
        ..Foot::default()
    }
}
/// Hole for the placing machine: 1.152 without copper, mask 0.148 larger all round.
pub fn tooling() -> Foot {
    Foot {
        name: TOOLING,
        text: "Tooling hole of JLCPCB",
        pads: vec![bare(0., 0., 1.152)],
        free: vec![[0., 0., 1.0]],
        ..Foot::default()
    }
}
pub const TOOLING: &str = "Tooling_hole";

/// Alps SSSS811101 on the underside, lever to the rear. Lever to the left joins 1 and 2.
pub fn slide() -> Foot {
    let pin = |n, x| smd(n, x, -1.43, 0.7, 1.5);
    // Its feet have no number.
    let foot = |x, y| smd("", x, y, 1.0, 0.8);
    Foot {
        name: "SSSS811101_under",
        text: "Alps SSSS811101 on the underside, lever to the rear, ON = left",
        pads: vec![
            pin("1", -2.25),
            pin("2", 0.75),
            pin("3", 2.25),
            foot(-3.65, -0.78),
            foot(-3.65, 1.43),
            foot(3.65, -0.78),
            foot(3.65, 1.43),
            bare(-1.5, 0.33, 0.9),
            bare(1.5, 0.33, 0.9),
        ],
        under: vec![
            [-3.85, 3.85, -0.97, 1.63, 1.4],
            [-1.4, 1.4, 1.63, 3.13, 1.2],
        ],
        model: model("switch"),
        // At 0 the pins are up and the lever is down.
        middle: [0., -0.13],
        zero: &[("1", -2.25, 1.3), ("2", 0.75, 1.3), ("3", 2.25, 1.3)],
        ..Foot::default()
    }
}

/// Wire pads of a XIAO: pin, printed name, place from the middle of the pin rows, and side of the name.
pub fn wires(m: &Module) -> Vec<(&'static str, &'static str, P, f64)> {
    let name = |pin: &'static str| match pin {
        "14" => "5V",
        "13" => "G",
        "12" => "3V",
        "1" => "0",
        "2" => "1",
        "3" => "2",
        "4" => "3",
        "5" => "4",
        "6" => "5",
        "7" => "6",
        "8" => "7",
        "9" => "8",
        "10" => "9",
        "11" => "10",
        edge => &edge[1..],
    };
    let column = |c: &crate::Column| {
        let (x, y, step, names) = (c.x, c.y, c.step, c.names);
        let pins = c.pins.iter().enumerate();
        pins.map(move |(i, p)| (*p, name(p), [x, y - step * i as f64 - MODULE], names))
    };
    m.columns.iter().flat_map(column).collect()
}
/// Place of a pin of the XIAO itself, from the middle of its pin rows.
pub fn pin(name: &str) -> P {
    let row = |i: f64| 7.62 - 2.54 * i;
    match name {
        "D11" => [-8.9, row(0.5)],
        "D12" => [-8.9, row(1.5)],
        "D13" => [-8.9, row(2.5)],
        "D17" => [8.9, row(5.5)],
        "D18" => [8.9, row(4.5)],
        "D19" => [8.9, row(3.5)],
        n => match n.parse::<u8>() {
            Ok(i @ 1..=7) => [-7.62, row(f64::from(i) - 1.)],
            Ok(i @ 8..=14) => [7.62, row(14. - f64::from(i))],
            _ => panic!("no pin {n} on the XIAO"),
        },
    }
}
/// Ends of the line between a wire pad and its name, from the middle of the pad.
pub const TIE: P = [0.75, 1.35];
/// The wires of the XIAO that lies in the case: pads in two blocks before it, left and right of its antenna.
pub fn xiao(m: &Module) -> Foot {
    let pad = |(n, _, [x, y], _): (_, _, P, _)| Pad {
        n,
        x,
        y,
        w: 1.3,
        h: 1.3,
        kind: Kind::Under(0.7),
    };
    // From each pad to its name.
    let tie = |(n, _, [x, y], side): (_, _, P, f64)| {
        let [from, to] = TIE.map(|d| [x + side * d, y]);
        Line(n, from, to, 0.2)
    };
    Foot {
        name: m.foot,
        text: "Wires AWG30 to a Seeed XIAO nRF52840 in the case, components up, port to the rear. Names as on the XIAO",
        pads: wires(m).into_iter().map(pad).collect(),
        silk: wires(m).into_iter().map(tie).collect(),
        room: Some([-9.6, 9.6, -11.0, 11.0]),
        model: model(m.model),
        ..Foot::default()
    }
}
/// The four wires of the USB outlet Adafruit 4396.
pub fn outlet() -> Foot {
    let mut model = model("outlet");
    if let Some((_, at, _)) = &mut model {
        at[1] = 1.65;
    }
    Foot {
        name: "Adafruit_4396_wires",
        text: "Four short wires to the USB-C outlet Adafruit 4396 under the board",
        pads: vec![
            square("V", -2.85, 0., 1.7, 0.9),
            hole("CC1", -0.75, 0., 1.7, 0.9),
            hole("CC2", 1.4, 0., 1.7, 0.9),
            hole("G", 4.9, 0., 1.7, 0.9),
        ],
        room: Some([-8.2, 8.2, -1.2, 16.0]),
        model,
        ..Foot::default()
    }
}
/// Wires of a cell holder.
pub fn cell_wires(turned: bool) -> Foot {
    let (name, s) = match turned {
        true => ("Cell_wires_minus_left", -1.),
        false => ("Cell_wires_plus_left", 1.),
    };
    Foot {
        name,
        text: "Two wires to a holder of a CR2032 in the case, pad 1 = plus",
        pads: vec![
            square("1", -1.7 * s, 0., 1.9, 1.0),
            hole("2", 1.7 * s, 0., 1.9, 1.0),
        ],
        ..Foot::default()
    }
}
pub const SCREW: &str = "Case_screw";
pub fn screw() -> Foot {
    Foot {
        name: SCREW,
        text: "M1.6 of the case",
        pads: vec![bare(0., 0., 2.0)],
        free: vec![[0., 0., 1.6]],
        ..Foot::default()
    }
}
/// One end of a Cherry stabiliser: `front` is the open slot for its screw, part of the outline.
pub fn stabiliser(front: bool) -> Foot {
    let mut pads = vec![bare(0., 8.255, 4.0)];
    if !front {
        pads.push(bare(0., -6.985, 3.05));
    }
    Foot {
        name: if front {
            "Stabiliser_front_row"
        } else {
            "Stabiliser"
        },
        text: "One end of a Cherry stabiliser screwed into the board, wire to the rear",
        pads,
        free: vec![[0., -6.985, 3.2], [0., 8.255, 2.6]],
        ..Foot::default()
    }
}
