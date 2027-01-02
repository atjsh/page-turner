//! Checks of a board and its case.
mod length;
mod moves;
use crate::{
    Design,
    board::{Board, foot::wires, jlc, names},
    caps,
    case::{self, Unit},
    mx::BOARD,
    prints,
};
use anyhow::{Result, ensure};
use cad::{M, Parts, TOUCH, block, sweep::Report, union, walls::Grid};
use keyboard::prints::WALLS;
use rayon::prelude::*;
use std::fs;

/// Parts that are joined, touch or stand nearer than the print error on purpose, with the least gap.
#[rustfmt::skip]
const NEAR: [(&str, &str, f64); 23] = [
    ("base", "deck", 0.), ("base", "board", 0.), ("base", "doors", 0.), ("base", "holders", 0.),
    ("base", "inboard", 0.), ("base", "inshell", 0.19), ("base", "nuts", 0.05), ("base", "outlet", 0.16),
    ("base", "screws", 0.23), ("base", "sockets", 0.19), ("deck", "board", 0.), ("deck", "door nuts", 0.),
    ("deck", "door screws", 0.19), ("deck", "holders", 0.11), ("deck", "inshield", 0.19), ("deck", "screws", 0.),
    ("deck", "stabilisers", 0.09), ("deck", "switches", 0.), ("doors", "door screws", 0.), ("doors", "holders", 0.21),
    ("inshell", "sockets", 0.30), ("slider", "board", 0.26), ("slider", "power switch", 0.26),
];
/// Printed parts need this much room for their errors.
const ROOM: f64 = 0.30;

/// Base and deck have known places thinner than the walls: roofs of 0.75 over the nuts, which lie against the board,
/// the wall of a cup of 0.35 beside a door screw, and edges of 0.02 to 0.3 at the nut slots and the stands of the
/// doors, about 1 mm long. Nothing rests on those. The end walls of the long deck are 0.80.
const CASE: Grid = Grid {
    tilt: 3.,
    least: 0.79,
    ..WALLS
};
/// The fork of the slider, as in the Air keyboards.
const SLIDER: [usize; 3] = [0, 228, 171];
/// The lips of the caps end in 0.96, the ridge on F and J is 0.65 wide.
const CAPS: Grid = Grid {
    least: 0.95,
    ..WALLS
};
const RIDGE: [usize; 3] = [0, 174, 0];

/// Where two solids meet, the largest places first.
fn places(hit: &M) -> String {
    let mut parts = hit.decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let place = |q: &M| {
        let b = q.bounding_box().expect("a solid");
        format!("{:.1?} to {:.1?}", b.min(), b.max())
    };
    parts
        .iter()
        .take(3)
        .map(place)
        .collect::<Vec<_>>()
        .join(", ")
}
fn hit(what: &str, a: &M, b: &M, most: f64) -> Option<String> {
    let common = a ^ b;
    let v = common.volume();
    (v > most).then(|| format!("{what}: {v:.3} mm³ in common at {}", places(&common)))
}

fn parts(u: &Unit) -> Parts {
    let own = [
        ("base", u.base.clone()),
        ("deck", u.deck.clone()),
        ("board", u.board.clone()),
        ("slider", u.slider.clone()),
        (
            "doors",
            union(&u.site.bays.each_ref().map(|b| b.door.clone())),
        ),
    ];
    let own = own.map(|(n, q)| (n.to_owned(), q)).into_iter();
    own.chain(u.bought.clone()).collect()
}

/// No two parts of the case meet, and the printed ones have their room.
pub fn clearances(parts: Parts) -> Vec<String> {
    let all: Vec<_> = parts.into_iter().collect();
    let printed = ["base", "deck", "slider", "doors"];
    let pairs: Vec<_> = (0..all.len())
        .flat_map(|i| (0..i).map(move |j| (j, i)))
        .collect();
    let check = |&(i, j): &(usize, usize)| {
        let ((a, p), (b, q)) = (&all[i], &all[j]);
        // The arms move in the stabilisers, under the keys.
        let key = |n: &String| ["wire arms", "stabilisers", "switches"].contains(&&n[..]);
        if key(a) && key(b) {
            return None;
        }
        let near = NEAR
            .iter()
            .find(|n| (n.0, n.1) == (a, b) || (n.0, n.1) == (b, a));
        let least = match near {
            Some(n) => n.2,
            None if printed.contains(&&a[..]) || printed.contains(&&b[..]) => ROOM,
            None => 0.,
        };
        let gap = p.min_gap(q, 1.);
        let close = (gap < least - 0.001)
            .then(|| format!("{a} and {b}: gap {gap:.3}, at least {least:.2}"));
        hit(&format!("{a} and {b}"), p, q, TOUCH).or(close)
    };
    pairs.par_iter().filter_map(check).collect()
}

