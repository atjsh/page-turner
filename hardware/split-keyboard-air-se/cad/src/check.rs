//! Checks the prints, the room of all parts in the closed case and how they go together. An error is one
//! displacement of 0.30 mm between two parts, not a sum of several.
use crate::{button, case::*, places::*, plan, printed, se::BUTTON};
use anyhow::{Result, ensure};
use cad::{sweep::*, walls::Grid, *};
use keyboard::{
    cyl,
    moves::{self, Pose, gap, note, path},
    prints,
    shell::{NECK, WALL_TOP},
};
use keycaps::fit;
use rayon::prelude::*;

type Test = fn(usize, &Half) -> Result<Vec<Report>>;

/// What turns into the base as one piece.
fn unit(h: &Half) -> Parts {
    let names = [
        "board",
        "electronics",
        "switches",
        "pegs",
        "stabilisers",
        "nuts",
    ];
    let mut out = only(&h.parts, &names);
    out.insert("deck".into(), h.deck.clone());
    out
}

/// The print files are current and have no thin walls. Under the skirts of the caps the
/// plate is 0.90, and beside the outermost switches its rim is 0.80 for a
/// height of 0.4. Behind the rear row it is 0.67, a few rays meet it.
fn files(r: usize, h: &Half) -> Result<Vec<Report>> {
    let all: Vec<_> = printed(r, h).into_iter().collect();
    let one = |(name, q): &(String, M)| {
        let grid = Grid {
            tilt: 3.,
            least: 0.79,
            spare: [0, 80, 0],
            ..prints::WALLS
        };
        let file = root(r).join(format!("enclosure/stl/{name}.stl"));
        Ok(prints::check(&file, &h.case.frame.world(q), &grid)?.0)
    };
    all.par_iter().map(one).collect()
}

/// No two parts share room, and the switches pass the deck.
fn room(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut all = unit(h);
    all.insert("base".into(), h.base.clone());
    all.insert("screws".into(), h.parts["screws"].clone());
    let all: Vec<_> = all.iter().collect();
    let pairs: Vec<_> = (0..all.len())
        .flat_map(|i| (0..i).map(move |j| (j, i)))
        .collect();
    // The catches of the switches are in the deck, wire and flanges lie on the board.
    let mut report = Report::new(format!("{} parts without overlap", all.len()));
    report.faults = pairs
        .par_iter()
        .filter_map(|&(i, j)| {
            let ((a, p), (b, q)) = (all[i], all[j]);
            let common = p ^ q;
            let v = common.volume();
            let at = common.bounding_box().map(|b| (b.min(), b.max()));
            (v > TOUCH).then(|| format!("{a} and {b} share {v:.4} mm³ at {at:.1?}"))
        })
        .collect();
    let mut way = Report::new("switches go through the deck");
    let skirt = switch::housing(0.).slice_to_cross_section(0.1).hull();
    let throat = prism(&skirt, 0., 5.);
    way.faults = real(r)
        .filter(|k| overlap(&throat.translate(k.stem[0], k.stem[1], 0.), &h.deck) > TOUCH)
        .map(|k| k.id.clone())
        .collect();
    Ok(vec![report, way])
}

