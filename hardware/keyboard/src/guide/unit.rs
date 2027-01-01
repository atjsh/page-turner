//! One case with its keys, wires and electronics.
use super::{
    Guide, Kit, blob, controller, diode, marked, of, placed, socket,
    wires::{Cover, Wire, drawn},
};
use crate::{
    Case,
    bay::Bay,
    covers, cyl,
    fasteners::{bolt, saddle},
    keys::Key,
    slope,
};
use anyhow::Result;
use cad::{glb::Mesh, *};
use glam::{DVec2, DVec3, dvec3};
use indexmap::IndexMap;
use key_table::Diode;
use rayon::prelude::*;

pub struct Layout<'a> {
    pub tag: &'static str,
    pub case: &'a Case,
    pub deck: &'a M,
    pub base: &'a M,
    pub keys: Vec<&'a Key>,
    /// It has two keys of the same name, so their names begin with the side.
    pub both: bool,
    /// How much higher a switch stands than the others.
    pub lift: fn(&Key) -> f64,
    /// The dot in a cover, if it has one.
    pub dot: fn(&Key) -> Option<[f64; 2]>,
}

impl Layout<'_> {
    /// Name of a key in wires.csv and in its parts.
    pub fn name(&self, k: &Key) -> String {
        let side = if self.both && doubled(k) {
            &k.id[..1]
        } else {
            ""
        };
        side.to_owned() + &k.name
    }

    pub fn key(&self, g: &mut Guide, k: &Key, diodes: Option<&[Diode]>, kit: &Kit) -> Result<()> {
        let s = self.tag;
        if k.cover() {
            let dot = (self.dot)(k);
            let solids = (covers::lid(k, dot), dot.map_or_else(M::empty, covers::mark));
            let name = [&format!("{s}/Cover"), &k.id[..]];
            marked(g, name, solids, 8.0, 0.02, DVec3::ZERO);
            return Ok(());
        }
        let place = |x, y, z| {
            let dot = block(-0.01, 0.01, -0.01, 0.01, 0., 0.02);
            placed(&dot, dvec3(x, y, z), 0.)
        };
        let key = &self.name(k);
        let ([x, y], short) = (k.stem, kit.short.get(&k.name).unwrap_or(&k.name));
        // Of two names alike only the last part is written on a drawing.
        let side = if self.both {
            format!("{}/", &k.id[..1])
        } else {
            String::new()
        };
        g.key(format!("{s}/Name/{side}{short}"), place(x, y, -4.));
        let at = dvec3(k.x, k.y, 0.);
        marked(g, [&format!("{s}/Cap"), key], kit.cap(k), 9.8, 0.01, at);
        g.key(format!("{s}/Cap name/{side}{short}"), place(k.x, k.y, 9.));
        for (part, q) in switch::parts() {
            g.key(
                format!("{s}/Switch/{key}/{part}"),
                placed(q, dvec3(x, y, 0.), k.turn.into()),
            );
        }
        if let Some(diodes) = diodes {
            let d = of(diodes, &k.id)?;
            let tab = DVec2::new(d.tab_x, d.tab_y);
            let at = dvec3(x, y, (self.lift)(k));
            let end = socket(g, &format!("{s}/Socket/{key}"), k.turn, tab, at);
            let way = DVec2::new(d.way_x, d.way_y);
            let at = dvec3(d.x, d.y, d.z);
            diode(g, &format!("{s}/Diode/{key}"), at, way, end, 0.);
            g.key(format!("{s}/Joint/D/{key}"), &blob(end, 1.3));
        }
        if let Some(at) = k.stabiliser {
            let solids = stabiliser::stab(at, y, k.wire_rear(), switch::SEAT);
            for (part, q) in ["Frame", "Stems", "Wire"].iter().zip(&solids) {
                g.key(format!("{s}/Stab/{key}/{part}"), q);
            }
        }
        Ok(())
    }
}

/// The case, what lies in it and where. The Split Keyboard Air has two of them.
pub struct Unit<'a> {
    pub layout: Layout<'a>,
    pub slider: &'a M,
    pub bays: &'a [Bay; 2],
    /// Middle of each holder, and its turn.
    pub cells: [[f64; 2]; 2],
    /// Of the case: x, y and the turn of the nut.
    pub screws: Vec<[f64; 3]>,
    /// x of the XIAO.
    pub port: f64,
    /// Side of the wall beside the XIAO. Wires leave it the other way.
    pub wall: Option<f64>,
    /// The pads on the edges of a XIAO Plus that have a wire: name, side and row, D0 is row 0.
    pub edge: &'a [(&'a str, f64, f64)],
    pub plus: bool,
    /// Names of the prints of the battery doors.
    pub doors: [&'static str; 2],
}

impl<'a> std::ops::Deref for Unit<'a> {
    type Target = Layout<'a>;
    fn deref(&self) -> &Self::Target {
        &self.layout
    }
}

/// The keys of both halves that have the same name.
fn doubled(k: &Key) -> bool {
    matches!(k.name.as_str(), "Shift" | "Option" | "Command")
}

