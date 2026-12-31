//! Checks of the caps in a keyboard. The keyboard passes its keys, covers, decks and neck; a
//! keyboard in one piece has one deck, a split one has one for each half.
use crate::check::{CONTACT, Minima, bounds};
use crate::{SEAT, SKIRT, SLOTS, Shape, dots, lips, shape, stl, turn};
use anyhow::{Context, Result, ensure};
use cad::{M, block, stabiliser::stab, switch};
use indexmap::IndexMap;
use rayon::prelude::*;
use std::f64::consts::PI;

/// The print allowance is one relative error, including between printed parts.
const ERROR: f64 = 0.30;
const ACTUATION: f64 = 1.60; // Islet 1.30 ± 0.30
const NORMAL: f64 = 2.80;
const STROKE: f64 = 3.05; // Islet 2.80 ± 0.25
const GROOVE: f64 = 3.88;
const BUDGET: f64 = 3.60; // includes travel, tilt and print error
const DOT_AIR: f64 = 0.60; // nominal straight press at maximum stroke
const FREE_TILT: f64 = 2.0;
const MESH_TOL: f64 = 0.0001;
/// Directions of a tilted press in degrees, none for a straight one.
const AZIMUTHS: [Option<f64>; 9] = [
    None,
    Some(0.),
    Some(45.),
    Some(90.),
    Some(135.),
    Some(180.),
    Some(225.),
    Some(270.),
    Some(315.),
];

pub struct Key {
    /// Names the key in messages.
    pub id: String,
    /// Name of its shape.
    pub cap: String,
    pub turned: bool,
    /// Middle of the cap in the switch plane of its deck.
    pub x: f64,
    pub y: f64,
    /// Turn of the switch in degrees.
    pub switch_turn: f64,
    /// Index into the decks. Caps on different decks cannot touch.
    pub deck: usize,
}
/// A fixed part beside the caps, placed on its deck.
pub struct Cover {
    pub id: String,
    pub deck: usize,
    pub solid: M,
}
pub enum Item {
    Key(Key),
    Cover(Cover),
}
/// The wall round the openings of the case, under the skirts of the caps.
pub struct Neck {
    pub foot: f64,
    pub top: f64,
}
pub struct Keyboard {
    /// Keys and covers. Of equal margins, the report names the first in this order.
    pub items: Vec<Item>,
    /// The plates the switches sit in, in the frame of the switch plane.
    pub decks: Vec<M>,
    /// Height of the top of the plates.
    pub plate: f64,
    pub neck: Neck,
}

/// Largest tilt in degrees. A stabiliser lifts 0.25 at one end of its span, 24 or 76 mm.
fn tilt(k: &Shape) -> f64 {
    match k.stems {
        Some([a, b]) if b - a > 50. => 0.19,
        Some(_) => 0.60,
        None => FREE_TILT,
    }
}

/// Rocks around an axis through the circular seat. The shell stays where it is.
fn pose(q: &M, k: &Shape, azimuth: Option<f64>) -> M {
    let Some(azimuth) = azimuth else {
        return q.clone();
    };
    q.translate(-k.dx, -k.dy, -SEAT)
        .rotate(0., 0., -azimuth)
        .rotate(tilt(k), 0., 0.)
        .rotate(0., 0., azimuth)
        .translate(k.dx, k.dy, SEAT)
}

/// Lower bound on free travel, including the gap between sampled positions. Rigid translation
/// cannot close a gap faster than one mm per mm of travel, so it advances by the clearance
/// remaining after the error allowance.
fn stop(moving: &M, fixed: &M, until: f64, error: f64) -> f64 {
    let mut t = 0.0;
    loop {
        let gap = moving.translate(0., 0., -t).min_gap(fixed, 1.5) - error;
        if gap <= CONTACT {
            return t;
        }
        if t == until || t + gap > until + CONTACT {
            return until;
        }
        t = f64::min(until, t + gap);
    }
}

fn obstacles(k: &Shape, turned: bool, switch_turn: f64, plate: f64) -> M {
    let mut q = switch::housing(switch_turn).translate(k.dx, k.dy, 0.);
    if let Some(stems) = k.stems {
        // Fixed walls of the stabiliser. The sliders move with the cap and their intentional
        // grip is not a collision. The wire of a turned cap is in front.
        let [housings, ..] = stab(stems, k.dy, !turned, plate);
        q = &q + &housings;
    }
    q
}

