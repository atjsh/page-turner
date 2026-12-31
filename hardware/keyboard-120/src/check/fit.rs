//! Parts printed or placed 0.3 off, the board on its posts, and a way in for every part.
use super::hit;
use crate::{case::Unit, stack::*};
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

/// Overlaps of a part moved by 0.3 to the four sides with the parts round it.
fn shifted(name: &str, q: &M, round: &[(&str, &M)]) -> Vec<String> {
    // The slider runs along the rear wall.
    let rear = if name == "slider" { 0.05 } else { 0.3 };
    let moves = [[0.3, 0.], [-0.3, 0.], [0., rear], [0., -0.3]];
    let one = |([x, y], (n, r)): ([f64; 2], &(&str, &M))| {
        let what = format!("{name} moved by {x} {y} and {n}");
        let q = q.translate(x, y, 0.);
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
    let mut out = vec![way("slider", &slider, &stand, 6.)];
    stand.add(&slider);
    out.push(way("board", &board, &stand, 6.));
    stand.add(&board);
    out.push(way("holders with cells", &cells, &stand, 1.));
    stand.add(&cells);
    out.push(way("deck", &u.deck, &stand, 6.));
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

const BOARD_PARTS: [&str; 6] = ["board", "module", "shield", "shell", "switch", "outlet"];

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
    // XIAO, socket and power switch are in the case with their real shape.
    let small = |p: &&crate::board::Part| !["A1", "A3", "SW1"].contains(&&p.id[..]);
    for p in site.board.parts.iter().filter(small) {
        let (Some([a, b, c, d]), Some((_, deep))) = (p.body(), p.foot.body) else {
            continue;
        };
        let low = BOARD_LOW - deep - AIR;
        let q = block(a - AIR, b + AIR, c - AIR, d + AIR, low, BOARD_LOW - 0.02);
        let near = round.iter();
        out.extend(near.filter_map(|(n, r)| hit(&format!("{} with its air and {n}", p.id), &q, r)));
    }
    out
}

pub fn check(u: &Unit) -> Vec<String> {
    let cells = joined(u, &["holder", "cell"]);
    let parts = joined(u, &["module", "shield", "outlet"]);
    let (base, deck) = (("the base", &u.base), ("the deck", &u.deck));
    let mut out = board(u);
    let near = [base, ("the cells", &cells), ("the board", &parts)];
    out.extend(shifted("deck", &u.deck, &near));
    let near = [base, deck, ("the cells", &cells)];
    out.extend(shifted("board", &joined(u, &BOARD_PARTS), &near));
    let near = [
        base,
        deck,
        ("the cells", &cells),
        ("the board", &joined(u, &["module", "switch", "outlet"])),
    ];
    out.extend(shifted("sheet", &joined(u, &["sheet", "foil"]), &near));
    out.extend(shifted("slider", &joined(u, &["slider"]), &[base, deck]));
    out.extend(shifted("cells", &cells, &[base, deck]));
    out.extend(shifted("doors", &union(&u.doors), &[base, deck]));
    // Nuts and wires sit close on purpose.
    let caps: Vec<_> = u.caps.iter().map(|c| c.1.clone()).collect();
    out.extend(shifted("caps", &union(&caps), &[base]));
    out.extend(ways(u));
    out
}
