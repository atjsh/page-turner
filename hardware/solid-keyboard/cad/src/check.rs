//! Checks of the case and of the keycaps in it.
use crate::{case, enclosure, prints as drawn, stl};
use anyhow::{Result, ensure};
use cad::{M, overlap, sweep::Report, switch, union, walls::Grid};
use keyboard::{
    covers::{self, BEAMS},
    keys::keys,
    moves,
    prints::{self, check_shared},
};
use keycaps::fit::{self, Cover, Item, Keyboard, Neck};
use rayon::prelude::*;

/// Parts that are joined, touch or stand nearer than the print error on purpose, with the least gap.
#[rustfmt::skip]
const NEAR: [(&str, &str, f64); 20] = [
    ("base", "deck", 0.), ("base", "nuts", 0.), ("base", "board", 0.), ("base", "inboard", 0.),
    ("base", "doors", 0.), ("base", "holders", 0.), ("base", "stabilisers", 0.14), ("base", "screws", 0.19),
    ("deck", "screws", 0.), ("deck", "sockets", 0.), ("deck", "stabilisers", 0.), ("deck", "switches", 0.),
    ("deck", "door nuts", 0.), ("deck", "door screws", 0.19), ("deck", "covers", 0.), ("doors", "door screws", 0.),
    ("board", "lever", 0.09), ("deck", "pegs", 0.29), ("deck", "doors", 0.29), ("base", "packages", 0.29),
];
/// Printed parts need this much room for their errors.
const ROOM: f64 = 0.30;
/// The bent tab of a holder lies in its own wire.
const SOLDER: f64 = 0.06;

/// The deck is thinner than the other prints in hidden places: 0.96 over the holders, 0.64 beside the inner end
/// of each, and under Option strips of 0.45 to 0.78 beside a holder tab and a web of 0.30, only 0.2 high, behind
/// the nut of the door. They carry no load. The 0.78 beside the bore of that nut does, and is strong enough.
/// `spare` counts the rays through all of them. The base has one ray at each front corner.
const DECK: Grid = Grid {
    tilt: 3.,
    least: 0.95,
    spare: [94, 90, 176],
    ..prints::WALLS
};
const BASE: Grid = Grid {
    tilt: 3.,
    spare: [0, 0, 2],
    ..prints::WALLS
};

/// The print files are current and sound, and no two parts of the assembled keyboard meet.
pub fn parts() -> Result<()> {
    let (frame, keys) = (case::case().frame, keys(enclosure().join("keys.csv"))?);
    let mut reports = check_shared(keys.iter())?;
    for (name, design) in drawn()? {
        let grid = if name.starts_with("deck") {
            &DECK
        } else {
            &BASE
        };
        let (mut report, part) = prints::check(&stl(&name), &design, grid)?;
        let beam = BEAMS.iter().find(|(deck, _)| *deck == name);
        if let (Some((_, beam)), Some(part)) = (beam, part) {
            let deck = frame.local(&part);
            for key in keys.iter().filter(|k| k.cover()) {
                // 0 if there is none.
                let found = moves::beam(key, &deck).unwrap_or(0.);
                let ok = (found - beam).abs() < 1e-5;
                report.expect(
                    ok,
                    format!("beam under {}: {found:.3} mm, not {beam}", key.id),
                );
            }
        }
        reports.push(report);
    }
    reports.iter().for_each(Report::print);
    ensure!(
        reports.iter().all(|r| r.faults.is_empty()),
        "a wrong print file"
    );
    ensure!(
        keys.iter().filter(|k| k.cover()).all(|k| !k.cap.is_empty()),
        "a cover without its print"
    );

    let solid = case::build(0.2, covers::BEAMS[0].1)?;
    let switches: Vec<_> = solid
        .keys
        .iter()
        .filter(|k| !k.cover())
        .map(|k| switch::housing(k.turn as f64).translate(k.stem[0], k.stem[1], 0.))
        .collect();
    let mut all = vec![
        ("base", solid.base),
        ("deck", solid.deck),
        ("doors", union(&solid.bays.map(|b| b.door))),
        ("switches", union(&switches)),
    ];
    let of = |start: &str| -> Vec<M> {
        let found = solid.others.iter().filter(|(n, _)| n.starts_with(start));
        found.map(|(_, q)| q.clone()).collect()
    };
    all.push(("covers", union(&of("cover "))));
    let single = solid
        .others
        .iter()
        .filter(|(n, _)| !n.starts_with("cover "));
    all.extend(single.map(|(n, q)| (n.as_str(), q.clone())));

    let printed = ["base", "deck", "doors", "slider", "covers"];
    let pairs: Vec<_> = (0..all.len())
        .flat_map(|i| (i + 1..all.len()).map(move |j| (i, j)))
        .collect();
    let found: Vec<_> = pairs
        .par_iter()
        .map(|&(i, j)| {
            let ((a, p), (b, q)) = (&all[i], &all[j]);
            (*a, *b, overlap(p, q), p.min_gap(q, 1.))
        })
        .collect();
    let mut wrong = 0;
    for (a, b, volume, gap) in found {
        let near = NEAR
            .iter()
            .find(|n| (n.0, n.1) == (a, b) || (n.1, n.0) == (a, b));
        let fixed = ["holders", "holder wires"];
        let most = if fixed.contains(&a) && fixed.contains(&b) {
            SOLDER
        } else {
            0.001
        };
        let least = match near {
            Some(n) => n.2,
            None if printed.contains(&a) || printed.contains(&b) => ROOM,
            None => 0.,
        };
        if volume > most || gap < least - 0.001 {
            println!("{a} and {b}: {volume:.3} mm³ in common, gap {gap:.3}, at least {least:.2}");
            wrong += 1;
        }
    }
    ensure!(wrong == 0, "{wrong} pairs of parts are too near");
    println!("{} pairs of parts have their room", pairs.len());
    Ok(())
}

pub fn caps() -> Result<()> {
    let solid = case::build(0.2, covers::BEAMS[0].1)?;
    let items = solid
        .keys
        .iter()
        .map(|k| {
            if k.cover() {
                return Item::Cover(Cover {
                    id: k.id.clone(),
                    deck: 0,
                    solid: solid.others[&format!("cover {}", k.id)].clone(),
                });
            }
            Item::Key(fit::Key {
                id: k.id.clone(),
                cap: k.cap.clone(),
                turned: k.turned,
                x: k.x,
                y: k.y,
                switch_turn: k.turn as f64,
                deck: 0,
            })
        })
        .collect();
    let deck = case::case().frame.local(&cad::read(stl("deck"))?);
    fit::check(&Keyboard {
        items,
        decks: vec![deck],
        plate: switch::SEAT,
        neck: Neck {
            foot: 0.42,
            top: 4.50,
        },
    })
}
