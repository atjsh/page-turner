//! Checks of a case: the print files, what touches what, the stroke of the keys, the band under them, and how the
//! parts go together.
mod band;
mod fit;
mod keys;
use crate::{
    Design,
    case::{self, Unit},
    measured::FOOT,
    prints,
    stack::*,
};
use anyhow::{Result, ensure};
use cad::{M, Parts, rod, sweep::Report, union, walls::Grid};
use keyboard::prints::WALLS;
use rayon::prelude::*;

/// The walls of the deck behind the lips are 0.7 thick.
const CASE: Grid = Grid {
    tilt: 3.,
    least: 0.67,
    ..WALLS
};
/// The deck of a wired keyboard, measured along its own plate: a slanting ray that leaves just over the plate would meet
/// only the foot of a wall there.
const PLATE: Grid = Grid { tilt: 0., ..CASE };
/// Lips end in 0.6, the hidden side of a sleeve behind one in 0.5. Space bars have an edge of 0.15 beside a groove.
const CAPS: Grid = Grid {
    least: 0.49,
    spare: [10, 0, 0],
    ..WALLS
};

/// Parts that touch.
const SMALL: f64 = 0.02;

/// Overlap of two parts, with its place.
fn hit(what: &str, a: &M, b: &M) -> Option<String> {
    let common = a ^ b;
    let v = common.volume();
    (v > SMALL).then(|| {
        let b = common.bounding_box().expect("a solid");
        let (from, to) = (b.min(), b.max());
        format!("{what}: {v:.3} mm³ in common at {from:.1?} to {to:.1?}")
    })
}

/// Everything but the caps.
fn fixed(u: &Unit) -> Parts {
    let feet = u.site.real().map(|k| {
        let [x, y] = u.site.design.dome(k);
        rod(x, y, FOOT.mm + 0.1, SHEET_TOP, SHEET_TOP + 1.2)
    });
    let feet = union(&feet.collect::<Vec<_>>());
    let own = [
        ("deck", case::rear::pressed(&u.site, &u.deck)),
        ("base", u.base.clone()),
        ("dome feet", feet),
    ];
    let own = own.map(|(n, q)| (n.to_owned(), q)).into_iter();
    let doors = u.doors.iter().enumerate();
    let doors = doors.map(|(i, q)| (format!("door {i}"), q.clone()));
    own.chain(doors).chain(u.others.clone()).collect()
}

/// No two of them meet.
fn pairs(fixed: &Parts) -> Vec<String> {
    let all: Vec<_> = fixed.iter().collect();
    let pairs: Vec<_> = (0..all.len())
        .flat_map(|i| (0..i).map(move |j| (j, i)))
        .collect();
    let meet = |&(i, j): &(usize, usize)| {
        let ((a, p), (b, q)) = (all[i], all[j]);
        hit(&format!("{a} and {b}"), p, q)
    };
    pairs.par_iter().filter_map(meet).collect()
}

/// The print files are current and sound.
fn files(design: &Design, u: &Unit) -> Result<()> {
    let all = prints::all(design, u);
    let one = |p: &prints::Print| -> Result<Report> {
        let grid = if p.name().contains("cap-") {
            CAPS
        } else if design.wired().is_some() && p.name().ends_with("deck") {
            PLATE
        } else if p.name().ends_with("base") {
            Grid {
                tilt: CASE.tilt + design.taper().atan().to_degrees(),
                ..CASE
            }
        } else {
            CASE
        };
        Ok(keyboard::prints::check(&p.path, &p.solid, &grid)?.0)
    };
    let reports: Vec<_> = all.par_iter().map(one).collect::<Result<_>>()?;
    reports.iter().for_each(Report::print);
    ensure!(
        reports.iter().all(|r| r.faults.is_empty()),
        "a wrong print file"
    );
    Ok(())
}

pub fn case(design: &Design) -> Result<()> {
    let mut u = case::build(design)?;
    let files = files(design, &u);
    let parts = fixed(&u);
    let mut faults = pairs(&parts);
    faults.extend(keys::check(&u, &parts));
    faults.extend(fit::check(&u));
    faults.extend(band::check(&u));
    if let Some(w) = design.wireless() {
        for (name, part) in case::module(w.module, case::THICK) {
            u.others.insert(name.into(), part);
        }
        faults.extend(pairs(&fixed(&u)));
        faults.extend(fit::thick_board(&u));
    } else {
        faults.extend(crate::board::check::crowded(&u.site.board));
        faults.extend(case::ports(&u));
        case::support(&u);
    }
    faults.iter().for_each(|f| println!("  {f}"));
    let (name, n) = (design.name, faults.len());
    ensure!(n == 0, "{name}: {n} faults");
    files?;
    println!("{name}: all parts have their room and go together");
    Ok(())
}
