//! Checks of the caps alone. A positive margin means clearance, distances in mm.
use crate::shape::anchor;
use crate::{SEAT, SHAPES, SLOTS, Shape, build, dots, light_blank, stl, stl_dir, turn};
use anyhow::{Context, Result, ensure};
use cad::walls::{self, Depth};
use cad::{M, block, stabiliser::BEHIND, switch};
use indexmap::IndexMap;
use rayon::prelude::*;
use std::{collections::BTreeSet, fs};

pub const CONTACT: f64 = 0.0001;
const MESH_TOL: f64 = 0.0001;
const VOLUME_TOL: f64 = 0.002; // mm³, after conversion to binary STL
const WEB_BOUNDS: f64 = 0.05;
const WEB_VOLUME: f64 = 0.005; // relative to the print mesh
const SAMPLE: f64 = 0.27; // longest edge of any surface sample
const DETAIL: f64 = 0.80; // dot height, tip diameter and gaps for powder removal
const WALL: f64 = 1.00; // straight skirt runs and roof
const LEDGE: f64 = 0.80;
const END: f64 = 0.40; // shortest ray through the round end of a 1.01 rail with R0.60
const ROOT: f64 = 1.54; // relieved part of the channel
/// Opening between the springs by height.
const SPRINGS: [(f64, f64); 3] = [(6.60, 1.00), (7.40, 0.60), (8.50, 0.60)];
const PRESS_STOP: f64 = 8.25;
/// A spring gives 0.20, or 0.37 with the opening 0.30 narrower. The wall may be 0.30 nearer.
const SPRING_ROOM: f64 = 0.70;

