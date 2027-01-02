//! The key boards with everything they carry on the underside. x to the right, y to the rear, seen from above.
use crate::{pcb, places::*, plan, planes, se, sheet};
use anyhow::{Result, ensure};
use keyboard::{keys::Key, rot};
use keyboard_pro::board::{
    jlc,
    router::{Tracks, Wire, session, stored},
    text::expression,
};
use pcb_check::kicad;
use se::{Pad, Part};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// Hot-swap socket soldered by hand, without paste or placement.
const SOCKET: &str = "CPG135001S30";
/// Middle of the processor.
const CPU: [P; 3] = [[88.5, 14.2], [62., 14.2], [120.8, 14.2]];
/// Small parts beside the processor whose first pad goes to it.
const TURNED: [&str; 9] = ["R4", "R5", "C8", "C10", "C11", "C12", "C13", "C14", "C17"];

/// Parts that stand elsewhere round the processor, from its middle.
const BESIDE: [(&str, P); 15] = [
    ("U2", [8.6, -1.9]),
    ("C8", [5.6, -0.5]),
    ("C10", [5.6, -3.9]),
    ("C17", [3.4, -5.9]),
    ("TP5", [1., -7.]),
    ("TP6", [3., -7.]),
    ("TP3", [-8.6, 3.2]),
    ("TP4", [-8.6, 4.8]),
    ("R3", [-6.0, 3.0]),
    ("C9", [-6.0, 1.9]),
    ("C5", [-6.0, 0.9]),
    ("R1", [-6.0, -0.2]),
    ("Y1", [-9.1, -1.0]),
    ("C1", [-8.0, -3.3]),
    ("C2", [-10.2, 1.3]),
];

/// Places of the parts of the ports, between the sockets.
const MOVED: [&[(&str, P)]; 3] = [
    &[
        ("R6", [92., 75.]),
        ("R7", [92., 74.]),
        ("R22", [96., 75.]),
        ("D94", [101., 74.]),
        ("R26", [88.5, 5.5]),
        ("D93", [131.6, 75.4]),
        ("R24", [124.4, 75.2]),
        ("R25", [124.4, 74.1]),
        ("R8", [124.4, 73.0]),
        ("R9", [124.4, 71.9]),
        ("U6", [128.5, 72.6]),
        ("D91", [123.4, 69.6]),
        ("D92", [123.4, 67.4]),
        ("C18", [128.5, 70.0]),
        ("U4", [128.5, 67.6]),
        ("U8", [132.6, 72.0]),
        ("C23", [132.6, 70.0]),
        ("R10", [132.6, 68.3]),
        ("R11", [132.6, 67.2]),
    ],
    &[
        ("R26", [62., 5.5]),
        ("U5", [31.3, 76.3]),
        ("U7", [37.2, 74.9]),
        ("R6", [40., 75.3]),
        ("R7", [40., 74.2]),
        ("R22", [43., 75.2]),
        ("U4", [8.2, 74.9]),
        ("U8", [11.5, 77.6]),
        ("C23", [8.2, 77.0]),
        ("R8", [4.35, 76.6]),
        ("R9", [4.35, 75.5]),
        ("C18", [4.35, 74.4]),
        ("R10", [12.0, 76.0]),
        ("R11", [12.0, 74.9]),
        ("U6", [8.2, 71.6]),
        ("D91", [8.6, 68.0]),
        ("D92", [4.4, 70.6]),
        ("Q1", [18.2, 74.4]),
        ("R23", [18.2, 71.8]),
        ("C22", [18.2, 76.6]),
        ("R20", [18.2, 77.6]),
        ("U9", [22.5, 74.4]),
        ("R19", [22.5, 72.2]),
        ("D90", [22.6, 70.5]),
        ("C21", [26.0, 75.6]),
        ("R21", [26.0, 74.5]),
        ("R18", [26.0, 73.4]),
        ("R12", [26.0, 71.4]),
        ("R13", [26.0, 70.3]),
        ("R14", [28.2, 75.6]),
        ("R15", [28.2, 74.5]),
        ("R16", [28.6, 73.4]),
        ("R17", [28.6, 72.3]),
        ("C19", [28.6, 71.2]),
        ("C20", [28.6, 70.1]),
    ],
    &[
        ("R26", [120.8, 5.5]),
        ("U5", [138.8, 74.5]),
        ("U7", [147.8, 74.5]),
        ("R6", [151., 75.3]),
        ("R7", [151., 74.2]),
        ("R22", [154., 75.2]),
    ],
];

