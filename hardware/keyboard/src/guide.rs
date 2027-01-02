//! Parts of the keyboards for the drawings and 3D steps of their guides. The XIAO, power switch and cell come from the
//! copy that the Blender run of hardware/page-turner-air/manual/bought.py leaves in var/manual. Run that first.
//!
//! All in the floor frame, so the desk is at z = 0 less the place for a magnet ring. The names of a unit begin with
//! its tag. Of them, Open/ are the wires while the deck stands up behind the base, Back/ is the open base behind the
//! deck, and Name/ marks each key. Port/ is the shared board with all its parts.
//! wires.csv holds the routes and diodes.csv the diodes of a product, both in the key frame.
pub mod board;
pub mod desk;
pub mod unit;
pub mod wires;

use crate::{
    Frame,
    board::{PCB, top},
    cyl,
    keys::Key,
    seats::rects,
};
use anyhow::{Context, Result};
use cad::{
    glb::{self, Mesh, Meshes},
    leaded::{between, tube, wire},
    *,
};
use glam::{DVec2, DVec3, dvec3};
use indexmap::IndexMap;
use key_table::Diode;
use rayon::prelude::*;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use wires::{WIRE, rounded};

/// Where the guides look for their parts.
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../var/manual")
}

/// The centre line of a wire for the 3D steps, before a drawing flattens or hides any of it.
#[derive(Serialize)]
pub struct Route {
    pub points: Vec<[f64; 3]>,
    diameter: f64,
}

pub struct Guide {
    pub parts: Meshes,
    pub routes: IndexMap<String, Route>,
    /// How the keys slope in the case.
    pub frame: Frame,
    /// Every group has its own place: x by the name of a part.
    place: fn(&str) -> f64,
}

/// To a tenth of a micrometre.
fn rounded4(p: DVec3) -> [f64; 3] {
    p.to_array().map(|v| (v * 1e4).round_ties_even() / 1e4)
}

impl Guide {
    pub fn new(frame: Frame, place: fn(&str) -> f64) -> Self {
        Self {
            parts: Meshes::new(),
            routes: IndexMap::new(),
            frame,
            place,
        }
    }
    /// Takes in what another one has drawn.
    pub fn extend(&mut self, other: Self) {
        self.parts.extend(other.parts);
        self.routes.extend(other.routes);
    }
    /// Writes both files of a product to var/manual.
    pub fn write(&self, product: &str) -> Result<()> {
        if exact() {
            return glb::write(&folder().join(format!("{product}.exact.glb")), &self.parts);
        }
        glb::write(&folder().join(format!("{product}.glb")), &self.parts)?;
        let routes = serde_json::to_vec(&self.routes)?;
        std::fs::write(folder().join(format!("{product}.routes.json")), routes)?;
        let triangles: usize = self.parts.values().map(|m| m.faces.len()).sum();
        println!(
            "{} parts, {} k triangles",
            self.parts.len(),
            triangles / 1000
        );
        Ok(())
    }
    /// Where the group of a part begins.
    pub fn place(&self, name: &str) -> f64 {
        (self.place)(name)
    }
    pub fn insert(&mut self, name: String, mesh: Mesh) {
        assert!(
            self.parts.insert(name.clone(), mesh).is_none(),
            "{name} twice"
        );
    }
    /// A part in the floor frame.
    pub fn floor(&mut self, name: impl Into<String>, q: impl Into<Mesh>) {
        let (name, mut mesh) = (name.into(), q.into());
        mesh.shift([self.place(&name), 0., 0.]);
        self.insert(name, mesh);
    }
    /// A part in the key frame.
    pub fn key(&mut self, name: impl Into<String>, q: impl Into<Mesh>) {
        let mut mesh = q.into();
        for p in &mut mesh.points {
            *p = self.frame.level((*p).into()).to_array();
        }
        self.floor(name, mesh);
    }
    pub fn wire(&mut self, name: impl Into<String>, points: &[DVec3]) {
        self.floor(name, tube(&rounded(points, 1.5), WIRE));
    }
    /// A wire of the 3D steps that ends in a joint.
    pub fn long_wire(&mut self, name: String, points: &[DVec3], joint: &str) -> Result<()> {
        self.course(&name, &rounded(points, 1.5), WIRE);
        let end = self.joint(joint)?;
        self.routes[&name].points.push(end);
        self.wire(name, points);
        Ok(())
    }
    pub fn course(&mut self, name: &str, points: &[DVec3], diameter: f64) {
        let by = dvec3(self.place(name), 0., 0.);
        let points = points.iter().map(|&p| rounded4(p + by)).collect();
        self.routes.insert(name.into(), Route { points, diameter });
    }
    pub fn ends(&mut self, name: &str, [first, last]: [[f64; 3]; 2]) -> Result<()> {
        let route = self
            .routes
            .get_mut(name)
            .with_context(|| format!("no way of {name}"))?;
        let n = route.points.len() - 1;
        (route.points[0], route.points[n]) = (first, last);
        Ok(())
    }
    /// The middle of a part.
    pub fn joint(&self, name: &str) -> Result<[f64; 3]> {
        let mesh = self
            .parts
            .get(name)
            .with_context(|| format!("no part {name}"))?;
        let [low, high] = mesh.bounds().map(DVec3::from);
        Ok(rounded4((low + high) / 2.))
    }
}

