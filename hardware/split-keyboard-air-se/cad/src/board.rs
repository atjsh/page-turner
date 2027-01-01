//! The small boards. The board of a half lies in the base with its parts on top. Its files show it turned over, as the
//! land patterns of the line are for the underside: x runs from the outer end to the inner one on the right half, y to
//! the rear.
use crate::{
    pcb,
    places::*,
    plan, planes, se, sheet,
    tracks::{edges, pair},
    wires::NETS,
};
use anyhow::Result;
use keyboard_pro::board::{
    router::{Tracks, Wire, session, stored},
    text::expression,
};
use pcb_check::kicad;
use se::{Pad, Part};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Mouth of the round jack on the board.
const MOUTH: f64 = 32.;
/// x of the board for a distance from the inner end of the case.
pub fn across(r: usize, inner: f64) -> f64 {
    if r == 0 { inner } else { 60. - inner }
}
/// A point of the floor frame on the board.
pub fn place(r: usize, [x, y]: P) -> P {
    [across(r, inward(r, x)), y - mouth() + MOUTH]
}

/// Middle of the processor. It stands half round with its group, so that the pins of the keys face their holes.
pub const CPU: [P; 2] = [[33.6, 8.4], [17.0, 9.3]];
/// Small parts beside the processor whose first pad goes to it.
const TURNED: [&str; 9] = ["R4", "R5", "C8", "C10", "C11", "C12", "C13", "C14", "C17"];
/// Parts beside the processor that stand elsewhere than in the plan of the line, from its middle.
const BESIDE: [(&str, P); 5] = [
    ("U2", [9.6, -2.3]),
    ("R2", [10.8, -4.65]),
    ("C10", [5.2, -0.05]),
    ("C17", [4.7, -3.6]),
    ("C8", [4.7, -4.4]),
];
/// Protection of the computer port, half round, on the way of its two lines.
pub const GUARD: P = [36.6, 11.0];
/// Places of all others, and their turn in degrees, counterclockwise as drawn.
pub const PLACES: [&[(&str, P, i32)]; 2] = [
    // left
    &[
        ("U3", [5.1, 13.7], 0),
        ("C3", [38.7, 9.6], 0),
        ("C4", [34.6, 13.4], 0),
        ("C15", [7.4, 14.9], 270),
        ("C16", [5.1, 11.4], 0),
        ("TP1", [23.8, 6.3], 0),
        ("TP2", [25.3, 7.0], 0),
        ("TP3", [40.7, 7.0], 0),
        ("TP4", [42.1, 5.9], 0),
        ("TP5", [40.7, 5.2], 0),
        ("TP6", [23.9, 7.7], 0),
        ("U4", [22.8, 14.8], 0),
        ("U8", [20.4, 8.0], 180),
        ("R8", [16.1, 23.8], 0),
        ("R9", [14.0, 12.6], 0),
        ("R10", [36.9, 13.3], 0),
        ("C18", [23.3, 16.8], 0),
        ("C23", [21.0, 6.2], 0),
        ("R11", [20.6, 12.0], 90),
        ("U6", [17.5, 11.6], 0),
        ("D91", [21.8, 20.1], 90),
        ("D92", [16.3, 8.8], 180),
        ("R24", [7.8, 16.4], 180),
        ("R25", [13.8, 24.1], 180),
        ("D93", [10.0, 15.4], 270),
        ("R6", [9.5, 10.8], 0),
        ("R7", [7.3, 10.8], 180),
        ("R22", [11.5, 11.9], 270),
        ("D94", [8.8, 12.7], 180),
        ("R26", [23.4, 9.0], 0),
    ],
    // right
    &[
        ("U3", [51.5, 9.9], 180),
        ("C3", [9.4, 8.1], 0),
        ("C4", [9.9, 6.4], 90),
        ("C15", [50.8, 7.7], 180),
        ("C16", [53.8, 9.3], 270),
        ("TP1", [6.8, 7.2], 0),
        ("TP2", [6.4, 5.5], 0),
        ("TP3", [21.8, 5.1], 0),
        ("TP4", [23.2, 5.0], 0),
        ("TP5", [24.6, 5.4], 0),
        ("TP6", [7.0, 8.7], 0),
        ("R22", [43.3, 11.0], 180),
        ("U7", [43.4, 20.9], 0),
        ("R6", [44.9, 23.7], 270),
        ("R7", [43.9, 23.7], 270),
        ("U4", [29.1, 9.6], 180),
        ("U8", [37.2, 8.0], 0),
        ("R8", [44.6, 15.2], 270),
        ("R9", [42.4, 17.6], 270),
        ("R10", [28.3, 7.8], 180),
        ("C18", [31.3, 9.3], 90),
        ("C23", [38.1, 6.0], 0),
        ("R11", [26.4, 10.1], 180),
        ("U6", [41.0, 7.9], 180),
        ("D91", [46.2, 6.6], 180),
        ("D92", [42.4, 14.2], 270),
        ("U9", [47.8, 10.4], 0),
        ("Q1", [52.1, 13.5], 270),
        ("R23", [54.8, 15.5], 90),
        ("D90", [32.7, 15.3], 90),
        ("R12", [44.5, 17.7], 270),
        ("R13", [43.4, 17.6], 270),
        ("R14", [30.1, 6.3], 90),
        ("R15", [35.0, 6.8], 90),
        ("R16", [29.1, 5.3], 90),
        ("R17", [32.3, 6.3], 270),
        ("C19", [28.0, 6.2], 270),
        ("C20", [33.5, 6.4], 270),
        ("R18", [32.6, 10.9], 270),
        ("R19", [45.5, 9.9], 90),
        ("R20", [48.7, 12.6], 0),
        ("C21", [47.5, 8.2], 180),
        ("C22", [46.6, 12.6], 0),
        ("R21", [54.9, 10.6], 270),
        ("R26", [6.7, 9.9], 0),
    ],
];
/// Those beside the processor.
pub fn cluster(id: &str) -> bool {
    let number = |c: char| id.strip_prefix(c).and_then(|n| n.parse::<u32>().ok());
    matches!(id, "U1" | "U2" | "Y1" | "R1" | "R2" | "R3" | "R4" | "R5")
        || number('C').is_some_and(|n| n <= 17 && ![3, 4, 15, 16].contains(&n))
}

