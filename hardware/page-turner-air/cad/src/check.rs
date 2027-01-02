//! Checks the released STL files and moves the parts by calculation.
//!
//! `cargo run --release -p page-turner-air-cad -- check` compares them with the case, reads the
//! KiCad board and tries the normal handling: closing, pressing, switching, plugging in,
//! assembling and changing the cell. Everything here is seen from the keys, as in the STL files:
//! the power slider is at -x.

mod assembly;

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::f64::consts::PI;

use anyhow::{Context, Result, bail, ensure};
use rayon::prelude::*;

use crate::case::*;
pub use assembly::assemble;
use cad::bought::{XIAO_BOARDS, XIAO_SOLDER, XIAO_USB};
use cad::sweep::*;
use cad::*;
use glam::dvec3;
use keyboard::fasteners::HEAD;

const OFF: f64 = 1.7; // slider travel to its stop; the switch moves 1.5
const PLAY: f64 = 0.2; // of the switch lever in the slider
const TRACKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../manual/tracks.json");
const LEAST: f64 = 0.15; // room for the board on its way in
const REACH: f64 = 5.0; // larger gaps are not measured

/// Everything the jobs share, read and built once.
#[derive(Clone)]
struct Things {
    drawn: Parts,
    prints: Parts,
    /// The assembled board by thickness of the XIAO.
    fitted: Vec<(f64, Parts)>,
}

impl Things {
    fn new() -> Result<Self> {
        let drawn = parts();
        let names: Vec<_> = drawn.keys().cloned().collect();
        let load = |name: String| {
            let q = read(here().join("stl").join(format!("{name}.stl")))?;
            Ok((name, q))
        };
        let prints: Vec<_> = names.into_par_iter().map(load).collect::<Result<_>>()?;
        let fit = |thick: f64| Ok((thick, assemble(thick)?));
        let fitted = XIAO_BOARDS
            .into_par_iter()
            .map(fit)
            .collect::<Result<_>>()?;
        let prints = prints.into_iter().collect();
        Ok(Self {
            drawn,
            prints,
            fitted,
        })
    }

    fn stl(&self, name: &str) -> &M {
        &self.prints[name]
    }

    fn fitted(&self, thick: f64) -> &Parts {
        let mut all = self.fitted.iter();
        &all.find(|f| f.0 == thick).expect("a known XIAO").1
    }
}

/// The four posts round the cross of the switch, by their slots and thickness.
fn check_cap(cap: &M, x: f64, width: f64) -> Result<()> {
    let near = |a: f64, b: f64, by: f64| (a - b).abs() <= by + 1e-5 * b;
    // The Choc V2 ribs end at 8.32. Only the 1.08 mm cross reaches the seat.
    for z in [6.8, 7.8, 8.32, 8.5499] {
        let mut posts = cap.slice_to_cross_section(z).to_polygons();
        posts.retain(|p| p.iter().all(|[_, y]| y.abs() < 3.));
        ensure!(posts.len() == 4, "{} posts at {z}", posts.len());
        for post in posts {
            let least = |f: &dyn Fn(&[f64; 2]) -> f64| post.iter().map(f).fold(9e9, f64::min);
            let slot = [least(&|p| (p[0] - x).abs()), least(&|p| p[1].abs())].map(|v| 2. * v);
            let size = [0, 1].map(|k| -least(&|p| -p[k]) - least(&|p| p[k]));
            let ok = |test: &dyn Fn(f64) -> bool| slot.iter().all(|&s| test(s));
            let ok = match z {
                6.8 => ok(&|s| near(s, width, 1e-8)),
                7.8 => size.iter().all(|&s| s >= 1.0 - 1e-5),
                8.32 => ok(&|s| s > 1.30),
                _ => ok(&|s| s > 1.08 && near(s, width + 0.10, 0.002)),
            };
            ensure!(ok, "slots {slot:.4?} and post {size:.4?} at {z}");
        }
    }
    Ok(())
}

/// Clearance of the left hooks and of the six board supports.
fn check_base(base: &M, frame: &M, expected: f64) -> Result<()> {
    for (y, w, tip) in LEFT {
        let window = block(-tip + 0.05, -19.4, y + w - 1., y + w - 0.5, -8., -6.);
        let gap = low(&(base ^ &window))?[2] - high(&(frame ^ &window))?[2];
        ensure!(
            (gap - expected).abs() < 1e-5,
            "gap of {gap:.5} over the hook at {y}"
        );
    }
    let supports = [
        [0., 1.],
        [6., -16.75],
        [-13.9, 2.8],
        [16., -4.25],
        [-16., 15.75],
        [-1.4, 18.],
    ];
    for [x, y] in supports {
        let tip = base ^ &block(x - 0.5, x + 0.5, y - 0.4, y + 0.4, FLOOR, board());
        let gap = board() - high(&tip)?[2];
        ensure!(
            (gap - 0.50).abs() < 1e-5,
            "gap of {gap:.5} over the support at {x}, {y}"
        );
    }
    Ok(())
}