/// The least value of each thing measured, in the order first met.
#[derive(Default)]
pub struct Minima(IndexMap<&'static str, (f64, String)>);
impl Minima {
    /// Fails below the limit.
    pub fn record(
        &mut self,
        what: &'static str,
        label: &str,
        value: f64,
        limit: f64,
    ) -> Result<()> {
        ensure!(
            value >= limit - 1e-6,
            "{label} {what} {value:.5} below {limit:.5} mm"
        );
        match self.0.get_mut(what) {
            Some(least) if value < least.0 => *least = (value, label.into()),
            Some(_) => {}
            None => {
                self.0.insert(what, (value, label.into()));
            }
        }
        Ok(())
    }
    pub fn least(&self, what: &str) -> Result<f64> {
        Ok(self.0.get(what).context(what.to_string())?.0)
    }
    pub fn print(&self) {
        for (what, (d, label)) in &self.0 {
            println!("{what:23} {d:8.4} mm  {label}");
        }
    }
}

pub fn bounds(q: &M) -> Result<[[f64; 3]; 2]> {
    let b = q.bounding_box().context("Empty solid")?;
    Ok([b.min(), b.max()])
}
fn near(a: &M, b: &M, within: f64) -> Result<bool> {
    let [a, b] = [bounds(a)?, bounds(b)?];
    let pairs = a.as_flattened().iter().zip(b.as_flattened());
    Ok(pairs.into_iter().all(|(a, b)| (a - b).abs() <= within))
}
fn closed(q: &M, label: &str) -> Result<()> {
    ensure!(
        q.status().is_ok() && q.volume() > 0. && q.decompose().len() == 1,
        "{label} must be one closed solid"
    );
    Ok(())
}

/// The print file, after its facets have been checked as they are stored.
fn read_cap(k: &Shape, suffix: &str, design: &M, light: &M) -> Result<M> {
    let label = format!("cap-{}{suffix}", k.name);
    let path = stl(k.name, suffix);
    // One closed shell with no empty facet and every face outwards.
    let shell = walls::shell(&path)?;
    let data = fs::read(&path)?;
    for (facet, t) in data[84..].chunks_exact(50).zip(&shell.triangles) {
        let normal: [f64; 3] = std::array::from_fn(|i| {
            f32::from_le_bytes([
                facet[4 * i],
                facet[4 * i + 1],
                facet[4 * i + 2],
                facet[4 * i + 3],
            ]) as f64
        });
        let [a, b, c] = t.map(glam::DVec3::from_array);
        ensure!(
            (b - a).cross(c - a).dot(normal.into()) > 0.,
            "{label} invalid facet or normal"
        );
    }
    let q = cad::read(&path)?;
    closed(&q, &label)?;
    closed(design, &format!("{label} CAD"))?;
    closed(light, &format!("{label} web"))?;
    ensure!(
        near(&q, design, MESH_TOL)?
            && (q.volume() - design.volume()).abs() < VOLUME_TOL
            && (&q - design).volume() + (design - &q).volume() < VOLUME_TOL,
        "{label} stale print file"
    );
    ensure!(
        near(&q, light, WEB_BOUNDS)? && (light.volume() / q.volume() - 1.).abs() <= WEB_VOLUME,
        "{label} web shape differs"
    );
    Ok(q)
}

/// Both sides of the stem and each stabiliser at the grip and root. Returns the gap between the
/// posts and the wall of the switch stem.
fn post_gaps(q: &M, k: &Shape, label: &str, slot: f64, turned: bool) -> Result<f64> {
    // Only the raised ribs grip. Measure the printed posts below the bearing face.
    let at = |m: M| m.translate(k.dx, k.dy, 0.);
    let tip = at(switch::cross().trim_by_plane([0., 0., 1.], 8.32));
    let posts = q.trim_by_plane([0., 0., -1.], 0.001 - SEAT);
    ensure!(posts.min_gap(&tip, 1.) > 0.06, "{label} stem tip to posts");
    // The ring and tip are flush, 0.02 below the seat before taking up play.
    ensure!(
        q.min_gap(&tip, 1.) >= SEAT - switch::HEIGHT - MESH_TOL,
        "{label} stem tip to seat"
    );
    let wall_gap = posts.min_gap(&at(switch::wall()), 1.);
    let gap = |at: [f64; 3], along: [f64; 3], want: f64| {
        let end = std::array::from_fn(|i| at[i] + along[i]);
        let hits = q.ray_cast(at, end);
        let fits = hits
            .first()
            .is_some_and(|h| (2. * h.distance - want).abs() < MESH_TOL);
        ensure!(fits, "{label} post gap at {at:?} along {along:?}");
        Ok(())
    };
    for side in [-1., 1.] {
        for sign in [-1., 1.] {
            for (z, width) in [(6.70, slot), (7.50, ROOT)] {
                gap([k.dx + side * 1.20, k.dy, z], [0., sign, 0.], width)?;
                gap([k.dx, k.dy + side * 1.20, z], [sign, 0., 0.], width)?;
            }
        }
    }
    for x in k.stems.into_iter().flatten() {
        let y = k.dy + if turned { -BEHIND } else { BEHIND };
        let s = anchor(k, x);
        for (z, width) in SPRINGS {
            for sign in [-1., 1.] {
                gap([x - s * 1.50, y, z], [0., sign, 0.], width)?;
            }
        }
        let hits = q.ray_cast([x + s, y, 5.], [x + s, y, 9.]);
        let stops = hits
            .first()
            .is_some_and(|h| (h.position[2] - PRESS_STOP).abs() < MESH_TOL);
        ensure!(stops, "{label} stop of the stabiliser");
        // Nothing may stand outside the free length of the two springs.
        for sign in [-1., 1.] {
            let face = y + sign * 3.40;
            let (a, b): (f64, f64) = (x - s * 2.05, x + s * 2.55);
            let (c, d): (f64, f64) = (face + sign * 0.01, face + sign * SPRING_ROOM);
            let room = block(a.min(b), a.max(b), c.min(d), c.max(d), 6.45, 9.);
            ensure!(
                (&room ^ q).volume() < VOLUME_TOL,
                "{label} room behind a spring at {x:.2}"
            );
        }
    }
    Ok(wall_gap)
}

fn check_dots(q: &M, k: &Shape, label: &str) -> Result<()> {
    let Some((_, count)) = k.marks else {
        return Ok(());
    };
    let marks = dots(k);
    ensure!((&marks - q).volume() < VOLUME_TOL, "{label} detached mark");
    let ceiling = 9.80;
    let walls = &(q - &marks) ^ &block(-30., 30., -10., 10., 0., ceiling - MESH_TOL);
    let dots = marks.decompose();
    ensure!(dots.len() == count, "{label} dot count");
    for dot in &dots {
        let z = bounds(dot)?[0][2];
        let flat = dot.slice_to_cross_section(z + MESH_TOL).bounds();
        let ([x, y], [right, rear]) = (flat.min(), flat.max());
        let size = [ceiling - z, right - x, rear - y];
        ensure!(
            size.iter().all(|&d| d >= DETAIL - MESH_TOL),
            "{label} dot size"
        );
    }
    let pairs = dots
        .iter()
        .enumerate()
        .flat_map(|(i, a)| dots[i + 1..].iter().map(move |b| (a, b)));
    for (a, b) in pairs.chain([(&marks, &walls)]) {
        ensure!(a.min_gap(b, 1.) >= DETAIL, "{label} powder gap");
    }
    Ok(())
}

/// Smallest depths at the round end, ledge, roof and rails.
fn thickness(q: &M, k: &Shape) -> Result<[f64; 4]> {
    const REACH: f64 = 3.0; // longer rays inform the roof minimum only
    let start = || [REACH * 2., f64::INFINITY, f64::INFINITY, REACH];
    let add = |mut low: [f64; 4], s: Depth| {
        let [x, y, z] = s.at.map(f64::abs);
        let [nx, ny, nz] = s.inward;
        let half = k.half();
        // Separate the short path across a rounded rail end from its straight wall.
        let ledge = (8.098 - MESH_TOL..=10.5).contains(&z);
        let roof = z > 10.5 && nz < -0.7;
        let xs = (x - half).abs() < MESH_TOL && nx.abs() > 0.9999 && y < 8.39;
        let ys = (y - 9.).abs() < MESH_TOL && ny.abs() > 0.9999 && x < half - 0.61;
        // Include the projecting walls above the rounded lower edge.
        let lip =
            (x > half + MESH_TOL && nx.abs() > 0.9999) || (y > 9. + MESH_TOL && ny.abs() > 0.9999);
        let rails = (xs || ys || (lip && z > 7.50)) && z < 8.098 - MESH_TOL;
        for (least, counts) in low.iter_mut().zip([true, ledge, roof, rails]) {
            if counts {
                *least = least.min(s.depth);
            }
        }
        low
    };
    let join = |a: [f64; 4], b: [f64; 4]| std::array::from_fn(|i| a[i].min(b[i]));
    let low = walls::depths(q, SAMPLE, REACH, start, add, join);
    ensure!(
        low.iter().all(|d| d.is_finite()),
        "No samples on the ledge or roof"
    );
    Ok(low)
}

/// One blank in its three slot widths.
struct Blank {
    parts: Vec<(String, M)>,
    gaps: Vec<f64>,
}

fn blank(k: &Shape) -> Result<Blank> {
    let light = light_blank(k);
    let mut parts: Vec<(String, M)> = vec![];
    let mut gaps = vec![];
    for (suffix, slot) in SLOTS {
        let label = format!("cap-{}{suffix}", k.name);
        let design = build(k, slot);
        let q = read_cap(k, suffix, &design, &light)?;
        gaps.push(post_gaps(&q, k, &label, slot, false)?);
        check_dots(&design, k, &label)?;
        if let Some((_, standard)) = parts.first() {
            // Only the inside of the grip may change. The travel envelope is shared.
            let grip = block(k.dx - 2., k.dx + 2., k.dy - 2., k.dy + 2., 6.29, 7.11);
            for (a, b) in [(&q, standard), (standard, &q)] {
                ensure!((&(a - b) - &grip).volume().abs() < VOLUME_TOL, "{label}");
            }
        }
        parts.push((label, q));
    }
    // The blank as it lies on a keyboard, either way round.
    for turned in [false, true] {
        let label = format!("{}{}", parts[0].0, if turned { "-180" } else { "" });
        let q = parts[0].1.rotate(0., 0., turn(turned));
        post_gaps(&q, &k.placed(turned), &label, SLOTS[0].1, turned)?;
        closed(&light.rotate(0., 0., turn(turned)), &label)?;
    }
    Ok(Blank { parts, gaps })
}

fn print_files() -> Result<()> {
    let expected: BTreeSet<_> = SHAPES
        .iter()
        .flat_map(|k| SLOTS.map(|(suffix, _)| stl(k.name, suffix)))
        .collect();
    let mut found = BTreeSet::new();
    for file in fs::read_dir(stl_dir())? {
        let path = file?.path();
        if path.extension().is_some_and(|e| e == "stl") {
            found.insert(path);
        }
    }
    let odd: Vec<_> = found.symmetric_difference(&expected).collect();
    ensure!(odd.is_empty(), "Missing or extra print files: {odd:?}");
    Ok(())
}

pub fn run() -> Result<()> {
    print_files()?;
    let blanks: Vec<_> = SHAPES.par_iter().map(blank).collect::<Result<_>>()?;
    let mut minima = Minima::default();
    for blank in &blanks {
        for ((label, _), &gap) in blank.parts.iter().zip(&blank.gaps) {
            minima.record("post to stem wall", label, gap, 0.27)?;
        }
    }
    let solids: Vec<_> = SHAPES
        .iter()
        .zip(&blanks)
        .flat_map(|(k, b)| b.parts.iter().map(move |part| (k, part)))
        .collect();
    let depths: Vec<_> = solids
        .par_iter()
        .map(|(k, (_, q))| thickness(q, k))
        .collect::<Result<_>>()?;
    let limits = [
        ("round end", END),
        ("ledge", LEDGE),
        ("roof", WALL),
        ("rail", WALL),
    ];
    for ((_, (label, _)), depths) in solids.iter().zip(&depths) {
        for ((what, limit), &d) in limits.into_iter().zip(depths) {
            minima.record(what, label, d, limit)?;
        }
    }
    println!(
        "{} closed solids, {} web shapes",
        solids.len(),
        SHAPES.len()
    );
    minima.print();
    Ok(())
}
