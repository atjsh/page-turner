//! The parts of the website models for hardware/keyboard/web_model.py: one mesh for each shape and material, and where
//! the shapes stand. The parts for the drawings of the guide come first, they have the components placed, their leads
//! bent and the boards lettered.
pub mod board;
pub mod model;
use crate::{
    bay::Bay,
    board::PCB,
    covers,
    fasteners::head,
    guide::{
        folder,
        unit::{Layout, Unit},
        wires::Wire,
    },
    keys::Key,
    seats::rects,
    *,
};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::{self, Mesh, Meshes},
    leaded::between,
    *,
};
use indexmap::IndexMap;
use model::{Holder, Model, NYLON, bead, part, pieces, tilted, usb};
pub use model::{Pieces, STEEL, level};
use std::f64::consts::PI;

fn middle(mesh: &Mesh) -> DVec3 {
    let [low, high] = mesh.bounds().map(DVec3::from);
    (low + high) / 2.
}
fn to_solid(mesh: &Mesh) -> M {
    solid(&mesh.points, &mesh.faces)
}

/// Where a unit stands.
#[derive(Clone, Copy)]
pub struct Stand {
    /// x of its left end in the parts of the guide and in the model.
    pub from: f64,
    pub to: f64,
    /// The group of its board there, and whether that one has the parts for the outlet.
    pub board: (&'static str, bool),
    /// Place of the board in the floor frame.
    pub shift: [f64; 2],
}

pub struct Scene<'a> {
    source: Meshes,
    pub model: Model,
    /// The same sockets with diodes, by the places of diode and joints.
    sockets: IndexMap<Vec<i64>, String>,
    unit: &'a Layout<'a>,
    stand: Stand,
}

