//! Parts printed or placed 0.3 off, the board on its posts, and a way in for every part.
use super::hit;
use crate::{
    button,
    case::{Unit, rear},
    stack::*,
};
use cad::*;
use keyboard::{D, cyl};
use rayon::prelude::*;
use std::collections::{BinaryHeap, HashMap};

fn joined(u: &Unit, names: &[&str]) -> M {
    let parts = u.others.iter();
    let parts = parts.filter(|(n, _)| names.iter().any(|s| n.starts_with(s)));
    union(&parts.map(|(_, q)| q.clone()).collect::<Vec<_>>())
}

/// Printed walls give way by this much when a part is 0.3 off, in mm³.
const LOOSE: f64 = 0.1;
/// Play of the board round the sleeves of the deck.
const HELD: f64 = 0.19;

/// Overlaps of a part moved by 0.3 to the four sides with the parts round it.
fn shifted(name: &str, q: &M, round: &[(&str, &M)]) -> Vec<String> {
    moved(name, q, round, 0.3)
}
fn moved(name: &str, q: &M, round: &[(&str, &M)], by: f64) -> Vec<String> {
    // The slider runs along the rear wall.
    let rear = if name == "slider" { 0.05 } else { by };
    let moves = [[by, 0.], [-by, 0.], [0., rear], [0., -by]];
    let one = |([x, y], (n, r)): ([f64; 2], &(&str, &M))| {
        let what = format!("{name} moved by {x} {y} and {n}");
        // The doors lie along the floor, which the keys lean against.
        let fall = if name == "doors" {
            keyboard::slope().1 * y
        } else {
            0.
        };
        let q = q.translate(x, y, -fall);
        hit(&what, &q, r).filter(|_| overlap(&q, r) > LOOSE)
    };
    let all = moves
        .into_iter()
        .flat_map(|m| round.iter().map(move |r| (m, r)));
    all.filter_map(one).collect()
}

/// Way of a part to its place, steps of y, height and turn about the rear edge, searched from the place out to where
/// it is free. `back` is how far it may move forward.
fn way(name: &str, q: &M, against: &M, back: f64) -> Option<String> {
    const STEP: [f64; 3] = [0.25, 0.5, 1.0];
    const NEXT: [[i32; 3]; 10] = [
        [0, 1, 0],
        [-1, 0, 0],
        [1, 0, 0],
        [0, 0, 1],
        [0, 0, -1],
        [0, 1, 1],
        [-1, 0, 1],
        [-1, 1, 0],
        [-1, 1, 1],
        [0, -1, 0],
    ];
    /// Free at this height.
    const GOAL: i32 = 14;
    let free = |n: [i32; 3]| {
        let [y, z, t] = [0, 1, 2].map(|i| f64::from(n[i]) * STEP[i]);
        let q = q.translate(0., -D, 0.).rotate(-t, 0., 0.);
        overlap(&q.translate(0., D + y, z), against) < 0.05
    };
    let least = -(back / STEP[0]) as i32;
    let allowed =
        |m: &[i32; 3]| (least..=2).contains(&m[0]) && m[1] >= 0 && (0..=20).contains(&m[2]);
    // A*, all next places tried at once.
    let mut seen = HashMap::from([([0; 3], ())]);
    let mut open = BinaryHeap::from([(0, 0, [0; 3])]);
    let mut tried = 0;
    while let Some((_, g, n)) = open.pop() {
        if n[1] >= GOAL {
            return None;
        }
        if tried > 1500 {
            break;
        }
        let next = NEXT.map(|d| [n[0] + d[0], n[1] + d[1], n[2] + d[2]]);
        let next: Vec<_> = next
            .into_iter()
            .filter(|m| allowed(m) && !seen.contains_key(m))
            .collect();
        tried += next.len();
        let ok: Vec<bool> = next.par_iter().map(|&m| free(m)).collect();
        for (m, _) in next.into_iter().zip(ok).filter(|n| n.1) {
            seen.insert(m, ());
            open.push((-(g + 1) - 4 * (GOAL - m[1]).max(0), g + 1, m));
        }
    }
    Some(format!("{name}: no way in"))
}