impl Unit<'_> {
    /// The printed parts with screws and nuts.
    pub fn shell(&self, g: &mut Guide) {
        let s = self.tag;
        // Simplifying the deck can move the seating faces into the base.
        g.key(format!("{s}/Deck"), self.deck);
        g.key(format!("{s}/Base"), &self.base.light(0.02));
        g.key(format!("{s}/Knob"), &self.slider.light(0.02));
        for (i, &[x, y, turn]) in self.screws.iter().enumerate() {
            let i = i + 1;
            g.key(format!("{s}/Screw/{i}"), &bolt(x, y));
            let [_, nut] = saddle(self.case, x, y, turn);
            g.key(format!("{s}/Case nut/{i}"), &nut);
            let (b, a) = turn.to_radians().sin_cos();
            g.key(
                format!("{s}/Case nut out/{i}"),
                &nut.translate(6. * a, 6. * b, 0.),
            );
        }
    }

    /// The keys with sockets and diodes, the holders, the XIAO and all wires.
    pub fn inside(&self, g: &mut Guide, wires: &[Wire], diodes: &[Diode], kit: &Kit) -> Result<()> {
        for k in &self.keys {
            self.key(g, k, Some(diodes), kit)?;
        }
        self.power(g, kit);
        self.stubs(g);
        self.wires(g, wires)
    }

    /// The holders with cells and doors, and the XIAO.
    fn power(&self, g: &mut Guide, kit: &Kit) {
        let (s, frame) = (self.tag, &self.case.frame);
        let (c, sine) = slope();
        let seat = 13.30 + frame.height() * sine / c;
        for (i, (b, [x, turn])) in self.bays.iter().zip(self.cells).enumerate() {
            let (i, at) = (i + 1, dvec3(x, seat, 6.86));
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
        let at = dvec3(self.port, frame.rear() - 1.525, 2.72);
        controller(g, &format!("{s}/XIAO"), &kit.xiao, at, self.plus);
    }

    /// The wires as they leave the XIAO.
    fn stubs(&self, g: &mut Guide) {
        let tag = self.tag;
        let row = |i: usize| 7.62 - 2.54 * i as f64;
        let mut pads: Vec<_> = (0..7).map(|i| (format!("D{i}"), -1., row(i))).collect();
        let right = ["5V", "GND", "3V3", "D10", "D9", "D8", "D7"]
            .into_iter()
            .enumerate();
        pads.extend(right.map(|(i, n)| (n.into(), 1., row(i))));
        pads.extend(self.edge.iter().map(|&(n, s, y)| (n.into(), s, y)));
        for (n, s, y) in pads {
            let a = dvec3(self.port + 8.2 * s, self.case.frame.rear() - 12. + y, 3.0);
            let off = |x: f64, z: f64| a - dvec3(s * x, 0., z);
            // The connector is in the way of the first two.
            let long = if y > 4. { 3.4 } else { 8. };
            let way = if self.wall.is_some_and(|wall| s * wall > 0.) {
                vec![off(long, -2.6), off(2.6, -2.6), off(1.2, -1.), a]
            } else {
                vec![a, off(-7., 0.)]
            };
            g.wire(format!("{tag}/Stub/{n}"), &way);
            let d = if s.abs() == 1. { 1.5 } else { 0.9 };
            g.floor(
                format!("{tag}/Stub joint/{n}"),
                &blob(a - dvec3(0., 0., 0.25), d),
            );
        }
    }
    fn wires(&self, g: &mut Guide, wires: &[Wire]) -> Result<()> {
        let s = self.tag;
        let cover = Cover::new(g, s);
        let drawn: Vec<_> = wires
            .par_iter()
            .map(|w| drawn(w, s, &g.frame, &cover))
            .collect::<Result<_>>()?;
        for w in drawn {
            w.put(g);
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
        Ok(())
    }
}

/// The base of a unit behind its deck that lies face down, rear edge to rear edge with 2 mm between them. `bench` are
/// y and z that turn over to 0. `groups` are the parts in the base that have no name of the unit, first the board.
pub fn behind(g: &mut Guide, tag: &str, groups: &[&str], bench: [f64; 2]) {
    let mut kept = ["Base", "Knob", "XIAO/", "Joint/XIAO/"]
        .map(|n| format!("{tag}/{n}"))
        .to_vec();
    kept.extend(groups.iter().map(|n| format!("{n}/")));
    let left_out = ["/Stub/", "/End/", "/Wire/", "/Leads"];
    for (name, Mesh { points, faces }) in g.parts.clone() {
        if !kept.iter().any(|k| name.starts_with(k)) || left_out.iter().any(|k| name.contains(k)) {
            continue;
        }
        let by = g.place(&name);
        let turned = |[x, y, z]: [f64; 3]| [x - by, bench[0] - y, bench[1] - z];
        let points = points.into_iter().map(turned).collect();
        let rest = name
            .strip_prefix(&format!("{tag}/"))
            .unwrap_or(&name)
            .replace(&format!("{}/", groups[0]), "Port/");
        g.key(format!("{tag}/Back/{rest}"), Mesh { points, faces });
    }
}
