//! Which part stands where on a board of the 120 line, with its nets. Key frame: x from the left, y from the front.
//! The circuit is that of the Pro line, with contact fields in the place of the switches.
pub mod check;
pub mod foot;
mod models;
pub mod names;
pub mod pcb;
mod planes;
pub mod router;
pub mod wired;
use crate::{Design, P, Pass, Wired, Wireless};
use anyhow::{Context, Result};
use cad::{C, M, Shape, prism, rect, rod};
use foot::{Foot, field, socket};
use keyboard::keys;
use keyboard_pro::board::{
    circuit, jlc,
    pcb::table,
    router::{Tracks, stored},
    sch,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// The board lies this far inside the outline of the keys, and ends here at the rear.
pub const EDGE: f64 = 3.0;
pub const REAR: f64 = 92.25;
/// End of the notches over the cells.
const NOTCH: f64 = 23.5;
/// Middle of the XIAO, of the power switch and of the pads for the wires of a cell.
pub(crate) const MODULE: f64 = 82.40;
const SWITCH: f64 = REAR - 2.15;
const WIRES: f64 = 18.6;
/// Rows of the supply.
const LOW: f64 = 72.9;
const HIGH: f64 = 76.3;
const MID: f64 = 74.6;
/// Radius of the post of the case under a dome.
pub const POST: f64 = 3.5;

pub struct Part {
    pub id: String,
    pub value: String,
    pub foot: Foot,
    pub at: P,
    /// Place of its printed name, if it has one.
    pub label: Option<P>,
    pub nets: BTreeMap<&'static str, String>,
    /// Bought part number.
    pub mpn: &'static str,
    /// Number at LCSC of the parts that JLCPCB places; empty for those fitted by hand.
    pub lcsc: &'static str,
}
impl Part {
    /// Its name in front of it instead of behind it, or beside it.
    fn below(&mut self) {
        self.label = self.label.map(|[x, y]| [x, -y]);
    }
    fn beside(&mut self, x: f64) {
        self.label = Some([x, 0.]);
    }
    /// The contact field of a key.
    pub fn dome(&self) -> bool {
        self.foot.field.is_some()
    }
    pub fn place(&self, p: P) -> P {
        [self.at[0] + p[0], self.at[1] + p[1]]
    }
    /// Body under the board: x, x, y, y.
    pub fn body(&self) -> Option<[f64; 4]> {
        let ([a, b, c, d], _) = self.foot.body?;
        let [x, y] = self.at;
        Some([x + a, x + b, y + c, y + d])
    }
}

pub struct Key {
    pub id: String,
    pub at: P,
    /// Number of its switch and diode, as on the boards of Air.
    pub number: usize,
    pub row: usize,
    pub col: usize,
}

pub struct Board<'a> {
    pub design: &'a Design,
    /// Against the clock from the left front corner. All sides lie along x or y.
    pub edge: Vec<P>,
    pub parts: Vec<Part>,
    pub keys: Vec<Key>,
    /// x, x, y, y: no copper at the antenna of a XIAO, and none on the underside below it.
    pub module: Option<[[f64; 4]; 2]>,
}

/// Symbols, footprints and models lie beside those of the other products.
fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../library")
}

fn outline(design: &Design) -> Vec<P> {
    let (l, r) = (EDGE, design.width() - EDGE);
    let mut p = vec![];
    let cut = |x: f64| {
        design
            .cells()
            .iter()
            .find(|c| c.cut[0] <= x && x <= c.cut[1])
    };
    match cut(l) {
        Some(c) => p.extend([[l, NOTCH], [c.cut[1], NOTCH], [c.cut[1], EDGE]]),
        None => p.push([l, EDGE]),
    }
    for [a, b] in design.cells().iter().map(|c| c.cut) {
        if a > l && b < r {
            p.extend([[a, EDGE], [a, NOTCH], [b, NOTCH], [b, EDGE]]);
        }
    }
    match cut(r) {
        Some(c) => p.extend([[c.cut[0], EDGE], [c.cut[0], NOTCH], [r, NOTCH]]),
        None => p.push([r, EDGE]),
    }
    p.push([r, REAR]);
    let outlet = design.wireless().and_then(|w| w.outlet);
    let computer = design.wired().and_then(|w| w.computer);
    let wide = [-foot::jack::TONGUE, foot::jack::TONGUE, foot::jack::END];
    let outlet = outlet.map(|x| (x, [-socket::TONGUE, socket::TONGUE, socket::EDGE]));
    // Against the clock, so from the right along the rear edge.
    for (x, [a, b, y]) in outlet.into_iter().chain(computer.map(|x| (x, wide))) {
        let (a, b) = (x + a, x + b);
        p.extend([[b, REAR], [b, y], [a, y], [a, REAR]]);
    }
    p.push([l, REAR]);
    p
}

