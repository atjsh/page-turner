//! Which part stands where on a board of the Pro line, with its nets. Key frame: x from the left, y from the front.
pub mod circuit;
pub mod foot;
pub mod jlc;
mod models;
pub mod names;
pub mod pcb;
mod room;
pub mod router;
pub mod sch;
pub mod socket;
pub mod text;
use crate::{Design, P};
use anyhow::{Context, Result};
use foot::{Foot, Socket};
use keyboard::keys;
use router::Tracks;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub struct Part {
    pub id: String,
    pub value: String,
    pub foot: Foot,
    pub at: P,
    /// Anticlockwise, seen from above.
    pub turn: f64,
    pub nets: BTreeMap<&'static str, String>,
    /// Bought part number.
    pub mpn: &'static str,
    /// Number at LCSC of the parts that JLCPCB places; empty for those fitted by hand.
    pub lcsc: &'static str,
}

/// The socket of a switch. Its value is the name of the key.
pub const SOCKET: (&str, &str) = ("CPG151101S11-16", "C41430893");

/// y of the XIAO, of the power switch and of the parts of the supply.
pub const MODULE: f64 = 82.76;
pub const SWITCH: f64 = 88.80;
pub const SUPPLY: f64 = 74.6;
/// y of the slot for the post of the deck.
const SLOT: P = [75.35, 77.55];

pub struct Key {
    pub id: String,
    pub name: String,
    pub at: P,
    pub stems: Vec<f64>,
    pub row: usize,
    pub col: usize,
}

pub struct Board<'a> {
    pub design: &'a Design,
    /// Clockwise from the right rear corner.
    pub edge: Vec<P>,
    /// It stands out beside a XIAO at the left end.
    pub ear: bool,
    pub parts: Vec<Part>,
    pub keys: Vec<Key>,
    /// Rectangles without copper: x, x, y, y.
    pub empty: Vec<[f64; 4]>,
    /// Slots through the board: x, x, y, y, corners 0.5.
    pub slots: Vec<[f64; 4]>,
    pub rows: usize,
    pub cols: usize,
}

/// Symbols, footprints and models of the Pro line lie beside those of the other products.
fn library() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../library")
}

pub fn turned([x, y]: P, turn: f64) -> P {
    let (s, c) = turn.to_radians().sin_cos();
    [x * c - y * s, x * s + y * c]
}

impl Part {
    pub fn place(&self, p: P) -> P {
        let q = turned(p, self.turn);
        [self.at[0] + q[0], self.at[1] + q[1]]
    }
    /// A rectangle of its footprint on the board: x, x, y, y.
    pub fn rect(&self, [a, b, c, d]: [f64; 4]) -> [f64; 4] {
        let (q, r) = (self.place([a, c]), self.place([b, d]));
        let (x, y) = ([q[0], r[0]], [q[1], r[1]]);
        [
            x[0].min(x[1]),
            x[0].max(x[1]),
            y[0].min(y[1]),
            y[0].max(y[1]),
        ]
    }
}

/// Middle, x and turn of the diode of a key. Usually it stands in the web to the right of the switch.
pub fn diode_at(design: &Design, key: &str, [x, y]: P) -> [f64; 3] {
    if let Some((_, at)) = design.diodes.iter().find(|(id, _)| *id == key) {
        return *at;
    }
    match y {
        80.0.. => [x + 10.16, 82.6, 90.],
        40.0.. => [x + 10.16, y, 90.],
        20.0.. => [x + 8.89, 30.5, 90.],
        _ => [x + 8.89, y, 90.],
    }
}

// Slots for the front screws of the stabilisers in the front row.
pub fn front_slot(x: f64) -> Vec<P> {
    let f = 3.;
    let n = 8;
    let mut p = vec![[x + 1.525, f]];
    p.extend((0..=n).map(|i| {
        let a = std::f64::consts::PI * i as f64 / n as f64;
        [x + 1.525 * a.cos(), 3.64 + 1.525 * a.sin()]
    }));
    p.push([x - 1.525, f]);
    p
}