impl<'a> Scene<'a> {
    fn side(&self) -> &'static str {
        self.unit.tag
    }
    fn case(&self) -> &'a Case {
        self.unit.case
    }
    /// Port of the module at x with this shell.
    pub fn usb(&self, x: f64, body: &M) -> [(&'static str, M); 3] {
        usb(&self.case().frame, x, body)
    }
    /// A part of the guide in the floor frame.
    pub fn source(&self, name: &str) -> Mesh {
        let mut mesh = self
            .source
            .get(name)
            .unwrap_or_else(|| panic!("No {name} in the guide"))
            .clone();
        mesh.shift([-self.stand.from, 0., 0.]);
        mesh
    }
    pub fn names(&self, starts: &[&str]) -> Vec<String> {
        let found = self.source.keys().filter(|k| sweep::starts(k, starts));
        found.cloned().collect()
    }
    /// The socket of a key with its diode, whose joints stay on it. Alike ones share a shape, also when a lead is
    /// bent to the other tab.
    fn socket(&mut self, key: &Key, joints: &[String]) {
        let ([x, y], up, id) = (key.stem, (self.unit.lift)(key), &self.unit.name(key));
        let frame = self.case().frame;
        let side = self.side();
        let (c, s) = ((PI / 60.).cos(), (PI / 60.).sin());
        let turn = f64::from(key.turn).to_radians();
        let (a, b) = (turn.cos(), turn.sin());
        let local = |name: &str| {
            let mut mesh = self.source(name);
            for p in &mut mesh.points {
                let [u, v, z] = [p[0], p[1], p[2] - frame.height()];
                let (u, v, z) = (u - x, v * c + z * s - y, -v * s + z * c - up);
                *p = [u * a + v * b, -u * b + v * a, z];
            }
            mesh
        };
        let base = format!("{side}/Diode/{id}/");
        let own = |tag: &str| local(&format!("{base}{tag}"));
        let (body, ring) = (middle(&own("Body")), middle(&own("Ring")));
        let mut ends = vec![middle(&local(&format!("{side}/Joint/D/{id}")))];
        ends.extend(joints.iter().map(|name| middle(&local(name))));
        assert_eq!(ends.len(), 3, "{id}");
        // Wire ends in the cutting table are rounded independently to 0.01 mm.
        let places = [body, ring].into_iter().chain(ends.iter().copied());
        let signature: Vec<_> = places
            .flat_map(|p| (p * 20.).to_array().map(|v| v.round_ties_even() as i64))
            .collect();
        let next = format!("socket-{}", self.sockets.len());
        let known = self.sockets.get(&signature).cloned();
        let shape = known.unwrap_or_else(|| next.clone());
        if shape == next {
            let way = (ring - body) / (ring - body).length();
            let mut solder = vec![];
            for tag in ["Lead", "Ring lead"] {
                solder.push(to_solid(&own(tag)).simplify(0.08));
            }
            solder.extend(ends.iter().map(|&p| bead(p, 0.65)));
            let diode = pieces([
                (
                    "Glass",
                    between(body - way * 1.95, body + way * 1.95, 1.95, 12),
                ),
                (
                    "Package",
                    between(ring - way * 0.25, ring + way * 0.25, 2., 12),
                ),
            ]);
            let mut solids = bare_socket();
            solids.extend(diode);
            solids.push(("Solder finish", Mesh::joined(solder.iter().map(Mesh::from))));
            self.sockets.insert(signature, shape.clone());
            self.model.shape(&shape, || solids);
        }
        let part = part("Socket", format!("socket-{}", key.id));
        let at = tilted([x, y, up], key.turn.into());
        self.model
            .put(part, &shape, at, &["Socket plastic", "Gold flash"]);
    }

    fn key(&mut self, key: &Key, joints: &[String]) -> Result<()> {
        let id = &key.id;
        let part = |name, what: &str| part(name, format!("{what}-{id}"));
        if key.cover() {
            let (shape, dot) = (format!("cover-{id}"), (self.unit.dot)(key));
            self.model.shape(&shape, || {
                pieces([(NYLON, covers::lid(key, dot).simplify(0.025))])
            });
            let [u, v] = covers::way(key);
            let out = [-covers::SLIDE * u, -covers::SLIDE * v, 0.];
            let part = part("Cover", "cover").out(out);
            self.model.put(part, &shape, tilted([0.; 3], 0.), &[]);
            return Ok(());
        }
        let [x, y] = key.stem;
        let (shape, cap) = (format!("cap-{}", key.cap), keycaps::shape(&key.cap)?);
        self.model
            .shape(&shape, || pieces([(NYLON, keycaps::light_blank(&cap))]));
        let at = tilted([key.x, key.y, 0.], keycaps::turn(key.turned));
        let cap = part("Keycap", "keycap").of(id);
        self.model.put(cap, &shape, at, &[]);
        // Switch pins leave with the removable switch. The diode and joint stay on the socket.
        self.model.shape("switch", || {
            let q = |name: &str| Mesh::from(&switch::parts()[name]);
            vec![
                ("Switch base", q("Base")),
                ("Polycarbonate", q("Cover")),
                ("Switch stem", q("Stem")),
                ("Gold flash", q("Pins")),
            ]
        });
        let at = tilted([x, y, 0.], key.turn.into());
        self.model
            .put(part("Switch", "switch").of(id), "switch", at, &[]);
        if !joints.is_empty() {
            self.socket(key, joints);
        }
        if let Some([a, b]) = key.stabiliser {
            let half = (b - a) / 2.;
            let shape = format!("stabiliser-{}", (half * 2e4).round() / 1e4);
            self.model.shape(&shape, || {
                let [frame, crosses, wire] =
                    stabiliser::stab([-half, half], 0., true, switch::SEAT);
                pieces([
                    ("Socket plastic", frame),
                    ("Polycarbonate", crosses),
                    (STEEL, wire.simplify(0.04)),
                ])
            });
            let at = tilted([a + half, y, 0.], if key.wire_rear() { 0. } else { 180. });
            self.model
                .put(part("Stabiliser", "stabiliser"), &shape, at, &[]);
        }
        Ok(())
    }

    fn bay(&mut self, unit: &Unit, i: usize, bay: &Bay) {
        let frame = self.case().frame;
        let [x, turn] = unit.cells[i];
        let y = 13.30 + frame.height() * (PI / 60.).sin() / (PI / 60.).cos();
        // The guide marks the wire above the tab. Seat its solder on the metal.
        let solder = ["+", "-"].map(|sign| {
            let name = format!("{}/Joint/holder/{} {sign}", self.side(), i + 1);
            let p = middle(&self.source(&name));
            dvec3(p.x - x, p.y - y, 0.)
        });
        let holder = Holder {
            x,
            turn,
            back: 0.,
            door: unit.doors[i],
            solder: &solder,
            nut: model::NUT,
        };
        self.model.bay(i, &bay.door, bay.xy, &holder);
    }

    /// Controller, power switch and the shared board.
    fn rear(&mut self, unit: &Unit) {
        let (side, case) = (self.side(), self.case());
        let lands = if unit.plus {
            to_solid(&self.source(&format!("{side}/XIAO/fine/Edge pads")))
        } else {
            M::empty()
        };
        let joints = self.names(&[&format!("{side}/Joint/XIAO/")]);
        let solder: Vec<_> = joints
            .iter()
            .map(|name| middle(&self.source(name)))
            .collect();
        self.model
            .controller([unit.port, 0.], case, &lands, &solder);

        // The power switch sits on the board, the same way round everywhere.
        let group = self.stand.board.0;
        let x = PCB.parts["SW1"].x + self.stand.shift[0];
        let switch = ["Body", "Lever"].map(|part| {
            to_solid(&self.source(&format!("{group}/SW1/{part}"))).translate(-x, 0., 0.)
        });
        let at = level([x, 0., 0.], 0.);
        self.model.power(x, unit.slider, switch, at);
        let pcb = self.board(group);
        self.model.add(
            "Power board",
            format!("power-board-{side}"),
            &format!("board-{side}"),
            level([0.; 3], 0.),
            pcb,
        );
    }

    /// The case and keys. `joints` are those of the matrix wires at each key.
    pub fn layout(
        &mut self,
        unit: &'a Layout<'a>,
        stand: Stand,
        joints: &IndexMap<[String; 2], Vec<String>>,
    ) -> Result<()> {
        (self.unit, self.stand) = (unit, stand);
        let (side, frame) = (self.side(), self.case().frame);
        self.model.next(side, frame, stand.to);
        let deck = unit.deck.simplify(0.035);
        self.model.print("Deck", "deck", tilted([0.; 3], 0.), deck);
        let base = frame.to_floor(unit.base).simplify(0.04);
        self.model.print("Base", "base", level([0.; 3], 0.), base);
        for key in &unit.keys {
            let own = joints.get(&[side.to_owned(), unit.name(key)]);
            ensure!(
                joints.is_empty() || key.cover() || own.is_some(),
                "missing wire at {}",
                key.id
            );
            self.key(key, own.map_or(&[], Vec::as_slice))?;
        }
        Ok(())
    }

    pub fn unit(
        &mut self,
        unit: &'a Unit<'a>,
        stand: Stand,
        joints: &IndexMap<[String; 2], Vec<String>>,
    ) -> Result<()> {
        self.layout(unit, stand, joints)?;
        for (i, &[x, y, turn]) in unit.screws.iter().enumerate() {
            let z = head(y);
            self.model.screw(i, [x, y, z], [x, y, z - 3.80], turn);
        }
        for (i, bay) in unit.bays.iter().enumerate() {
            self.bay(unit, i, bay);
        }
        self.rear(unit);
        Ok(())
    }
}

