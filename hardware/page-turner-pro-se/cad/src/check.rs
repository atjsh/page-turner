//! Fit of the closed case and every movement: keys, plug, nuts, board and base. The outside is that of Page Turner Air.
use crate::{case::*, parts};
use anyhow::{Result, ensure};
use cad::*;
use keyboard_pro::mx;
use page_turner_air_cad::case::POST;
use rayon::prelude::*;

/// Turned by `a` degrees round the line y, z along x, then moved.
fn tilt(q: &M, a: f64, [y, z]: [f64; 2], [dy, dz]: [f64; 2]) -> M {
    q.translate(0., -y, -z)
        .rotate(a, 0., 0.)
        .translate(0., y + dy, z + dz)
}
/// Tries every shift at every angle and follows those that are connected, from the closed place outwards.
/// Returns how far it can be turned with this much room, and the shifts there.
fn way(
    still: &M,
    moving: &M,
    pivot: [f64; 2],
    angles: &[f64],
    room: f64,
) -> (usize, Vec<[f64; 2]>) {
    const SHIFT: f64 = 0.1;
    let (wide, high) = (-27i32..=14, -14i32..=5);
    let mut open: Vec<[i32; 2]> = vec![[0, 0]];
    for (i, &a) in angles.iter().enumerate() {
        let near = |p: [i32; 2], q: &[i32; 2]| (p[0] - q[0]).abs() <= 1 && (p[1] - q[1]).abs() <= 1;
        let cells: Vec<[i32; 2]> = wide
            .clone()
            .flat_map(|y| high.clone().map(move |z| [y, z]))
            .collect();
        let free = |p: &&[i32; 2]| {
            tilt(
                moving,
                a,
                pivot,
                [f64::from(p[0]) * SHIFT, f64::from(p[1]) * SHIFT],
            )
            .min_gap(still, room)
                >= room
        };
        // Only what the last angle reaches, then what that touches, and so on.
        let (mut found, mut edge, mut seen) = (vec![], open.clone(), vec![]);
        while !edge.is_empty() {
            let next: Vec<_> = cells
                .iter()
                .filter(|c| !seen.contains(*c) && edge.iter().any(|e| near(**c, e)))
                .copied()
                .collect();
            seen.extend(&next);
            edge = next.par_iter().filter(free).copied().collect();
            found.extend(&edge);
        }
        if found.is_empty() {
            if std::env::var("SHOW").is_ok() {
                for p in &cells {
                    let hit = &tilt(
                        moving,
                        a,
                        pivot,
                        [f64::from(p[0]) * SHIFT, f64::from(p[1]) * SHIFT],
                    ) ^ still;
                    if hit.volume() < 0.6 {
                        println!("    {a} {p:?} {:.3}", hit.volume());
                        for q in hit.decompose().iter().take(6) {
                            println!(
                                "        {:.3} {:?}",
                                q.volume(),
                                q.bounding_box().map(|b| (
                                    b.min().map(|v| (v * 100.).round() / 100.),
                                    b.max().map(|v| (v * 100.).round() / 100.)
                                ))
                            );
                        }
                    }
                }
            }
            return (
                i,
                open.iter()
                    .map(|p| p.map(|v| f64::from(v) * SHIFT))
                    .collect(),
            );
        }
        open = found;
    }
    (
        angles.len(),
        open.iter()
            .map(|p| p.map(|v| f64::from(v) * SHIFT))
            .collect(),
    )
}

