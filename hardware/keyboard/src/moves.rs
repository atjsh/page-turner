//! Checks that the cases share: putting parts in and taking them out, screws and nuts, and the spring
//! catches of the plate. Parts stand in the key frame unless it says floor frame.
use crate::{bay::*, covers, fasteners::*, keys::Key, *};
use cad::{stabiliser::stab, sweep::*};
use rayon::prelude::*;

/// Parts stop just short of the faces they bear on.
pub const SHORT: f64 = 0.002;
/// Where a plate turns down on its rear edge.
const REAR_EDGE: [f64; 3] = [0., D - 2.05, 0.42];

/// A turn about the x axis in degrees, and the shift from the place of the part.
pub type Pose = [f64; 4];

/// Notes a gap and what one error leaves of it.
pub fn note(report: &mut Report, what: &str, gap: f64, least: f64) {
    let line = format!("{what:36} {gap:8.5} {:+8.5} mm", gap - ERROR);
    report.notes.push(line);
    report.expect(
        gap + 1e-5 >= least,
        format!("{what}: {gap:.5} mm, not {least}"),
    );
}

/// Notes the gap between two parts, 8 mm at most. The time grows fast with the distance searched, so it
/// starts near.
pub fn gap(report: &mut Report, what: &str, a: &M, b: &M, least: f64) {
    let end = (least + 1.).max(8.);
    let mut reach = least + 0.5;
    let mut gap = a.min_gap(b, reach);
    while gap >= reach && reach < end {
        reach = (2. * reach).min(end);
        gap = a.min_gap(b, reach);
    }
    note(report, what, gap, least);
}

fn turned(q: &M, [x, y, z]: [f64; 3], [angle, u, v, w]: Pose) -> M {
    let q = q.translate(-x, -y, -z).rotate(angle, 0., 0.);
    q.translate(x + u, y + v, z + w)
}

/// Moves a part past those that stand still.
pub fn path(what: &str, q: &M, pivot: [f64; 3], way: &[Pose], still: Parts) -> Report {
    let mut report = Report::new(format!("{what}: {} poses", way.len()));
    report.faults = Group::new(still).sweep(TOUCH, way, |&pose| {
        (format!("at {pose:.2?}"), turned(q, pivot, pose))
    });
    report
}

/// The smallest gap to one part on such a way, 1 mm at most.
pub fn nearest(q: &M, pivot: [f64; 3], way: &[Pose], to: &M) -> f64 {
    let gaps = way
        .par_iter()
        .map(|&pose| turned(q, pivot, pose).min_gap(to, 1.));
    gaps.reduce(|| 1., f64::min)
}

/// The same without a turn.
pub fn slide(what: &str, q: &M, way: &[[f64; 3]], still: Parts) -> Report {
    let way: Vec<_> = way.iter().map(|&[x, y, z]| [0., x, y, z]).collect();
    path(what, q, [0.; 3], &way, still)
}

/// Straight up or down along z, `n` poses.
pub fn rise(what: &str, q: &M, [from, to]: [f64; 2], n: usize, still: Parts) -> Report {
    let way: Vec<_> = linspace(from, to, n).map(|z| [0., 0., z]).collect();
    slide(what, q, &way, still)
}

/// How a plate turns down, in degrees.
fn closing() -> impl Iterator<Item = f64> {
    linspace(-32., 0., 129)
}

/// The plate with all it carries: its rear edge is seated first, then it turns down.
pub fn close(loaded: &M, still: Parts) -> Report {
    let drop = steps(&[[-32., 0., 0., 12.], [-32., 0., 0., 0.]], 10);
    let mut way = drop[..10].to_vec();
    way.extend(closing().map(|angle| [angle, 0., 0., 0.]));
    path("loaded deck", loaded, REAR_EDGE, &way, still)
}

/// The toes of the rear hooks on that way, over everything in the base.
pub fn swing(toes: &M, below: &M) -> Report {
    let way: Vec<_> = closing().collect();
    let gaps = way
        .par_iter()
        .map(|&angle| turned(toes, REAR_EDGE, [angle, 0., 0., 0.]).min_gap(below, 1.));
    let gap = gaps.reduce(|| 1., f64::min);
    let mut report = Report::new(format!(
        "Rear hook swing {gap:.3}, {:.3} mm after error",
        gap - ERROR
    ));
    report.expect(gap > ERROR, "the hooks come too close");
    report
}

