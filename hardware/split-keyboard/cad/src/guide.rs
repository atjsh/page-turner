//! Parts of the Split Keyboard for the drawings and 3D steps of its guides: var/manual/split-keyboard.glb and
//! split-keyboard.routes.json. The XIAO, power switch and cell come from the copy that the Blender run of
//! hardware/page-turner/manual/bought.py leaves in var/manual. Run that first.
//!
//! All in the floor frame, so the desk is at z = -0.5. The left half starts at x = 0, the right one at x = RIGHT.
//! Names begin with L/, R/, Port/ (right board), Power/ (left board), Outlet/ (Adafruit 4396) or Under/ (4396 turned
//! over). The other groups lie elsewhere: Bare/ one socket for each diode shape, Loose/ parts for the lists at the
//! start, Tab/ the holders on the bench with the wires at their tabs, each of which leaves the way it goes on in the
//! case, Reach/ and Reach left/ the XIAO on the bench, Bench/ the holders of the left half behind its board, Use/ what the user guide shows around the finished keyboard.
//! In both halves, Open/ are the wires while the deck stands up behind the base, Back/ is the open base behind the
//! deck, and Name/ marks each key.
//! wires.csv holds the routes and diodes.csv the diodes, both in the key frame.
pub mod board;
mod loose;
pub mod wires;

use crate::case::{self, *};
use anyhow::{Context, Result, ensure};
use cad::{
    glb::{self, Mesh, Meshes},
    leaded::{between, tapered, tube, wire},
    *,
};
use glam::{DVec2, DVec3, dvec3};
use indexmap::IndexMap;
use key_table::Diode;
use keyboard::{
    U,
    board::{PCB, top},
    cyl,
    fasteners::{bolt, saddle},
    keys::Key,
    seats::rects,
    slope,
};
use rayon::prelude::*;
use serde::Serialize;
use std::{collections::BTreeMap, path::PathBuf};
use wires::{Cover, WIRE, Wire, drawn, rounded};

pub const RIGHT: f64 = 7.25 * U + 5.;

/// Where the guides look for their parts.
pub fn folder() -> PathBuf {
    enclosure().join("../../../var/manual")
}

/// The centre line of a wire for the 3D steps, before a drawing flattens or hides any of it.
#[derive(Serialize)]
struct Route {
    points: Vec<[f64; 3]>,
    diameter: f64,
}

#[derive(Default)]
pub struct Guide {
    parts: Meshes,
    routes: IndexMap<String, Route>,
}

/// To a tenth of a micrometre.
fn rounded4(p: DVec3) -> [f64; 3] {
    p.to_array().map(|v| (v * 1e4).round_ties_even() / 1e4)
}