/// Turns a part by quarters. A resistor or capacitor turned half round is the same with its nets swapped.
pub fn quarters(p: &mut Part, degrees: i32) {
    let even = p.id.starts_with(['R', 'C']);
    if even && degrees >= 180 {
        swap(p);
    }
    let degrees = if even { degrees % 180 } else { degrees };
    if degrees == 0 {
        return;
    }
    for _ in 0..degrees / 90 {
        p.body.swap(0, 1);
        for q in &mut p.pads {
            q.at = [-q.at[1], q.at[0]];
            q.size.swap(0, 1);
        }
    }
    p.foot = format!("{}_{degrees}", p.foot).leak();
}
/// Swaps the two ends of a part with two pads.
pub fn swap(p: &mut Part) {
    let first = p.pads[0].net;
    p.pads[0].net = p.pads[1].net;
    p.pads[1].net = first;
}

/// Everything on the board of a half.
pub fn electronics(r: usize) -> Vec<Part> {
    all(r, PLACES[r])
}
fn all(r: usize, places: &[(&str, P, i32)]) -> Vec<Part> {
    let link = [across(r, 7.70), MOUTH];
    let port = [across(r, PORT), MOUTH - SET_BACK];
    let right = se::parts(CPU[r], port, Some(link));
    let of = |id: &str| right.iter().find(|p| p.id == id).expect("a part").clone();
    let mut all = match r {
        0 => se::parts(CPU[r], link, None),
        _ => right.clone(),
    };
    let named = |mut p: Part, id: &str, nets: &[&'static str]| {
        p.id = id.into();
        for (q, net) in p.pads.iter_mut().zip(nets) {
            q.net = net;
        }
        p
    };
    if r == 0 {
        // The port for the firmware, turned to the front, feeds the board through a resistor and a diode.
        let chip = all
            .iter_mut()
            .find(|p| p.id == "U1")
            .expect("the processor");
        for (n, net) in [("46", "DM"), ("47", "DP")] {
            chip.pads.iter_mut().find(|q| q.n == n).expect("a pad").net = net;
        }
        let mut usb = named(of("J1"), "J2", &[]);
        usb.foot = "HRO16_180";
        let front = MOUTH - FRONT - TONGUE - PROUD;
        usb.at = [across(r, SERVICE), front + 3.65];
        for q in &mut usb.pads {
            q.at = q.at.map(|v| -v);
        }
        let diode = all.iter().find(|p| p.id == "D93").expect("a diode").clone();
        all.extend([of("R4"), of("R5"), of("R6"), of("R7"), usb]);
        all.push(named(of("R22"), "R22", &["VBUS1", "SERVICE"]));
        all.push(named(diode, "D94", &["5V", "SERVICE"]));
    }
    // Two pads side by side start the processor without its memory: for new firmware.
    all.push(named(of("R1"), "R26", &["BOOT", "CS"]));
    for p in &mut all {
        if p.id == "TP6" {
            p.pads[0].net = "BOOT";
        }
        if TURNED.contains(&p.id.as_str()) {
            swap(p);
        }
        if let Some((_, [x, y])) = BESIDE.iter().find(|(id, _)| *id == p.id) {
            p.at = [CPU[r][0] + x, CPU[r][1] + y];
        }
        if cluster(&p.id) {
            p.at = [0, 1].map(|k| 2. * CPU[r][k] - p.at[k]);
            quarters(p, 180);
        }
        // Room for the lines of the computer along the front.
        p.at[1] += match (r, p.id.as_str()) {
            (_, "C6" | "C7") => 0.25,
            (_, "C14") => 0.1,
            (0, "C13") => 0.23,
            (1, "C13") => 0.15,
            // The lines of the keys pass above the crystal.
            (1, "Y1" | "C1" | "C2") => -2.6,
            (0, "C11") => 0.35,
            (1, "C11") => 0.2,
            _ => 0.,
        };
        if (r, p.id.as_str()) == (1, "U5") {
            p.at = GUARD;
            quarters(p, 180);
        }
        if let Some((_, at, turned)) = places.iter().find(|(id, ..)| *id == p.id) {
            p.at = *at;
            quarters(p, *turned);
        }
    }
    let holes: Vec<P> = plan::holes(r).into_iter().map(|p| place(r, p)).collect();
    let at = [0, 1].map(|k| (holes[0][k] + holes[11][k]) / 2.);
    let pads = std::array::from_fn(|i| [holes[i][0] - at[0], holes[i][1] - at[1]]);
    let nets = NETS[r].map(|n| if (r, n) == (0, "S5") { "" } else { n });
    all.push(se::wires(["Wires_left", "Wires_right"][r], at, nets, pads));
    all
}