/// Which way a part bears at once when it starts one error off its place. Nothing here is a fault.
pub fn contacts(what: &str, q: &M, still: &M) -> String {
    let mut line = what.to_owned();
    for e in [ERROR, -ERROR] {
        for [x, y, z] in [[e, 0., 0.], [0., e, 0.], [0., 0., e]] {
            let hit = overlap(&q.translate(x, y, z), still) > TOUCH;
            line += if hit { " hit" } else { " -" };
        }
    }
    line
}

/// How far a shape placed with `Frame::low` moves to the rear in the floor frame.
fn back(frame: &Frame) -> f64 {
    let (c, s) = slope();
    frame.height() * s / c
}

/// Changing a cell: the door comes off, then the cell comes out past the holder. `x` is the middle of the
/// holder and `side` that of its positive tab. `still` is all the rest, in the floor frame.
pub fn cell(n: usize, frame: &Frame, bay: &Bay, x: f64, side: f64, still: &Parts) -> [Report; 2] {
    let area = block(x - 18., x + 18., -1., 31., -4., 16.);
    let near = |others: &[(&str, &M)]| {
        let near = still.iter().map(|(name, q)| (name.clone(), q ^ &area));
        let mut near: Parts = near.collect();
        near.extend(
            others
                .iter()
                .map(|&(name, q)| (name.into(), frame.to_floor(q))),
        );
        near
    };
    // Without its screw the door drops a little before its front tips down.
    let way = [
        [0., 0., 0.],
        [0., 0., 0.14],
        [8.5, 0., 0.14],
        [10., 1.6, 0.14],
        [10., 1.83, 0.25],
        [10., 2.1, 0.70],
        [10., 2.3, 3.],
    ]
    .map(|[angle, front, down]| [angle, 0., -front, -down - SHORT]);
    let door = path(
        &format!("door {n}"),
        &frame.to_floor(&bay.door),
        [0., 25.35 + back(frame), 1.36],
        &steps(&way, 8),
        near(&[
            ("holder", &bay.holder),
            ("lugs of the holder", &bay.lugs),
            ("cell", &bay.coin),
        ]),
    );

    // The negative edge tips down first. Seen from below the middle of the cell stays in the cradle.
    let edge = [x + side * 10., 13.30 + back(frame), 6.86 - 4.35];
    let disc = frame.to_floor(&bay.coin);
    let disc = disc.translate(-edge[0], -edge[1], -edge[2]);
    let way = [
        [0., 0., 0.],
        [30., 0., 0.],
        [30., 0., 1.],
        [30., 0.4, 3.],
        [30., 1.2, 8.],
    ];
    let way = steps(&way, 12);
    let mut out = Report::new(format!("cell {n}: {} poses", way.len()));
    out.faults =
        Group::new(near(&[("holder", &bay.holder)])).sweep(TOUCH, &way, |&[angle, aside, down]| {
            let (s, c) = angle.to_radians().sin_cos();
            let shift = 10. * (1. - c) - 1.6 * s + aside;
            let q = disc.rotate(0., -side * angle, 0.);
            let q = q.translate(edge[0] - side * shift, edge[1], edge[2] - down - SHORT);
            (format!("{angle:.1} degrees, {down:.2} down"), q)
        });
    [door, out]
}

/// Slides a cover on over its spring catch. `still` is all the rest: the plate without catches, the parts
/// in it, the other catches, and the covers that are already there.
pub fn cover(key: &Key, lid: &M, still: &Parts) -> Report {
    let end = covers::axes(key).length + 1.;
    let zone = covers::placed(key, &block(-4., end, 0., 19.1, 2.65, 9.4));
    let near = still.iter().map(|(name, q)| (name.clone(), q ^ &zone));
    let [x, y] = covers::way(key);
    let way = [
        [covers::SLIDE, 4.],
        [covers::SLIDE, 0.],
        [2.36, 0.],
        [1.7, 0.],
        [0.45, 0.],
        [0., 0.],
    ];
    let way = steps(&way, 7);
    let at = |&[d, up]: &[f64; 2]| lid.translate(-x * d, -y * d, up);
    let what = |[d, up]: &[f64; 2]| format!("{d:.2} before its place, {up:.2} up");
    let mut report = Report::new(format!(
        "{} cover slide, 0.46 mm peak spring deflection",
        key.id
    ));
    report.faults = Group::new(near.collect()).sweep(TOUCH, &way, |p| (what(p), at(p)));
    let spring = |p: &[f64; 2]| {
        let d = p[0];
        // The shoe lifts the tip on its slope and holds it until it falls into place.
        let lift = if d < 0.45 {
            0.20 + 0.26 * d / 0.45
        } else {
            (0.46 * (2.36 - d) / 0.66).clamp(0., 0.46)
        };
        let [hook, slim] = covers::BEAMS.map(|(_, beam)| covers::hook(key, lift, beam));
        if overlap(&at(p), &hook) >= TOUCH {
            return Some(format!("{}: its own spring catch", what(p)));
        }
        // What clears the thick beam then clears the thin one too.
        let inside = (&slim - &hook).volume().abs() < TOUCH;
        (!inside).then(|| format!("{}: the thin beam leaves the thick one", what(p)))
    };
    report.faults.par_extend(way.par_iter().filter_map(spring));
    report
}