fn check_print_dimensions(on: &Things) -> Result<()> {
    for (key, x) in [("left", -9.95), ("right", 9.95)] {
        for (suffix, width) in [("-tight", 1.12), ("", 1.22), ("-wide", 1.32)] {
            let name = format!("cap-{key}{suffix}");
            check_cap(on.stl(&name), x, width).context(name)?;
        }
    }
    for (key, gap) in HOOK_GAPS {
        check_base(on.stl(key), on.stl("prod2-th-frame"), gap).context(key)?;
    }
    println!("ok    Cap slots, left hook clearances and board supports");
    Ok(())
}

/// M1.6 × 5 pan head: the longest and the shortest shank below the head, ISO 7045.
const LONGEST: f64 = 5.24;
const SHORTEST: f64 = 4.76;
const PRINT: f64 = 0.30; // error of a printed size
/// N, more than gentle tightening gives.
const PULL: f64 = 100.;
/// MPa: white PA12 of JLC3DP, and a third less across the layers.
const STRENGTH: [f64; 2] = [46., 30.5];

fn fastener(on: &Things) -> Result<()> {
    let sunk = HALF - 0.02 - SEAT - HEAD;
    ensure!(sunk >= 0.10, "the head lies only {sunk:.2} mm deep");
    // The hole stops the thread before the recess touches the head.
    ensure!(RECESS - 3.20 >= HOLE - 1.60, "the recess is too narrow");
    let grip = SEAT - NUT_FACE;
    let beyond = SHORTEST - (grip + PRINT) - 1.30;
    ensure!(
        beyond >= 0.35,
        "the screw ends {beyond:.2} mm beyond the nut"
    );
    // The plastic between the head and the post of the base.
    let wall = under_head(on.stl("prod2-th-frame"))?;
    ensure!(wall >= 0.90, "the wall under the head has {wall:.2} mm");
    let ring = |head: f64, hole: f64| (head * head - hole * hole) * PI / 4.;
    let press = PULL / ring(3.20, HOLE + PRINT).min(ring(2.90, HOLE));
    let shear = PULL / (PI * 3.20 * (wall - PRINT));
    ensure!(press < STRENGTH[0], "{press:.0} MPa under the head");
    ensure!(
        shear < STRENGTH[1] / 3f64.sqrt(),
        "{shear:.0} MPa round the head"
    );
    // A 3.41 corner span can spin. Epoxy must fill the flats, even at nominal.
    ensure!(
        NUT_SLOT - PRINT > 3.20 && NUT_SLOT > 3.41,
        "the nut slot is too narrow"
    );
    let fill = (NUT_SLOT + PRINT - 3.02) / 2.;
    ensure!(fill < 0.50, "epoxy would have to fill {fill:.2} mm");
    let gauge = real(nut(NUT_FACE - 1.60, NUT_FACE, 3.50));
    for (key, _) in HOOK_GAPS {
        for z in linspace(0., 5., 21) {
            let hit = overlap(on.stl(key), &gauge.translate(0., 0., z));
            ensure!(hit < TOUCH, "{key}: the nut catches {z:.2} above its place");
        }
    }
    // Furthest possible tip: long screw, deep seat and short grip.
    let tip = real(bar(1.60, SEAT - LONGEST - 2. * PRINT, NUT_FACE));
    let mut near = vec![];
    for (_, e) in &on.fitted {
        near.extend(except(e, &["Screw", "Nut"]).into_values());
    }
    for (key, _) in TOES {
        near.extend([-0.14, OFF].map(|shift| on.stl(key).translate(-shift, 0., 0.)));
    }
    let gaps = near.par_iter().map(|q| q.min_gap(&tip, REACH));
    let gap = gaps.reduce(|| REACH, f64::min);
    ensure!(
        gap >= 0.30,
        "the rear screw comes within {gap:.2} mm of a part"
    );
    println!("Nut needs epoxy on both flats, centred gap up to {fill:.2} mm per side");
    println!("Rear screw: {beyond:.2} mm beyond nut, {gap:.2} mm to parts");
    println!(
        "Under its head {wall:.2} mm, {press:.0} MPa pressed and {shear:.0} MPa sheared at {PULL} N"
    );
    Ok(())
}