/// A cap pressed one way, as far as it does not depend on the deck.
struct Press {
    azimuth: Option<f64>,
    moving: M,
    lips: M,
    /// Free travel to the switch housing and stabiliser, and the same with the print error.
    nominal: f64,
    housing_stop: f64,
    /// At full stroke, for a straight press.
    bottom_air: Option<f64>,
}
/// What keys with the same cap, way round and switch turn have in common.
struct Motion {
    housing: M,
    presses: Vec<Press>,
}
type Kind = (String, bool, u64);
fn kind(key: &Key) -> Kind {
    (key.cap.clone(), key.turned, key.switch_turn.to_bits())
}

fn motion(key: &Key, q: &M, plate: f64) -> Result<Motion> {
    let k = shape(&key.cap)?.placed(key.turned);
    let housing = obstacles(&k, key.turned, key.switch_turn, plate);
    let extensions = lips(&shape(&key.cap)?).rotate(0., 0., turn(key.turned));
    let presses = AZIMUTHS
        .map(|azimuth| {
            let moving = pose(q, &k, azimuth);
            let nominal = stop(&moving, &housing, STROKE, 0.);
            let bottom_air = azimuth.is_none().then(|| {
                let bottom = moving.translate(0., 0., -STROKE);
                bottom.min_gap(&housing, 1.)
            });
            Press {
                azimuth,
                housing_stop: stop(&moving, &housing, nominal, ERROR),
                // Keep the lips clear even without the housing stopping the tilt.
                lips: pose(&extensions, &k, azimuth).translate(0., 0., -STROKE),
                moving,
                nominal,
                bottom_air,
            }
        })
        .into();
    Ok(Motion { housing, presses })
}

type Margin = (&'static str, f64, f64);

/// Margins of one key: what, value and limit.
fn press(key: &Key, motion: &Motion, q: &M, board: &Keyboard) -> Result<Vec<Margin>> {
    let mut found: Vec<Margin> = vec![];
    let k = shape(&key.cap)?.placed(key.turned);
    let half = k.half() + 2.;
    let deck = &board.decks[key.deck].translate(-key.x, -key.y, 0.)
        ^ &block(-half, half, -11., 11., -1., 12.);
    let marks = dots(&shape(&key.cap)?);
    if !marks.is_empty() {
        let pressed = marks
            .rotate(0., 0., turn(key.turned))
            .translate(0., 0., -STROKE);
        let gap = f64::min(
            pressed.min_gap(&motion.housing, 3.),
            pressed.min_gap(&deck, 3.),
        );
        found.push(("dot at full stroke", gap, DOT_AIR));
    }
    let edged = !k.edges.is_empty();
    let floor = board.neck.foot;
    if edged {
        let at_rest = bounds(q)?[0][2] - floor;
        ensure!(
            (at_rest - GROOVE).abs() < MESH_TOL,
            "{} groove height {at_rest:.4}",
            key.id
        );
        // Worst vertical projection for any tilt axis. Ignore the small favourable rise as
        // the bottom face rotates about the seat.
        let radius = (k.half() + k.dx.abs()).hypot(9. + k.dy.abs());
        let low = at_rest - radius * (tilt(&k) * (PI / 180.)).sin();
        found.push(("groove at 2.80", low - NORMAL, ERROR));
        found.push(("groove at 3.05", low - STROKE, CONTACT));
    }
    for p in &motion.presses {
        let nominal = p.nominal;
        found.push(("lip to deck", p.lips.min_gap(&deck, 1.), ERROR));
        let least = if p.azimuth.is_none() {
            STROKE
        } else {
            ACTUATION
        };
        found.push(("travel", nominal, least));
        found.push(("deck travel", stop(&p.moving, &deck, nominal, 0.), nominal));
        let at_stop = p.moving.translate(0., 0., -nominal);
        found.push(("deck at stop", at_stop.min_gap(&deck, 1.), CONTACT));
        let deck_stop = stop(&p.moving, &deck, nominal, ERROR);
        found.push(("deck at error", deck_stop, ACTUATION));
        let adverse = f64::min(p.housing_stop, deck_stop);
        found.push(("travel at error", adverse, ACTUATION));
        if let Some(air) = p.bottom_air {
            found.push(("straight bottom air", air, CONTACT));
            let bottom = p.moving.translate(0., 0., -STROKE);
            found.push(("straight deck air", bottom.min_gap(&deck, 1.), ERROR));
        }
        if edged {
            // The inclusive budget is independent of these physical contacts. All three
            // adverse cases shift only one interface at a time.
            let gap = bounds(&at_stop)?[0][2] - floor;
            found.push(("skirt at stop", gap, CONTACT));
            let travel = f64::min(STROKE, nominal + gap - ERROR);
            found.push(("skirt travel at error", travel, NORMAL));
        }
    }
    Ok(found)
}

/// A part seen from above with the room its tilt needs.
struct Plan<'a> {
    id: &'a str,
    deck: usize,
    from: [f64; 2],
    to: [f64; 2],
    reach: f64,
}

