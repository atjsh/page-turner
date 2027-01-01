//! The base: pan with its lip, posts under the board, and the places of the cells and the XIAO.
use super::*;
use crate::{Module, seat};
use anyhow::ensure;
use cad::{Shape as _, knob, union};
use keyboard::{
    PORT_Z,
    shell::{self, NECK},
};
use serde::Deserialize;

/// A bare spot of the board over a post of the floor, one for nearly each key.
#[derive(Deserialize)]
struct Spot {
    x: f64,
    y: f64,
    size_x: f64,
    size_y: f64,
}

/// The posts of the floor. Their roots are wider.
fn posts(site: &Site) -> Result<Vec<M>> {
    let path = site.design.enclosure();
    let path = path.join(format!("{}posts.csv", site.design.prefix));
    let mut table = csv::Reader::from_path(path)?;
    let spots = table.deserialize().collect::<Result<Vec<Spot>, _>>()?;
    let post = |s: &Spot| {
        let (x, y, a, b) = (s.x, s.y, s.size_x / 2., s.size_y / 2.);
        let cells = &site.design.cells;
        ensure!(
            y - b > 27.2 || cells.iter().all(|c| (x - c.x).abs() > 15.5),
            "the post at {x}, {y} stands on a door"
        );
        ensure!(
            site.board.bare([x - a, x + a, y - b, y + b]),
            "the post at {x}, {y} has no bare spot on the board"
        );
        let z = site.case.frame.floor(y) + 0.5;
        let r = 0.35;
        let root = block(x - a - r, x + a + r, y - b - r, y + b + r, z, z + 1.6);
        Ok(&block(x - a, x + a, y - b, y + b, z, LOW - 0.10) + &root)
    };
    spots.iter().map(post).collect()
}

/// The pan with its floor, thinner under the XIAO and where the doors are.
fn pan(site: &Site) -> M {
    let (design, w) = (site.design, site.case.width);
    let Module { x, low, .. } = design.module;
    let ports: Vec<_> = design.outlet.into_iter().chain([x]).collect();
    // A port that lies lower gets its opening below.
    let usual = ports.iter().filter(|&&p| p != x || low == 0.);
    let shifted: Vec<_> = usual.map(|x| x + GROW).collect();
    let mut base = out(shell::pan(&site.wide, &shifted));
    let (a, b) = (1.5 - GROW, w - 1.5 + GROW);
    let mut floor = &block(a, b, 1.5, D - 1.5, 0.5, 1.4) + &block(a, b, 22., D - 1.5, 0.5, 1.6);
    let frame = &site.case.frame;
    let f = frame.rear();
    for p in ports {
        floor.cut(&block(p - 10.4, p + 10.4, f - 24., 99., 1.0, 3.));
    }
    if low > 0. {
        // Its module lies flat on the floor there, which has no height left for feet.
        let room = block(x - 10.4, x + 10.4, f - 24., f - 1.3, seat::Z[0] - low, 3.);
        floor.cut(&room);
        base.cut(&(&frame.from_floor(&room) + &frame.lower(&shell::port(frame, x), low)));
    }
    for c in &design.cells {
        let (a, b) = (
            (c.x - 13.).min(c.screw - 4.5),
            (c.x + 13.).max(c.screw + 4.5),
        );
        floor.cut(&block(a, b, 0., 28., 1.0, 3.));
    }
    base.add(&site.case.frame.from_floor(&floor));
    if let Some([x, y]) = design.ring {
        // The place of the magnet ring goes into the wedge.
        let mut up = M::cylinder(1.3, 33., 32., 128, false).translate(x, y, 0.8);
        for c in &design.cells {
            up.cut(&block(c.x - 12., c.x + 12., 0., 27.5, 1.0, 9.));
        }
        base.add(&site.case.frame.from_floor(&up));
        let q = M::cylinder(1.5, 31., 31., 256, false).translate(x, y, -1.);
        base.cut(&site.case.frame.from_floor(&q));
    }
    base
}

/// Openings of the doors, and what holds the holders.
fn doors(site: &Site, base: &mut M) {
    for b in &site.bays {
        base.cut(&b.opening);
        base.add(&b.stand);
    }
    if site.long() {
        for c in &site.design.cells {
            // Behind the stops, which lose 0.4 to that room.
            let b = |y: f64| {
                let ends = [c.x + c.side * 13.40, c.x + c.side * 14.90];
                site.case
                    .frame
                    .low(&between(ends, [y, y + 2.], [0.40, 2.80]))
            };
            base.add(&(&b(7.1) + &b(17.5)));
        }
        base.cut(&union(&site.bays.each_ref().map(beside)));
    }
}