/// Pushes the stabiliser of a wide key into the plate from below, then brings the socket of its switch,
/// which lies under the wire. `lift` is the height of the switch. None for the other keys.
pub fn stabiliser(key: &Key, lift: f64, deck: &M, stabs: &M) -> Option<[Report; 2]> {
    let at = key.stabiliser?;
    let [x, y] = key.stem;
    let mut unit = union(&stab(at, y, key.wire_rear(), switch::SEAT));
    for u in at {
        // The noses give way.
        for a in [u - 4., u + 3.15] {
            unit.cut(&block(a, a + 0.85, y - 5., y + 5., switch::SEAT, 4.));
        }
    }
    let near = block(at[0] - 6., at[1] + 6., y - 22., y + 22., -9., 12.);
    let mut still = Parts::from([("deck".into(), deck ^ &near)]);
    let first = rise(
        &format!("{} stabiliser", key.id),
        &unit,
        [-14., -SHORT],
        57,
        still.clone(),
    );
    still.insert("stabiliser".into(), stabs ^ &near);
    let own = seats::socket(x, y, key.turn, lift);
    let what = format!("{} socket", key.id);
    Some([first, rise(&what, &own, [-10., -SHORT], 26, still)])
}

/// Shortest and longest M1.6 x 5 screw below its head.
const REACH: [f64; 2] = [4.76 - ERROR, 5.24 + ERROR];

/// The largest nut, as a prism.
fn gauge() -> M {
    nut(3.2 + ERROR, 1.30 + ERROR).hull()
}

/// A large nut fits a narrow slot, and in a wide one a small nut needs epoxy on its flats.
pub fn slots() -> Report {
    let gap = (ACROSS + ERROR - 3.02) / 2.;
    let mut report = Report::new(format!(
        "Fill both flats with epoxy, centred gap up to {gap:.2} mm a side"
    ));
    let fits = ACROSS - ERROR >= 3.2 && ACROSS + ERROR > 3.41;
    report.expect(fits, format!("a slot of {ACROSS} mm"));
    report
}

/// A case screw and its nut, which goes down beside the post and slides in along `turn`.
pub fn case_screw([x, y, turn]: [f64; 3], base: &M, deck: &M) -> Report {
    let z = head(y);
    let nut = gauge().translate(0., 0., z - 4.13);
    let hull =
        |a: [f64; 3], b: [f64; 3]| M::batch_hull(&[a, b].map(|[x, y, z]| nut.translate(x, y, z)));
    let way = &hull([4.35, 0., 0.], [4.35, 0., 8.]) + &hull([4.35, 0., 0.], [0.; 3]);
    let way = way.rotate(0., 0., turn).translate(x, y, 0.);
    let ledge = &cyl(x, y, 1.55, z - 2.50, z - 1.30) - &cyl(x, y, 1.01, z - 3., z);
    let beyond = REACH[0] - 3.80;
    let mut report = Report::new(format!(
        "Top screw at x{x:.2}: {beyond:.2} mm beyond nut at minimum reach"
    ));
    report.expect(overlap(&way, base) < TOUCH, "the way of the nut");
    report.expect((&ledge - base).volume() < TOUCH, "the ledge over the nut");
    let shank = cyl(x, y, 0.80, z - REACH[1], z);
    report.expect(
        overlap(&shank, base) < TOUCH,
        "the longest screw in the base",
    );
    let top = cyl(x, y, 1.60 + ERROR / 2., z, 10.);
    report.expect(
        overlap(&top, deck) < TOUCH,
        "the head of the screw in the deck",
    );
    report.expect(beyond > 0.35, "the shortest screw");
    report
}