fn gaps(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut report = Report::new("Clearances                       nominal   adverse");
    let out = &mut report;
    let q = |name: &str| &h.parts[name];
    let electronics = if r == SOLID {
        q("electronics").clone()
    } else {
        q("electronics") - &plan::link(r)
    };
    gap(
        out,
        "sockets and chips to base",
        &electronics,
        &h.base,
        0.30,
    );
    let all = crate::board::electronics(r);
    let button = all.iter().find(|p| p.id == BUTTON).expect("a button");
    let [_, stem] = button::solids(button, plan::LOW);
    gap(out, "BOOT button to base", &stem, &h.base, button::AIR);
    gap(out, "pegs to base", q("pegs"), &h.base, 0.30);
    gap(out, "stabilisers to base", q("stabilisers"), &h.base, 0.30);
    gap(out, "screws to board", q("screws"), q("board"), 0.25);
    gap(
        out,
        "electronics to screws",
        q("electronics"),
        q("screws"),
        1.0,
    );
    // Sideways between board and base.
    let band = h.base.trim_by_plane([0., 0., 1.], plan::LOW + 0.05);
    gap(out, "board edge to base", q("board"), &band, 0.30);
    // Sliders at the end of their stroke, in the openings of the board.
    let up = h.parts["stabilisers"].trim_by_plane([0., 0., 1.], 1.05);
    let sliders = up.translate(0., 0., -3.05);
    let stroke: Vec<M> = real(r)
        .filter_map(|k| k.stabiliser.map(|at| (at, k)))
        .flat_map(|(at, k)| at.map(|x| [x, k.stem[1]]))
        .map(|[x, y]| block(x - 2.05, x + 2.05, y - 3.2, y + 3.2, -9., 9.))
        .collect();
    let sliders = &sliders ^ &union(&stroke);
    gap(out, "pressed stabilisers to base", &sliders, &h.base, 0.30);
    // Support of the board.
    let span = farthest(r, h);
    out.notes
        .push(format!("board at most {span:.1} mm from a support"));
    {
        let x = USB[r];
        let shell = plan::shell(r);
        gap(
            out,
            &format!("shell of the port at {x:.1} to base"),
            &shell,
            &h.base,
            0.30,
        );
    }
    if r != 0 {
        // 15 × 8 mm grip on a 6.51 mm exposed shell at the deepest 6.40 mm datum.
        let [x, y] = [USB[r], MOUTH[r]];
        let face = if r == SOLID { 94.25 } else { grip::USB_FACE };
        // An uninterrupted rim around the opening, measured from the seat floor.
        let hole = cad::port(x, PORT_Z, 10.36, 4.22, face - 0.80, y + 1., 1.72);
        let rim = &cad::port(x, PORT_Z, 11.96, 5.82, face - 0.80, face, 2.52) - &hole;
        out.expect(
            (&rim - &h.base).volume() < TOUCH && overlap(&hole, &h.base) < TOUCH,
            "USB opening or surrounding wall interrupted".to_owned(),
        );
        let grip = block(
            x - 7.5,
            x + 7.5,
            y + 0.11,
            y + 35.11,
            PORT_Z - 4.,
            PORT_Z + 4.,
        );
        gap(out, "USB plug to case", &grip, &(&h.base + &h.deck), 0.29);
        gap(out, "USB plug to board", &grip, q("board"), 0.30);
        let desk = h
            .case
            .frame
            .world(&grip)
            .bounding_box()
            .expect("plug")
            .min()[2];
        note(out, "USB plug above desk", desk, 0.30);
        if r == SOLID {
            return Ok(vec![report]);
        }
    }
    let grip = crate::case::along(LINK[r], LINK_Z, [5.; 2], RIM, RIM + 25.);
    gap(out, "Jack grip to base", &grip, &h.base, 0.60);
    let link = plan::link(r);
    gap(out, "round jack to base", &link, &h.base, 0.14);
    let middle = link
        .trim_by_plane([0., 1., 0.], TAIL + 0.5)
        .trim_by_plane([0., -1., 0.], 0.5 - SHOULDER);
    gap(
        out,
        "round jack to base sideways and below",
        &middle,
        &h.base,
        0.30,
    );
    let nose = link.trim_by_plane([0., 1., 0.], SHOULDER + 0.2);
    gap(out, "nose of the round jack to base", &nose, &h.base, 0.30);
    Ok(vec![report])
}

/// Largest distance of a point of the board from a post, the rim of the case left out.
fn farthest(r: usize, h: &Half) -> f64 {
    let all: Vec<P> = h
        .posts
        .iter()
        .copied()
        .chain(SCREWS[r].iter().map(|&[x, y, _]| [x, y]))
        .collect();
    let near = |x: f64, y: f64| {
        let far = all.iter().map(|[a, b]| (a - x).hypot(b - y));
        far.fold(99., f64::min)
    };
    let (w, n) = (h.case.width, 60);
    let spots = (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j)));
    spots
        .map(|(i, j)| {
            let t = |k: i32, a: f64, b: f64| a + (b - a) * f64::from(k) / f64::from(n);
            near(t(i, SIDE, w - SIDE), t(j, FRONT, REAR))
        })
        .fold(0., f64::max)
}