/// The thinnest wall between the head of the screw and the post of the base.
fn under_head(frame: &M) -> Result<f64> {
    let mut least = f64::MAX;
    for r in [HOLE / 2. + 0.05, 1.37, 1.58] {
        for a in (0..72).map(|i| f64::from(i) * PI / 36.) {
            let at = |y| [r * a.sin(), y, SCREW_Z + r * a.cos()];
            let hits = frame.ray_cast(at(HALF + 1.), at(JOINT - 1.));
            let [seat, end, ..] = &hits[..] else {
                bail!("no wall under the head of the screw")
            };
            let [seat, end] = [seat, end].map(|hit| hit.position[1]);
            ensure!((seat - SEAT).abs() < 1e-4, "the seat lies at {seat:.3}");
            least = least.min(seat - end);
        }
    }
    Ok(least)
}

/// A doubled cord as it lies in the tunnel for the lanyard.
pub fn cord(d: f64) -> M {
    let ([x, y, r, z], out) = (POST, 6.);
    let r = r + OPENING[0] / 2.;
    let strand = |z: f64| {
        let turn = linspace(0., 90f64.to_radians(), 16);
        let bend = turn.map(|t| dvec3(x - r * t.cos(), y - r * t.sin(), z));
        let ends = [dvec3(x - r, y + out, z), dvec3(x + out, y - r, z)];
        let way: Vec<_> = [ends[0]].into_iter().chain(bend).chain([ends[1]]).collect();
        leaded::wire(&way, d)
    };
    real(&strand(z - d / 2.) + &strand(z + d / 2.))
}

/// How far a cord of this width gets from the middle of the tunnel in the closed case: its plan
/// at each height. Flat discs go wherever a ball does, so this never misses a way out.
fn reached(case: &M, outside: &M, d: f64) -> Vec<C> {
    let heights: Vec<_> = linspace(FLOOR + 0.05, board() - 0.05, 63).collect();
    let free = |&z: &f64| {
        let room = &outside.slice_to_cross_section(z).hull() - &case.slice_to_cross_section(z);
        offset(&room, -d / 2., 0).decompose()
    };
    let free: Vec<_> = heights.par_iter().map(free).collect();
    let [x, y, r, z] = POST;
    let r = (r + OPENING[0] / 2.) * 0.5f64.sqrt();
    let start = C::circle(0.05, 8).translate(r - x, y - r);
    let mut found = vec![C::empty(); heights.len()];
    let near = |a: &f64, b: &f64| (a - z).abs().total_cmp(&(b - z).abs());
    let first = heights.iter().copied().min_by(near);
    let at = heights.iter().position(|&z| Some(z) == first).unwrap();
    let mut open = vec![(at, start)];
    while let Some((at, from)) = open.pop() {
        for part in &free[at] {
            if (part ^ &from).is_empty() || !(part ^ &found[at]).is_empty() {
                continue;
            }
            found[at] = &found[at] + part;
            open.extend((at > 0).then(|| (at - 1, part.clone())));
            open.extend((at + 1 < heights.len()).then(|| (at + 1, part.clone())));
        }
    }
    found
}

/// The lanyard: its way round the post, the post itself, and the shield that keeps it from all
/// other parts, also from the solder of C1 while the base comes off.
fn lanyard(on: &Things) -> Result<()> {
    let cord = cord(1.2);
    let sliders = TOES.map(|(key, _)| [-0.14, OFF].map(|t| on.stl(key).translate(-t, 0., 0.)));
    let sliders = union(sliders.as_flattened());
    // The room of the shield, without the hook in front of it.
    let place = block(-18.96, -16.3, 13.6, 19.8, FLOOR + 0.01, 0.);
    let frame = on.stl("prod2-th-frame");
    let electronics = union(&on.fitted.iter().map(|f| joined(&f.1)).collect::<Vec<_>>());
    let pcb = BOARD.solid(board());
    let [x, y, _, z] = POST;
    let within = C::circle(0.1, 8).translate(-x, y);
    let corner = frame.slice_to_cross_section(z).decompose();
    let post = corner.iter().find(|part| !(*part ^ &within).is_empty());
    let post = post.map_or(0., |part| part.area());
    ensure!(
        (5.0..6.0).contains(&post),
        "the post for the lanyard has {post:.2} mm2, not 5.3"
    );
    let solder: Vec<_> = on.fitted.iter().map(|f| &f.1["C1.joints"]).collect();
    for (key, _) in HOOK_GAPS {
        let base = on.stl(key);
        let shield = base ^ &place;
        for pose in opening() {
            let gap = solder
                .iter()
                .map(|q| swing(&shield, pose).min_gap(q, REACH));
            let gap = gap.fold(REACH, f64::min);
            ensure!(
                gap >= 0.15,
                "{key}: shield to the solder of C1 {gap:.2} mm on the way off"
            );
        }
        for (a, p, b, q, least) in [
            ("cord", &cord, "frame", frame, 0.30),
            ("cord", &cord, key, base, 0.30),
            ("cord", &cord, "slider", &sliders, 1.0),
            ("cord", &cord, "electronics", &electronics, 1.0),
            ("shield", &shield, "slider", &sliders, 0.30),
            ("shield", &shield, "board", &pcb, 0.30),
            ("shield", &shield, "frame", frame, 0.29),
        ] {
            let gap = p.min_gap(q, REACH);
            ensure!(gap >= least, "{key}: {a} to {b} {gap:.2} mm");
        }
        // The rest of the plan lies behind the shield.
        let tunnel = &rect(10., 10., -21., 18.6, 0.) + &rect(2.75, 20., -20.6, 20., 0.);
        for plan in reached(
            &union(&[frame.clone(), base.clone(), pcb.clone()]),
            frame,
            0.5,
        ) {
            let out = &plan - &tunnel;
            ensure!(out.area() < TOUCH, "{key}: the tunnel is open inside");
        }
    }
    println!("ok    Lanyard: doubled 1.2 mm cord, shield, tunnel closed to a cord of 0.5 mm");
    Ok(())
}

