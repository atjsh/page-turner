//! Checks the prints, the room of all parts in the closed case and how they go together. An error is one
//! displacement of 0.30 mm between two parts, not a sum of several.
use crate::{case::*, places::*, plan, printed, wires};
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
    let names = ["switches", "sockets", "pegs", "stabilisers", "nuts"];
    let mut out = only(&h.parts, &names);
    out.insert("deck".into(), h.deck.clone());
    out
}
/// What lies in the open base.
fn stock(h: &Half) -> Parts {
    let mut out = only(&h.parts, &["board", "electronics"]);
    out.insert("base".into(), h.base.clone());
    out
}

/// The print files are current and have no thin walls, as in the Air: under the skirts of the caps the plate is
/// 0.90, behind the rear row it is 0.67.
fn files(r: usize, h: &Half) -> Result<Vec<Report>> {
    let all: Vec<_> = printed(r, h).into_iter().collect();
    let one = |(name, q): &(String, M)| {
        let grid = Grid {
            tilt: 3.,
            least: 0.79,
            spare: [0, 80, 0],
            ..prints::WALLS
        };
        let file = root().join(format!("enclosure/stl/{name}.stl"));
        Ok(prints::check(&file, &h.case.frame.world(q), &grid)?.0)
    };
    all.par_iter().map(one).collect()
}