fn bare_socket() -> Pieces {
    let sk = rects(0);
    let slab = |[a, end, y, rear]: [f64; 4], z, top| block(a, end, y, rear, z, top);
    let mut body = vec![slab(sk[0], -3.4, -1.60), slab(sk[1], -3.4, -1.60)];
    body.extend(
        switch::PINS.map(|[x, y]| &cyl(x, y, 1.45, -1.7, -0.35) - &cyl(x, y, 0.5, -3.5, 0.)),
    );
    pieces([
        ("Socket plastic", union(&body).simplify(0.15)),
        (
            "Gold flash",
            union(&[slab(sk[2], -2.50, -2.20), slab(sk[3], -2.50, -2.20)]),
        ),
    ])
}
/// Joints of the matrix wires by unit and key.
pub fn joints(wires: &[Wire], tag: impl Fn(&str) -> &str) -> IndexMap<[String; 2], Vec<String>> {
    let mut out: IndexMap<_, Vec<_>> = IndexMap::new();
    for w in wires {
        if matches!(w.name.as_bytes(), [b'S' | b'C', b'0'..=b'9']) {
            let tag = tag(&w.half).to_owned();
            let name = format!("{tag}/Joint/{}/{}", w.name, w.step);
            out.entry([tag, w.to.clone()]).or_default().push(name);
        }
    }
    out
}

impl<'a> Scene<'a> {
    /// Begins with the parts of the guide.
    pub fn new(product: &str, unit: &'a Layout<'a>, stand: Stand) -> Result<Self> {
        let source = folder().join(format!("{product}.glb"));
        Ok(Self {
            source: glb::read(&source).context("Run guide first")?,
            model: Model::new(unit.tag, unit.case.frame, stand.to),
            sockets: IndexMap::new(),
            unit,
            stand,
        })
    }
}