/// The base turns on its two hooks on the right and drops on the left.
fn swing(q: &M, [angle, x, y, down]: [f64; 4]) -> M {
    let (s, c) = angle.to_radians().sin_cos();
    let down = down + (0.98 * s - (-6.65 - FLOOR) * (1. - c)).max(0.);
    let q = q.translate(-20.60, 0., 6.65).rotate(0., -angle, 0.);
    q.translate(20.60 + x, y, -6.65 - down)
}

/// Push it to the front, turn it down, pull the hooks out and take it away.
fn opening() -> Vec<[f64; 4]> {
    let slope = 37f64.to_radians().tan();
    let aside = |a: f64| 0.35 * ((20. - a) / 11.).clamp(0., 1.) - 0.12 * ((a - 20.) / 17.).max(0.);
    let mut way: Vec<_> = linspace(0., SLIDE, 9).map(|y| [0., 0., -y, 0.]).collect();
    way.extend(linspace(0., 37., 112).map(|a| [a, aside(a), -SLIDE, 0.]));
    way.extend(linspace(0., 2.8, 15).map(|x| [37., -0.12 - x, -SLIDE, x * slope]));
    way.extend(linspace(2.8 * slope, 14., 30).map(|z| [37., -2.92, -SLIDE, z]));
    way
}

/// A position of the base in whole steps. The queue returns the lowest number first.
#[derive(PartialEq)]
struct Next(f64, [i32; 4]);

impl Eq for Next {}

impl Ord for Next {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl PartialOrd for Next {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Tries every reachable position of the base; true if it comes off, and how many it tried.
fn escape(base: &M, still: &M) -> Result<(bool, usize)> {
    // The base only turns down and drops. Leave out what lies above it.
    let top = high(base)?[2] + 1.;
    let still = &(still ^ &block(-40., 40., -40., 40., -40., top));
    let mut steps = vec![];
    for sign in [1, -1] {
        steps.extend((0..4).map(|k| std::array::from_fn(|i| if i == k { sign } else { 0 })));
    }
    steps.push([2, 0, 0, 0]);
    let mut seen = HashSet::from([[0; 4]]);
    let mut queue = BinaryHeap::from([Next(0., [0; 4])]);
    while let Some(Next(_, at)) = queue.pop() {
        if at[0] >= 25 || at[3] >= 20 {
            return Ok((true, seen.len()));
        }
        for step in &steps {
            let n @ [a, x, y, z]: [i32; 4] = std::array::from_fn(|k| at[k] + step[k]);
            if a < 0 || z < 0 || x.abs() > 14 || y.abs() > 12 || !seen.insert(n) {
                continue;
            }
            let [turn, u, v, w] = n.map(f64::from);
            if overlap(&swing(base, [turn, u * 0.108, v * 0.15, w * 0.2]), still) < 4e-3 {
                let far = 0.2 * f64::from(x.abs() + y.abs());
                queue.push(Next(f64::from(-a - 4 * z) + far, n));
            }
        }
    }
    Ok((false, seen.len()))
}

/// The middle of the weight of a part.
fn middle(q: &M) -> [f64; 3] {
    let (points, width, faces) = q.to_mesh_f32();
    let (mut all, mut sum) = (0., dvec3(0., 0., 0.));
    for face in faces.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| {
            let p = &points[face[i] as usize * width..];
            dvec3(p[0].into(), p[1].into(), p[2].into())
        });
        let part = a.dot(b.cross(c)) / 6.;
        all += part;
        sum += (a + b + c) / 4. * part;
    }
    (sum / all).into()
}