/// Outline with its openings over the holders.
fn outline(design: &Design, keys: &[Key], ear: bool) -> Vec<P> {
    let w = design.width();
    let (l, r, f, b) = (3.0, w - 3.0, 3.0, 92.25);
    let stems = keys.iter().filter(|k| k.at[1] < 15.).flat_map(|k| &k.stems);
    let mut front: Vec<_> = stems.map(|&x| (x, front_slot(x))).collect();
    let mut ends = [vec![[l, f]], vec![[r, f]]];
    for c in &design.cells {
        match c.cut {
            Some([a, b]) => front.push((a, vec![[b, f], [b, 24.0], [a, 24.0], [a, f]])),
            None if c.x < w / 2. => {
                ends[0] = vec![
                    [32.5, 3.0],
                    [32.5, 8.0],
                    [30.05, 8.0],
                    [30.05, 19.3],
                    [29.0, 19.3],
                    [27.3, 20.4],
                    [25.7, 21.8],
                    [24.0, 22.5],
                    [20.5, 24.0],
                    [15.0, 24.0],
                    [13.0, 23.3],
                    [11.0, 22.0],
                    // Between the holder and the screw hole of the stabiliser of Shift.
                    [8.51, 21.76],
                    [7.84, 21.02],
                    [7.7, 20.4],
                    [l, 20.4],
                ];
            }
            None => {
                let (inner, outer) = (w - 32.5, w - 30.4);
                ends[1] = vec![
                    [r, 24.0],
                    [outer, 24.0],
                    [outer, 8.0],
                    [inner, 8.0],
                    [inner, f],
                ];
            }
        }
    }
    front.sort_by(|a, b| b.0.total_cmp(&a.0));
    let [left, right] = ends;
    let mut p = vec![[r - 1.0, b], [r, b - 1.0]];
    if design.side == "R" {
        // Keep the outer solder tab of Del on the board.
        p.extend([[r, 85.], [r + 0.5, 84.5], [r + 0.5, 79.5], [r, 79.]]);
    }
    p.extend(right);
    p.extend(front.into_iter().flat_map(|f| f.1));
    p.extend(left);
    if ear {
        p.extend([[l, 73.0], [l - 0.5, 73.5], [l - 0.5, b - 1.0], [l + 0.5, b]]);
    } else {
        p.extend([[l, b - 1.0], [l + 1.0, b]]);
    }
    if let Some(x) = design.outlet {
        // The tongue that carries the USB socket into the rear wall.
        let (h, y) = (socket::TONGUE, socket::MOUTH - socket::SIZE[2]);
        p.extend([[x - h, b], [x - h, y], [x + h, y], [x + h, b]]);
    }
    p
}