/// Every part goes in, in the order of assembly.
fn ways(u: &Unit) -> Vec<String> {
    let [slider, cells] = [&["slider"][..], &["holder", "cell"]].map(|n| joined(u, n));
    let board = joined(u, &BOARD_PARTS);
    let mut stand = u.base.clone();
    let mut out = vec![];
    if !slider.is_empty() {
        out.push(way("slider", &slider, &stand, 6.));
        stand.add(&slider);
    }
    out.push(way("board", &board, &stand, 6.));
    stand.add(&board);
    if !cells.is_empty() {
        out.push(way("holders with cells", &cells, &stand, 1.));
        stand.add(&cells);
    }
    // The sheet gives way by a tenth while the deck swings in under the teeth.
    let deck = rear::pressed(&u.site, &u.deck).translate(0., 0., -0.1);
    out.push(way("deck", &deck, &stand, 6.));
    // The doors go in from below and turn about their tongues in front, so all is turned over.
    let frame = u.site.case.frame;
    let turn = |q: &M| {
        let q = frame.world(q).rotate(0., 180., 0.);
        q.translate(0., D - 26., 0.)
    };
    let whole = turn(&(&(&u.base + &u.deck) + &cells));
    for (i, d) in u.doors.iter().enumerate() {
        out.push(way(&format!("door {i}"), &turn(d), &whole, 6.));
    }
    out.into_iter().flatten().collect()
}

const BOARD_PARTS: [&str; 9] = [
    "board", "module", "shield", "shell", "switch", "outlet", "socket", "service", "link",
];

#[test]
fn plug_and_viewer_coordinates() {
    use crate::{board::foot::socket, case};
    let at = |y, drop| {
        let p = crate::desk(
            crate::frame().level(glam::dvec3(0., y, BOARD_LOW - drop)),
            crate::TAPER,
        );
        let back = p.y - keyboard::D * keyboard::slope().0 / 2.;
        [(back * 100.).round(), (p.z * 10000.).round()]
    };
    assert_eq!(at(case::MOUTH, case::THIN + case::AXIS), [4698., 43366.]);
    assert_eq!(at(case::MOUTH, case::THICK + case::AXIS), [4700., 40372.]);
    assert_eq!(at(socket::MOUTH, socket::SOCKET), [4705., 56183.]);
}

/// Only the underside changes with the thicker XIAO.
pub(super) fn thick_board(u: &Unit) -> Vec<String> {
    let board = joined(u, &BOARD_PARTS);
    let stand = &u.base + &u.others["slider"];
    let mut out = shifted("board with 1.60 mm XIAO", &board, &[("the base", &u.base)]);
    out.extend(way("board with 1.60 mm XIAO", &board, &stand, 6.));
    out
}

/// Board under every contact field and the foot of its dome, no post under a tooling hole, air round the small parts.
fn board(u: &Unit) -> Vec<String> {
    let mut out = vec![];
    let site = &u.site;
    let plate = &u.others["board"];
    let missing = |[x, y]: [f64; 2], r: f64| {
        let q = cyl(x, y, r, BOARD_LOW, BOARD_TOP);
        1. - overlap(&q, plate) / q.volume()
    };
    for k in site.real() {
        let at = site.design.dome(k);
        if missing(at, 3.5) > 0.001 || missing(at, 4.95) > 0.02 {
            out.push(format!("no board under the dome of {}", k.id));
        }
    }
    for &[x, y] in &site.design.tooling {
        let pin = cyl(x, y, 1.0, BOARD_LOW - 1., BOARD_LOW - 0.02);
        out.extend(hit("a tooling hole and the base", &pin, &u.base));
    }
    let round = [
        ("the base", &u.base),
        ("the deck", &u.deck),
        ("the doors", &union(&u.doors)),
        ("the cells", &joined(u, &["holder", "cell"])),
    ];
    const AIR: f64 = 0.15;
    let wired = site.design.wired().is_some();
    // XIAO, socket and power switch are in the case with their real shape.
    let small = |p: &&crate::board::Part| match &p.id[..] {
        "A1" | "A3" | "J1" | "J2" => false,
        "SW1" => wired,
        _ => true,
    };
    for p in site.board.parts.iter().filter(small) {
        let (Some([a, b, c, d]), Some((_, deep))) = (p.body(), p.foot.body) else {
            continue;
        };
        // The base must not press the BOOT button.
        let under = if p.id == "SW1" { button::AIR } else { AIR };
        let low = BOARD_LOW - deep - under;
        let q = block(a - AIR, b + AIR, c - AIR, d + AIR, low, BOARD_LOW - 0.02);
        let near = round.iter();
        out.extend(near.filter_map(|(n, r)| hit(&format!("{} with its air and {n}", p.id), &q, r)));
    }
    out
}