/// Turns a part clockwise.
fn quarter(p: &mut Part, foot: &'static str) {
    p.foot = foot;
    p.body.swap(0, 1);
    for q in &mut p.pads {
        q.at = [q.at[1], -q.at[0]];
        q.size.swap(0, 1);
    }
}

/// Processor, BOOTSEL pads and ports.
pub fn electronics(r: usize) -> Vec<Part> {
    let port = [USB[r], MOUTH[r]];
    let mut all = if r == SOLID {
        se::solid(CPU[r], port)
    } else {
        split(r, port)
    };
    se::bootsel(&mut all, CPU[r]);
    for p in &mut all {
        if TURNED.contains(&p.id.as_str()) {
            let first = p.pads[0].net;
            p.pads[0].net = p.pads[1].net;
            p.pads[1].net = first;
        }
        if let Some((_, [x, y])) = BESIDE.iter().find(|(id, _)| *id == p.id) {
            p.at = [CPU[r][0] + x, CPU[r][1] + y];
        }
        if p.id == "U2" {
            p.foot = "USON8_180";
            for q in &mut p.pads {
                q.at = q.at.map(|v| -v);
            }
        }
        if let Some((_, at)) = MOVED[r].iter().find(|(id, _)| *id == p.id) {
            p.at = *at;
        }
        // The data lines of the computer run straight through their protection.
        if r != 0 && p.id == "U5" {
            quarter(p, "SOT23-6_90");
        }
        if (r, p.id.as_str()) == (1, "D92") {
            quarter(p, "SOD123_270");
        }
    }
    all
}

fn split(r: usize, port: P) -> Vec<Part> {
    let link = [LINK[r], RIM];
    let (input, output) = if r == 0 {
        (link, None)
    } else {
        (port, Some(link))
    };
    let mut all = se::compact(CPU[r], input, output);
    let right = se::parts(CPU[r], port, Some(link));
    let of = |id: &str| right.iter().find(|p| p.id == id).expect("a part").clone();
    let jack = all
        .iter_mut()
        .find(|p| p.foot == "PJ320D")
        .expect("a round jack");
    *jack = of("J2");
    if r == 0 {
        jack.id = "J1".into();
    }
    let named = |mut p: Part, id: &str, nets: &[&'static str]| {
        p.id = id.into();
        for (q, net) in p.pads.iter_mut().zip(nets) {
            q.net = net;
        }
        p
    };
    if r == 0 {
        // The port for the firmware feeds the board through a resistor and a diode.
        let chip = all
            .iter_mut()
            .find(|p| p.id == "U1")
            .expect("the processor");
        for (n, net) in [("46", "DM"), ("47", "DP")] {
            chip.pads.iter_mut().find(|q| q.n == n).expect("a pad").net = net;
        }
        let usb = named(of("J1"), "J2", &[]);
        let diode = all.iter().find(|p| p.id == "D93").expect("a diode").clone();
        all.extend([of("R4"), of("R5"), of("R6"), of("R7"), usb]);
        all.push(named(of("R22"), "R22", &["VBUS1", "SERVICE"]));
        all.push(named(diode, "D94", &["5V", "SERVICE"]));
    }
    all
}