fn parts(design: &Design, keys: &[Key], turns: &[i32]) -> Result<Vec<Part>> {
    let mut parts = vec![];
    let mut add = |id: &str,
                   value: &str,
                   foot: Foot,
                   [x, y, turn]: [f64; 3],
                   nets: &[(&'static str, &str)],
                   mpn| {
        let placed = circuit::placed(value).or(foot.name.starts_with("MX").then_some(SOCKET));
        let (mpn, lcsc) = placed.unwrap_or((mpn, ""));
        parts.push(Part {
            id: id.into(),
            value: value.into(),
            foot,
            at: [x, y],
            turn,
            nets: nets.iter().map(|(p, n)| (*p, n.to_string())).collect(),
            mpn,
            lcsc,
        });
    };
    for (n, (k, turn)) in (101..).zip(keys.iter().zip(turns)) {
        let id = &k.id.as_str();
        let kind = match () {
            _ if design.beside_module.contains(id) => Socket::Xiao,
            _ if design.beside_cell.contains(id) => Socket::Cell,
            _ => Socket::Usual,
        };
        let (own, col, row) = (
            format!("K_{id}"),
            format!("C{}", k.col),
            format!("S{}", k.row),
        );
        let [x, y] = k.at;
        let nets = [("1", &*col), ("2", &*own)];
        add(
            &format!("SW{n}"),
            &k.name,
            foot::mx(kind),
            [x, y, f64::from(*turn)],
            &nets,
            "",
        );
        let nets = [("1", &*row), ("2", &*own)];
        add(
            &format!("D{n}"),
            "1N4148W",
            foot::diode(),
            diode_at(design, &k.id, k.at),
            &nets,
            "",
        );
        for (x, end) in k.stems.iter().zip(["A", "B"]) {
            let foot = foot::stabiliser(y < 15.);
            add(
                &format!("ST{n}{end}"),
                "Stabiliser",
                foot,
                [*x, y, 0.],
                &[],
                "",
            );
        }
    }
    for (i, [x, y]) in design.screws.iter().enumerate() {
        add(
            &format!("H{}", i + 1),
            "Case screw",
            foot::screw(),
            [*x, *y, 0.],
            &[],
            "",
        );
    }
    for (i, [x, y]) in design.tooling.iter().enumerate() {
        add(
            &format!("TH{}", i + 1),
            "Tooling hole",
            foot::tooling(),
            [*x, *y, 0.],
            &[],
            "",
        );
    }

    let module = &design.module;
    let (value, mpn, nets) = circuit::xiao(module.pins);
    add(
        "A1",
        value,
        foot::xiao(module),
        [module.x, MODULE, 0.],
        &nets,
        mpn,
    );

    // The supply in the free band between the two rear rows.
    let at = |x: f64, turn: f64| [design.supply + x, SUPPLY, turn];
    let mut known = |id: &str, foot: Foot, at: [f64; 3], mpn| {
        let (value, nets) = circuit::part(id)?;
        add(id, value, foot, at, nets, mpn);
        Ok::<_, anyhow::Error>(())
    };
    known("SW1", foot::slide(), [design.switch, SWITCH, 0.], "")?;
    known("D1", foot::diode(), at(0., 180.), "")?;
    known("D2", foot::diode(), at(6.5, 180.), "")?;
    known("R4", foot::r0805(), at(11.5, 0.), "")?;
    known("C1", foot::c1206(), at(16.2, 0.), "")?;
    known("C3", foot::c1206(), at(21.7, 0.), "")?;
    known("Q1", foot::mosfet(), at(27., 180.), "")?;
    known("R1", foot::r0805(), at(32., 0.), "")?;
    known("C2", foot::c0805(), at(36.5, 0.), "")?;
    for (c, id) in design.cells.iter().zip(["BT1", "BT2"]) {
        let [x, y] = c.wires;
        known(id, foot::cell_wires(c.turned), [x, y, 0.], "BS-08-B2AA016")?;
    }
    if let Some(x) = design.outlet {
        let nets = circuit::part("USB")?.1;
        let at = [x, socket::place(), 0.];
        add("J2", "GT-USB-7040C", socket::socket(), at, nets, "");
    }
    for e in design.extra {
        let (value, nets) = circuit::part(e.id)?;
        add(e.id, value, (e.foot)(), e.at, nets, "");
    }
    Ok(parts)
}

impl<'a> Board<'a> {
    pub fn read(design: &'a Design) -> Result<Self> {
        Self::new(design, &design.keys()?)
    }
    /// `all` are the keys of this board and its blank blocks.
    pub fn new(design: &'a Design, all: &[keys::Key]) -> Result<Self> {
        let matrix = key_table::read(&design.table())?;
        let real = || all.iter().filter(|k| !k.cover());
        let key = |k: &keys::Key| {
            let cell = matrix.iter().find(|m| m.id == k.id);
            let cell = cell.with_context(|| format!("no matrix place of {}", k.id))?;
            Ok(Key {
                id: k.id.clone(),
                name: k.name.clone(),
                at: k.stem,
                stems: k.stabiliser.into_iter().flatten().collect(),
                row: cell.matrix_row.parse()?,
                col: cell.matrix_col.parse::<usize>()? - design.column,
            })
        };
        let keys = real().map(key).collect::<Result<Vec<_>>>()?;
        let turns: Vec<_> = real().map(|k| k.turn).collect();
        let module = &design.module;
        let ear = module.x < 14.;
        let [a, b] = module.antenna;
        let [x, x2] = module.slot;
        let slot = [x, x2, SLOT[0], SLOT[1]];
        let g = 0.35;
        Ok(Self {
            design,
            edge: outline(design, &keys, ear),
            ear,
            parts: parts(design, &keys, &turns)?,
            rows: 1 + keys.iter().map(|k| k.row).max().context("no keys")?,
            cols: 1 + keys.iter().map(|k| k.col).max().context("no keys")?,
            keys,
            empty: vec![
                [module.x + a, module.x + b, 68.8, 75.9],
                [slot[0] - g, slot[1] + g, slot[2] - g, slot[3] + g],
            ],
            slots: vec![slot],
        })
    }

    /// Room of the small parts under the board with their pads and print: x, x, y, y, height.
    pub fn under(&self) -> Vec<[f64; 5]> {
        let small = self.parts.iter().filter(|p| p.foot.small());
        let room = |p: &Part| {
            let [a, b, c, d] = p.rect(p.foot.extent());
            [a, b, c, d, p.foot.under[0][4]]
        };
        small.map(room).collect()
    }

    /// Nothing on the underside lies within 0.39 of this rectangle, and it is on the board.
    pub fn bare(&self, [x, x2, y, y2]: [f64; 4]) -> bool {
        let g = 0.39;
        let r = [x - g, x2 + g, y - g, y2 + g];
        let taken = self.parts.iter().flat_map(|p| {
            let f = &p.foot;
            let pads = f.pads.iter().map(foot::Pad::rect);
            let bodies = f.under.iter().map(|u| [u[0], u[1], u[2], u[3]]);
            let free = f.free.iter().map(|[x, y, r]| [x - r, x + r, y - r, y + r]);
            let all = pads.chain(bodies).chain(free).chain(f.room);
            all.map(|q| p.rect(q)).collect::<Vec<_>>()
        });
        let hit = |t: [f64; 4]| r[0] < t[1] && t[0] < r[1] && r[2] < t[3] && t[2] < r[3];
        let corners = [[r[0], r[2]], [r[1], r[2]], [r[0], r[3]], [r[1], r[3]]];
        corners.iter().all(|&p| inside(&self.edge, p)) && !taken.chain(self.slots.clone()).any(hit)
    }

    /// The KiCad files with these tracks, the list of the parts and their positions, and what the board uses of
    /// hardware/library.
    pub fn files(&self, tracks: &Tracks) -> Result<Vec<(PathBuf, String)>> {
        let name = self.design.name;
        let own = [
            (format!("{name}.kicad_sch"), self.sheet()?),
            (format!("{name}.kicad_pcb"), pcb::pcb(self, tracks)),
            (format!("{name}.kicad_pro"), pcb::project(name)),
            (
                "fp-lib-table".into(),
                pcb::table("fp_lib_table", "Pro", "Pro.pretty"),
            ),
            (
                "sym-lib-table".into(),
                pcb::table("sym_lib_table", "Pro", "Pro.kicad_sym"),
            ),
            (format!("{name}-bom.csv"), jlc::bom(self)),
            (format!("{name}-positions.csv"), jlc::positions(self)),
        ];
        let own = own.map(|(file, text)| (self.design.file(&file), text));
        let folder = library();
        let feet = self
            .parts
            .iter()
            .map(|p| (p.foot.name, pcb::footprint(&p.foot, None, "")));
        let feet = BTreeMap::from_iter(feet).into_iter();
        let feet =
            feet.map(|(name, text)| (folder.join(format!("Pro.pretty/{name}.kicad_mod")), text));
        let models = models::models(&self.design.module).into_iter();
        let models = models.map(|(name, text)| (folder.join(format!("models/{name}.wrl")), text));
        Ok(own.into_iter().chain(feet).chain(models).collect())
    }

    fn sheet(&self) -> Result<String> {
        fn item(p: &Part) -> sch::Item<'_> {
            sch::Item {
                id: &p.id,
                value: &p.value,
                foot: p.foot.name,
                mpn: p.mpn,
                lcsc: p.lcsc,
                nets: &p.nets,
            }
        }
        let keys = (101..).zip(&self.keys).map(|(number, k)| sch::Spot {
            id: &k.id,
            number,
            row: k.row,
            col: k.col,
        });
        sch::schematic(&sch::Drawing {
            name: self.design.name,
            title: self.design.title,
            xiao: self.design.module.symbol,
            diode: "D",
            outlet: self.design.outlet.map(|_| ["USB_C_7040C", "J2"]),
            feet: "Pro",
            parts: self.parts.iter().map(item).collect(),
            keys: keys.collect(),
        })
    }

    /// Its tracks as they are in the board file.
    pub fn tracks(&self) -> Result<Tracks> {
        {
            let file = self.design.file(&format!("{}.kicad_pcb", self.design.name));
            router::stored(&file, pcb::frame)
        }
    }
}

/// Distance of a point from a rectangle.
fn far([a, b, c, d]: &[f64; 4], [x, y]: P) -> f64 {
    let (u, v) = ((a - x).max(x - b), (c - y).max(y - d));
    u.max(0.).hypot(v.max(0.))
}

fn inside(edge: &[P], [x, y]: P) -> bool {
    let sides = (0..edge.len()).map(|i| (edge[i], edge[(i + 1) % edge.len()]));
    let crossed = sides.filter(|(a, b)| {
        (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    });
    crossed.count() % 2 == 1
}