/// Middle of the diode of a key in the strip between two rows, never under a dome, and whether its field has pad 2 to
/// the rear.
fn diode(design: &Design, k: &Key) -> (P, bool) {
    if let Some((_, at)) = design.diodes.iter().find(|d| d.0 == k.id) {
        return (*at, false);
    }
    let (y, rear) = match k.id.as_bytes()[1] {
        b'0' => (79.9, false),
        b'1' => (60.6, false),
        b'2' => (54.0, true),
        b'3' => (41.6, true),
        _ => (36.8, true),
    };
    ([k.at[0], y], rear)
}

struct Parts(Vec<Part>);
impl Parts {
    fn add(
        &mut self,
        id: &str,
        value: &str,
        foot: Foot,
        at: P,
        nets: &[(&'static str, &str)],
        mpn: &'static str,
    ) -> &mut Part {
        let nets = nets.iter().map(|(p, n)| (*p, (*n).to_owned())).collect();
        self.put(id, value, foot, at, nets, mpn)
    }
    fn put(
        &mut self,
        id: &str,
        value: &str,
        foot: Foot,
        at: P,
        nets: BTreeMap<&'static str, String>,
        mpn: &'static str,
    ) -> &mut Part {
        let (mpn, lcsc) = circuit::placed(value).unwrap_or((mpn, ""));
        let (id, value) = (id.to_owned(), value.to_owned());
        let label = (!foot.pads.is_empty()).then_some(foot.label);
        self.0.push(Part {
            id,
            value,
            foot,
            at,
            label,
            nets,
            mpn,
            lcsc,
        });
        self.0.last_mut().expect("a part")
    }
    /// A part of the circuit that all keyboards have. Only the holders of the cells are fitted by hand.
    fn known(&mut self, id: &str, foot: Foot, at: P) -> Result<&mut Part> {
        let (value, nets) = circuit::part(id)?;
        Ok(self.add(id, value, foot, at, nets, "BS-08-B2AA016"))
    }
}

/// The XIAO with its supply from two cells, and the USB socket for the other half.
fn wireless(parts: &mut Parts, design: &Wireless) -> Result<()> {
    let (value, mpn) = circuit::XIAO;
    let nets = circuit::xiao(design.pins);
    let at = [design.module, MODULE];
    parts.add(
        "A1",
        value,
        foot::xiao(design.symbol, design.pins),
        at,
        &nets,
        mpn,
    );
    parts.known("SW1", foot::slide(), [design.switch, SWITCH])?;

    // The supply in one block between the two rear rows.
    let x = design.supply;
    let d1 = parts.known("D1", foot::diode(), [x, HIGH])?;
    d1.beside(-3.5);
    parts.known("D2", foot::diode(), [x, LOW])?.below();
    parts.known("R4", foot::r0805(), [x + 4.3, MID])?;
    parts.known("C1", foot::c1206(), [x + 8.6, HIGH])?;
    let c3 = parts.known("C3", foot::c1206(), [x + 8.6, LOW])?;
    c3.below();
    parts.known("Q1", foot::mosfet(), [x + 14.6, MID])?;
    let r1 = parts.known("R1", foot::r0805(), [x + 19.6, HIGH])?;
    r1.beside(2.9);
    let c2 = parts.known("C2", foot::c0805(), [x + 19.6, LOW])?;
    c2.below();
    if let Some(x) = design.outlet {
        parts.known("K1", foot::relay(), [x + 20.15, MID])?;
        parts.known("F1", foot::fuse(), [x + 30.65, HIGH])?;
        parts.known("R3", foot::r0805(), [x + 36.15, HIGH])?;
        let r2 = parts.known("R2", foot::r0805(), [x + 36.15, LOW])?;
        r2.below();
        parts.known("D21", foot::diode(), [x + 42.15, HIGH])?;
        let d22 = parts.known("D22", foot::diode(), [x + 42.15, LOW])?;
        d22.below();
        let (at, nets) = ([x, socket::place()], circuit::part("USB")?.1);
        parts.add("A3", socket::VALUE, foot::socket(), at, nets, "");
    }
    for (c, id) in design.cells.iter().zip(["BT1", "BT2"]) {
        // The names stand away from the opening over the cell.
        let right = c.wires < c.cut[0];
        parts.known(id, foot::cell_wires(right), [c.wires, WIRES])?;
    }
    Ok(())
}

impl<'a> Board<'a> {
    pub fn read(design: &'a Design) -> Result<Self> {
        Self::new(design, &design.keys()?)
    }
    /// `all` are the keys of this board and its blank blocks.
    pub fn new(design: &'a Design, all: &[keys::Key]) -> Result<Self> {
        let matrix = key_table::read(Path::new(design.table))?;
        let module = design.wireless().map(|w| {
            let (x, front) = (w.module, MODULE - 11.78);
            [
                [x - 5.5, x + 5.5, front, front + 5.5],
                [x - 5.3, x + 5.3, front, MODULE + 10.52],
            ]
        });
        let mut b = Self {
            design,
            edge: outline(design),
            parts: vec![],
            keys: vec![],
            module,
        };
        for k in all.iter().filter(|k| !k.cover()) {
            let cell = matrix.iter().find(|m| m.id == k.id);
            let cell = cell.with_context(|| format!("no matrix place of {}", k.id))?;
            b.keys.push(Key {
                id: k.id.clone(),
                at: design.dome(k),
                number: 101 + cell.position.parse::<usize>()?,
                row: cell.matrix_row.parse()?,
                col: cell.matrix_col.parse::<usize>()? - design.column,
            });
        }
        let names = all.iter().filter(|k| !k.cover()).map(|k| &k.name[..]);
        b.parts = b.place(names)?;
        Ok(b)
    }

    /// The field of a key: a lead of full length needs board round its end, room for a track and no antenna. Over the
    /// XIAO no via may come through.
    fn field(&self, k: &Key, rear: bool) -> Foot {
        let ([x, y], [a, b, c, d]) = (k.at, self.module.map_or([0.; 4], |m| m[0]));
        let wireless = self.design.wireless();
        let over = wireless.is_some_and(|w| (x - w.module).abs() < 9.5);
        let bad = |p: P, s: f64| {
            let copper = a < p[0] + 0.4 && p[0] - 0.4 < b && c < p[1] + 0.4 && p[1] - 0.4 < d;
            copper || !self.inside([p[0], p[1] + s * 1.5])
        };
        let short = [1., -1.].map(|s| {
            let clear = over && y + s * field::LEAD_SHORT > 72.;
            let end = |d| [x + d, y + s * field::LEAD];
            !clear && [-0.5, 0., 0.5].iter().any(|&d| bad(end(d), s))
        });
        let xiao = wireless.is_some_and(|w| w.outlet.is_some()) && over && y > 80.;
        let antenna = wireless.is_some() && short[0] && bad([x, y + field::LEAD_SHORT], 1.);
        foot::field(rear, short, xiao, antenna)
    }

    fn place<'k>(&self, names: impl Iterator<Item = &'k str>) -> Result<Vec<Part>> {
        let (design, mut parts) = (self.design, Parts(vec![]));
        for (k, name) in self.keys.iter().zip(names) {
            let (at, rear) = diode(design, k);
            let nets = |one: String| BTreeMap::from([("1", one), ("2", format!("K_{}", k.id))]);
            let (row, col) = (nets(format!("S{}", k.row)), nets(format!("C{}", k.col)));
            let id = format!("D{}", k.number);
            // These have no printed name, only their line.
            parts.put(&id, "BAT54W", foot::diode(), at, row, "").label = None;
            let foot = self.field(k, rear);
            parts.put(&format!("SW{}", k.number), name, foot, k.at, col, "");
        }
        if let Some(w) = design.wireless() {
            wireless(&mut parts, w)?;
        }
        if let Some(w) = design.wired() {
            parts.0.extend(wired::parts(w));
        }
        for (i, at) in design.tooling.iter().enumerate() {
            let id = format!("TH{}", i + 1);
            parts.add(&id, "Tooling hole", foot::tooling(), *at, &[], "");
        }
        // The board of a wired keyboard has screws over its whole width. Case and board do not grow alike, so the holes
        // far from the one that places the board are wider.
        let round = design.screws.iter().find(|(_, pass)| *pass == Pass::Round);
        for (i, (at, pass)) in design.screws.iter().enumerate() {
            let id = format!("H{}", i + 1);
            let far = round.is_some_and(|(r, _)| (r[0] - at[0]).abs() > foot::FAR);
            let foot = foot::screw(*pass, far && design.wired().is_some());
            parts.add(&id, "M1.6", foot, *at, &[], "");
        }
        Ok(parts.0)
    }

    pub fn inside(&self, p: P) -> bool {
        let k = self.edge.len();
        let sides = (0..k).map(|i| (self.edge[i], self.edge[(i + 1) % k]));
        let crossed = sides.filter(|(a, b)| {
            (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        });
        crossed.count() % 2 == 1
    }

    /// The bare board between two heights.
    pub fn solid(&self, low: f64, top: f64) -> M {
        let mut q = prism(
            &C::from_polygons(std::slice::from_ref(&self.edge)),
            low,
            top,
        );
        for p in &self.parts {
            // The joints of a socket fill its slots.
            for &(_, at, long) in &p.foot.legs {
                let ([x, y], [w, h]) = (p.place(at), socket::ring(long));
                q.cut(&prism(&rect(w, h, x, y, 0.), low - 1., top + 1.));
            }
            for s in &p.foot.slots {
                let ([x, y], [w, h]) = (p.place(s.at), s.size);
                q.cut(&prism(&rect(w, h, x, y, 0.), low - 1., top + 1.));
            }
            for &[x, y, w, h] in &p.foot.holes {
                let [x, y] = p.place([x, y]);
                q.cut(&if w == h {
                    rod(x, y, w, low - 1., top + 1.)
                } else {
                    prism(&rect(w, h, x, y, h / 2. - 1e-3), low - 1., top + 1.)
                });
            }
        }
        q
    }

    /// The KiCad files with these tracks, the list of the parts and their positions, and what the board uses of
    /// hardware/library.
    pub fn files(&self, tracks: &Tracks) -> Result<Vec<(PathBuf, String)>> {
        let name = self.design.name;
        let stored = self.design.file(&format!("{name}.kicad_pcb"));
        let fills = fs::read_to_string(stored).map_or(BTreeMap::new(), |s| pcb::fills(&s));
        let placed = || self.parts.iter().filter(|p| !p.lcsc.is_empty());
        let list = placed().map(|p| [&p.id[..], p.mpn, &p.foot.name, p.lcsc]);
        let feet = table("fp_lib_table", "120", "120.pretty");
        let symbols = table("sym_lib_table", "Pro", "Pro.kicad_sym");
        let (feet, symbols) = match self.design.wired() {
            // Two libraries in one table.
            Some(_) => {
                let more = wired::land::TABLE.split_once("(version 7)");
                let more = more.context("a library table")?.1.trim_start();
                let feet = feet.trim_end().trim_end_matches(')').trim_end();
                (format!("{feet}\n  {more}"), wired::sheet::TABLE.to_owned())
            }
            None => (feet, symbols),
        };
        let own = [
            (format!("{name}.kicad_sch"), self.sheet()?),
            (format!("{name}.kicad_pcb"), pcb::pcb(self, tracks, &fills)),
            (format!("{name}.kicad_pro"), pcb::project(self)),
            ("fp-lib-table".into(), feet),
            ("sym-lib-table".into(), symbols),
            (format!("{name}-bom.csv"), jlc::list(list)),
            (format!("{name}-positions.csv"), pcb::positions(placed())),
        ];
        let own = own.map(|(file, text)| (self.design.file(&file), text));
        let core = self.design.wired().map(wired::bought).unwrap_or_default();
        let core = core.iter().map(|p| {
            let path = library().join(format!("SE.pretty/{}.kicad_mod", p.foot));
            (path, wired::land::footprint(p))
        });
        let core = BTreeMap::from_iter(core);
        let feet = self.parts.iter().filter(|p| p.foot.library.is_empty());
        let feet = feet.map(|p| (&p.foot.name, &p.foot));
        let feet = BTreeMap::from_iter(feet).into_iter().map(|(name, f)| {
            let path = library().join(format!("120.pretty/{name}.kicad_mod"));
            (path, pcb::footprint(f, None, ""))
        });
        let models = models::models().into_iter().map(|(name, text)| {
            let path = library().join(format!("models/{name}.wrl"));
            (path, text)
        });
        Ok(own
            .into_iter()
            .chain(feet)
            .chain(core)
            .chain(models)
            .collect())
    }

    /// The sheet of a board with its own controller.
    fn wired_sheet(&self, design: &Wired) -> String {
        use wired::sheet;
        let foot = |id: String| {
            let part = self.parts.iter().find(|p| p.id == id);
            part.map_or("", |p| &p.foot.name)
        };
        let value = |id: String| {
            let part = self.parts.iter().find(|p| p.id == id);
            part.map_or("", |p| &p.value)
        };
        let keys = self.keys.iter().map(|k| sheet::Key {
            id: &k.id,
            number: k.number,
            row: k.row,
            col: k.col,
            switch: value(format!("SW{}", k.number)),
            foot: foot(format!("SW{}", k.number)),
            mpn: "",
            lcsc: "",
            diode: foot(format!("D{}", k.number)),
        });
        let keys: Vec<_> = keys.collect();
        let library = wired::land::LIB;
        let mut s = sheet::schematic(
            self.design.name,
            self.design.title,
            library,
            &wired::bought(design),
            &keys,
        );
        // The fields and the diodes of the keys come out of the library of this line.
        for p in self.parts.iter().filter(|p| p.foot.library.is_empty()) {
            let name = &p.foot.name;
            s = s.replace(&format!("\"{library}:{name}\""), &format!("\"120:{name}\""));
        }
        s
    }

    fn sheet(&self) -> Result<String> {
        if let Some(w) = self.design.wired() {
            return Ok(self.wired_sheet(w));
        }
        fn item(p: &Part) -> sch::Item<'_> {
            sch::Item {
                id: &p.id,
                value: &p.value,
                foot: &p.foot.name,
                mpn: p.mpn,
                lcsc: p.lcsc,
                nets: &p.nets,
            }
        }
        let keys = self.keys.iter().map(|k| sch::Spot {
            id: &k.id,
            number: k.number,
            row: k.row,
            col: k.col,
        });
        let wireless = self.design.wireless();
        let wireless = wireless.context("a board with cells")?;
        sch::schematic(&sch::Drawing {
            name: self.design.name,
            title: self.design.title,
            xiao: wireless.symbol,
            outlet: wireless.outlet.map(|_| ["USB_C", "A3"]),
            feet: "120",
            parts: self.parts.iter().map(item).collect(),
            keys: keys.collect(),
        })
    }

    /// Distance of a point from the edge.
    fn room(&self, p: P) -> f64 {
        let n = self.edge.len();
        let sides = (0..n).map(|i| [self.edge[i], self.edge[(i + 1) % n]]);
        let way = sides.map(|s| check::far(check::beside(p, s), p));
        way.fold(f64::MAX, f64::min)
    }

    /// Its tracks as they are in the board file.
    pub fn tracks(&self) -> Result<Tracks> {
        let file = self.design.file(&format!("{}.kicad_pcb", self.design.name));
        stored(&file, pcb::frame)
    }
}