/// Nets with a plane.
pub const PLANES: [&str; 2] = ["3V3", "GND"];
/// Width and distance of the two data lines of the computer: 90 ohms over the ground.
const PAIR: [f64; 2] = [0.15, 0.17];
/// The two lines on the underside, without a via, from the port to the resistors at the processor.
fn pair(r: usize) -> Tracks {
    let mut out = Tracks::default();
    let parts = electronics(r);
    let pad = |id: &str, n: &str| -> P {
        let p = parts.iter().find(|p| p.id == id).expect("a part");
        let q = p.pads.iter().find(|q| q.n == n).expect("a pad");
        [p.at[0] + q.at[0], p.at[1] + q.at[1]]
    };
    let x = USB[r];
    let jack = if r == 0 { "J2" } else { "J1" };
    let by = (PAIR[0] + PAIR[1]) / 2.;
    let mut lines = vec![];
    for (net, a, b, dy) in [("USB_P", "A6", "B6", 1.1), ("USB_M", "A7", "B7", -1.1)] {
        let (a, b) = (pad(jack, a), pad(jack, b));
        lines.push((net, vec![a, [a[0], a[1] + dy], [b[0], b[1] + dy], b]));
    }
    // Centre lines of the pairs, around the switch bores and the pads of the keys.
    let run: &[P] = if r == SOLID {
        &[
            [138.8, 72.0],
            [139.5, 71.3],
            [139.5, 58.],
            [135.1, 53.6],
            [135.1, 38.1],
            [133., 36.],
            [133., 16.5],
            [131.95, 15.45],
            [127.3, 15.45],
        ]
    } else if r == 0 {
        &[
            [93.15, 81.1],
            [93.15, 80.5],
            [97.35, 76.3],
            [98., 76.3],
            [98.7, 75.6],
            [98.7, 65.9],
            [105.5, 59.1],
            [105.5, 39.1],
            [101., 34.6],
            [101., 16.5],
            [99.95, 15.45],
            [95., 15.45],
        ]
    } else {
        &[
            [31.3, 73.8],
            [30., 72.5],
            [30., 69.2],
            [27.1, 66.3],
            [23.1, 66.3],
            [22.8, 66.],
            [22.8, 62.3],
            [30.4, 54.7],
            [40.8, 54.7],
            [46.6, 48.9],
            [46.6, 43.2],
            [54.1, 35.7],
            [57.8, 35.7],
            [63.5, 30.],
            [63.5, 24.4],
            [65.9, 22.],
            [72.8, 22.],
            [75., 19.8],
            [75., 16.45],
            [74., 15.45],
            [68.5, 15.45],
        ]
    };
    for (net, sign, socket, input, output, resistor) in [
        ("USB_M", -1., "B7", "4", "3", "R4"),
        ("USB_P", 1., "B6", "6", "1", "R5"),
    ] {
        let y = pad(jack, socket)[1] - 1.1;
        let mut line = vec![pad(jack, socket), [x + sign * 0.75, y]];
        if r == SOLID {
            // Both traces pass between the USB lands and the peg of 7, then through U5.
            let (a, b) = (pad("U5", input), pad("U5", output));
            if sign > 0. {
                line.push([x + 0.75, y - 0.32]);
            }
            line.extend(beside(
                &[
                    [141.4, y - by],
                    [141., y - by],
                    [139.87, y - by - 1.13],
                    [139.87, 79.],
                    [138.8, 77.93],
                    [138.8, 77.8],
                ],
                -sign * by,
            ));
            line.extend([[a[0], 77.01], a, b, [b[0], 72.72]]);
        } else {
            let centre = run[0][0];
            let lane = centre + sign * by;
            let slope = x - 0.75 - y;
            if sign > 0. {
                line.extend([
                    [x + 0.75, y - 0.25],
                    [x + 0.45, y - 0.55],
                    [slope + 2. * by * 2f64.sqrt() + y - 0.55, y - 0.55],
                ]);
            }
            line.push([
                lane,
                lane - slope - if sign > 0. { 2. * by * 2f64.sqrt() } else { 0. },
            ]);
            if r != 0 {
                let (a, b) = (pad("U5", input), pad("U5", output));
                line.extend([
                    [lane, 79.],
                    [a[0], 79. - (a[0] - lane).abs()],
                    a,
                    b,
                    [b[0], 74.59],
                ]);
            }
        }
        line.extend(beside(run, -sign * by));
        line.push(pad(resistor, "1"));
        lines.push((net, line));
    }
    for (net, line) in lines {
        out.wires.extend(line.windows(2).map(|w| Wire {
            net: net.into(),
            layer: "B.Cu".into(),
            width: PAIR[0],
            from: w[0],
            to: w[1],
        }));
    }
    out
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

fn bare(at: P, d: f64) -> Pad {
    Pad {
        n: "",
        at,
        size: [d; 2],
        drill: Some([d; 2]),
        net: "",
    }
}
fn net(name: String) -> &'static str {
    name.leak()
}

