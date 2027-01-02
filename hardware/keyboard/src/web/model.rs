//! The shapes of a website model, where they stand, and the parts that all keyboards have.
use crate::{
    bay::{DOOR_HEAD, DOOR_NUT},
    fasteners,
    guide::folder,
    *,
};
use anyhow::{Result, ensure};
use cad::{
    glb::{self, Mesh, Meshes},
    *,
};
use indexmap::{IndexMap, IndexSet};
use serde::Serialize;
use std::{f64::consts::PI, path::Path};

pub const NYLON: &str = "White nylon";
pub const STEEL: &str = "Steel";
/// Height of the back of a holder, which opens down.
const BACK: f64 = 6.86;

#[derive(Serialize, Default)]
pub struct Part {
    id: String,
    name: &'static str,
    half: &'static str,
    size: [f64; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    key: Option<String>,
    /// Where the wire of a wide key turns in the deck, to the rear and up from its bar.
    #[serde(skip_serializing_if = "Option::is_none")]
    hinge: Option<[f64; 2]>,
    /// The way out of a cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    out: Option<[f64; 3]>,
    /// Size without solder, where that differs.
    #[serde(skip_serializing_if = "Option::is_none")]
    bare: Option<[f64; 3]>,
}
impl Part {
    /// It belongs to this key.
    pub fn of(self, key: &str) -> Self {
        let key = Some(key.to_owned());
        Self { key, ..self }
    }
    pub fn turns(self, at: [f64; 2]) -> Self {
        let hinge = Some(at);
        Self { hinge, ..self }
    }
    pub fn out(self, way: [f64; 3]) -> Self {
        let out = Some(way);
        Self { out, ..self }
    }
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
pub struct At {
    origin: [f64; 3],
    turn: f64,
    level: bool,
}
pub fn tilted(origin: [f64; 3], turn: f64) -> At {
    At {
        origin,
        turn,
        level: false,
    }
}
pub fn level(origin: [f64; 3], turn: f64) -> At {
    At {
        level: true,
        ..tilted(origin, turn)
    }
}
pub fn part(name: &'static str, id: String) -> Part {
    Part {
        name,
        id,
        ..Default::default()
    }
}

pub type Pieces = Vec<(&'static str, Mesh)>;

pub fn pieces<const N: usize>(q: [(&'static str, M); N]) -> Pieces {
    q.into_iter().map(|(mat, q)| (mat, (&q).into())).collect()
}
fn round(p: [f64; 3], digits: i32) -> [f64; 3] {
    let k = 10f64.powi(digits);
    p.map(|v| (v * k).round_ties_even() / k)
}
fn span([low, high]: [[f64; 3]; 2]) -> [f64; 3] {
    [0, 1, 2].map(|k| high[k] - low[k])
}
/// Solder.
pub fn bead(p: DVec3, radius: f64) -> M {
    M::sphere(radius, 8)
        .scale(1., 1., 0.7)
        .translate(p.x, p.y, p.z)
}
fn screw() -> M {
    fasteners::screw(0., 0., 0.).light(0.055)
}
fn nut() -> Pieces {
    pieces([(STEEL, fasteners::nut(3.2, 1.30).light(0.02))])
}
/// Port of a USB module: shield round an opening, the tongue and its contacts.
pub fn usb(frame: &Frame, x: f64, body: &M) -> [(&'static str, M); 3] {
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

/// A holder in the model.
pub struct Holder<'a> {
    /// Its middle and the turn that brings the positive tab from +x to its side.
    pub x: f64,
    pub turn: f64,
    /// It lies this much further to the rear.
    pub back: f64,
    /// Doors of one name are the same print.
    pub door: &'a str,
    /// Solder on its tabs, from its middle.
    pub solder: &'a [DVec3],
    /// Height and turn of the nut of the door.
    pub nut: [f64; 2],
}
/// The usual one.
pub const NUT: [f64; 2] = [DOOR_NUT, 30.];

/// Left ends of cases of these widths side by side round the middle.
pub fn beside(widths: &[f64]) -> Vec<f64> {
    const GAP: f64 = 6.;
    let all = widths.iter().sum::<f64>() + GAP * (widths.len() - 1) as f64;
    let before = |i: usize| widths[..i].iter().map(|w| w + GAP).sum::<f64>();
    (0..widths.len()).map(|i| before(i) - all / 2.).collect()
}

pub struct Model {
    meshes: Meshes,
    /// Materials of each shape.
    layout: IndexMap<String, Vec<&'static str>>,
    nodes: Vec<Node>,
    /// The middle of the mouth of each port.
    ports: IndexMap<&'static str, Vec<[f64; 3]>>,
    side: &'static str,
    frame: Frame,
    left: f64,
    /// Extra pitch of the entire assembly around a line on the inner floor (y, radians).
    pub floor_tilt: Option<(f64, f64)>,
}

impl Model {
    /// For the case of this name with its left end at x = `left`.
    pub fn new(side: &'static str, frame: Frame, left: f64) -> Self {
        Self {
            meshes: Meshes::new(),
            layout: IndexMap::new(),
            nodes: vec![],
            ports: IndexMap::new(),
            side,
            frame,
            left,
            floor_tilt: None,
        }
    }
    /// Goes on with another case.
    pub fn next(&mut self, side: &'static str, frame: Frame, left: f64) {
        (self.side, self.frame, self.left) = (side, frame, left);
    }
    pub fn has(&self, shape: &str) -> bool {
        self.layout.contains_key(shape)
    }
    pub fn shape(&mut self, shape: &str, solids: impl FnOnce() -> Pieces) {
        if self.has(shape) {
            return;
        }
        let solids = solids();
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
    /// The place of an origin on the website.
    fn stand(&self, &At { origin, level, .. }: &At) -> [f64; 3] {
        let (sin, cos) = (PI / 60.).sin_cos();
        let (s, c) = if level { (0., 1.) } else { (sin, cos) };
        let [x, y, z] = origin;
        let lift = if level { 0. } else { self.frame.height() };
        let p = dvec3(
            x + self.left,
            y * c - z * s - D * cos / 2.,
            y * s + z * c + self.frame.pocket + lift,
        );
        let Some((y, pitch)) = self.floor_tilt else {
            return p.to_array();
        };
        let pivot = dvec3(0., y - D * cos / 2., 0.);
        (glam::DMat3::from_rotation_x(pitch) * (p - pivot) + pivot).to_array()
    }
    /// A port on the board, for the cables of the website.
    pub fn port(&mut self, name: &'static str, mouth: [f64; 3]) {
        let at = round(self.stand(&tilted(mouth, 0.)), 2);
        self.ports.entry(name).or_default().push(at);
    }
    /// Puts a shape. `bare` are the materials of the loose part as the parts list describes it.
    pub fn put(&mut self, mut part: Part, shape: &str, at: At, bare: &[&str]) {
        part.half = self.side;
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
        let mut rotation = [[a, -b, 0.], [c * b, c * a, -s], [s * b, s * a, c]];
        let place = |p: [f64; 3], m: &[[f64; 3]; 3]| {
            [0, 1, 2].map(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2])
        };
        let position = self.stand(&at);
        if let Some((_, pitch)) = self.floor_tilt {
            let turn = glam::DMat3::from_rotation_x(pitch);
            if part.name == "Base" && at.level && at.turn == 0. {
                // Like its print it lies as on the desk, and it has that size.
                for mat in &self.layout[shape] {
                    let mesh = self
                        .meshes
                        .get_mut(&format!("{shape}/{mat}"))
                        .expect("a mesh");
                    for p in &mut mesh.points {
                        *p = (turn * DVec3::from(*p)).to_array().map(|v| v as f32 as f64);
                    }
                }
                part.size = round(self.size(shape, None), 6);
            } else {
                let axes = glam::DMat3::from_cols_array_2d(&rotation).transpose();
                rotation = (turn * axes).transpose().to_cols_array_2d();
            }
        }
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
    pub fn add(&mut self, name: &'static str, id: String, shape: &str, at: At, solids: Pieces) {
        self.shape(shape, || solids);
        self.put(part(name, id), shape, at, &[]);
    }
    /// A part of one material that only this case has.
    pub fn print(&mut self, name: &'static str, word: &str, at: At, q: M) {
        let id = format!("{word}-{}", self.side);
        self.add(name, id.clone(), &id, at, pieces([(NYLON, q)]));
    }

    /// A case screw, which goes in from above, unlike those of the doors, and its nut.
    pub fn screw(&mut self, i: usize, bolt: [f64; 3], nut_at: [f64; 3], turn: f64) {
        let side = self.side;
        let q = pieces([(STEEL, screw().rotate(180., 0., 0.))]);
        self.add(
            "Screw",
            format!("screw-{side}{i}"),
            "bolt",
            tilted(bolt, 0.),
            q,
        );
        let id = format!("nut-{side}{i}");
        self.add("Nut", id, "nut", tilted(nut_at, turn), nut());
    }

    /// The holder of a cell with its door, whose screw stands at `screw`, and its nut.
    pub fn bay(&mut self, i: usize, door: &M, screw: [f64; 2], holder: &Holder) {
        let frame = self.frame;
        let slope = (PI / 60.).sin() / (PI / 60.).cos();
        let (x, tag) = (holder.x, format!("{}{i}", self.side));
        let y = 13.30 + holder.back + frame.height() * slope;
        // The holder, its two springs and the cell share one origin, for the way in `cell.json`.
        let (shape, at) = (format!("holder-{tag}"), || level([x, y, BACK], holder.turn));
        let down = |q: &M| q.rotate(180., 0., 0.).light(0.03);
        let [body, contacts, spring, leaf] = cad::cell::holder().map(|(_, q)| down(&q));
        self.shape(&shape, || {
            let solder: Vec<_> = holder.solder.iter().map(|&p| bead(p, 0.55)).collect();
            pieces([
                ("Brown PPA", body.light(0.05)),
                ("Nickel", contacts),
                ("Solder finish", union(&solder).rotate(0., 0., -holder.turn)),
            ])
        });
        let part = part("Battery holder", shape.clone());
        self.put(part, &shape, at(), &["Brown PPA", "Nickel"]);
        for (name, word, q) in [
            ("Battery spring", "spring", spring),
            ("Battery leaf", "leaf", leaf),
        ] {
            let q = pieces([("Nickel", q)]);
            self.add(name, format!("{shape}-{word}"), word, at(), q);
        }
        let cell = pieces([("Nickel", down(&cad::cell::cell()).light(0.06))]);
        self.add("Battery", format!("cell-{tag}"), "battery", at(), cell);
        let door = pieces([(NYLON, frame.to_floor(door).translate(-x, 0., 0.))]);
        self.add(
            "Battery door",
            format!("door-{tag}"),
            &format!("door-{}", holder.door),
            level([x, 0., 0.], 0.),
            door,
        );
        let [x, y] = [screw[0], screw[1] + frame.height() * slope];
        self.add(
            "Door screw",
            format!("door-screw-{tag}"),
            "screw",
            level([x, y, DOOR_HEAD], 0.),
            pieces([(STEEL, self::screw())]),
        );
        self.add(
            "Door nut",
            format!("door-nut-{tag}"),
            "nut",
            level([x, y, holder.nut[0]], holder.nut[1]),
            nut(),
        );
    }

    /// The controller with its port at x, `low` under the usual height. `lands` are gold like the pins of its two rows.
    pub fn controller(&mut self, [x, low]: [f64; 2], case: &Case, lands: &M, solder: &[DVec3]) {
        let module = xiao::xiao(case, x);
        let floor = |name: &str| case.frame.to_floor(&module[name]);
        let f = case.frame.rear();
        let pins: Vec<_> = (0..7)
            .flat_map(|i| [-1., 1.].map(|s| (x + s * 8., f - 20.25 + i as f64 * 2.54)))
            .map(|(x, y)| block(x - 0.70, x + 0.70, y, y + 1.50, 2.72, 2.78))
            .collect();
        let pins = &union(&pins) + lands;
        let [shell, package, gold] = usb(&case.frame, x, &floor("inshell"));
        let solder: Vec<_> = solder.iter().map(|&p| bead(p, 0.55)).collect();
        let module = [
            shell,
            package,
            (gold.0, &gold.1 + &pins),
            ("Solder finish", union(&solder)),
            ("XIAO black", floor("inboard")),
            ("Shield steel", floor("inshield")),
        ]
        .map(|(mat, q)| (mat, q.translate(-x, 0., -low)));
        let shape = format!("controller-{}", self.side);
        self.shape(&shape, || pieces(module));
        let part = part("Controller", shape.clone());
        let bare = ["XIAO black", "Shield steel", "Connector shield", "Package"];
        self.put(part, &shape, level([x, 0., 0.], 0.), &bare);
    }

    /// The printed knob of the power switch at x, and the bought switch behind it from its middle.
    pub fn power(&mut self, x: f64, knob: &M, switch: [M; 2], at: At) {
        let side = self.side;
        let knob = self.frame.to_floor(knob).translate(-x, 0., 0.);
        self.add(
            "Power knob",
            format!("knob-{side}"),
            "knob",
            level([x, 0., 0.], 0.),
            pieces([(NYLON, knob)]),
        );
        let [body, lever] = switch;
        self.add(
            "Power switch",
            format!("power-switch-{side}"),
            "power-switch",
            at,
            pieces([("Nickel", body), ("Package", lever)]),
        );
    }

    /// Place the website parts in the floor frame for the guide, keeping materials separate.
    pub fn draw(&self, guide: &mut guide::Guide) {
        let offset = [0., D * slope().0 / 2., -self.frame.pocket];
        for node in &self.nodes {
            for material in &self.layout[&node.shape] {
                let mut mesh = self.meshes[&format!("{}/{material}", node.shape)].clone();
                for point in &mut mesh.points {
                    let p = DVec3::from(*point);
                    *point = [0, 1, 2]
                        .map(|i| p.dot(node.rotation[i].into()) + node.position[i] + offset[i]);
                }
                guide.floor(format!("{}/{material}", node.part.id), mesh);
            }
        }
    }

    /// Writes var/manual/<product>-web.glb and the places of its shapes beside it.
    pub fn write(&self, product: &str) -> Result<()> {
        let mut ids = IndexSet::new();
        for node in &self.nodes {
            ensure!(ids.insert(&node.part.id), "Two parts {}", node.part.id);
        }
        let file = |end: &str| folder().join(format!("{product}-web.{end}"));
        glb::write(&file("glb"), &self.meshes)?;
        std::fs::write(file("json"), serde_json::to_vec(&self.nodes)?)?;
        if !self.ports.is_empty() {
            let file = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../{product}/enclosure/ports.json"));
            std::fs::write(file, serde_json::to_string(&self.ports)? + "\n")?;
        }
        println!("{} shapes, {} parts", self.layout.len(), self.nodes.len());
        Ok(())
    }
}
