//! The deck: plate, wall round the keys, blank blocks, and what hangs from it.
use super::*;
use crate::seat;
use cad::{C, Shape as _, loft, offset, prism, rr, union};
use keyboard::{
    cyl,
    shell::{self, NECK},
};

/// Lower side of the webs under the plate.
const WEB: f64 = BOARD + 1.70;
/// Half the hole of a switch.
const HOLE: f64 = 7.05;

fn whole(outline: &[P], z: f64, top: f64) -> M {
    loft(&[(outline, z), (outline, top)])
}

/// Room of a switch.
fn hole(site: &Site, k: &Key) -> Vec<M> {
    let [x, y] = k.stem;
    let g = site.stretch(x);
    let (a, b) = (HOLE + g, HOLE + 0.003 * (y - D / 2.).abs());
    let mut hole = whole(&rr(x - a, x + a, y - b, y + b, [0.3; 4]), DEEP, 20.);
    if k.turn % 180 != 0 {
        // The catches of a turned switch point to the ends and need their hold there: the wall comes back to
        // them. Their tongues give way when the print is too long or too short.
        for s in [-1., 1.] {
            let ends = [x + s * (HOLE + g.min(0.05)), x + s * 8.];
            hole.cut(&between(ends, [y - 2.9, y + 2.9], [PLATE - 1.5, PLATE]));
        }
    }
    // Under the catches the deck is 1.5 thick.
    let catches = block(-2.7, 2.7, -7.90, 7.90, DEEP, PLATE - 1.5)
        .rotate(0., 0., f64::from(k.turn))
        .translate(x, y, 0.);
    // The flange stands 0.08 clear in the wall round the keys.
    let e = 7.88;
    let (end, thick) = site.ends();
    let keep = end + thick;
    let (from, to) = (
        (x - e - g).max(keep),
        (x + e + g).min(site.case.width - keep),
    );
    let flange = block(from, to, y - e, y + e, PLATE, 20.);
    vec![hole, catches, flange]
}

/// Room of a stabiliser, wire to the rear.
fn stand(site: &Site, k: &Key) -> Vec<M> {
    let Some(at) = k.stabiliser else {
        return vec![];
    };
    let y = k.stem[1];
    let g = 0.30;
    let (end, thick) = site.ends();
    let keep = end + thick;
    let b = |x: f64, [y0, y1]: P, top: f64| {
        let half = 3.4 + g + site.stretch(x);
        let (from, to) = ((x - half).max(keep), (x + half).min(site.case.width - keep));
        block(from, to, y + y0 - g, y + y1 + g, DEEP, top)
    };
    let mut q = vec![];
    for x in at {
        q.push(b(x, [-8.2, 10.5], BOARD + 2.4 + g));
        q.push(b(x, [-6.3, 8.3], BOARD + 3.5 + 0.1));
        q.push(b(x, [-5.5, 5.5], 20.));
        // The arm of the wire, highest while the key is up.
        let arm = 1.15 + site.stretch(x);
        q.push(block(x - arm, x + arm, y, y + 6.4, DEEP, 20.));
        q.push(block(x - arm, x + arm, y, y + 6.9, DEEP, BOARD + 4.0));
    }
    let wire = block(
        at[0] - 1.2,
        at[1] + 1.2,
        y + 6.7,
        y + 9.2,
        DEEP,
        BOARD + 2.4 + g,
    );
    q.push(wire);
    q
}