/// No two parts share room, and the switches pass the deck.
fn room(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut all = unit(h);
    all.extend(stock(h));
    all.insert("screws".into(), h.parts["screws"].clone());
    let all: Vec<_> = all.iter().collect();
    let pairs: Vec<_> = (0..all.len())
        .flat_map(|i| (0..i).map(move |j| (j, i)))
        .collect();
    let mut report = Report::new(format!("{} parts without overlap", all.len()));
    report.faults = pairs
        .par_iter()
        .filter_map(|&(i, j)| {
            let ((a, p), (b, q)) = (all[i], all[j]);
            // The catches of the switches are in the deck, their pins in the sockets.
            if [a, b].iter().any(|n| *n == "switches") {
                return None;
            }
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
    let frame = &h.case.frame;
    let q = |name: &str| &h.parts[name];
    let link = frame.from_floor(&plan::link(r));
    let rest = q("electronics") - &link;
    gap(out, "sockets to base", q("sockets"), &h.base, 0.30);
    gap(out, "sockets to small parts", q("sockets"), &rest, 0.30);
    gap(out, "sockets to round jack", q("sockets"), &link, 0.30);
    gap(out, "sockets to board", q("sockets"), q("board"), 0.30);
    gap(out, "pegs to base", q("pegs"), &h.base, 0.30);
    // The bars beside the sliders stand 0.15 below their flanges, as in the Air.
    gap(out, "stabilisers to base", q("stabilisers"), &h.base, 0.14);
    gap(out, "small parts to deck", &rest, &h.deck, 0.30);
    gap(out, "round jack to deck", &link, &h.deck, HOLD - 0.01);
    gap(out, "board to deck", q("board"), &h.deck, HOLD - 0.01);
    gap(out, "screws to board", q("screws"), q("board"), 0.30);
    gap(out, "small parts to base", &rest, &h.base, 0.30);
    // Sideways between board and base: the rests and the floor left out.
    let band = frame.from_floor(
        &frame
            .to_floor(&h.base)
            .trim_by_plane([0., 0., 1.], LOW + 0.05),
    );
    gap(out, "board edge to base", q("board"), &band, PUSH - 0.01);
    // Sliders at the end of their stroke.
    let up = h.parts["stabilisers"].trim_by_plane([0., 0., 1.], 1.05);
    let sliders = up.translate(0., 0., -3.05);
    let stroke: Vec<M> = real(r)
        .filter_map(|k| k.stabiliser.map(|at| (at, k)))
        .flat_map(|(at, k)| at.map(|x| [x, k.stem[1]]))
        .map(|[x, y]| block(x - 2.05, x + 2.05, y - 3.2, y + 3.2, -9., 9.))
        .collect();
    let sliders = &sliders ^ &union(&stroke);
    gap(out, "pressed stabilisers to base", &sliders, &h.base, 0.30);
    let shell = frame.from_floor(&plan::shell(r));
    gap(out, "shell of the USB port to base", &shell, &h.base, 0.30);
    gap(out, "shell of the USB port to deck", &shell, &h.deck, 0.30);
    let m = mouth();
    let cut = |q: &M, from: f64, to: f64| {
        let q = frame.to_floor(q);
        let q = q
            .trim_by_plane([0., 1., 0.], m - from)
            .trim_by_plane([0., -1., 0.], to - m);
        frame.from_floor(&q)
    };
    gap(out, "round jack to base", &link, &h.base, PUSH - 0.01);
    let middle = cut(&link, TAIL - 0.5, SHOULDER + 0.5);
    gap(out, "round jack to base sideways", &middle, &h.base, 0.30);
    let nose = cut(&link, SHOULDER - 0.2, -1.);
    gap(out, "nose of the round jack to base", &nose, &h.base, 0.30);
    // The plug of the cable, Ø8 at most, and the overmould of a USB plug over the desk.
    let desk = LINK_Z + POCKET;
    out.notes.push(format!(
        "axis of the round jack {desk:.2} over the desk, a plug Ø8 clears it by {:.2}",
        desk - 4.
    ));
    out.notes.push(format!(
        "middle of the USB port {:.2} over the desk",
        PORT_HIGH + POCKET
    ));
    Ok(vec![report])
}

/// The board goes into the open base: the nose of its jack along its hole, then down over the foot in front.
pub const WAY: [Pose; 7] = [
    [-24., 0., -3.3, 12.],
    [-24., 0., -3.0, 1.9],
    [-24., 0., -2.35, 1.25],
    [-24., 0., -1.3, 0.3],
    [-24., 0., -0.7, 0.],
    [-4., 0., -0.02, 0.],
    [0., 0., 0., 0.],
];

fn closing(r: usize, h: &Half) -> Result<Vec<Report>> {
    let frame = &h.case.frame;
    let board = frame.to_floor(&joined(&only(&h.parts, &["board", "electronics"])));
    let base = Parts::from([("base".to_owned(), frame.to_floor(&h.base))]);
    let pivot = [0., mouth() - 1.1, LINK_Z];
    let first = path("board into the base", &board, pivot, &steps(&WAY, 20), base);
    // The wires from key to key and the diodes move with the deck. Those to the board bend.
    let mut deck = unit(h);
    let fixed = wires::all(r)?.into_iter().filter(|w| w.step > 1);
    deck.insert(
        "wires".into(),
        wires::wire_solid(&fixed.collect::<Vec<_>>()),
    );
    deck.insert("diodes".into(), wires::diode_solid(&wires::diodes(r)?));
    let loaded = joined(&deck);
    let toes = union(&HOOKS[r].iter().map(|&x| toe(x)).collect::<Vec<_>>());
    let below = joined(&stock(h));
    Ok(vec![
        first,
        moves::close(&loaded, stock(h)),
        moves::swing(&toes, &below),
    ])
}

fn stabilisers(r: usize, h: &Half) -> Result<Vec<Report>> {
    let keys =
        real(r).filter_map(|k| moves::stabiliser(k, lift(k), &h.deck, &h.parts["stabilisers"]));
    Ok(keys.map(|[first, _]| first).collect())
}

/// The screw holds 1.3 of thread in its nut, and its head has a seat and hides in the base.
fn screws(r: usize, h: &Half) -> Result<Vec<Report>> {
    let mut report = Report::new("Case screws");
    let out = &mut report;
    for &[x, y, turn] in SCREWS[r] {
        let z = bearing(&h.case, y);
        let what = format!("screw at {x:.1}, {y:.1}");
        out.notes.push(format!(
            "{what}: head {:.2} under the bottom, tip {:.2} over the nut",
            z - 0.82 - bottom(&h.case, y),
            z + LENGTH - 2.5
        ));
        out.expect(z + LENGTH >= 2.5 + 0.3, format!("{what}: short in the nut"));
        let seat = &cyl(x, y, 1.60, z + 0.01, z + 1.0) - &cyl(x, y, 0.97, z, z + 2.);
        let full = (&seat ^ &h.base).volume() / seat.volume();
        out.expect(full > 0.98, format!("{what}: seat of the head {full:.3}"));
        let seat = &cyl(x, y, 1.55, 0.05, 1.05) - &cyl(x, y, 1.02, 0., 2.);
        let full = (&seat ^ &h.deck).volume() / seat.volume();
        out.expect(full > 0.98, format!("{what}: seat of the nut {full:.3}"));
        // The nut slides in from the room of the block.
        let (s, c) = turn.to_radians().sin_cos();
        let nut = keyboard::fasteners::nut(3.2, 1.30)
            .rotate(0., 0., turn)
            .translate(x, y, 1.20);
        let way = (0..=12).map(|i| f64::from(i) * 0.5);
        let hit = way.filter(|d| overlap(&nut.translate(c * d, s * d, 0.), &h.deck) > TOUCH);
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

pub fn check(halves: &[usize], only: Option<&str>) -> Result<()> {
    let tests: [(&str, Test); 8] = [
        ("files", files),
        ("room", room),
        ("gaps", gaps),
        ("closing", closing),
        ("stabilisers", stabilisers),
        ("screws", screws),
        ("hooks", hooks),
        ("wires", wires::check),
    ];
    let tests: Vec<Test> = tests
        .into_iter()
        .filter(|(name, _)| only.is_none_or(|o| o == *name))
        .map(|(_, t)| t)
        .collect();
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
pub fn caps() -> Result<()> {
    let halves = [0, 1].map(half);
    let items = KEYS.iter().filter(|k| !k.cover()).map(|key| {
        fit::Item::Key(fit::Key {
            id: key.id.clone(),
            cap: key.cap.clone(),
            turned: key.turned,
            x: key.x,
            y: key.y,
            switch_turn: key.turn.into(),
            deck: usize::from(key.id.starts_with('R')),
        })
    });
    let covers = [0, 1].into_iter().flat_map(|r| {
        blanks(r).map(move |k| {
            fit::Item::Cover(fit::Cover {
                id: k.id.clone(),
                deck: r,
                solid: blank(k).trim_by_plane([0., 0., 1.], NECK),
            })
        })
    });
    // The wall, plate and grooves as printed. The blocks are checked as covers.
    let decks = halves.iter().enumerate().map(|(r, h)| {
        let blocks: Vec<M> = blanks(r)
            .map(|k| blank(k).trim_by_plane([0., 0., 1.], WALL_TOP))
            .collect();
        &h.deck - &union(&blocks)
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