/// Turned about z, then moved.
pub fn placed(q: impl Into<Mesh>, at: DVec3, turn: f64) -> Mesh {
    let (s, c) = turn.to_radians().sin_cos();
    let mut mesh = q.into();
    for p in &mut mesh.points {
        let [x, y, z] = *p;
        *p = [x * c - y * s + at.x, x * s + y * c + at.y, z + at.z];
    }
    mesh
}

pub fn blob(p: DVec3, d: f64) -> M {
    M::sphere(d / 2., 24)
        .scale(1., 1., 0.7)
        .translate(p.x, p.y, p.z)
}

/// Parts used in several places.
pub struct Kit {
    /// The XIAO, shield up.
    pub xiao: Vec<(String, Mesh)>,
    /// Power switch on the board: body and lever.
    pub power: [(&'static str, Mesh); 2],
    /// Opening down, z from the solder side of the tabs.
    pub holder: [(String, M); 4],
    cell: Vec<(String, Mesh)>,
    /// Every shape of a cap, and its dots.
    caps: BTreeMap<&'static str, [M; 2]>,
    /// Short names of keys.
    short: BTreeMap<String, String>,
}

impl Kit {
    /// Parts of the Page Turner Air model, each in a frame that suits this keyboard, and the caps.
    /// `names` is a table of short key names.
    pub fn new(names: &Path) -> Result<Self> {
        let source = glb::read(&folder().join("page-turner-air-blend.glb"))
            .context("Run blender -b -P hardware/page-turner-air/manual/bought.py first")?;
        let part = |n: &str| {
            source
                .get(n)
                .with_context(|| format!("page-turner-air.blend has no {n}"))
        };
        // Turned over by half a turn about y. The file has single precision, and so have the sums.
        let over = |n: &str, by: [f64; 3]| -> Result<Mesh> {
            let mut mesh = part(n)?.clone();
            for p in &mut mesh.points {
                *p = [by[0] - p[0], p[1] + by[1], by[2] - p[2]];
            }
            Ok(mesh)
        };
        let single = |a: f64, b: f64| (a as f32 + b as f32) as f64;

        // Keep the drawing's 0.003 mm offset at the rear of the module.
        let module = part("XIAO board")?;
        let [low, high] = module.bounds();
        let by = [module.centre()[0], single(0.003, -high[1]), low[2]];
        let xiao = leaded::XIAO.map(|n| {
            let own = n.strip_prefix("XIAO ").unwrap_or(n);
            let fine = if ["board", "shield", "USB-C"].contains(&own) {
                ""
            } else {
                "fine/"
            };
            let (first, rest) = own.split_at(1);
            Ok((
                format!("{fine}{}{rest}", first.to_uppercase()),
                over(n, by)?,
            ))
        });

        // Flat on the front of the shared board, lever at ON. The body with its tabs is 0.12 off the origin of the
        // footprint.
        let (body, f) = (part("SW1")?, &PCB.parts["SW1"]);
        let [x, y, _] = body.centre();
        let by = [
            single(f.x, x),
            single(f.y - 0.12, -y),
            single(top(), body.bounds()[1][2]),
        ];

        let [x, y, _] = part("CR2032 positive case")?.centre();
        let cell = source.iter().filter_map(|(n, mesh)| {
            let name = n.strip_prefix("CR2032")?.trim_start();
            Some((
                name.to_owned(),
                placed(mesh.clone(), dvec3(-x, -y, 3.61), 0.),
            ))
        });
        let holder = cell::holder().map(|(part, q)| {
            let fine = if part == "Body" { "" } else { "fine/" };
            (format!("{fine}{part}"), q.rotate(180., 0., 0.))
        });
        let shapes = keycaps::SHAPES.par_iter();
        let names = std::fs::read_to_string(names)?;
        Ok(Self {
            xiao: xiao.into_iter().collect::<Result<_>>()?,
            power: [
                ("Body", over("SW1", by)?),
                ("Lever", over("SW1 lever", by)?),
            ],
            holder,
            cell: cell.collect(),
            caps: shapes
                .map(|k| {
                    (
                        k.name,
                        [keycaps::build(k, keycaps::SLOTS[0].1), keycaps::dots(k)],
                    )
                })
                .collect(),
            short: serde_json::from_str(&names)?,
        })
    }
    /// The cap of a key and its dots, centred on the cap.
    pub fn cap(&self, key: &Key) -> (M, M) {
        let [cap, dots] = &self.caps[key.cap.as_str()];
        let turn = keycaps::turn(key.turned);
        (cap.rotate(0., 0., turn), dots.rotate(0., 0., turn))
    }
}

/// A XIAO nRF52840 Plus with the pads on its edges.
pub fn controller(g: &mut Guide, name: &str, xiao: &[(String, Mesh)], at: DVec3) {
    for (part, mesh) in xiao {
        g.floor(format!("{name}/{part}"), placed(mesh.clone(), at, 0.));
    }
    let pads = [(-1., 0..6), (1., 3..6)].into_iter().flat_map(|(s, some)| {
        some.map(move |i| {
            let (a, b): (f64, f64) = (s * 8.35, s * 8.93);
            let v = 7.62 - 1.27 - 2.54 * i as f64;
            block(a.min(b), a.max(b), v - 0.45, v + 0.45, -1.2, 0.04)
        })
    });
    let pads = union(&pads.collect::<Vec<_>>());
    let at = at.with_y(at.y + 1.525 - 12.);
    g.floor(format!("{name}/fine/Edge pads"), placed(&pads, at, 0.));
}

/// A socket at the switch, and where the diode is soldered to it. The tab nearest to `tab` gets the diode.
pub fn socket(g: &mut Guide, name: &str, turn: i32, tab: DVec2, at: DVec3) -> DVec3 {
    let r = rects(turn);
    let [a, b] = [0, 1].map(|i| block(r[i][0], r[i][1], r[i][2], r[i][3], -3.4, -1.6));
    let [c, d] = switch::PINS.map(|p| {
        let [x, y] = crate::rot(p, turn);
        &cyl(x, y, 1.45, -1.7, -0.35) - &cyl(x, y, 0.55, -3.2, 0.)
    });
    g.key(
        format!("{name}/Body"),
        placed(&union(&[a, b, c, d]), at, 0.),
    );
    let middle = |b: &[f64; 4]| dvec3((b[0] + b[1]) / 2., (b[2] + b[3]) / 2., -2.6) + at;
    let far = |b: &[f64; 4]| middle(b).truncate().distance(tab);
    let mut tabs = [r[2], r[3]];
    tabs.sort_by(|a, b| far(a).total_cmp(&far(b)));
    for (part, [x, end, y, rear]) in ["Diode tab", "Free tab"].iter().zip(tabs) {
        let q = block(x, end, y, rear, -2.5, -2.2);
        g.key(format!("{name}/{part}"), placed(&q, at, 0.));
    }
    middle(&tabs[0])
}

/// `way` points to the socket. `long` lets the lead of the ring side as it comes.
pub fn diode(g: &mut Guide, name: &str, at: DVec3, way: DVec2, tab: DVec3, long: f64) {
    let way = way.extend(0.);
    g.key(
        format!("{name}/Body"),
        &between(at - way * 1.95, at + way * 1.95, 1.95, 32),
    );
    g.key(
        format!("{name}/Ring"),
        &between(at - way * 1.6, at - way * 1.1, 2.0, 32),
    );
    let lead = [at + way * 1.9, at + way * 3., tab - dvec3(0., 0., 0.2)];
    g.key(format!("{name}/Lead"), &wire(&lead, 0.5));
    let end = at - way * (3.4 + long);
    g.key(
        format!("{name}/Ring lead"),
        &between(at - way * 1.9, end, 0.5, 20),
    );
}

pub fn of<'a>(diodes: &'a [Diode], key: &str) -> Result<&'a Diode> {
    let found = diodes.iter().find(|d| d.key == key);
    found.with_context(|| format!("no diode for {key}"))
}

/// A keycap or cover, and the dots under its roof as a part of their own, so that a figure can fill them.
pub fn marked(
    g: &mut Guide,
    [kind, name]: [&str; 2],
    (mut q, dots): (M, M),
    roof: f64,
    coarse: f64,
    at: DVec3,
) {
    if !dots.is_empty() {
        let dots = dots.trim_by_plane([0., 0., -1.], -roof);
        q = &q - &dots;
        g.key(format!("{kind} dots/{name}"), placed(&dots, at, 0.));
    }
    g.key(format!("{kind}/{name}"), placed(&q.light(coarse), at, 0.));
}