/// A way of the assembly guide and the website between two places on it: a turn in degrees, then a shift.
/// Returns its corners.
fn track(name: &str, [from, to]: [f64; 2]) -> Result<Vec<[f64; 4]>> {
    let all: serde_json::Value = serde_json::from_slice(&std::fs::read(TRACKS)?)?;
    let track = &all[name];
    if name == "Board" {
        // About the rear edge of the board, as below.
        ensure!(
            track["pivot"] == serde_json::json!([0, 19.7, -1.6]),
            "pivot of the board"
        );
        ensure!(
            track["axis"] == serde_json::json!([1, 0, 0]),
            "axis of the board"
        );
    }
    let keys: Vec<[f64; 5]> = serde_json::from_value(track["keys"].clone())?;
    let on = keys.iter().filter(|k| from <= k[0] && k[0] <= to);
    let way: Vec<_> = on.map(|&[_, turn, x, y, z]| [turn, x, y, z]).collect();
    ensure!(way.len() > 2, "{name}: no way");
    Ok(way)
}

fn handling(on: &Things, bottom: &str, thick: f64) -> Result<Report> {
    let (mut faults, mut notes) = (vec![], vec![]);
    let sliders = TOES.map(|(key, _)| on.stl(key));
    let [long, slider, _] = sliders; // the second one fits a print without error
    let mut everything = Parts::new();
    for (part, file) in [
        ("cap-left", "cap-left"),
        ("cap-right", "cap-right"),
        ("frame", "prod2-th-frame"),
        ("base", bottom),
    ] {
        everything.insert(part.into(), on.stl(file).clone());
    }
    everything.insert("slider".into(), slider.clone());
    let e = on.fitted(thick);
    everything.extend(e.clone());

    // Closed.
    let meant = |a: &str, b: &str| {
        let pair = [
            ("Holder", "Cell"),
            ("cap-left", "Left.stem"),
            ("cap-right", "Right.stem"),
        ];
        a.split('.').next() == b.split('.').next()
            || pair.contains(&(a, b))
            || pair.contains(&(b, a))
    };
    for (i, (a, p)) in everything.iter().enumerate() {
        for (b, q) in everything.iter().skip(i + 1).filter(|(b, _)| !meant(a, b)) {
            let volume = overlap(p, q);
            if volume > TOUCH {
                faults.push(format!("closed: {a} and {b} overlap {volume:.4} mm3"));
            }
        }
    }

    // Power slider, keys, and the plug of a USB-C cable.
    let still = Group::new(except(&everything, &["slider", "SW1.lever"]));
    let travel = linspace(-0.14, OFF, 24).flat_map(|t| sliders.map(|slider| (t, slider)));
    let travel: Vec<_> = travel.collect();
    faults.extend(still.sweep(TOUCH, &travel, |(t, q)| {
        (format!("slider at {t:.2}"), q.translate(-t, 0., 0.))
    }));
    let press: Vec<_> = linspace(0., 3.2, 17).collect();
    let mut pressed = only(&everything, &["frame", "base", "slider"]);
    for (cap, stem) in [("cap-left", "Left.stem"), ("cap-right", "Right.stem")] {
        let q = on.stl(cap);
        let still = Group::new(except(&everything, &[cap, stem]));
        faults.extend(still.sweep(TOUCH, &press, |z| {
            (format!("{cap} down {z:.1}"), q.translate(0., 0., -z))
        }));
        pressed.insert(cap.into(), q.translate(0., 0., -3.2));
    }
    let (y, z) = (
        // Seeed v15 STEP gives 5.30 from the mouth to the stop. Allow 0.20 more.
        high(&e["XIAO.usb"])?[1] - 5.50,
        board() - XIAO_SOLDER - thick - XIAO_USB,
    );
    let x = a1().x;
    let grip = block(x - 7.5, x + 7.5, y + 6.51, y + 41.51, z - 4., z + 4.);
    let gap = grip.min_gap(&joined(&pressed), 1.);
    notes.push(format!("15 × 8 USB grip: {gap:.3} mm clear"));
    if gap < 0.30 {
        faults.push(format!("USB grip clearance {gap:.3} mm"));
    }
    let plug = &port(x, z, 8.34, 2.56, y, y + 6.51, 1.2) + &grip;
    faults.extend(Group::new(pressed).sweep(TOUCH, &[plug], |q| ("USB plug".into(), q.clone())));

    // Assembly: the slider, the board with the cell holder, then the switches from above.
    let still = Group::new(only(&everything, &["frame"]));
    let way = along(&track("Slider in", [0., 1.])?, 15); // to the front, down
    faults.extend(still.sweep(TOUCH, &way, |&[_, x, y, z]| {
        (
            format!("slider in, {:.1} down", z.abs()),
            long.translate(x, y, z),
        )
    }));
    // While the frame is upside down the slider lies on its two brackets, one on each side of its weight.
    let lies = &long.translate(0., 0., 0.05) ^ &everything["frame"];
    let (x, [low, high]) = (middle(long)[0], [low(&lies)?[0], high(&lies)?[0]]);
    if lies.decompose().len() != 2 || x < low + 1. || x > high - 1. {
        faults.push("nothing carries the slider".into());
    }
    let first = ["PCB", "XIAO", "Holder", "SW1", "C", "U", "Q", "R1"];
    let soldered = pick(e, |k| starts(k, &first) && k != "Cell");
    let mut still = only(&everything, &["frame"]);
    still.insert("slider".into(), long.clone());
    let unit = joined(&soldered);
    let placed = |&[tilt, x, y, z]: &[f64; 4]| {
        let q = unit.translate(0., -19.7, 1.6).rotate(tilt, 0., 0.);
        q.translate(x, 19.7 + y, z - 1.6)
    };
    let way = along(&track("Board", [4.302, 4.63])?, 9);
    let walls = union(&still.values().cloned().collect::<Vec<_>>());
    let walls = &walls ^ &block(-40., 40., -40., 40., -40., BOARD_TOP - 0.02);
    let room = way
        .par_iter()
        .map(|at| (placed(at).min_gap(&walls, 0.5), at));
    let (room, at) = room.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    notes.push(format!("board in: {room:.3} mm at {:.0} degrees", at[0]));
    if room < LEAST {
        faults.push(format!("board in, {:.0} degrees: only {room:.3} mm", at[0]));
    }
    faults.extend(Group::new(still).sweep(0.01, &way, |at| {
        let name = format!("board in, {:.0} degrees, {:.1} down", at[0], at[3].abs());
        (name, placed(at))
    }));
    let mut still = only(&everything, &["frame"]);
    still.extend(soldered);
    let keys = pick(e, |k| starts(k, &["Left", "Right"]));
    let lift = linspace(0., 6., 25).flat_map(|z| keys.iter().map(move |key| (z, key)));
    let lift: Vec<_> = lift.collect();
    faults.extend(Group::new(still).sweep(TOUCH, &lift, |&(z, (key, q))| {
        (format!("{key} in, {z:.2} up"), q.translate(0., 0., z))
    }));

    // Changing the cell: the base comes off at OFF only, then the cell comes out.
    let lid = &everything["base"] + &e["Nut"];
    let mut fixed = except(e, &["Nut", "Screw", "SW1.lever"]);
    fixed.extend(only(&everything, &["frame", "cap-left", "cap-right"]));
    fixed.insert("SW1.lever".into(), e["SW1.lever"].translate(-1.5, 0., 0.));
    fixed.insert("slider".into(), slider.translate(-OFF, 0., 0.));
    let ring = Group::new(except(&fixed, &["Holder", "Cell", "slider"]));
    let way = opening();
    faults.extend(Group::new(fixed).sweep(TOUCH, &way, |&pose| {
        (
            format!("base off, {:.0} degrees", pose[0]),
            swing(&lid, pose),
        )
    }));
    let mut pads = pick(e, |k| starts(k, &["SW2.", "SW3."]));
    pads.sort_keys();
    let pads = pads.iter().map(|(pad, q)| ("base", &lid, pad.as_str(), q));
    let xiao = ["XIAO.board", "XIAO.solder"].map(|k| ("nut", &e["Nut"], k, &e[k]));
    for (part, lid, near, q) in pads.chain(xiao) {
        // Sweep it backwards relative to the base for the full straight slide.
        let slide = lid.min_gap(&(q + &q.translate(0., SLIDE, 0.)).hull(), REACH);
        let gaps = way
            .par_iter()
            .map(|&pose| swing(lid, pose).min_gap(q, REACH));
        let gap = gaps.reduce(|| slide, f64::min);
        notes.push(format!("{part} to {near} along opening {gap:.3} mm"));
        if gap < 0.30 {
            faults.push(format!("{part} too close to {near} on the way off"));
        }
    }
    let out = cell::out(dvec3(0., 0., board()), 0.);
    faults.extend(ring.sweep(TOUCH, &steps(&cell::WAY, 8), |pose| {
        let (what, q) = out(pose);
        (what, bt1().place(q))
    }));

    // Room for a print that is 0.3 mm off.
    let still = Group::new(only(&everything, &["frame"]));
    let off = [[0.3, 0.], [-0.3, 0.], [0., 0.3], [0., -0.3]];
    faults.extend(still.sweep(TOUCH, &off, |&[x, y]| {
        (
            format!("board moved by {x}, {y}"),
            e["PCB"].translate(x, y, 0.),
        )
    }));
    let by_frame = ["XIAO.usb", "XIAO.board", "XIAO.solder", "Cell"].map(|b| ("frame", b));
    let by_base = [
        "XIAO.usb",
        "XIAO.board",
        "XIAO.shield",
        "XIAO.small parts",
        "XIAO.solder",
        "Cell",
    ];
    let by_base = ["base", "Nut"].map(|a| by_base.map(|b| (a, b)));
    for (a, b) in by_frame.into_iter().chain(by_base.into_iter().flatten()) {
        let gap = everything[a].min_gap(&everything[b], REACH);
        notes.push(format!("{a} to {b} {gap:.2} mm"));
        if gap < 0.30 {
            faults.push(format!("{a} to {b} is too close"));
        }
    }
    let what = format!("{bottom} with a {thick:.2} mm XIAO");
    Ok(Report {
        what,
        faults,
        notes,
    })
}