/// Independent opposing tilts, including simultaneous presses and fixed covers.
fn neighbours(
    board: &Keyboard,
    meshes: &IndexMap<(String, bool), M>,
    minima: &mut Minima,
) -> Result<()> {
    let mut plans = vec![];
    for item in &board.items {
        plans.push(match item {
            Item::Cover(cover) => {
                let [a, b] = bounds(&cover.solid)?;
                Plan {
                    id: &cover.id,
                    deck: cover.deck,
                    from: [a[0], a[1]],
                    to: [b[0], b[1]],
                    reach: 0.,
                }
            }
            Item::Key(key) => {
                let k = shape(&key.cap)?.placed(key.turned);
                let [[a, b, c], [right, rear, top]] =
                    bounds(&meshes[&(key.cap.clone(), key.turned)])?;
                let r = f64::max(right - k.dx, k.dx - a).hypot(f64::max(rear - k.dy, k.dy - b));
                let angle = tilt(&k) * (PI / 180.);
                Plan {
                    id: &key.id,
                    deck: key.deck,
                    from: [key.x + a, key.y + b],
                    to: [key.x + right, key.y + rear],
                    reach: f64::max(top - SEAT, SEAT - c) * angle.sin() + r * (1. - angle.cos()),
                }
            }
        });
    }
    for (i, p) in plans.iter().enumerate() {
        for q in &plans[i + 1..] {
            if p.deck != q.deck || (p.reach == 0. && q.reach == 0.) {
                continue;
            }
            let gap = [
                p.from[0] - q.to[0],
                q.from[0] - p.to[0],
                p.from[1] - q.to[1],
                q.from[1] - p.to[1],
            ]
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max);
            let pair = format!("{} / {}", p.id, q.id);
            minima.record("neighbour", &pair, gap - p.reach - q.reach, ERROR)?;
        }
    }
    Ok(())
}

/// Checks the print files of the caps in a keyboard and prints the margins.
pub fn check(board: &Keyboard) -> Result<()> {
    let keys: Vec<&Key> = board
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Key(key) => Some(key),
            Item::Cover(_) => None,
        })
        .collect();
    // Each shape either way round, as its print file has it.
    let mut meshes = IndexMap::new();
    for key in &keys {
        let at = (key.cap.clone(), key.turned);
        if !meshes.contains_key(&at) {
            shape(&key.cap)?;
            let q = cad::read(stl(&key.cap, SLOTS[0].0))?.rotate(0., 0., turn(key.turned));
            q.status()
                .map_err(|e| anyhow::anyhow!("{}: {e:?}", key.cap))?;
            meshes.insert(at, q);
        }
    }
    let mut minima = Minima::default();
    println!("{} keys, {} orientations", keys.len(), meshes.len());
    neighbours(board, &meshes, &mut minima)?;

    let top = board.neck.top;
    ensure!(top >= SKIRT, "The neck no longer overlaps the skirt");
    minima.record("neck overlap", "at rest", top - SKIRT, CONTACT)?;
    const { assert!(GROOVE >= BUDGET, "Skirt budget exhausted") };
    let mesh = |key: &Key| &meshes[&(key.cap.clone(), key.turned)];
    let kinds: IndexMap<Kind, &Key> = keys.iter().map(|&key| (kind(key), key)).collect();
    let motions: Vec<_> = kinds
        .par_values()
        .map(|key| motion(key, mesh(key), board.plate))
        .collect::<Result<_>>()?;
    let margins: Vec<_> = keys
        .par_iter()
        .map(|&key| {
            let n = kinds.get_index_of(&kind(key)).context("Unknown kind")?;
            press(key, &motions[n], mesh(key), board)
        })
        .collect::<Result<_>>()?;
    for (key, margins) in keys.iter().zip(margins) {
        for (what, value, limit) in margins {
            minima.record(what, &key.id, value, limit)?;
        }
    }
    minima.print();
    println!("Inclusive groove reserve {:.2} mm", GROOVE - BUDGET);
    for what in [
        "neighbour",
        "neck overlap",
        "groove at 2.80",
        "groove at 3.05",
        "straight deck air",
    ] {
        let d = minima.least(what)?;
        println!(
            "{what:23} {:8.4} to {:.4} mm with print error",
            d - ERROR,
            d + ERROR
        );
    }
    println!(
        "A short skirt can expose the top of the neck. A long skirt can limit the end of a tilted press."
    );
    Ok(())
}