/// Where the unit turns: in the rear wall, at the middle of the ports.
const PIVOT: [f64; 3] = [0., 93.4, PORT_Z];
/// Along the nose of the round jack into its hole behind the wall, ports into their openings, then down in front.
pub const WAY: [Pose; 11] = [
    [-24., 0., -4.5, 12.],
    [-24., 0., -4.5, 1.8],
    [-24., 0., -2.45, 0.85],
    [-24., 0., -1.5, 0.35],
    [-21., 0., -1.09, 0.27],
    [-15., 0., -0.78, 0.22],
    [-8., 0., -0.45, 0.2],
    [-3., 0., -0.1, 0.21],
    [-2., 0., -0.03, 0.22],
    [-1., 0., 0., 0.20],
    [0., 0., 0., 0.],
];

fn closing(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut way = WAY;
    if r == SOLID {
        // No jack nose to thread through the wall. Start closer to clear the middle posts.
        way[0][2] = -3.10;
        way[1] = [-24., 0., -3.10, 1.3];
    }
    let loaded = joined(&unit(h));
    let still = Parts::from([("base".to_owned(), h.base.clone())]);
    Ok(vec![path(
        "deck and board into the base",
        &loaded,
        PIVOT,
        &steps(&way, 20),
        still,
    )])
}

/// Slightly to the rear, so that the hook behind the socket of Esc passes it, then forward at the end.
const LOWER: [Pose; 3] = [[0., 0., 0.4, 14.], [0., 0., 0.4, 0.6], [0.; 4]];

fn lowering(_: usize, h: &Half) -> Result<Vec<Report>> {
    let deck = &h.deck + &h.parts["stabilisers"];
    let still = only(&h.parts, &["board", "electronics"]);
    Ok(vec![path(
        "deck onto the board",
        &deck,
        PIVOT,
        &steps(&LOWER, 20),
        still,
    )])
}

fn stabilisers(r: usize, h: &Half) -> Result<Vec<Report>> {
    let keys = real(r).filter_map(|k| moves::stabiliser(k, 0., &h.deck, &h.parts["stabilisers"]));
    Ok(keys.map(|[first, _]| first).collect())
}

/// The screw goes through the whole nut, its head has a seat and hides in the base, and the nut gets to its place.
fn screws(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut report = Report::new("Case screws");
    let out = &mut report;
    let (z, base) = (BEARING, plan::LOW - 0.05 - BEARING);
    note(out, "thread beyond the nut", z + LENGTH - SHELF - NUT, 0.30);
    out.notes.push(format!(
        "nylon {base:.2} under the head, {SHELF:.2} under the nut"
    ));
    out.expect(base.min(SHELF) >= 0.80, "thin seat".to_owned());
    for &[x, y, turn] in SCREWS[r] {
        let what = format!("screw at {x:.1}, {y:.1}");
        let deep = z - keyboard::fasteners::HEAD - bottom(&h.case, y);
        note(out, &format!("{what}: head under the bottom"), deep, 0.30);
        let seat = &cyl(x, y, 1.60, z + 0.01, z + base - 0.01) - &cyl(x, y, 0.97, z, 2.);
        let full = (&seat ^ &h.base).volume() / seat.volume();
        out.expect(full > 0.98, format!("{what}: seat of the head {full:.3}"));
        let seat = &cyl(x, y, 1.55, 0.05, SHELF - 0.05) - &cyl(x, y, 1.02, 0., 2.);
        let full = (&seat ^ &h.deck).volume() / seat.volume();
        out.expect(full > 0.98, format!("{what}: seat of the nut {full:.3}"));
        // The nut slides in from the room of the block over the floor of the slot, then drops into its pocket.
        let (s, c) = turn.to_radians().sin_cos();
        let nut = keyboard::fasteners::nut(3.2, NUT)
            .rotate(0., 0., turn)
            .translate(x, y, SHELF);
        let way = (0..=12).map(|i| f64::from(i) * 0.5);
        let up = 0.40;
        let drop = linspace(0., up, 5).map(|w| [0., 0., w]);
        let way = drop.chain(way.map(|d| {
            if vertical([x, y, turn]) {
                [0., 0., d]
            } else {
                [c * d, s * d, up]
            }
        }));
        let hit = way.filter(|[u, v, w]| overlap(&nut.translate(*u, *v, *w), &h.deck) > TOUCH);
        let hit: Vec<_> = hit.collect();
        out.expect(hit.is_empty(), format!("{what}: nut hits at {hit:.1?}"));
    }
    Ok(vec![report])
}