impl Guide {
    fn insert(&mut self, name: String, mesh: Mesh) {
        assert!(
            self.parts.insert(name.clone(), mesh).is_none(),
            "{name} twice"
        );
    }
    /// A part in the floor frame. Every group has its own place.
    fn floor(&mut self, name: impl Into<String>, q: impl Into<Mesh>) {
        let (name, mut mesh) = (name.into(), q.into());
        let mut group = name.split('/');
        let x = match group.next().unwrap() {
            "R" | "Port" | "Reach" | "Outlet" | "Under" => RIGHT,
            // Seen from below, 1 comes first.
            "Bare" => -240. - 30. * group.next().unwrap().parse::<f64>().unwrap(),
            "Loose" => -240.,
            _ => 0.,
        };
        mesh.shift([x, 0., 0.]);
        self.insert(name, mesh);
    }
    /// A part in the key frame.
    fn key(&mut self, name: impl Into<String>, q: impl Into<Mesh>) {
        let mut mesh = q.into();
        for p in &mut mesh.points {
            *p = on_floor((*p).into()).to_array();
        }
        self.floor(name, mesh);
    }
    fn wire(&mut self, name: impl Into<String>, points: &[DVec3]) {
        self.floor(name, tube(&rounded(points, 1.5), WIRE));
    }
    /// A wire of the 3D steps that ends in a joint.
    fn long_wire(&mut self, name: String, points: &[DVec3], joint: &str) -> Result<()> {
        self.course(&name, &rounded(points, 1.5), WIRE);
        let end = self.joint(joint)?;
        self.routes[&name].points.push(end);
        self.wire(name, points);
        Ok(())
    }
    fn course(&mut self, name: &str, points: &[DVec3], diameter: f64) {
        let left = ["L/", "Reach left/", "Bench/"]
            .iter()
            .any(|s| name.starts_with(s));
        let by = dvec3(if left { 0. } else { RIGHT }, 0., 0.);
        let points = points.iter().map(|&p| rounded4(p + by)).collect();
        self.routes.insert(name.into(), Route { points, diameter });
    }
    fn ends(&mut self, name: &str, [first, last]: [[f64; 3]; 2]) -> Result<()> {
        let route = self
            .routes
            .get_mut(name)
            .with_context(|| format!("no way of {name}"))?;
        let n = route.points.len() - 1;
        (route.points[0], route.points[n]) = (first, last);
        Ok(())
    }
    /// The middle of a part.
    fn joint(&self, name: &str) -> Result<[f64; 3]> {
        let mesh = self
            .parts
            .get(name)
            .with_context(|| format!("no part {name}"))?;
        let [low, high] = mesh.bounds().map(DVec3::from);
        Ok(rounded4((low + high) / 2.))
    }
}

/// Key frame to floor frame.
fn on_floor(p: DVec3) -> DVec3 {
    let (c, s) = slope();
    dvec3(
        p.x,
        p.y * c - p.z * s,
        p.y * s + p.z * c + case(0).frame.height(),
    )
}

/// Turned about z, then moved.
fn placed(q: impl Into<Mesh>, at: DVec3, turn: f64) -> Mesh {
    let (s, c) = turn.to_radians().sin_cos();
    let mut mesh = q.into();
    for p in &mut mesh.points {
        let [x, y, z] = *p;
        *p = [x * c - y * s + at.x, x * s + y * c + at.y, z + at.z];
    }
    mesh
}

fn blob(p: DVec3, d: f64) -> M {
    M::sphere(d / 2., 24)
        .scale(1., 1., 0.7)
        .translate(p.x, p.y, p.z)
}

