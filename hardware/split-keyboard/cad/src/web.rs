//! The parts of the website model for enclosure/web_model.py: one mesh for each shape and material, and where the
//! shapes stand. The parts for the drawings of the guide come first, they have the components placed, their leads
//! bent and the boards lettered.
mod board;
use crate::{
    case::{self, *},
    guide,
};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::{self, Mesh, Meshes},
    leaded::between,
    *,
};
use glam::{DVec3, dvec3};
use indexmap::{IndexMap, IndexSet};
use keyboard::{
    bay::{self, DOOR_HEAD, DOOR_NUT},
    board::PCB,
    covers,
    fasteners::{self, head},
    keys::Key,
    seats::rects,
    *,
};
use serde::Serialize;
use std::f64::consts::PI;

const NYLON: &str = "White nylon";
const STEEL: &str = "Steel";
/// Between the halves.
const GAP: f64 = 6.;
/// Height of the back of a holder, which opens down.
const BACK: f64 = 6.86;

#[derive(Serialize, Default)]
struct Part {
    id: String,
    name: &'static str,
    half: &'static str,
    size: [f64; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    key: Option<String>,
    /// The way out of a cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    out: Option<[f64; 3]>,
    /// Size without solder, where that differs.
    #[serde(skip_serializing_if = "Option::is_none")]
    bare: Option<[f64; 3]>,
}
#[derive(Serialize)]
struct Node {
    part: Part,
    shape: String,
    rotation: [[f64; 3]; 3],
    position: [f64; 3],
    min: [f64; 3],
    max: [f64; 3],
}

/// Where a part stands. The own z of a tilted one follows the normal of the keys, else it is upright.
struct At {
    origin: [f64; 3],
    turn: f64,
    level: bool,
}
fn tilted(origin: [f64; 3], turn: f64) -> At {
    At {
        origin,
        turn,
        level: false,
    }
}
fn level(origin: [f64; 3], turn: f64) -> At {
    At {
        level: true,
        ..tilted(origin, turn)
    }
}
fn part(name: &'static str, id: String) -> Part {
    Part {
        name,
        id,
        ..Default::default()
    }
}

type Pieces = Vec<(&'static str, Mesh)>;

fn pieces<const N: usize>(q: [(&'static str, M); N]) -> Pieces {
    q.into_iter().map(|(mat, q)| (mat, (&q).into())).collect()
}
fn round(p: [f64; 3], digits: i32) -> [f64; 3] {
    let k = 10f64.powi(digits);
    p.map(|v| (v * k).round_ties_even() / k)
}
fn span([low, high]: [[f64; 3]; 2]) -> [f64; 3] {
    [0, 1, 2].map(|k| high[k] - low[k])
}
fn middle(mesh: &Mesh) -> DVec3 {
    let [low, high] = mesh.bounds().map(DVec3::from);
    (low + high) / 2.
}
fn to_solid(mesh: &Mesh) -> M {
    solid(&mesh.points, &mesh.faces)
}
/// Solder.
fn bead(p: DVec3, radius: f64) -> M {
    M::sphere(radius, 8)
        .scale(1., 1., 0.7)
        .translate(p.x, p.y, p.z)
}
struct Scene {
    source: Meshes,
    meshes: Meshes,
    /// Materials of each shape.
    layout: IndexMap<String, Vec<&'static str>>,
    nodes: Vec<Node>,
    /// The same sockets with diodes, by the places of diode and joints.
    sockets: IndexMap<Vec<i64>, String>,
    r: usize,
}

impl Scene {
    fn side(&self) -> &'static str {
        ["L", "R"][self.r]
    }
    fn case(&self) -> Case {
        case::case(self.r)
    }
    /// A part of the guide in the floor frame.
    fn source(&self, name: &str) -> Mesh {
        let mut mesh = self
            .source
            .get(name)
            .unwrap_or_else(|| panic!("No {name} in the guide"))
            .clone();
        if self.r == 1 {
            // It stands beside the left half there.
            mesh.shift([-guide::RIGHT, 0., 0.]);
        }
        mesh
    }
    fn names(&self, starts: &[&str]) -> Vec<String> {
        let found = self.source.keys().filter(|k| sweep::starts(k, starts));
        found.cloned().collect()
    }
    fn shape(&mut self, shape: &str, solids: impl FnOnce(&Self) -> Pieces) {
        if self.layout.contains_key(shape) {
            return;
        }
        let solids = solids(self);
        let materials = solids.iter().map(|q| q.0).collect();
        for (mat, mut mesh) in solids {
            for v in mesh.points.as_flattened_mut() {
                *v = *v as f32 as f64
            }
            self.meshes.insert(format!("{shape}/{mat}"), mesh);
        }
        self.layout.insert(shape.into(), materials);
    }
    /// Size of a shape, or of its pieces of some materials.
    fn size(&self, shape: &str, only: Option<&[&str]>) -> [f64; 3] {
        let picked = self.layout[shape]
            .iter()
            .filter(|mat| only.is_none_or(|only| only.contains(mat)));
        let points = picked.flat_map(|mat| self.meshes[&format!("{shape}/{mat}")].bounds());
        span(
            Mesh {
                points: points.collect(),
                faces: vec![],
            }
            .bounds(),
        )
    }
    /// Puts a shape. `bare` are the materials of the loose part as the parts list describes it.
    fn put(&mut self, mut part: Part, shape: &str, at: At, bare: &[&str]) {
        let case = self.case();
        part.half = self.side();
        part.size = round(self.size(shape, None), 6);
        if !bare.is_empty() {
            let size = round(self.size(shape, Some(bare)), 3);
            part.bare = (size != round(part.size, 3)).then_some(size);
        }
        let (c, s) = if at.level {
            (1., 0.)
        } else {
            ((PI / 60.).cos(), (PI / 60.).sin())
        };
        let (a, b) = (at.turn.to_radians().cos(), at.turn.to_radians().sin());
        let rotation = [[a, -b, 0.], [c * b, c * a, -s], [s * b, s * a, c]];
        let place = |p: [f64; 3], m: &[[f64; 3]; 3]| {
            [0, 1, 2].map(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2])
        };
        let left = -(16. * U - 2.10 + GAP) / 2. - 0.525;
        let right = if self.r == 1 {
            7.25 * U - 1.05 + GAP
        } else {
            0.
        };
        let to = [
            left + right,
            -D * (PI / 60.).cos() / 2.,
            case.frame.pocket + if at.level { 0. } else { case.frame.height() },
        ];
        let tilt = [[1., 0., 0.], [0., c, -s], [0., s, c]];
        let origin = place(at.origin, &tilt);
        let position = [0, 1, 2].map(|k| origin[k] + to[k]);
        let points = self.layout[shape]
            .iter()
            .flat_map(|mat| &self.meshes[&format!("{shape}/{mat}")].points)
            .map(|&p| {
                let p = place(p, &rotation);
                [0, 1, 2].map(|k| p[k] + position[k])
            });
        let [min, max] = Mesh {
            points: points.collect(),
            faces: vec![],
        }
        .bounds()
        .map(|p| round(p, 6));
        self.nodes.push(Node {
            part,
            shape: shape.into(),
            rotation,
            position,
            min,
            max,
        });
    }
    /// A part whose shape is used once or always the same.
    fn add(&mut self, name: &'static str, id: String, shape: &str, at: At, solids: Pieces) {
        self.shape(shape, |_| solids);
        self.put(part(name, id), shape, at, &[]);
    }

    /// Port of a USB module: shield round an opening, the tongue and its contacts.
    fn usb(&self, x: f64, body: &M) -> [(&'static str, M); 3] {
        let frame = self.case().frame;
        let void = frame.to_floor(&frame.axis(x, 8.48, 2.72, -4.0, 1.0, 1.28));
        let back = frame.axis(x, 8.48, 2.72, -4.10, -3.90, 1.28);
        let tongue = frame.axis(x, 6.55, 0.68, -3.90, -0.65, 0.32);
        // Twelve contacts on each face of the tongue.
        let contacts: Vec<_> = (0..12)
            .map(|i| frame.axis(x + i as f64 / 2. - 2.75, 0.25, 0.74, -3.90, -1.0, 0.))
            .collect();
        [
            ("Connector shield", body - &void),
            ("Package", frame.to_floor(&(&back + &tongue))),
            ("Gold flash", frame.to_floor(&(&union(&contacts) - &tongue))),
        ]
    }

    /// The socket of a key with its diode, whose joints stay on it. Alike ones share a shape, also when a lead is
    /// bent to the other tab.
    fn socket(&mut self, key: &Key, joints: &[String]) {
        let ([x, y], up, id) = (key.stem, lift(key), &key.name);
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
            self.shape(&shape, |_| solids);
        }
        let part = part("Socket", format!("socket-{}", key.id));
        let at = tilted([x, y, up], key.turn.into());
        self.put(part, &shape, at, &["Socket plastic", "Gold flash"]);
    }

    fn key(&mut self, key: &Key, joints: &[String]) -> Result<()> {
        let id = &key.id;
        let part = |name, what: &str| part(name, format!("{what}-{id}"));
        if key.cover() {
            let shape = format!("cover-{id}");
            self.shape(&shape, |_| pieces([(NYLON, lid(key).simplify(0.025))]));
            let [u, v] = covers::way(key);
            let out = Some([-covers::SLIDE * u, -covers::SLIDE * v, 0.]);
            let part = Part {
                out,
                ..part("Cover", "cover")
            };
            self.put(part, &shape, tilted([0.; 3], 0.), &[]);
            return Ok(());
        }
        let [x, y] = key.stem;
        let (shape, cap) = (format!("cap-{}", key.cap), keycaps::shape(&key.cap)?);
        self.shape(&shape, |_| pieces([(NYLON, keycaps::light_blank(&cap))]));
        let at = tilted([key.x, key.y, 0.], keycaps::turn(key.turned));
        let named = |part| Part {
            key: Some(id.clone()),
            ..part
        };
        self.put(named(part("Keycap", "keycap")), &shape, at, &[]);
        // Switch pins leave with the removable switch. The diode and joint stay on the socket.
        self.shape("switch", |_| {
            let q = |name: &str| Mesh::from(&switch::parts()[name]);
            vec![
                ("Switch base", q("Base")),
                ("Polycarbonate", q("Cover")),
                ("Switch stem", q("Stem")),
                ("Gold flash", q("Pins")),
            ]
        });
        let at = tilted([x, y, 0.], key.turn.into());
        self.put(named(part("Switch", "switch")), "switch", at, &[]);
        self.socket(key, joints);
        if let Some([a, b]) = key.stabiliser {
            let half = (b - a) / 2.;
            let shape = format!("stabiliser-{}", (half * 2e4).round() / 1e4);
            self.shape(&shape, |_| {
                let [frame, crosses, wire] =
                    stabiliser::stab([-half, half], 0., true, switch::SEAT);
                pieces([
                    ("Socket plastic", frame),
                    ("Polycarbonate", crosses),
                    (STEEL, wire.simplify(0.04)),
                ])
            });
            let at = tilted([a + half, y, 0.], if key.wire_rear() { 0. } else { 180. });
            self.put(part("Stabiliser", "stabiliser"), &shape, at, &[]);
        }
        Ok(())
    }

    /// The holder of a cell with its door, screw and nut.
    fn bay(&mut self, i: usize, bay: &bay::Bay) {
        let (r, frame) = (self.r, self.case().frame);
        let slope = (PI / 60.).sin() / (PI / 60.).cos();
        let (x, tag) = (CELLS[r][i], format!("{}{i}", self.side()));
        let y = 13.30 + frame.height() * slope;
        let turn = if x == CELLS[0][0] { 180. } else { 0. };
        // The positive shoulder and contacts of the holder face +x.
        let shape = format!("holder-{tag}");
        self.shape(&shape, |scene| {
            let invert = |q: &M| q.translate(0., -13.30, 0.).rotate(180., 0., 0.);
            let tabs = bay::tabs(0.);
            let holder = &bay::holder(0., 5.50) - &cyl(0., 13.3, 10.15, 1.15, 7.0);
            // The guide marks the wire above the tab. Seat its solder on the metal.
            let ends = ["+", "-"].map(|sign| {
                let name = format!("{}/Joint/holder/{} {sign}", scene.side(), i + 1);
                let p = middle(&scene.source(&name));
                bead(dvec3(p.x - x, p.y - y, 0.), 0.55)
            });
            pieces([
                ("Brown PPA", invert(&(&holder - &tabs)).simplify(0.05)),
                ("Nickel", invert(&tabs)),
                ("Solder finish", union(&ends).rotate(0., 0., -turn)),
            ])
        });
        let part = part("Battery holder", shape.clone());
        self.put(
            part,
            &shape,
            level([x, y, BACK], turn),
            &["Brown PPA", "Nickel"],
        );
        let cell = pieces([("Nickel", cyl(0., 0., 10.0, 0., 3.20))]);
        self.add(
            "Battery",
            format!("cell-{tag}"),
            "battery",
            level([x, y, BACK - 4.35], 0.),
            cell,
        );
        let door = pieces([(NYLON, frame.to_floor(&bay.door).translate(-x, 0., 0.))]);
        // Both inner doors use the same print.
        let shape = format!("door-{}", if i == r { self.side() } else { "inner" });
        self.add(
            "Battery door",
            format!("door-{tag}"),
            &shape,
            level([x, 0., 0.], 0.),
            door,
        );
        let [x, y] = [bay.xy[0], bay.xy[1] + frame.height() * slope];
        self.add(
            "Door screw",
            format!("door-screw-{tag}"),
            "screw",
            level([x, y, DOOR_HEAD], 0.),
            pieces([(STEEL, screw())]),
        );
        self.add(
            "Door nut",
            format!("door-nut-{tag}"),
            "nut",
            level([x, y, DOOR_NUT], 30.),
            nut(),
        );
    }

    /// Controller, power switch and the shared board.
    fn rear(&mut self, half: &Half) {
        let (r, side, case) = (self.r, self.side(), self.case());
        let floor = |name: &str| case.frame.to_floor(&half.parts[name]);
        let at = |x| level([x, 0., 0.], 0.);
        let (x, f) = (controller(r), case.frame.rear());
        let lands: Vec<_> = (0..7)
            .flat_map(|i| [-1., 1.].map(|s| (x + s * 8., f - 20.25 + i as f64 * 2.54)))
            .map(|(x, y)| block(x - 0.70, x + 0.70, y, y + 1.50, 2.72, 2.78))
            .collect();
        let mut lands = union(&lands);
        if r == 1 {
            lands.add(&to_solid(&self.source("R/XIAO/fine/Edge pads")));
        }
        let [shell, package, gold] = self.usb(x, &floor("inshell"));
        let joints = self.names(&[&format!("{side}/Joint/XIAO/")]);
        let solder: Vec<_> = joints
            .iter()
            .map(|name| bead(middle(&self.source(name)), 0.55))
            .collect();
        let module = [
            shell,
            package,
            (gold.0, &gold.1 + &lands),
            ("Solder finish", union(&solder)),
            ("XIAO black", floor("inboard")),
            ("Shield steel", floor("inshield")),
        ]
        .map(|(mat, q)| (mat, q.translate(-x, 0., 0.)));
        let shape = format!("controller-{side}");
        self.shape(&shape, |_| pieces(module));
        let part = part("Controller", shape.clone());
        let bare = ["XIAO black", "Shield steel", "Connector shield", "Package"];
        self.put(part, &shape, at(x), &bare);

        // The power switch sits on the board, the same way round on both halves.
        let group = ["Power", "Port"][r];
        let x = PCB.parts["SW1"].x + shift(r)[0];
        let knob = pieces([(NYLON, floor("button").translate(-x, 0., 0.))]);
        self.add("Power knob", format!("knob-{side}"), "knob", at(x), knob);
        let [body, lever] = ["Body", "Lever"].map(|part| {
            to_solid(&self.source(&format!("{group}/SW1/{part}"))).translate(-x, 0., 0.)
        });
        self.add(
            "Power switch",
            format!("power-switch-{side}"),
            "power-switch",
            at(x),
            pieces([("Nickel", body), ("Package", lever)]),
        );
        let pcb = self.board(group);
        self.add(
            "Power board",
            format!("power-board-{side}"),
            &format!("board-{side}"),
            at(0.),
            pcb,
        );
    }

    fn half(&mut self, half: &Half, joints: &IndexMap<[String; 2], Vec<String>>) -> Result<()> {
        let (r, side) = (self.r, self.side());
        let deck = pieces([(NYLON, half.deck.simplify(0.035))]);
        let name = format!("deck-{side}");
        self.add("Deck", name.clone(), &name, tilted([0.; 3], 0.), deck);
        let base = self.case().frame.to_floor(&half.base).simplify(0.04);
        let name = format!("base-{side}");
        self.add(
            "Base",
            name.clone(),
            &name,
            level([0.; 3], 0.),
            pieces([(NYLON, base)]),
        );
        for key in rows(r) {
            let own = joints.get(&[side.to_owned(), key.name.clone()]);
            self.key(key, own.map_or(&[], Vec::as_slice))?;
        }
        for (i, &[x, y, turn]) in BOSSES[r].iter().enumerate() {
            let at = |z, turn| tilted([x, y, z], turn);
            // The case screws go in from above, the door screws from below.
            let bolt = pieces([(STEEL, screw().rotate(180., 0., 0.))]);
            self.add(
                "Screw",
                format!("screw-{side}{i}"),
                "bolt",
                at(head(y), 0.),
                bolt,
            );
            let at = at(head(y) - 3.80, turn);
            self.add("Nut", format!("nut-{side}{i}"), "nut", at, nut());
        }
        for (i, bay) in half.bays.iter().enumerate() {
            self.bay(i, bay);
        }
        self.rear(half);
        Ok(())
    }

    /// The separate USB board has lands on both sides, including the four soldered ones.
    fn outlet(&mut self) {
        let one = |name: &str| self.source(&format!("Outlet/{name}"));
        let [_, _, (_, gold)] = self.usb(PORT, &M::empty());
        let solder = self.names(&["Outlet/fine/", "Outlet/Joint/"]);
        let solids = vec![
            ("Connector shield", one("Shell")),
            ("Package", one("Tongue")),
            ("Gold flash", (&gold).into()),
            ("Green resist", one("Wings")),
            (STEEL, one("Anchors")),
            (
                "Solder finish",
                Mesh::joined(solder.iter().map(|k| self.source(k))),
            ),
        ];
        self.add(
            "USB-C outlet",
            "outlet-R".into(),
            "outlet",
            level([0.; 3], 0.),
            solids,
        );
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
fn screw() -> M {
    fasteners::screw(0., 0., 0.).simplify(0.055)
}
fn nut() -> Pieces {
    pieces([(STEEL, fasteners::nut(3.2, 1.30).simplify(0.02))])
}

/// Joints of the matrix wires by half and key, from the wire list.
fn matrix_joints() -> Result<IndexMap<[String; 2], Vec<String>>> {
    let mut out: IndexMap<_, Vec<_>> = IndexMap::new();
    let path = enclosure().join("../manual/wires.csv");
    for row in csv::Reader::from_path(path)?.deserialize() {
        let key_table::WireRow {
            half,
            wire,
            step,
            to,
            ..
        } = row?;
        if matches!(wire.as_bytes(), [b'S' | b'C', b'0'..=b'9']) {
            let name = format!("{half}/Joint/{wire}/{step}");
            out.entry([half, to]).or_default().push(name);
        }
    }
    Ok(out)
}

/// Writes var/manual/split-keyboard-web.glb and the places of its shapes beside it.
pub fn write() -> Result<()> {
    let folder = guide::folder();
    let source = glb::read(&folder.join("split-keyboard.glb")).context("Run guide first")?;
    let joints = matrix_joints()?;
    let mut scene = Scene {
        source,
        meshes: Meshes::new(),
        layout: IndexMap::new(),
        nodes: vec![],
        sockets: IndexMap::new(),
        r: 0,
    };
    for r in [0, 1] {
        scene.r = r;
        scene.half(&half(r), &joints)?;
    }
    scene.outlet();
    let mut ids = IndexSet::new();
    for node in &scene.nodes {
        ensure!(ids.insert(&node.part.id), "Two parts {}", node.part.id);
    }
    glb::write(&folder.join("split-keyboard-web.glb"), &scene.meshes)?;
    let nodes = serde_json::to_vec(&scene.nodes)?;
    std::fs::write(folder.join("split-keyboard-web.json"), nodes)?;
    println!("{} shapes, {} parts", scene.layout.len(), scene.nodes.len());
    Ok(())
}