fn socket(k: &Key, number: usize, col: usize) -> Part {
    let [one, two] = plan::PINS.map(|p| rot(p, k.turn));
    let mid = [(one[0] + two[0]) / 2., (one[1] + two[1]) / 2.];
    let from = |p: P| [p[0] - mid[0], p[1] - mid[1]];
    let pads = plan::socket(&Key {
        turn: k.turn,
        ..Key::default()
    });
    let pad = |n, [a, b, c, d]: plan::Rect, net| Pad {
        n,
        at: from([(a + b) / 2., (c + d) / 2.]),
        size: [b - a, d - c],
        drill: None,
        net,
    };
    Part {
        id: format!("SW{number}"),
        value: net(k.name.clone()),
        foot: match k.turn.rem_euclid(360) {
            0 => "Choc_socket",
            90 => "Choc_socket_90",
            180 => "Choc_socket_180",
            _ => "Choc_socket_270",
        },
        lcsc: "",
        mpn: SOCKET,
        at: [k.stem[0] + mid[0], k.stem[1] + mid[1]],
        body: [0., 0., plan::SOCKET],
        pads: vec![
            pad("1", pads[2], net(format!("C{col}"))),
            pad("2", pads[3], net(format!("K_{}", k.id))),
            bare(from([0., 0.]), plan::PEG),
            bare(from(one), plan::PIN),
            bare(from(two), plan::PIN),
        ],
    }
}

fn diode(r: usize, k: &Key, number: usize, row: usize) -> Part {
    let [x, y, turn] = plan::diode(r, k);
    let (s, c) = turn.to_radians().sin_cos();
    let (foot, size, body) = match turn {
        0. => ("SOD123", [0.95, 1.2], [3.8, 1.8]),
        _ => ("SOD123_90", [1.2, 0.95], [1.8, 3.8]),
    };
    let pad = |n, d: f64, net| Pad {
        n,
        at: [d * c, d * s],
        size,
        drill: None,
        net,
    };
    Part {
        id: format!("D{number}"),
        value: "BAT54W",
        foot,
        lcsc: "C7502705",
        mpn: "BAT54W",
        at: [x, y],
        body: [body[0], body[1], plan::DIODE],
        pads: vec![
            pad("1", 1.65, net(format!("S{row}"))),
            pad("2", -1.65, net(format!("K_{}", k.id))),
        ],
    }
}

fn hole(id: String, at: P, d: f64, foot: &'static str) -> Part {
    Part {
        id,
        value: foot,
        foot,
        lcsc: "",
        mpn: "",
        at,
        body: [0.; 3],
        pads: vec![bare([0.; 2], d)],
    }
}