/// Parts used in several places.
pub struct Kit {
    /// The XIAO, shield up.
    xiao: Vec<(String, Mesh)>,
    /// Power switch on the board: body and lever.
    power: [(&'static str, Mesh); 2],
    /// Opening down, z from the solder side of the tabs.
    holder: [(&'static str, M); 2],
    cell: Vec<(String, Mesh)>,
    /// Every shape of a cap, and its dots.
    caps: BTreeMap<&'static str, [M; 2]>,
    /// Short names of keys.
    short: BTreeMap<String, String>,
}

impl Kit {
    /// Parts of the Page Turner model, each in a frame that suits this keyboard, and the caps.
    fn new() -> Result<Self> {
        let source = glb::read(&folder().join("page-turner-blend.glb"))
            .context("Run blender -b -P hardware/page-turner/manual/bought.py first")?;
        let part = |n: &str| {
            source
                .get(n)
                .with_context(|| format!("page-turner.blend has no {n}"))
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
        let [housing, contacts] = leaded::cell_holder().map(|q| q.rotate(180., 0., 0.));
        let shapes = keycaps::SHAPES.par_iter();
        let names = std::fs::read_to_string(manual().join("key-names.json"))?;
        Ok(Self {
            xiao: xiao.into_iter().collect::<Result<_>>()?,
            power: [
                ("Body", over("SW1", by)?),
                ("Lever", over("SW1 lever", by)?),
            ],
            holder: [("Body", housing), ("fine/Contacts", contacts)],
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
    fn cap(&self, key: &Key) -> (M, M) {
        let [cap, dots] = &self.caps[key.cap.as_str()];
        let turn = keycaps::turn(key.turned);
        (cap.rotate(0., 0., turn), dots.rotate(0., 0., turn))
    }
}

fn manual() -> PathBuf {
    enclosure().join("../manual")
}

fn controller(g: &mut Guide, name: &str, xiao: &[(String, Mesh)], at: DVec3, plus: bool) {
    for (part, mesh) in xiao {
        g.floor(format!("{name}/{part}"), placed(mesh.clone(), at, 0.));
    }
    if plus {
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
}

/// A socket at the switch, and where the diode is soldered to it. The tab nearest to `tab` gets the diode.
fn socket(g: &mut Guide, name: &str, turn: i32, tab: DVec2, at: DVec3) -> DVec3 {
    let r = rects(turn);
    let [a, b] = [0, 1].map(|i| block(r[i][0], r[i][1], r[i][2], r[i][3], -3.4, -1.6));
    let [c, d] = switch::PINS.map(|p| {
        let [x, y] = keyboard::rot(p, turn);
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
fn diode(g: &mut Guide, name: &str, at: DVec3, way: DVec2, tab: DVec3, long: f64) {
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

fn of<'a>(diodes: &'a [Diode], key: &str) -> Result<&'a Diode> {
    let found = diodes.iter().find(|d| d.key == key);
    found.with_context(|| format!("no diode for {key}"))
}

/// A keycap or cover, and the dots under its roof as a part of their own, so that a figure can fill them.
fn marked(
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
    g.key(
        format!("{kind}/{name}"),
        placed(&q.simplify(coarse), at, 0.),
    );
}

/// One half with its wires.
fn half(r: usize, wires: &[Wire], diodes: &[Diode], kit: &Kit) -> Result<Guide> {
    let (g, s, case) = (&mut Guide::default(), ["L", "R"][r], &case::case(r));
    let all = case::half(r);
    // Simplifying the deck can move the seating faces into the base.
    g.key(format!("{s}/Deck"), &all.deck);
    g.key(format!("{s}/Base"), &all.base.simplify(0.02));
    g.key(format!("{s}/Knob"), &all.parts["button"].simplify(0.02));
    for (i, &[x, y, turn]) in BOSSES[r].iter().enumerate() {
        let i = i + 1;
        g.key(format!("{s}/Screw/{i}"), &bolt(x, y));
        let [_, nut] = saddle(case, x, y, turn);
        g.key(format!("{s}/Case nut/{i}"), &nut);
        let (b, a) = turn.to_radians().sin_cos();
        g.key(
            format!("{s}/Case nut out/{i}"),
            &nut.translate(6. * a, 6. * b, 0.),
        );
    }
    if r == 1 {
        // A toothpick at the slot of a nut for a battery door.
        let (tip, way) = (dvec3(137.69, 7.3, 5.0), dvec3(0.35, 0.6, -0.72));
        let stick = &tapered(tip, tip + way * 5., 0.3, 1.8, 24)
            + &between(tip + way * 5., tip + way * 55., 1.8, 20);
        g.floor("R/Toothpick", &stick);
        // The tape folded over the edge of the tab of Fn that faces Enter.
        g.floor("R/Fn tape", &block(150.68, 151.9, 36.4, 39.05, 5.6, 6.2));
    }

    let place = |x, y, z| {
        placed(
            &block(-0.01, 0.01, -0.01, 0.01, 0., 0.02),
            dvec3(x, y, z),
            0.,
        )
    };
    for k in rows(r) {
        let key = &k.name;
        if k.cover() {
            let solids = (lid(k), mark(k).unwrap_or_else(M::empty));
            marked(
                g,
                [&format!("{s}/Cover"), &k.id],
                solids,
                8.0,
                0.02,
                DVec3::ZERO,
            );
            continue;
        }
        let ([x, y], short) = (k.stem, kit.short.get(key).unwrap_or(key));
        g.key(format!("{s}/Name/{short}"), place(x, y, -4.));
        marked(
            g,
            [&format!("{s}/Cap"), key],
            kit.cap(k),
            9.8,
            0.01,
            dvec3(k.x, k.y, 0.),
        );
        g.key(format!("{s}/Cap name/{short}"), place(k.x, k.y, 9.));
        for (part, q) in switch::parts() {
            g.key(
                format!("{s}/Switch/{key}/{part}"),
                placed(q, dvec3(x, y, 0.), k.turn.into()),
            );
        }
        let d = of(diodes, &k.id)?;
        let tab = DVec2::new(d.tab_x, d.tab_y);
        let end = socket(
            g,
            &format!("{s}/Socket/{key}"),
            k.turn,
            tab,
            dvec3(x, y, lift(k)),
        );
        let way = DVec2::new(d.way_x, d.way_y);
        diode(
            g,
            &format!("{s}/Diode/{key}"),
            dvec3(d.x, d.y, d.z),
            way,
            end,
            0.,
        );
        g.key(format!("{s}/Joint/D/{key}"), &blob(end, 1.3));
        if let Some(at) = k.stabiliser {
            let solids = stabiliser::stab(at, y, k.wire_rear(), switch::SEAT);
            for (part, q) in ["Frame", "Stems", "Wire"].iter().zip(&solids) {
                g.key(format!("{s}/Stab/{key}/{part}"), q);
            }
        }
    }

    let (c, sine) = slope();
    let seat = 13.30 + case.frame.height() * sine / c;
    for (i, (b, x)) in all.bays.iter().zip(CELLS[r]).enumerate() {
        let (i, at) = (i + 1, dvec3(x, seat, 6.86));
        let turn = if x == CELLS[0][0] { 180. } else { 0. };
        for (part, q) in &kit.holder {
            g.floor(format!("{s}/Holder/{i}/{part}"), placed(q, at, turn));
        }
        // Closes the opening of the holder.
        g.floor(
            format!("{s}/Blank/{i}"),
            placed(&cyl(0., 0., 9., -0.6, -0.5), at, 0.),
        );
        for (part, mesh) in &kit.cell {
            // The letters upright for someone who holds the keyboard with its front edge toward them.
            g.floor(
                format!("{s}/Cell/{i}/{part}"),
                placed(mesh.clone(), at, 180.),
            );
        }
        g.key(format!("{s}/Door/{i}"), &b.door);
        g.key(format!("{s}/Door screw/{i}"), &b.screw);
        g.key(format!("{s}/Nut/{i}"), &b.nut);
        g.key(format!("{s}/Nut out/{i}"), &b.nut.translate(0., 7., 0.));
    }
    let (port, rear) = (case::controller(r), case.frame.rear());
    controller(
        g,
        &format!("{s}/XIAO"),
        &kit.xiao,
        dvec3(port, rear - 1.525, 2.72),
        r == 1,
    );
    stubs(g, r, port, rear);

    let cover = Cover::new(&g.parts, r);
    let drawn: Vec<_> = wires
        .par_iter()
        .map(|w| drawn(w, &cover))
        .collect::<Result<_>>()?;
    for w in drawn {
        let (name, points, d) = w.course;
        g.course(&name, &points, d);
        for (name, mesh) in w.parts {
            g.key(name, mesh);
        }
    }
    // The ends of the wires by name.
    let mut ends = IndexMap::new();
    for w in wires {
        ends.insert(&w.from, w.route[0]);
        ends.insert(&w.to, w.route[w.route.len() - 1]);
    }
    for (name, p) in ends {
        if let Some((kind @ ("XIAO" | "holder"), rest)) = name.split_once(' ') {
            g.key(format!("{s}/Joint/{kind}/{rest}"), &blob(p, 1.1));
        }
    }
    for w in wires {
        if w.name.len() == 2 && w.name.starts_with(['S', 'C']) {
            let end = w.route[w.route.len() - 1];
            g.key(format!("{s}/Joint/{}/{}", w.name, w.step), &blob(end, 1.3));
        }
    }
    Ok(std::mem::take(g))
}

/// The wires as they leave the XIAO: away from the wall of the case, which is on the side of the outer keys.
fn stubs(g: &mut Guide, r: usize, port: f64, rear: f64) {
    let half = ["L", "R"][r];
    let row = |i: usize| 7.62 - 2.54 * i as f64;
    let mut pads: Vec<_> = (0..7).map(|i| (format!("D{i}"), -1., row(i))).collect();
    let right = ["5V", "GND", "3V3", "D10", "D9", "D8", "D7"]
        .into_iter()
        .enumerate();
    pads.extend(right.map(|(i, n)| (n.into(), 1., row(i))));
    if r == 1 {
        let plus = [
            ("D11", -1.09, 6.35),
            ("D12", -1.09, 3.81),
            ("D13", -1.09, 1.27),
            ("D17", 1.09, -6.35),
        ];
        pads.extend(plus.map(|(n, s, y)| (n.into(), s, y)));
    }
    for (n, s, y) in pads {
        let a = dvec3(port + 8.2 * s, rear - 12. + y, 3.0);
        let off = |x: f64, z: f64| a - dvec3(s * x, 0., z);
        // The connector is in the way of the first two.
        let long = if y > 4. { 3.4 } else { 8. };
        let way = if (s > 0.) == (r == 1) {
            vec![off(long, -2.6), off(2.6, -2.6), off(1.2, -1.), a]
        } else {
            vec![a, off(-7., 0.)]
        };
        g.wire(format!("{half}/Stub/{n}"), &way);
        let d = if s.abs() == 1. { 1.5 } else { 0.9 };
        g.floor(
            format!("{half}/Stub joint/{n}"),
            &blob(a - dvec3(0., 0., 0.25), d),
        );
    }
}

pub fn write() -> Result<()> {
    let wires = wires::read(&manual().join("wires.csv"))?;
    let mut table = csv::Reader::from_path(manual().join("diodes.csv"))?;
    let diodes: Vec<Diode> = table.deserialize().collect::<Result<_, _>>()?;
    ensure!(diodes.len() == 62, "62 keys have a diode");
    let kit = Kit::new()?;
    // wires.csv lists the right half first.
    let of = |s: &str| {
        wires
            .iter()
            .filter(|w| w.half == s)
            .cloned()
            .collect::<Vec<_>>()
    };
    let (left, right) = rayon::join(
        || half(0, &of("L"), &diodes, &kit),
        || half(1, &of("R"), &diodes, &kit),
    );
    let (mut g, right) = (left?, right?);
    g.parts.extend(right.parts);
    g.routes.extend(right.routes);
    board::port(&mut g, &kit, &wires)?;
    board::power_wires(&mut g, &kit, &wires)?;
    board::bench(&mut g, &kit)?;
    loose::behind(&mut g, 0);
    loose::behind(&mut g, 1);
    loose::bare(&mut g, &diodes)?;
    wires::tabs(&mut g, &kit, &wires);
    loose::loose(&mut g, &kit)?;
    loose::stands(&mut g);
    wires::join(&mut g, &wires)?;

    glb::write(&folder().join("split-keyboard.glb"), &g.parts)?;
    let routes = serde_json::to_vec(&g.routes)?;
    std::fs::write(folder().join("split-keyboard.routes.json"), routes)?;
    let triangles: usize = g.parts.values().map(|m| m.faces.len()).sum();
    println!("{} parts, {} k triangles", g.parts.len(), triangles / 1000);
    Ok(())
}