/// Rays from all sides meet this case and the published parts of Page Turner Air at the same places, except at the
/// openings in the rear wall and in its hollow.
fn same_outside(all: &Parts, faults: &mut Vec<String>) -> Result<()> {
    let stl = here().join("../../page-turner-air/enclosure/stl");
    let old = ["prod2-th-frame", "base", "cap-left", "cap-right"]
        .map(|k| read(stl.join(format!("{k}.stl"))).map(|q| q.translate(0., 0., LIFT)));
    let old = old.into_iter().collect::<Result<Vec<_>>>()?;
    let new = ["frame", "base", "Left keycap", "Right keycap"].map(|k| &all[k]);
    for (k, side, name) in [
        (0, 1., "right"),
        (0, -1., "left"),
        (1, -1., "front"),
        (1, 1., "rear"),
        (2, 1., "top"),
        (2, -1., "below"),
    ] {
        let (u, v) = ([1, 0, 0][k], [2, 2, 1][k]);
        let half = [22., 21.3];
        let range = |i: usize| {
            if i == 2 {
                linspace(BOTTOM + 0.03, 11. + LIFT - 0.05, 90)
            } else {
                linspace(0.03 - half[i], half[i] - 0.04, 120)
            }
        };
        // Not through the gap between the keycaps.
        let rays: Vec<_> = range(u)
            .filter(|a| u == 1 || a.abs() > 0.5)
            .flat_map(|a| range(v).map(move |b| (a, b)))
            .collect();
        let first = |q: &M, a: f64, b: f64| {
            let (mut from, mut to) = ([0.; 3], [0.; 3]);
            (from[u], from[v], from[k]) = (a, b, 40. * side);
            (to[u], to[v], to[k]) = (a, b, -40. * side);
            q.ray_cast(from, to)
                .first()
                .map_or(-40., |h| h.position[k] * side)
        };
        let far: Vec<_> = rays
            .par_iter()
            .map(|&(a, b)| {
                let hit = |of: &[&M]| of.iter().map(|q| first(q, a, b)).fold(-40., f64::max);
                // What is seen deep in the tunnel for the lanyard does not count as outside.
                let deep = k == 0 && a > 14.;
                let hit = |of: &[&M]| hit(of).max(if deep { 20. } else { -40. });
                (a, b, hit(&new) - hit(&old.iter().collect::<Vec<_>>()))
            })
            .collect();
        let off: Vec<_> = far.iter().filter(|p| p.2.abs() > 0.01).collect();
        let b = |f: fn(&(f64, f64, f64)) -> f64| {
            let all = || off.iter().map(|p| f(p));
            (all().fold(99., f64::min), all().fold(-99., f64::max))
        };
        println!(
            "Outside {name}: {} of {} rays differ by more than 0.01, {:.2?} x {:.2?} by {:.2?}",
            off.len(),
            far.len(),
            b(|p| p.0),
            b(|p| p.1),
            b(|p| p.2)
        );
        if std::env::var("SHOW").is_ok() {
            for p in off.iter().step_by(off.len().div_ceil(12).max(1)) {
                println!("    {p:.2?}");
            }
        }
        if matches!(name, "front" | "top" | "left" | "right") && !off.is_empty() {
            faults.push(format!("the {name} is not that of Page Turner Air"));
        }
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let all = assembly()?;
    let prints = prints();
    for (name, q) in &prints {
        let file = read(here().join(format!("stl/{name}.stl")))?;
        ensure!(
            q.decompose().len() == 1 && (q - &file).volume() + (&file - q).volume() < 1e-3,
            "{name}.stl is old or in pieces"
        );
    }
    let mut faults = vec![];
    let names: Vec<_> = all.keys().cloned().collect();
    let kin = |a: &str, b: &str| {
        let word = |s: &str| s.split(' ').next().unwrap().to_owned();
        let on = |s: &str| s.contains(" switch ") || s.contains(" joint ");
        on(a) && on(b) && word(a) == word(b)
            || a == "Board" && (b.contains("Socket") || b.contains("Pins"))
            || a.contains("keycap") && b.contains("Stem") && word(a) == word(b)
            || (a == "Board" && (b == "Jack" || b.contains(" joint ") || b == "Parts"))
            || (a.starts_with("Nut") && b.starts_with("Screw")
                || a.starts_with("Screw") && b.starts_with("Nut"))
    };
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            if !kin(a, b) && !kin(b, a) {
                let v = overlap(&all[a], &all[b]);
                if v > 2e-3 {
                    let b2 = (&all[a] ^ &all[b]).bounding_box().unwrap();
                    faults.push(format!(
                        "closed: {a} and {b} overlap {v:.3} mm3 from {:.2?} to {:.2?}",
                        b2.min(),
                        b2.max()
                    ));
                }
            }
        }
    }
    let (frame, base) = (&all["frame"], &all["base"]);
    // Keys: the neck stops them at TRAVEL. Up to there nothing else may be near. A cap also turns a little on its stem.
    let others = union(
        &[
            "frame",
            "base",
            "Board",
            "Parts",
            "Jack",
            "Left switch Housing",
            "Right switch Housing",
        ]
        .map(|k| all[k].clone()),
    );
    for (cap, x) in [("Left keycap", -KEY), ("Right keycap", KEY)] {
        for turn in [[0., 0.], [0.7, 0.], [-0.7, 0.], [0., 0.7], [0., -0.7]] {
            let q = all[cap]
                .translate(-x, 0., -7.)
                .rotate(turn[0], turn[1], 0.)
                .translate(x, 0., 7.);
            let gap = linspace(0., if turn == [0., 0.] { TRAVEL - 0.1 } else { 3. }, 5)
                .map(|z| q.translate(0., 0., -z).min_gap(&others, 2.))
                .fold(9., f64::min);
            if turn == [0., 0.] {
                println!("{cap} pressed {TRAVEL} mm less 0.1: {gap:.2} mm to everything still");
            }
            if gap < if turn == [0., 0.] { 0.09 } else { 0.05 } {
                faults.push(format!("{cap} turned {turn:?}: {gap:.2} mm"));
            }
        }
    }
    let solid = cap_outside().0;
    let air = &block(-60., 60., -60., 60., 0., 40.) - &solid;
    let wall = crown_room()
        .trim_by_plane([0., 0., 1.], 6.67 + LIFT)
        .min_gap(&air, 3.);
    println!("Crown {wall:.2} mm thick at least");
    if wall < 0.85 {
        faults.push("the crown is too thin".into());
    }
    // Plugs: shell and the thickest grip, 15 x 8, 0.14 from the rear face.
    let shell = port(0., PORT_Z, 8.34, 2.56, MOUTH - 5., MOUTH + 1., 1.2);
    println!(
        "Plug shell to the opening {:.2} mm",
        shell.min_gap(frame, 2.)
    );
    let grip = block(
        -7.5,
        7.5,
        MOUTH + 0.15,
        MOUTH + 35.,
        PORT_Z - 4.,
        PORT_Z + 4.,
    );
    println!(
        "15 x 8 grip: {:.2} mm to the case, {:.2} mm over the desk, port axis {:.2} mm",
        grip.min_gap(frame, 2.),
        PORT_Z - 4. - DESK,
        PORT_Z - DESK
    );
    let middle = frame.ray_cast([7., MOUTH + 5., PORT_Z], [7., 0., PORT_Z])[0].position[1];
    println!(
        "Rear face {:.3} mm in front of the mouth at 7 mm beside the axis",
        MOUTH - middle
    );

    // The lanyard: a doubled cord of 1.2 goes through, and its tunnel has no way to the inside.
    let cord = page_turner_air_cad::check::cord(1.2).translate(0., 0., LIFT);
    for (k, least) in [
        ("frame", 0.30),
        ("base", 0.50),
        ("Board", 1.),
        ("Parts", 1.),
    ] {
        let gap = cord.min_gap(&all[k], 9.);
        println!("Lanyard to {k} {gap:.2} mm");
        if gap < least {
            faults.push(format!("the lanyard is {gap:.2} mm from {k}"));
        }
    }
    let [x, y, _, z] = POST;
    let corner = rect(10., 10., -21.5, 19., 0.);
    let around = C::circle(2.8, 48).translate(-x, y);
    let open = linspace(z - 1.55, z + 1.55, 32).any(|z| {
        let plan = frame.slice_to_cross_section(z + LIFT);
        let air = (&plan.hull() - &plan).decompose();
        air.iter()
            .any(|q| !(q ^ &around).is_empty() && (q - &corner).area() > TOUCH)
    });
    if open {
        faults.push("the tunnel for the lanyard is open inside".into());
    }
    let plan = frame.slice_to_cross_section(z + LIFT).decompose();
    let axis = C::circle(0.1, 8).translate(-x, y);
    let post = plan
        .iter()
        .find(|q| !(*q ^ &axis).is_empty())
        .map_or(0., |q| q.area());
    println!("Post for the lanyard {post:.2} mm2");
    if !(5.0..6.0).contains(&post) {
        faults.push("the post for the lanyard is not that of Page Turner Air".into());
    }

    // Nuts: up beside the post, then over it.
    for (i, [x, _]) in SCREWS.into_iter().enumerate() {
        let (q, s) = (&all[&format!("Nut {i}")], -x.signum());
        let way = linspace(-5., 0.17, 9)
            .map(|z| [5.2 * s, z])
            .chain(linspace(5.2, 0., 9).map(|u| [u * s, 0.17]));
        let hit = way
            .map(|[u, z]| overlap(&q.translate(u, 0., z), frame))
            .fold(0., f64::max);
        if hit > TOUCH {
            faults.push(format!("nut {i} does not get in: {hit:.3} mm3"));
        }
    }
    // The soldered board without switches turns down about its port, the rear last.
    // The sockets come soldered.
    let sockets = [-KEY, KEY].map(|x| socket(0.).translate(x, 0., LOW));
    let unit = union(
        &["Board", "Parts", "Jack"]
            .map(|k| all[k].clone())
            .into_iter()
            .chain(sockets)
            .collect::<Vec<_>>(),
    );
    // In its place it touches the deck: the same with 0.1 of air.
    let angles: Vec<f64> = (1..=14).map(|a| f64::from(a) * 0.5).collect();
    let (n, at) = way(
        frame,
        &unit.translate(0., 0., -0.08),
        [MOUTH, PORT_Z],
        &angles,
        0.05,
    );
    println!(
        "Board turned down about the port by {n} of {} degrees",
        angles.len()
    );
    // From there it drops out.
    let ways: Vec<_> = at
        .iter()
        .flat_map(|d| [0., 0.1, 0.2, 0.4].map(|a| (d, a)))
        .collect();
    let free = ways.par_iter().any(|(d, slope)| {
        let least = linspace(0., 12., 25).map(|k| {
            tilt(
                &unit,
                angles[n.max(1) - 1],
                [MOUTH, PORT_Z],
                [d[0] - slope * k, d[1] - k],
            )
            .min_gap(frame, 0.3)
        });
        least.fold(9., f64::min) >= 0.05
    });
    if !free && std::env::var("SHOW").is_ok() {
        for k in 0..14 {
            let d = [-2.1 - 0.05 * f64::from(k), -0.6 - 0.5 * f64::from(k)];
            let hit = &tilt(&unit, angles[n.max(1) - 1], [MOUTH, PORT_Z], d) ^ frame;
            println!(
                "  {d:?} hit {:.3} {:.2?}",
                hit.volume(),
                hit.decompose()
                    .iter()
                    .take(4)
                    .filter_map(|q| q.bounding_box())
                    .map(|b| (b.min(), b.max()))
                    .collect::<Vec<_>>()
            );
        }
    }
    if n < angles.len() || !free {
        faults.push(format!(
            "the board does not get in, last shifts {:.2?}, drops {free}",
            &at[..at.len().min(6)]
        ));
    }
    // The base: tongues in front, then the rear comes up.
    let hang = union(
        &names
            .iter()
            .filter(|k| !matches!(k.as_str(), "base") && !k.starts_with("Screw"))
            .map(|k| all[k].clone())
            .collect::<Vec<_>>(),
    );
    let angles: Vec<f64> = (1..=8).map(|a| -0.5 * f64::from(a)).collect();
    let (n, at) = way(&hang, base, [-20., SEAM], &angles, 0.03);
    let free = at.par_iter().any(|d| {
        let least = linspace(0., 4., 17).map(|k| {
            tilt(
                base,
                angles[n.max(1) - 1],
                [-20., SEAM],
                [d[0] + k, d[1] - 0.25 * k],
            )
            .min_gap(&hang, 0.3)
        });
        least.fold(9., f64::min) >= 0.05
    });
    println!(
        "Base turned down about its tongues by {n} of {} degrees",
        angles.len()
    );
    if n < angles.len() || !free {
        faults.push(format!("the base does not get in, drops {free}"));
    }
    // Screw: head under the base, thread beyond the nut, its way to other parts.
    println!(
        "Screw: head {:.2} mm deep, {:.2} mm beyond the nut",
        BEARING - keyboard::fasteners::HEAD - BOTTOM,
        BEARING + 4.76 - NUT - 1.30
    );
    for (i, _) in SCREWS.iter().enumerate() {
        let gap = ["Board", "Parts", "Jack"]
            .map(|k| all[&format!("Screw {i}")].min_gap(&all[k], 9.))
            .into_iter()
            .fold(9., f64::min);
        println!("Screw {i} to the electronics {gap:.2} mm");
    }
    let gap = |a: &str, b: &str| all[a].min_gap(&all[b], 3.);
    println!(
        "Base to board {:.2}, to sockets {:.2}, to parts {:.2} mm; frame to jack {:.2}, to parts {:.2} mm",
        gap("base", "Board"),
        gap("base", "Left switch Socket").min(gap("base", "Left switch Pins")),
        gap("base", "Parts").min(gap("base", "Jack")),
        gap("frame", "Jack"),
        gap("frame", "Parts")
    );
    println!("Board edge to the rear {:.2} mm", MOUTH - END);
    same_outside(&all, &mut faults)?;
    // Parts among each other, by their pads and bodies.
    let small = bodies(0.);
    for (i, (p, q)) in small.iter().enumerate() {
        for (o, r) in &small[i + 1..] {
            let gap = q.min_gap(r, 1.);
            if gap < 0.10 {
                faults.push(format!("{} to {} {gap:.2} mm", p.id, o.id));
            }
        }
        if [-KEY, KEY]
            .iter()
            .any(|x| !(&mx::lower().translate(*x, 0., 0.) ^ q).is_empty())
        {
            faults.push(format!("{} touches a switch", p.id));
        }
        let b = q.bounding_box().unwrap();
        for s in ["SW2", "SW3"].map(parts::switch).concat() {
            let [x, y] = s.at;
            let far = (b.min()[0] - x)
                .max(x - b.max()[0])
                .max(0.)
                .hypot((b.min()[1] - y).max(y - b.max()[1]).max(0.));
            if far < s.size[0] / 2. + 0.2 {
                faults.push(format!("{} {far:.2} mm from a hole of a switch", p.id));
            }
        }
        let inside = (b.max()[0].abs().max(b.min()[0].abs()) < SIDE - 0.3)
            && b.max()[1] < BACK - 0.3
            && b.min()[1]
                > if b.max()[0].abs().max(b.min()[0].abs()) < STEP[0] - 0.2 {
                    FRONT
                } else {
                    STEP[1]
                } + 0.3;
        if !inside {
            faults.push(format!("{} too near to the edge", p.id));
        }
    }
    for f in &faults {
        println!("FAULT {f}");
    }
    ensure!(faults.is_empty(), "{} faults", faults.len());
    println!("ok");
    Ok(())
}