/// Board of a half with its keys by number, row and column.
pub struct Board {
    pub r: usize,
    pub parts: Vec<Part>,
    pub edge: Vec<P>,
    cuts: Vec<Vec<P>>,
    keys: Vec<(&'static Key, usize, usize, usize)>,
}

impl Board {
    pub fn new(r: usize) -> Result<Self> {
        let mut keys = vec![];
        for (number, id, row, col) in matrix(r)? {
            let key = real(r).find(|k| k.id == id).expect("a key of this half");
            keys.push((key, number, row, col));
        }
        let mut parts = electronics(r);
        for &(k, number, row, col) in &keys {
            parts.extend([socket(k, number, col), diode(r, k, number, row)]);
        }
        for (i, &[x, y, _]) in SCREWS[r].iter().enumerate() {
            parts.push(hole(
                format!("H{}", i + 1),
                [x, y],
                SCREW_HOLE,
                "Screw_hole",
            ));
        }
        for (i, &at) in TOOLING[r].iter().enumerate() {
            parts.push(hole(format!("TH{}", i + 1), at, TOOL_HOLE, "Tooling_hole"));
        }
        Ok(Self {
            r,
            parts,
            edge: plan::edge(r),
            cuts: plan::cuts(r, 0.),
            keys,
        })
    }
    pub fn name(&self) -> &'static str {
        side(self.r)
    }
    pub fn file(&self, name: &str) -> PathBuf {
        root(self.r).join("pcb").join(self.name()).join(name)
    }
    fn plain(&self) -> pcb::Board<'_> {
        pcb::Board {
            name: self.name(),
            edge: &self.edge,
            cuts: &self.cuts,
            parts: &self.parts,
            keepouts: &[],
            names: vec![],
        }
    }
    fn sheet(&self) -> String {
        let keys = self.keys.iter().map(|&(k, number, row, col)| sheet::Key {
            id: &k.id,
            number,
            row,
            col,
            switch: &k.name,
            foot: self.part(&format!("SW{number}")).foot,
            mpn: SOCKET,
            lcsc: "",
            diode: self.part(&format!("D{number}")).foot,
        });
        let title = [
            "Split Keyboard Air SE, left half",
            "Split Keyboard Air SE, right half",
            "Solid Keyboard Air SE",
        ][self.r];
        sheet::schematic(
            self.name(),
            title,
            pcb::LIB,
            &electronics(self.r),
            &keys.collect::<Vec<_>>(),
        )
    }
    fn part(&self, id: &str) -> &Part {
        self.parts.iter().find(|p| p.id == id).expect("a part")
    }
    /// The KiCad files with these tracks and the copper of the planes as KiCad has filled it, the part list and the positions, and the land patterns in the library.
    pub fn files(
        &self,
        tracks: &Tracks,
        fills: &BTreeMap<String, String>,
    ) -> Vec<(PathBuf, String)> {
        let (b, name) = (self.plain(), self.name());
        let own = [
            (format!("{name}.kicad_sch"), self.sheet()),
            (format!("{name}.kicad_pcb"), filled(&b.pcb(tracks), fills)),
            (format!("{name}.kicad_pro"), pcb::PROJECT.into()),
            ("fp-lib-table".into(), pcb::TABLE.into()),
            ("sym-lib-table".into(), sheet::TABLE.into()),
            (format!("{name}-bom.csv"), b.bom()),
            (format!("{name}-positions.csv"), b.positions(turn)),
        ];
        let library = root(self.r).join("../library/SE.pretty");
        let foot = |p: &Part| {
            (
                library.join(format!("{}.kicad_mod", p.foot)),
                pcb::footprint(p),
            )
        };
        let own = own.into_iter().map(|(file, text)| (self.file(&file), text));
        own.chain(self.parts.iter().map(foot)).collect()
    }
    pub fn tracks(&self) -> Result<Tracks> {
        stored(
            &self.file(&format!("{}.kicad_pcb", self.name())),
            pcb::frame,
        )
    }
    /// The board for the router. The pads on the two planes have their vias already, each as a net of its own.
    pub fn dsn(&self) -> Result<String> {
        let mut parts = self.parts.clone();
        let mut tracks = pair(self.r);
        let joined = planes::join(self, &mut tracks, true)?;
        for p in &mut parts {
            for (i, q) in p.pads.iter_mut().enumerate() {
                if PLANES.contains(&q.net) {
                    let to = joined.iter().find(|[a, _]| a.0 == p.id && a.1 == i);
                    let (part, pad) = to.map_or((&p.id, i), |[_, b]| (&b.0, b.1));
                    q.net = net(alone(q.net, part, pad));
                }
            }
        }
        // Its tracks stay away from the openings and notches.
        let cuts = plan::cuts(self.r, 0.20);
        let notch = |x: &f64| [x - NOTCH - 0.36, x + NOTCH + 0.36, NOTCH_Y - 0.36, REAR];
        let notches: Vec<_> = HOOKS[self.r].iter().map(notch).collect();
        let text = pcb::Board {
            parts: &parts,
            cuts: &cuts,
            keepouts: &notches,
            ..self.plain()
        }
        .dsn(&tracks);
        // No hole of a via in a pad, nor at its edge.
        let mut out = String::new();
        let um = |v: f64| (v * 1000.).round() as i64;
        for (i, (p, q)) in self
            .parts
            .iter()
            .flat_map(|p| p.pads.iter().map(move |q| (p, q)))
            .enumerate()
        {
            if q.drill.is_none() && q.n != "57" {
                let [[a, b], [c, d]] = [0, 1].map(|k| {
                    let (at, half) = (p.at[k] + q.at[k], (q.size[k] / 2. - 0.24).max(0.005));
                    [um(at - half), um(at + half)]
                });
                out += &format!("  (via_keepout v{i} (rect B.Cu {a} {c} {b} {d}))\n");
            }
        }
        let at = text.find("  (via Via) (rule").expect("the rules");
        Ok(format!("{}{out}{}", &text[..at], &text[at..]))
    }
    /// The data lines of the computer and the vias to the planes.
    pub fn fixed(&self) -> Result<Tracks> {
        let mut out = pair(self.r);
        planes::join(self, &mut out, false)?;
        Ok(out)
    }
    /// A track with an end that joins nothing.
    fn loose(&self, t: &Tracks) -> Option<usize> {
        let joined = |i: usize, net: &str, layer: &str, e: P| {
            let pads = self
                .parts
                .iter()
                .flat_map(|p| p.pads.iter().map(move |q| (p, q)));
            let on = |(p, q): (&Part, &Pad)| {
                q.net == net
                    && [0, 1]
                        .iter()
                        .all(|&k| (p.at[k] + q.at[k] - e[k]).abs() <= q.size[k] / 2.)
            };
            let via = |(n, v): &(String, P)| n == net && (v[0] - e[0]).hypot(v[1] - e[1]) < 0.2;
            let wire = |(k, w): (usize, &Wire)| {
                k != i
                    && w.net == net
                    && w.layer == layer
                    && planes::to_line(e, w.from, w.to) < 0.07
            };
            pads.into_iter().any(on)
                || t.vias.iter().any(via)
                || t.wires.iter().enumerate().any(wire)
        };
        let mut all = t.wires.iter().enumerate();
        all.position(|(i, w)| {
            [w.from, w.to]
                .iter()
                .any(|&e| !joined(i, &w.net, &w.layer, e))
        })
    }
    /// What the router has added to them.
    fn routed(&self, folder: &Path) -> Result<Tracks> {
        let mut t = session(&fs::read_to_string(
            folder.join(format!("{}.ses", self.name())),
        )?);
        let fixed = self.fixed()?;
        for net in t
            .wires
            .iter_mut()
            .map(|w| &mut w.net)
            .chain(t.vias.iter_mut().map(|v| &mut v.0))
        {
            net.truncate(net.find('~').unwrap_or(net.len()));
        }
        let near = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.01;
        t.wires.retain(|w| {
            !fixed
                .wires
                .iter()
                .any(|f| near(f.from, w.from) && near(f.to, w.to))
        });
        t.wires.retain(|w| !w.net.starts_with("USB_"));
        t.vias
            .retain(|v| !fixed.vias.iter().any(|f| near(f.1, v.1)));
        // The router may run the same piece twice.
        let mut once: Vec<Wire> = vec![];
        for w in t.wires {
            let twin = |o: &Wire| {
                o.layer == w.layer
                    && ((near(o.from, w.from) && near(o.to, w.to))
                        || (near(o.from, w.to) && near(o.to, w.from)))
            };
            if !once.iter().any(twin) {
                once.push(w);
            }
        }
        t.wires = once;
        t.wires.extend(fixed.wires);
        t.vias.extend(fixed.vias);
        while let Some(i) = self.loose(&t) {
            t.wires.remove(i);
        }
        Ok(t)
    }
}