pub fn check(u: &Unit) -> Vec<String> {
    let cells = joined(u, &["holder", "cell"]);
    let parts = joined(u, &["module", "shield", "outlet"]);
    let pressed = rear::pressed(&u.site, &u.deck);
    let (base, deck) = (("the base", &u.base), ("the deck", &pressed));
    let mut out = board(u);
    // The lower socket is the limiting one for the desk. Check both against the wall.
    let design = u.site.design;
    let mut grip = |x, y, drop, xiao| {
        let z = BOARD_LOW - drop;
        let q = keyboard::shell::usb_grip(x, y, z, xiao);
        let gap = q.min_gap(&u.base, 1.);
        let low = crate::desk(
            u.site.case.frame.level(glam::dvec3(x, y, z - 4.)),
            design.taper(),
        )
        .z;
        if low < 0. || gap < if xiao { 0.90 } else { 0.15 } {
            out.push(format!(
                "USB grip at {x}: {low:.3} over desk, {gap:.3} to base"
            ));
        }
    };
    use crate::{board::foot::socket, case};
    if let Some(w) = design.wireless() {
        for thickness in [case::THIN, case::THICK] {
            grip(w.module, case::MOUTH, thickness + case::AXIS, true);
        }
        if let Some(x) = w.outlet {
            grip(x, socket::MOUTH, socket::SOCKET, false);
        }
    }
    let near = [base, ("the cells", &cells), ("the board", &parts)];
    out.extend(shifted("deck", &pressed, &near));
    let near = [base, ("the cells", &cells)];
    out.extend(shifted("board", &joined(u, &BOARD_PARTS), &near));
    // The sleeves place the board, the domes in their guides the sheet.
    out.extend(moved("board", &joined(u, &BOARD_PARTS), &[deck], HELD));
    let round = joined(u, &["module", "switch", "outlet"]);
    let (sheet, foil) = (joined(u, &["sheet"]), joined(u, &["foil"]));
    out.extend(moved(
        "sheet",
        &sheet,
        &[deck, ("the board", &round)],
        PLACE,
    ));
    // Its rubber edge gives way at the lip of the base.
    out.extend(moved("sheet", &sheet, &[base], HELD));
    out.extend(shifted("foil", &foil, &[base, deck, ("the board", &round)]));
    // At a cell the rubber may come close: it gives way.
    out.extend(moved(
        "sheet",
        &joined(u, &["sheet", "foil"]),
        &[("the cells", &cells)],
        0.1,
    ));
    out.extend(shifted("slider", &joined(u, &["slider"]), &[base, deck]));
    out.extend(shifted("cells", &cells, &[base, deck]));
    out.extend(shifted("doors", &union(&u.doors), &[base, deck]));
    // Nuts and wires sit close on purpose.
    let caps: Vec<_> = u.caps.iter().map(|c| c.1.clone()).collect();
    out.extend(shifted("caps", &union(&caps), &[base]));
    out.extend(ways(u));
    // Screws and nuts stay off the desk.
    let desk = u
        .site
        .case
        .frame
        .from_floor(&block(-9., 999., -9., 120., -9., 0.1));
    let metal = u.others.iter();
    let metal = metal.filter(|(n, _)| n.contains("nut") || n.contains("screw"));
    out.extend(metal.filter_map(|(n, q)| hit(n, q, &desk).map(|_| format!("{n} is too low"))));
    out
}