/// The base must hold until the switch is off, with each of the three sliders.
///
/// Until the keys are soldered, and a little after, the board can move 0.5 sideways and
/// takes the lever along. Both the middle and nearly the end of that way are tried.
fn lock(on: &Things, bottom: &str, key: &str, toe: f64) -> Result<Report> {
    let e = on.fitted(XIAO_BOARDS[0]);
    let board = joined(&except(e, &["SW1.lever", "Nut", "Screw"]));
    let case = ["prod2-th-frame", "cap-left", "cap-right"].map(|k| on.stl(k).clone());
    let case = union(&case);
    let ways = [0., 0.45].map(|shift| [0., 0.75, 1.5].map(|travel| (shift, travel)));
    let search = |&(shift, travel): &(f64, f64)| {
        let lever = e["SW1.lever"].translate(-travel - shift, 0., 0.);
        let at = travel + shift + if travel > 0. { PLAY } else { 0. };
        let slider = on.stl(key).translate(-at, 0., 0.);
        let still = union(&[case.clone(), board.translate(-shift, 0., 0.), lever, slider]);
        escape(on.stl(bottom), &still)
    };
    let found: Vec<_> = ways
        .as_flattened()
        .par_iter()
        .map(search)
        .collect::<Result<_>>()?;
    let (mut faults, mut notes) = (vec![], vec![]);
    for ((shift, travel), (free, tried)) in ways.as_flattened().iter().zip(found) {
        let word = if free { "comes off" } else { "holds" };
        notes.push(format!(
            "lever at {travel} of 1.5, board {shift} aside: base {word}, {tried} tried"
        ));
        if free && *travel < 1.5 {
            faults.push(format!("base comes off with the lever at {travel}"));
        }
        if !free && *travel == 1.5 && key != "slider-1" {
            faults.push("base does not come off at OFF".into());
        }
    }
    let what = format!("{bottom} with {key}, toe {toe:.2} mm");
    Ok(Report {
        what,
        faults,
        notes,
    })
}