/// Room of every part on the underside with its pads, and the holes: x from, x to, y from, y to, and whether it is round.
fn rooms(b: &Board) -> Vec<(String, plan::Rect, bool)> {
    let mut out = vec![];
    for p in &b.parts {
        let ([x, y], [w, d, _]) = (p.at, p.body);
        let mut at = [x - w / 2., x + w / 2., y - d / 2., y + d / 2.];
        for q in &p.pads {
            let (u, v) = (x + q.at[0], y + q.at[1]);
            let one = [
                u - q.size[0] / 2.,
                u + q.size[0] / 2.,
                v - q.size[1] / 2.,
                v + q.size[1] / 2.,
            ];
            if q.drill.is_some() || p.id.starts_with(['S', 'J']) {
                out.push((p.id.clone(), one, q.drill.is_some()));
            } else {
                at = [
                    at[0].min(one[0]),
                    at[1].max(one[1]),
                    at[2].min(one[2]),
                    at[3].max(one[3]),
                ];
            }
        }
        if w > 0. {
            out.push((p.id.clone(), at, false));
        }
    }
    for (k, number, ..) in &b.keys {
        let body = plan::socket(k);
        out.extend(
            body[..2]
                .iter()
                .map(|&at| (format!("SW{number}"), at, false)),
        );
    }
    out
}
/// Parts that lie on each other or on a hole.
fn crowded(b: &Board) -> Vec<String> {
    let all = rooms(b);
    let apart = |(a, round): (&plan::Rect, bool), (b, other): (&plan::Rect, bool)| {
        let (x, y, radius) = ((a[0] + a[1]) / 2., (a[2] + a[3]) / 2., (a[1] - a[0]) / 2.);
        match (round, other) {
            (true, true) => {
                (x - (b[0] + b[1]) / 2.).hypot(y - (b[2] + b[3]) / 2.) - radius - (b[1] - b[0]) / 2.
            }
            (true, false) => {
                (b[0] - x)
                    .max(x - b[1])
                    .max(0.)
                    .hypot((b[2] - y).max(y - b[3]).max(0.))
                    - radius
            }
            _ => (a[0] - b[1])
                .max(b[0] - a[1])
                .max(a[2] - b[3])
                .max(b[2] - a[3]),
        }
    };
    let pairs = all
        .iter()
        .enumerate()
        .flat_map(|(i, a)| all[..i].iter().map(move |b| (a, b)));
    let near = pairs.filter(|(a, b)| a.0 != b.0).filter_map(|(a, b)| {
        let (p, q) = if a.2 { (a, b) } else { (b, a) };
        let d = apart((&p.1, p.2), (&q.1, q.2));
        (d < 0.05).then(|| format!("{} on {} by {:.2}", a.0, b.0, -d))
    });
    let mut faults: Vec<_> = near.collect();
    // Keep the iron clear of factory joints and bodies on every side of both lands.
    for (key, number, ..) in &b.keys {
        for [a, b, c, d] in plan::socket(key)[2..].iter().copied() {
            for (name, [x, y, u, v], _) in all.iter().filter(|(id, _, _)| !id.starts_with("SW")) {
                let gap = (a - y).max(x - b).max(0.).hypot((c - v).max(u - d).max(0.));
                if gap < 1. {
                    faults.push(format!("SW{number} to {name}: {gap:.3} mm"));
                }
            }
        }
    }
    faults
}