/// A door screw, its nut, which goes into the plate from the rear, and what carries the rim of the door: at
/// least `rim` mm² of the front ledge and of the rear stop.
pub fn door_screw(frame: &Frame, bay: &Bay, base: &M, deck: &M, rim: [f64; 2]) -> Report {
    let [x, y] = bay.xy;
    let z = DOOR_NUT;
    let front = gauge().rotate(0., 0., 30.).translate(x, y, z + 0.02);
    let rear = front.translate(0., 4.5, 0.);
    let below = rear.translate(0., 0., -6.);
    let way = &M::batch_hull(&[front, rear.clone()]) + &M::batch_hull(&[rear, below]);
    let way = frame.low(&way);
    let seat = &cyl(x, y, 1.55, z - 1.49, z) - &cyl(x, y, 1.01, z - 2., z + 1.);
    let shank = cyl(x, y, 0.8, DOOR_HEAD, DOOR_HEAD + REACH[1]);
    let beyond = DOOR_HEAD + REACH[0] - z - 1.30;
    // Both the front ledge and the rear stop have to carry the rim.
    let plan = |q: &M, z: f64| frame.to_floor(q).slice_to_cross_section(z);
    let face = plan(&bay.door, 2.599);
    let [ledge, stop] = [&bay.ledge, &bay.rear].map(|q| (&face ^ &plan(q, 2.601)).area());
    let mut report = Report::new(format!(
        "Door screw at x{x:.2}: {beyond:.2} mm beyond nut, {:.3} mm² bearing",
        ledge + stop
    ));
    report.expect(overlap(&way, deck) < TOUCH, "the way of the nut");
    report.expect(
        overlap(&way, &bay.rear) > 1.,
        "the base must keep the nut in",
    );
    report.expect(
        (&frame.low(&seat) - deck).volume() < TOUCH,
        "the shelf under the nut",
    );
    report.expect(
        overlap(&frame.low(&shank), deck) < TOUCH,
        "the longest screw in the deck",
    );
    report.expect(beyond > 0.35, "the shortest screw");
    gap(&mut report, "Door to nut post", &bay.door, deck, ERROR);
    for (what, q) in [("ledge", &bay.ledge), ("rear stop", &bay.rear)] {
        report.expect(
            (q - base).volume() < TOUCH,
            format!("the {what} in the base"),
        );
    }
    report.expect(
        ledge > rim[0] && stop > rim[1],
        format!("the rim of the door bears on {ledge:.3} and {stop:.3} mm²"),
    );
    report
}

/// The post of a door nut in a plate as printed, in the desk frame, has no wall under 1 mm. Level with the
/// desk it is a prism between two of its horizontal faces, so one slice between each two is enough.
pub fn door_post(frame: &Frame, bay: &Bay, deck: &M) -> Vec<String> {
    let post = deck ^ &frame.world(&bay.post);
    let (points, stride, _) = post.to_mesh_f32();
    let mut levels: Vec<_> = points
        .chunks_exact(stride)
        .map(|p| (f64::from(p[2]) * 1e4).round() / 1e4)
        .collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let thin = levels.windows(2).filter_map(|z| {
        let face = post
            .slice_to_cross_section((z[0] + z[1]) / 2.)
            .simplify(1e-4);
        // Opened by 1.00 mm. A miter limit above 2 keeps the 60 degree corners of the nut.
        let miter = |q: &C, by: f64| q.offset(by, JoinType::Miter, 3., 0);
        let loss = (&face - &miter(&miter(&face, -0.50), 0.50)).area();
        (loss >= TOUCH).then(|| {
            let x = bay.xy[0];
            format!("thin door post at x{x:.2}, z {:.2} to {:.2}", z[0], z[1])
        })
    });
    thin.collect()
}

/// Thickness of the beam of a spring catch in its middle, 4 mm behind the nose. None if it is not there.
pub fn beam(key: &Key, deck: &M) -> Option<f64> {
    let covers::Axes {
        origin: [x, y],
        u: [a, b],
        v: [c, d],
        ..
    } = covers::axes(key);
    let u = covers::offsets(key).0 + 4.;
    let [x, y] = [x + a * u + c * 2.80, y + b * u + d * 2.80];
    match deck.ray_cast([x, y, 5.50], [x, y, 7.50])[..] {
        [ref low, ref top] => Some(2. * (top.distance - low.distance)),
        _ => None,
    }
}