/// Each released file must be one closed part, the same as case.rs draws it.
fn check_files(on: &Things) -> Vec<String> {
    let same = |(name, new): (&String, &M)| {
        let q = on.stl(name);
        let apart = (q - new).volume() + (new - q).volume();
        let ok = q.status().is_ok() && q.decompose().len() == 1 && apart.abs() < 1e-3;
        (name.clone(), ok)
    };
    let drawn: Vec<_> = on.drawn.iter().collect();
    let mut found: Vec<_> = drawn.into_par_iter().map(same).collect();
    for (name, ok) in &found {
        println!("{} {name}.stl: one closed part, as in case.rs", word(*ok));
    }
    found.retain(|(_, ok)| !ok);
    found.into_iter().map(|(name, _)| name).collect()
}

pub fn run() -> Result<()> {
    let on = Things::new()?;
    check_print_dimensions(&on)?;
    fastener(&on)?;
    lanyard(&on)?;
    let mut faults = check_files(&on);
    let mut jobs = vec![];
    for (bottom, _) in HOOK_GAPS {
        jobs.extend(XIAO_BOARDS.map(|thick| (bottom, None, thick)));
        jobs.extend(TOES.map(|(key, toe)| (bottom, Some(key), toe)));
    }
    let run = |(bottom, key, size)| match key {
        Some(key) => lock(&on, bottom, key, size),
        None => handling(&on, bottom, size),
    };
    let reports: Vec<_> = jobs.into_par_iter().map(run).collect::<Result<_>>()?;
    for report in reports {
        report.print();
        faults.extend(report.faults);
    }
    ensure!(faults.is_empty(), "{} faults", faults.len());
    Ok(())
}