/// Names beside the holes and pads that are used by hand: text, middle, whether on the side of the parts.
pub fn names(parts: &[Part]) -> Vec<(String, P, bool)> {
    let of = |id: &str| parts.iter().find(|p| p.id == id).expect("a part");
    let mut out = vec![];
    let j = of("J3");
    for q in &j.pads {
        // Between the two columns.
        let side = -q.at[0].signum() * 1.85;
        let text = if q.net.is_empty() { "-" } else { q.net };
        let at = [j.at[0] + q.at[0] + side, j.at[1] + q.at[1]];
        for top in [true, false] {
            out.push((text.to_owned(), at, top));
        }
    }
    out
}

/// Nets with a plane.
pub const PLANES: [&str; 2] = ["3V3", "GND"];

/// Board of a half.
pub struct Board {
    pub r: usize,
    pub parts: Vec<Part>,
    pub edge: Vec<P>,
    pub cuts: Vec<Vec<P>>,
}

impl Board {
    pub fn new(r: usize) -> Self {
        let (edge, cuts) = edges(r, 0.);
        Self {
            r,
            parts: electronics(r),
            edge,
            cuts,
        }
    }
    pub fn name(&self) -> &'static str {
        side(self.r)
    }
    pub fn file(&self, name: &str) -> PathBuf {
        root().join("pcb").join(self.name()).join(name)
    }
    fn plain(&self) -> pcb::Board<'_> {
        pcb::Board {
            name: self.name(),
            edge: &self.edge,
            cuts: &self.cuts,
            parts: &self.parts,
            keepouts: &[],
            names: names(&self.parts),
        }
    }
    fn sheet(&self) -> String {
        let title = [
            "Split Keyboard Air SE, left half",
            "Split Keyboard Air SE, right half",
        ][self.r];
        sheet::schematic(self.name(), title, pcb::LIB, &self.parts, &[])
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
        let library = root().join("../library/SE.pretty");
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
        let mut tracks = pair(self.r, &self.parts);
        let joined = planes::join(self, &mut tracks, true)?;
        for p in &mut parts {
            for (i, q) in p.pads.iter_mut().enumerate() {
                if PLANES.contains(&q.net) {
                    let to = joined.iter().find(|[a, _]| a.0 == p.id && a.1 == i);
                    let (part, pad) = to.map_or((&p.id, i), |[_, b]| (&b.0, b.1));
                    q.net = alone(q.net, part, pad).leak();
                }
            }
        }
        // The router keeps its usual distance from the edges, and the factory needs more.
        let (edge, cuts) = edges(self.r, 0.17);
        let text = pcb::Board {
            parts: &parts,
            edge: &edge,
            cuts: &cuts,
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
        let mut out = pair(self.r, &self.parts);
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
        if self.r == 1 {
            t.wires.retain(|w| !w.net.starts_with("USB_"));
        }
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
        // A prepared via that the router did not need.
        let front: Vec<&Wire> = t.wires.iter().filter(|w| w.layer == "F.Cu").collect();
        t.vias.retain(|(net, v)| {
            let on = |w: &&Wire| w.net == *net && planes::to_line(*v, w.from, w.to) < 0.2;
            PLANES.contains(&net.as_str()) || front.iter().any(on)
        });
        while let Some(i) = self.loose(&t) {
            t.wires.remove(i);
        }
        Ok(t)
    }
}

/// Name of a pad on a plane for the router.
pub fn alone(net: &str, part: &str, pad: usize) -> String {
    format!("{net}~{part}~{pad}")
}

/// Turn at JLCPCB, seen from below.
fn turn(p: &Part) -> i32 {
    let (kind, turned) = match p.foot.rsplit_once('_') {
        Some((kind, end @ ("90" | "180" | "270"))) => (kind, end.parse().expect("degrees")),
        _ => (p.foot, 0),
    };
    let base = match (kind, p.id.as_str()) {
        ("PJ3585", _) | ("USON8" | "SOT23-5" | "SOT23-6", _) => 270,
        ("HRO16" | "SC70-5" | "SOT23", _) => 180,
        (_, "U1") => 90,
        _ => 0,
    };
    (base - turned + 360) % 360
}

/// What KiCad has filled into the planes of a stored board, by layer.
pub fn fills(text: &str) -> BTreeMap<String, String> {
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
    let b = Board::new(r);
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