/// Name of a pad on a plane for the router.
pub fn alone(net: &str, part: &str, pad: usize) -> String {
    format!("{net}~{part}~{pad}")
}

/// Turn at JLCPCB, seen from below, by the pins of its library.
fn turn(p: &Part) -> i32 {
    let zero: &[(&str, f64, f64)] = match p.foot {
        "SOD123" | "SOD123_90" | "SOD123_270" => &[("1", -1.635, 0.), ("2", 1.635, 0.)],
        _ => {
            return match p.id.as_str() {
                "U5" if p.foot == "SOT23-6_90" => 0,
                "U1" => 90,
                "U2" if p.foot == "USON8_180" => 90,
                "U3" | "U5" | "U6" | "U7" | "U9" => 270,
                "U4" | "U8" | "Q1" => 180,
                _ if p.foot == "HRO16" => 180,
                _ if p.foot.starts_with("PJ3585") => 270,
                _ => 0,
            };
        }
    };
    let (turn, far) = jlc::nearest(zero, |n| {
        let at = p.pads.iter().find(|q| q.n == n).expect("a pad").at;
        [-at[0], at[1]]
    });
    assert!(far < 0.6, "{}: a pin {far:.2} from its pad", p.id);
    turn as i32
}

/// What KiCad has filled into the planes of a stored board, by layer.
fn fills(text: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<_, String> = BTreeMap::new();
    for (i, _) in text.match_indices("(filled_polygon") {
        let part = expression(&text[i..], "(filled_polygon").expect("an area");
        let layer = part.split('"').nth(1).expect("its layer");
        let words: Vec<_> = part.split_whitespace().collect();
        *out.entry(layer.to_owned()).or_default() += &format!("\n    {}", words.join(" "));
    }
    out
}
/// The board file with this copper in its planes.
fn filled(text: &str, fills: &BTreeMap<String, String>) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let layer = fills.keys().find(|l| {
            line.starts_with("  (zone (net") && line.contains(&format!("(layer \"{l}\")"))
        });
        match layer {
            Some(l) => {
                out += &format!(
                    "{}{})\n",
                    line.strip_suffix(')').expect("its end"),
                    fills[l]
                )
            }
            None => out += &format!("{line}\n"),
        }
    }
    out
}