/// Run them with `--release`: a wrong print must be found, with the part and the pose named.
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    static ON: LazyLock<Things> = LazyLock::new(|| Things::new().unwrap());

    fn with(name: &str, q: M) -> Things {
        let mut on = ON.clone();
        on.prints.insert(name.into(), q);
        on
    }

    fn faults(on: &Things) -> Vec<String> {
        handling(on, "base", 1.25).unwrap().faults
    }

    fn finds(faults: &[String], expected: &str) {
        assert!(faults.iter().any(|f| f == expected), "{faults:#?}");
    }

    #[test]
    fn released_files_pass() {
        assert!(check_files(&ON).is_empty());
        check_print_dimensions(&ON).unwrap();
        fastener(&ON).unwrap();
        lanyard(&ON).unwrap();
        assert!(faults(&ON).is_empty());
    }

    #[test]
    fn narrow_cap_slot() {
        let on = with("cap-left", ON.stl("cap-left-tight").clone());
        assert_eq!(
            check_print_dimensions(&on).unwrap_err().to_string(),
            "cap-left"
        );
        assert_eq!(check_files(&on), ["cap-left"]);
    }

    #[test]
    fn low_lip_of_the_base() {
        let on = with("base", ON.stl("base-resin").clone());
        assert_eq!(check_print_dimensions(&on).unwrap_err().to_string(), "base");
        assert_eq!(check_files(&on), ["base"]);
    }

    #[test]
    fn lump_behind_the_slider() {
        let lump = block(-9., -4., 18., 21., -9.0, -7.6);
        let found = faults(&with("prod2-th-frame", ON.stl("prod2-th-frame") + &lump));
        finds(&found, "slider at -0.14: frame");
        finds(&found, "slider in, 0.0 down: frame");
    }

    #[test]
    fn slider_without_a_bracket() {
        for x in [-16., -7.] {
            let bracket = block(x, x + 3., 18., HALF - 1.23, -5.6, -3.7);
            let found = faults(&with("prod2-th-frame", ON.stl("prod2-th-frame") - &bracket));
            finds(&found, "nothing carries the slider");
        }
    }

    #[test]
    fn sill_without_its_bevel() {
        let x = a1().x;
        let edge = block(x - 5., x + 5., HALF - 2.05, HALF - 1.1, FLOOR, -8.865);
        let on = with("prod2-th-frame", ON.stl("prod2-th-frame") + &edge);
        assert!(faults(&on).iter().any(|f| f.starts_with("board in, ")));
    }

    #[test]
    fn blocked_usb_port() {
        let (x, z) = (a1().x, board() - XIAO_SOLDER - 1.25 - XIAO_USB);
        let bridge = block(x - 1., x + 1., 20., 21., z - 3., z + 3.);
        let found = faults(&with("prod2-th-frame", ON.stl("prod2-th-frame") + &bridge));
        finds(&found, "USB plug: frame");
    }

    #[test]
    fn post_under_the_xiao() {
        let post = block(6., 10., 8., 12., -10., -6.2);
        let found = faults(&with("base", ON.stl("base") + &post));
        finds(&found, "closed: base and XIAO.shield overlap 12.0000 mm3");
        finds(&found, "base to XIAO.shield is too close");
    }

    #[test]
    fn nut_or_post_too_high() {
        // By the error of a print, under the thicker XIAO.
        let faults = |on: &Things| handling(on, "base", 1.60).unwrap().faults;
        let mut on = ON.clone();
        for (_, e) in &mut on.fitted {
            let nut = e["Nut"].translate(0., 0., 0.3);
            e.insert("Nut".into(), nut);
        }
        let found = faults(&on);
        finds(&found, "Nut to XIAO.board is too close");
        finds(&found, "nut too close to XIAO.board on the way off");
        let post = block(1.8, 2.8, 14.6, NUT_FACE, -5.8, -5.42);
        let found = faults(&with("base", ON.stl("base") + &post));
        finds(&found, "base to XIAO.board is too close");
    }

    #[test]
    fn tunnel_without_its_shield() {
        let shield = block(-18.96, -17., 13.6, 19.8, FLOOR + 0.01, 0.);
        let on = with("base", ON.stl("base") - &shield);
        let found = lanyard(&on).unwrap_err().to_string();
        assert_eq!(found, "base: the tunnel is open inside");
    }

    #[test]
    fn frame_without_a_whole_post() {
        for x in [-23., -20.8] {
            let post = block(x, -19.4, 16.5, 21., -8.3, -5.2);
            let on = with("prod2-th-frame", ON.stl("prod2-th-frame") - &post);
            let found = lanyard(&on).unwrap_err().to_string();
            assert!(found.starts_with("the post"), "{found}");
        }
    }

    #[test]
    fn shield_in_the_way_of_the_solder() {
        let tip = block(-18.95, -17.5, 13.6, 14.6, -6., -4.2);
        let on = with("base", ON.stl("base") + &tip);
        let found = lanyard(&on).unwrap_err().to_string();
        assert!(
            found.contains("base: shield to the solder of C1"),
            "{found}"
        );
    }

    #[test]
    fn slider_without_its_toe() {
        let toe = block(-20., 0., 14., 18.6, -9.45, -7.3);
        let on = with("slider-2", ON.stl("slider-2") - &toe);
        let found = lock(&on, "base", "slider-2", 0.).unwrap().faults;
        finds(&found, "base comes off with the lever at 0");
    }
}