/// The lip under the deck, the ledges over its toes, and the lands on which it rests.
fn lip(site: &Site, base: &mut M) {
    let (design, w) = (site.design, site.case.width);
    let mut lip = out(shell::lip(&site.wide));
    if site.long() {
        // A deck that came out short still stands on it.
        for x in [2.4 - GROW, w - 2.85 + GROW] {
            lip.add(&block(x, x + 0.45, 3., D - 3., -0.66, NECK));
        }
    }
    let mut ledges = vec![];
    for &x in design.hooks {
        let [ledge, room] = fittings::ledge(x);
        ledges.push(ledge);
        lip.cut(&room);
    }
    base.add(&lip);
    // Beside the holders and the stabilisers of the front row.
    let free = |x: &f64| {
        let stands = site.real().filter(|k| k.y < 15.);
        let stands = stands.flat_map(|k| k.stabiliser).flatten();
        design.cells.iter().all(|c| (x - c.x).abs() > 17.)
            && stands.into_iter().all(|a| (a - x).abs() > 7.)
    };
    let front: Vec<f64> = (1..design.units as usize)
        .map(|i| i as f64 * U + 2.)
        .filter(free)
        .step_by(2)
        .collect();
    let rear: Vec<f64> = design.hooks.iter().map(|x| x + 9.5).collect();
    let lands = shell::lands(&site.wide, &front, &rear);
    for (i, land) in lands.into_iter().enumerate() {
        // The four at the ends come in the frame of the wide case, the first two of them would stand in the
        // way of a socket at the edge.
        let x = if i < 4 { -GROW } else { 0. };
        base.add(&land.translate(x, if i < 2 { 3.5 } else { 0. }, 0.));
    }
    base.add(&(&union(&ledges) ^ &out(shell::outer(&site.wide))));
    for b in &site.bays {
        base.cut(&(&b.notch - &block(0., w, 0., 2.10, -9., 2.)));
        base.cut(&block(b.xy[0] - 3.3, b.xy[0] + 3.3, 2.10, 3., -4., NECK));
    }
}

/// Takes away what is in the way of the board and its parts.
fn clear(site: &Site, base: &mut M) {
    let (design, w) = (site.design, site.case.width);
    let at = |q: M, k: &Key| {
        q.rotate(0., 0., f64::from(k.turn))
            .translate(k.stem[0], k.stem[1], LOW)
    };
    let sockets = site.real().map(|k| at(&socket(0.25) + &pegs(0.25), k));
    base.cut(&union(&sockets.collect::<Vec<_>>()));
    // Room for the parts under the board, down to 1.55 over the desk at the least.
    let frame = &site.case.frame;
    let deep = frame.from_floor(&block(-9., w + 9., -9., 120., 1.55, 20.));
    let g = 0.2;
    let rooms =
        site.board.under().into_iter().map(|[x, x2, y, y2, high]| {
            block(x - g, x2 + g, y - g, y2 + g, LOW - high - 0.25, LOW)
        });
    base.cut(&(&union(&rooms.collect::<Vec<_>>()) ^ &deep));
    // The stand of a door nut in a corner ends below the board.
    for c in design.cells.iter().filter(|c| c.cut.is_none()) {
        let s = (c.screw - c.x).signum();
        let b = |a: f64, y: P| between([c.screw + s * a, c.screw + s * 5.], y, [LOW - 0.35, NECK]);
        base.cut(&(&b(0.25, [7.6, 12.]) + &b(3.1, [2.4, 8.])));
    }
    if site.board.ear {
        base.cut(&block(2.05, 3., 72.6, 93.2, LOW - 0.35, NECK));
    }
    // The tab of a socket at the edge passes the lip on the way in.
    let ends = &block(0., 3., 0., 100., -9., 1.) + &block(w - 3., w, 0., 100., -9., 1.);
    let tabs = site.real().map(|k| {
        let q = socket(0.25);
        at((&q + &q.translate(0., 0., 5.)).hull(), k)
    });
    base.cut(&(&union(&tabs.collect::<Vec<_>>()) ^ &ends));
    // The stabilisers of the front row reach in front of the board.
    for k in site.real().filter(|k| k.y < 15.) {
        for x in k.stabiliser.into_iter().flatten() {
            base.cut(&block(x - 3.9, x + 3.9, 2.10, 4., -3.2, NECK));
        }
    }
}

pub fn base(site: &Site) -> Result<M> {
    let design = site.design;
    let frame = &site.case.frame;
    let f = frame.rear();
    let mut base = pan(site);
    let screws = design.screws.iter().map(|&p| fittings::screw(site, p).post);
    base.add(&union(&screws.collect::<Vec<_>>()));
    base.add(&union(&posts(site)?));
    if let Some(p) = design.outlet {
        // The bought outlet hangs on its wires, rests on two feet and pushes against a block.
        for ([a, b], [c, d], z) in [
            ([-7.4, -5.6], [16.5, 12.5], 3.45),
            ([5.6, 7.4], [16.5, 12.5], 3.45),
            ([-4., 3.], [19.1, 17.5], 4.60),
        ] {
            base.add(&frame.from_floor(&block(p + a, p + b, f - c, f - d, 0.6, z)));
        }
    }
    doors(site, &mut base);
    lip(site, &mut base);
    clear(site, &mut base);
    base.cut(&frame.from_floor(&knob::opening(design.switch, PORT_Z, f - 3., f + 2.)));
    // Last, so that nothing above cuts it.
    base.add(&frame.from_floor(&seat::seat([design.module.x, design.module.low], f)));
    Ok(largest(&base))
}