/// A stabiliser of the front row has no screw in front, so the deck holds its foot, whose top is at 2.25.
fn feet(u: &Unit) -> Vec<String> {
    let front = u.site.real().filter(|k| k.stem[1] < 15.);
    let feet = front.flat_map(|k| k.stabiliser.into_iter().flatten().map(|x| [x, k.stem[1]]));
    let loose = |[x, y]: [f64; 2]| {
        let foot = block(x - 1.4, x + 1.4, y - 8.2, y - 5.7, BOARD, BOARD + 2.25);
        let gap = foot.min_gap(&u.deck, 1.);
        (!(0.2..0.3).contains(&gap))
            .then(|| format!("foot of the stabiliser at {x:.1}: {gap:.2} below the deck"))
    };
    feet.filter_map(loose).collect()
}

/// The joints of the wires under the board stay clear of the case, the XIAO and the sockets.
fn joints(u: &Unit) -> Vec<String> {
    let module = &u.site.design.module;
    let joint = |(_, _, [x, y], _): (_, _, [f64; 2], _)| {
        let low = BOARD - crate::mx::THICK;
        keyboard::cyl(module.x + x, y + crate::board::MODULE, 0.8, low - 1.5, low)
    };
    let joints = union(&wires(module).into_iter().map(joint).collect::<Vec<_>>());
    let xiao = union(&["inboard", "inshield", "inshell"].map(|n| u.bought[n].clone()));
    let near = [
        ("base", &u.base),
        ("deck", &u.deck),
        ("XIAO", &xiao),
        ("sockets", &u.bought["sockets"]),
    ];
    let gaps = near.map(|(name, q)| (name, joints.min_gap(q, 1.)));
    let close = gaps.into_iter().filter(|g| g.1 < 0.2);
    close
        .map(|(name, gap)| format!("joints of the XIAO's wires and {name}: gap {gap:.2}"))
        .collect()
}

/// The print files are current and sound.
fn files(design: &Design, u: &Unit) -> Result<()> {
    let used = |name: &str| {
        u.site
            .real()
            .any(|k| name.trim_start_matches("cap-") == k.cap)
    };
    let shared = prints::shared().into_iter().filter(|(path, _)| {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let name = name.trim_end_matches("-tight").trim_end_matches("-wide");
        name == "power-slider" || used(name)
    });
    let all: Vec<_> = shared.chain(prints::case(design, u)).collect();
    let reports: Vec<Report> = all
        .par_iter()
        .map(|(path, q)| {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let [base, deck] = design.thin;
            let grid = match &*name {
                n if n.ends_with("base") => Grid {
                    spare: base,
                    ..CASE
                },
                n if n.ends_with("deck") => Grid {
                    spare: deck,
                    ..CASE
                },
                "power-slider" => Grid {
                    spare: SLIDER,
                    ..CASE
                },
                n if n.starts_with("cap-1u-bar") => Grid {
                    spare: RIDGE,
                    ..CAPS
                },
                n if n.starts_with("cap-") => CAPS,
                _ => CASE,
            };
            Ok(keyboard::prints::check(path, q, &grid)?.0)
        })
        .collect::<Result<_>>()?;
    reports.iter().for_each(Report::print);
    ensure!(
        reports.iter().all(|r| r.faults.is_empty()),
        "a wrong print file"
    );
    Ok(())
}

/// The cap of each key fits its place in the table.
fn table(u: &Unit) -> Result<()> {
    for k in u.site.real() {
        let shape = caps::shape(&k.cap)?.placed(k.turned);
        let half = k.span * keyboard::U / 2. - 0.525;
        let b = caps::cap(k)?.bounding_box().expect("a cap");
        let sides = |c: char| k.edges.contains(c);
        let same = shape.edges.chars().all(sides) && shape.edges.len() == k.edges.len();
        ensure!(
            same && (b.max()[0] - half).abs() < 0.2,
            "{}: not the cap {}",
            k.id,
            k.cap
        );
    }
    Ok(())
}

pub fn keys(u: &Unit) -> Result<Vec<String>> {
    table(u)?;
    let mut faults = feet(u);
    faults.extend(moves::keys(u));
    faults.extend(moves::housings(u));
    faults.extend(moves::lean(u));
    Ok(faults)
}
pub fn case(design: &Design) -> Result<()> {
    let u = case::build(design)?;
    files(design, &u)?;
    let mut faults = clearances(parts(&u));
    let out = &u.base - &u.site.outside();
    faults.extend(hit("base and its outside", &u.base, &out, TOUCH));
    faults.extend(joints(&u));
    faults.extend(keys(&u)?);
    faults.extend(moves::unit(&u));
    faults.extend(moves::module(&u));
    faults.extend(length::check(&u));
    faults.iter().for_each(|f| println!("  {f}"));
    ensure!(
        faults.is_empty(),
        "{}: {} faults",
        design.name,
        faults.len()
    );
    println!("{}: all parts have their room and go together", design.name);
    Ok(())
}

pub fn board(b: &Board) -> Result<()> {
    let name = b.design.name;
    for (path, text) in b.files(&b.tracks()?)? {
        let same = fs::read_to_string(&path).is_ok_and(|old| old == text);
        ensure!(same, "{} is not current", path.display());
    }
    let faults = [b.conflicts(), names::check(b), jlc::reach(b)].concat();
    ensure!(faults.is_empty(), "{name}: {}", faults.join("\n"));
    jlc::check(b)
}