/// Writes the boards: with the tracks they have, or those of the router from `<side>.ses` in a folder.
pub fn write(r: usize, ses: Option<&Path>) -> Result<()> {
    let b = Board::new(r)?;
    let tracks = match ses {
        Some(folder) => b.routed(folder)?,
        None => b.tracks().or_else(|_| b.fixed())?,
    };
    let write = |fills: &BTreeMap<String, String>| -> Result<()> {
        for (path, text) in b.files(&tracks, fills) {
            fs::create_dir_all(path.parent().expect("a folder"))?;
            fs::write(path, text)?;
        }
        Ok(())
    };
    write(&BTreeMap::new())?;
    // KiCad fills the planes, then the files are written once more with them.
    let file = b.file(&format!("{}.kicad_pcb", b.name()));
    let report = tempfile::NamedTempFile::new()?;
    kicad(
        &["pcb", "drc", "--refill-zones", "--save-board"],
        &file,
        report.path(),
    )?;
    write(&fills(&fs::read_to_string(&file)?))?;
    println!(
        "{}: {} parts, {} track pieces, {} vias",
        b.name(),
        b.parts.len(),
        tracks.wires.len(),
        tracks.vias.len()
    );
    Ok(())
}

/// The files are current, KiCad finds nothing, and the net list of the drawing has every pad of the board.
pub fn check(r: usize) -> Result<()> {
    let b = Board::new(r)?;
    let name = b.name();
    let crowded = crowded(&b);
    ensure!(crowded.is_empty(), "{name}: {crowded:?}");
    let [pcb, sch] = ["pcb", "sch"].map(|end| b.file(&format!("{name}.kicad_{end}")));
    let tracks = b.tracks()?;
    for (path, text) in b.files(&tracks, &fills(&fs::read_to_string(&pcb)?)) {
        let same = fs::read_to_string(&path).is_ok_and(|old| old == text);
        ensure!(same, "{} is not current", path.display());
    }
    let dir = tempfile::tempdir()?;
    let out = |file: &str| dir.path().join(file);
    kicad(
        &["sch", "erc", "--severity-all", "--exit-code-violations"],
        &sch,
        &out("erc"),
    )?;
    let rules = [
        "pcb",
        "drc",
        "--severity-all",
        "--all-track-errors",
        "--schematic-parity",
        "--exit-code-violations",
    ];
    kicad(&rules, &pcb, &out("drc"))?;
    kicad(
        &["sch", "export", "netlist", "--format", "kicadxml"],
        &sch,
        &out("net"),
    )?;
    let text = fs::read_to_string(out("net"))?;
    let doc = roxmltree::Document::parse(&text)?;
    let nets = doc.descendants().filter(|n| n.has_tag_name("net"));
    let drawn: BTreeSet<String> = nets
        .flat_map(|n| {
            let net = n
                .attribute("name")
                .unwrap_or_default()
                .trim_start_matches('/');
            let nodes = n.children().filter(|q| q.has_tag_name("node"));
            let pins = nodes.map(move |q| {
                let of = |key| q.attribute(key).unwrap_or_default();
                format!("{}.{} {net}", of("ref"), of("pin"))
            });
            pins.filter(|_| !net.starts_with("unconnected-"))
                .collect::<Vec<_>>()
        })
        .collect();
    let pads = b.parts.iter().flat_map(|p| {
        let pads = p.pads.iter().filter(|q| !q.net.is_empty());
        pads.map(|q| format!("{}.{} {}", p.id, q.n, q.net))
    });
    let pads: BTreeSet<String> = pads.collect();
    ensure!(
        drawn == pads,
        "drawing and board differ: {:?}",
        drawn.symmetric_difference(&pads)
    );
    // Both data lines stay on the underside, including the stubs at the processor.
    let host = |net: &str| matches!(net, "USB_M" | "USB_P" | "DM" | "DP");
    let under = tracks
        .wires
        .iter()
        .filter(|w| host(&w.net))
        .all(|w| w.layer == "B.Cu");
    ensure!(
        under && !tracks.vias.iter().any(|v| host(&v.0)),
        "{name}: a data line leaves the underside"
    );
    println!(
        "{name}: files, ERC, DRC, parity and {} connections OK",
        pads.len()
    );
    Ok(())
}