/// Walls that hang from the deck round the back of a cell holder, and ribs that hold it down.
fn cup(site: &Site, x: f64, s: f64, away: &M) -> M {
    // s is the side of the positive tab.
    let at = |a: f64, b: f64, y: P, z: P| {
        let q = between([x + s * a, x + s * b], y, z);
        site.case.frame.low(&q)
    };
    let top = 11.;
    let over = 6.86 + 0.35;
    // The cell itself stands out in front and behind between x -6 and 6. Walls that would meet a
    // switch or the post of the door nut are left out.
    let rear = 5.95;
    // The long deck may come out short by 0.45 here.
    let slack = if site.long() { 0.2 } else { 0. };
    let walls = [
        at(-9.0, -6.4, [3.5, 4.62], [3.6, top]),
        at(6.4, 9.0, [3.5, 4.62], [3.6, top]),
        at(-9.0, -6.4, [21.4, 22.5], [rear, top]),
        at(6.4, 9.0, [21.4, 22.5], [rear, top]),
        at(-12.2 + slack, -11.1 + slack, [16.4, 18.9], [3.6, top]),
    ];
    let trim = block(-50., 400., 0., 30., -12., PLATE - 1.0);
    let mut q: Vec<_> = walls
        .into_iter()
        .map(|q| &q ^ &trim)
        .filter(|q| cad::overlap(q, away) < 0.01)
        .collect();
    assert!(q.len() >= 2, "holder at {x}: {} walls", q.len());
    q.push(at(-5., -3.8, [4.6, 21.4], [over, top]));
    q.push(at(5., 6.2, [4.6, 21.4], [over, top]));
    &union(&q) ^ &trim
}

/// Cuts for the switches and stabilisers, without strips under 0.9 between two of them.
fn rooms(site: &Site) -> M {
    let holes: Vec<_> = site.real().flat_map(|k| hole(site, k)).collect();
    let stands: Vec<_> = site.real().flat_map(|k| stand(site, k)).collect();
    let rooms = &union(&holes) + &union(&stands);
    // Through the plate, and below it.
    let close = |z: f64, top: f64| {
        let q = C::from_polygons(&rooms.slice_at_z(z));
        prism(&offset(&offset(&q, 0.45, 24), -0.45, 24), DEEP, top)
    };
    let closed = &close(PLATE - 0.75, 20.) + &close(WEB + 0.3, PLATE - 1.5);
    let (end, thick) = site.ends();
    let (w, inner) = (site.case.width, SET + RIM_WALL);
    let inside = block(end + thick, w - end - thick, inner, D - inner, DEEP, 20.);
    &rooms + &(&closed ^ &inside)
}

/// Cuts at the edges beside the outer keys: no thin strip between a hole and the room of the lip.
fn strips(site: &Site) -> Vec<M> {
    let w = site.case.width;
    let mut cuts = vec![];
    for k in site.real() {
        let [x, y] = k.stem;
        for (c, ends) in [
            ('l', [-2., x - HOLE + 0.1]),
            ('r', [x + HOLE - 0.1, w + 2.]),
        ] {
            if k.edges.contains(c) && k.span < 1.2 {
                cuts.push(between(ends, [y - 7.6, y + 7.6], [DEEP, NECK]));
            }
        }
        for (c, ends) in [('f', [0., y - HOLE + 0.1]), ('b', [y + HOLE - 0.1, D])] {
            if k.edges.contains(c) {
                let wide = [x - HOLE - 0.4, x + HOLE + 0.4];
                cuts.push(between(wide, ends, [DEEP, NECK]));
            }
        }
    }
    cuts
}

/// Adds the blank blocks.
fn blanks(site: &Site, deck: &mut M) {
    for k in site.keys.iter().filter(|k| k.cover()) {
        let blank = caps::blank(k);
        deck.add(&blank);
        // Flesh round a screw at its foot
        let full = blank.hull();
        for &[x, y] in site.design.screws {
            deck.add(&(&full ^ &cyl(x, y, 3.0, PLATE, caps::LEDGE - 0.6)));
        }
        // A way out for the powder
        let r = (k.span * U / 2. - 3.4).min(4.);
        if r > 1. {
            deck.cut(&cyl(k.x, k.y.max(9.), r, -3., 9.));
        }
    }
}