/// Hooks and ledges: how far they overlap to the rear, and their gap.
fn hooks(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut report = Report::new("Toes of the deck");
    for &x in HOOKS[r] {
        let near = block(x - 2.1, x + 2.1, 88., 95., -7., -0.5);
        let (toe, ledge) = (&h.deck ^ &near, &h.base ^ &near);
        let up = linspace(0., 1., 101)
            .find(|z| overlap(&toe.translate(0., 0., *z), &ledge) > TOUCH)
            .unwrap_or(1.);
        note(&mut report, &format!("toe at {x:.1} rises"), up, 0.);
        report.expect((0.1..0.8).contains(&up), format!("toe at {x:.1}: {up:.2}"));
    }
    Ok(vec![report])
}

pub fn check(halves: &[usize]) -> Result<()> {
    let tests: [Test; 8] = [
        files,
        room,
        gaps,
        lowering,
        closing,
        stabilisers,
        screws,
        hooks,
    ];
    let built: Vec<_> = halves.par_iter().map(|&r| (r, half(r))).collect();
    let mut faults = 0;
    for (r, h) in &built {
        let reports: Vec<_> = tests.par_iter().map(|t| t(*r, h)).collect::<Result<_>>()?;
        println!("{}", side(*r));
        for report in reports.iter().flatten() {
            report.print();
            faults += report.faults.len();
        }
    }
    ensure!(faults == 0, "{faults} faults");
    Ok(())
}

/// The keycaps of the Air against the new decks with their blank blocks.
pub fn caps(sides: &[usize]) -> Result<()> {
    let halves: Vec<_> = sides.iter().copied().map(half).collect();
    let items = sides.iter().copied().flat_map(real).map(|key| {
        fit::Item::Key(fit::Key {
            id: key.id.clone(),
            cap: key.cap.clone(),
            turned: key.turned,
            x: key.x,
            y: key.y,
            switch_turn: key.turn.into(),
            deck: usize::from(sides.len() > 1 && key.id.starts_with('R')),
        })
    });
    let covers = sides.iter().copied().enumerate().flat_map(|(i, r)| {
        blanks(r).map(move |k| {
            fit::Item::Cover(fit::Cover {
                id: k.id.clone(),
                deck: i,
                solid: blank(k).trim_by_plane([0., 0., 1.], NECK),
            })
        })
    });
    // The wall, plate and grooves as printed. The blocks are checked as covers.
    let decks = halves.iter().enumerate().map(|(i, h)| {
        let r = sides[i];
        let blocks: Vec<M> = blanks(r)
            .map(|k| blank(k).trim_by_plane([0., 0., 1.], WALL_TOP))
            .collect();
        let deck = &h.deck - &union(&blocks);
        if r == SOLID {
            &(&deck + &h.parts["screws"]) + &h.parts["nuts"]
        } else {
            deck
        }
    });
    fit::check(&fit::Keyboard {
        items: items.chain(covers).collect(),
        decks: decks.collect(),
        plate: switch::SEAT,
        neck: fit::Neck {
            foot: NECK,
            top: WALL_TOP,
        },
    })
}