/// Takes away what is thinner than 0.94 in the webs and in the plate.
fn no_thin(site: &Site, deck: &mut M) {
    let (end, thick) = site.ends();
    let (w, inner) = (site.case.width, SET + RIM_WALL);
    for [z, at, top] in [
        [WEB - 0.01, WEB + 0.6, NECK],
        [NECK, NECK + 0.14, PLATE - 1.5],
        [PLATE - 1.5, PLATE - 0.7, PLATE],
    ] {
        let q = C::from_polygons(&deck.slice_at_z(at));
        let open = offset(&offset(&q, -0.47, 24), 0.53, 24);
        // The walls at the edges stay, 0.92 and 0.80 thick.
        let y = if z > 0. { inner - 0.1 } else { 0. };
        let x = if z > 0. { end + thick } else { -2. };
        deck.cut(&(&block(x, w - x, y, D - y, z, top) - &prism(&open, z - 1., top + 1.)));
    }
}

pub fn deck(site: &Site, wired: bool) -> M {
    let (design, w) = (site.design, site.case.width);
    let (end, thick) = site.ends();
    let inner = SET + RIM_WALL;
    let outline = rr(end, w - end, SET, D - SET, [0.95; 4]);
    let mut deck = whole(&outline, WEB, PLATE);
    let inside = block(end + thick, w - end - thick, inner, D - inner, 0., 9.);
    deck.add(&(&whole(&outline, NECK, caps::RIM) - &inside));

    let relief = if site.long() { 1.18 } else { 0.40 };
    let mut cuts = vec![out(shell::relief(&site.wide, relief))];
    let line = rr(2.40 - GROW, w - 2.40 + GROW, 2.40, D - 2.40, [0.9; 4]);
    cuts.push(&block(-1., w + 1., 1., D - 1., DEEP, NECK) - &whole(&line, DEEP - 1., 1.));
    cuts.extend(strips(site));
    let rooms = rooms(site);
    cuts.push(rooms.clone());
    let mut add = vec![];
    for (cell, b) in design.cells.iter().zip(&site.bays).filter(|_| !wired) {
        let x = cell.x;
        cuts.push(b.socket_cut.clone());
        // The front wall goes down to the lip, or light falls in below it.
        cuts.push(block(x - 14.8, x + 14.8, 2.70, 24., DEEP, PLATE - 1.5));
        let door = [-0.4, 0.4].map(|d| &b.stand.translate(d, 0., 0.) + &b.nut.translate(d, 0., 0.));
        let screw = cyl(b.xy[0], b.xy[1], 2.4, -9., 0.);
        let away = union(&[rooms.clone(), union(&door), screw]);
        add.push(cup(site, x, cell.side, &away));
        add.push(&b.post - &b.nut_pocket);
    }
    let screws: Vec<_> = design
        .screws
        .iter()
        .map(|&p| fittings::screw(site, p))
        .collect();
    add.extend(screws.iter().map(|s| s.sleeve.clone()));
    for &x in design.hooks {
        add.push(fittings::toe(x));
        cuts.push(block(x - 3., x + 3., 91.3, 99., DEEP, NECK));
    }
    deck.cut(&union(&cuts));
    deck.add(&(&union(&add) - &rooms));
    blanks(site, &mut deck);
    let bores: Vec<_> = screws.into_iter().map(|s| s.bore).collect();
    deck.cut(&union(&bores));
    if !wired {
        deck.add(&seat::post(&site.case, design.module.slot));
    }
    if !wired && site.long() {
        // Length errors of a long print move it against the holders, which hang on their wires.
        for b in &site.bays {
            deck.cut(&beside(b));
        }
    }
    no_thin(site, &mut deck);
    // The stabilisers of the front row have no screw in front: the deck holds the foot, whose top is at 2.25.
    for k in site.real().filter(|k| k.stem[1] < 15.) {
        for x in k.stabiliser.into_iter().flatten() {
            let y = k.stem[1];
            deck.add(&block(
                x - 1.5,
                x + 1.5,
                y - 8.0,
                y - 6.75,
                BOARD + 2.50,
                1.,
            ));
        }
    }
    for &x in design.hooks {
        let round = fittings::rounding(x);
        deck.add(&(&(&round - &rooms) - &rooms.translate(0., 2.5, 0.)));
    }
    largest(&deck)
}
