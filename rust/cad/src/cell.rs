//! The holder of the CR2032 in detail and the way of the cell into it. `cell.json` has the way with what the two
//! contacts do meanwhile, for the guides and the website. Everything is seen with the solder side on z = 0, the
//! middle of the cell at x = y = 0 and the wide + contact at +x.
use crate::{
    C, M, block,
    bought::holder,
    leaded::{between, cylinder},
    linspace, prism, sweep, union,
};
use anyhow::{Context, Result, ensure};
use glam::{DVec3, dvec3};
use rayon::prelude::*;
use serde_json::{Value, json};

/// Lower side of the lugs, and the room round the cell, which fills 1.15 to 4.35. The largest cell passes only with
/// both at the upper end of the maker's tolerance of 0.2, else the housing has to give way a little.
pub const LUGS: f64 = 4.5;
const SEAT: f64 = holder::SEAT + 0.12;
/// Two lugs at the minus end grip over the edge of the cell, and the cell goes under them first. Their sizes are
/// scaled from the maker's drawing, which prints none for them.
pub fn lugs() -> C {
    &sector(9.42, 142., 161., 12) + &sector(9.42, 199., 218., 12)
}
/// From a radius into the wall, between two angles.
fn sector(inner: f64, a: f64, b: f64, points: usize) -> C {
    let ring: Vec<_> = linspace(a, b, points)
        .map(|t| t.to_radians().sin_cos())
        .collect();
    let outer = ring.iter().map(|(s, c)| [c * 10.3, s * 10.3]);
    let inner = ring.iter().rev().map(|(s, c)| [c * inner, s * inner]);
    C::from_simple_polygon(&outer.chain(inner).collect::<Vec<_>>())
}

/// Where the contacts turn, as x and z: the minus one at the floor, the plus one at the foot of its leaf.
const SPRING: [f64; 2] = [-0.5, 0.90];
const LEAF: [f64; 2] = [10.1, 0.3];

/// The holder `bought::holder`: its housing, what stands still of both contacts, the spring under the cell and the
/// leaf with a lip over its edge. Both are free, as without a cell.
pub fn holder() -> [(&'static str, M); 4] {
    /// An outline from its lower half, left to right.
    fn even(half: &[[f64; 2]]) -> C {
        let back = half.iter().rev().map(|&[x, y]| [x, -y]);
        C::from_simple_polygon(&half.iter().copied().chain(back).collect::<Vec<_>>())
    }
    let bar = |x, end, half: f64, z, top| block(x, end, -half, half, z, top);
    let pin = |d: f64, x: f64| M::cylinder(1., d / 2., d / 2., 24, true).translate(x, 0., 0.);

    // A floor between a wall round the minus end and a lower one round the plus end.
    let (side, shelf, top) = (-holder::DEPTH / 2., -holder::SHELF / 2., holder::HEIGHT);
    let round = &C::circle(holder::RADIUS, 128) ^ &even(&[[-12., side], [0.1, side]]);
    let plan = [
        [0., side],
        [7.95, side],
        [9.06, shelf],
        [holder::END, shelf],
    ];
    let plan = &round + &even(&plan);
    let plan = &plan - &even(&[[9.97, -4.95], [12.17, -4.95], [12.17, -4.46], [13., -4.46]]);
    let ends = &block(-12., -6.4, -8., 8., 0., top) + &block(6.4, 13., -8., 8., 0., 4.7);
    let walls = &prism(&plan, 0., top) ^ &ends;
    let body = &(&prism(&plan, 0., 1.) + &walls) - &cylinder(5., SEAT, 128).translate(0., 0., 1.);
    // The lugs slope towards the wall.
    let slopes = [(142., 161.), (199., 218.)].map(|(a, b)| {
        let edges: Vec<_> = linspace(a, b, 12).collect();
        let pieces = edges.windows(2).map(|p| {
            let low = prism(&sector(9.42, p[0], p[1], 2), LUGS, top - 0.5);
            (&low + &prism(&sector(10.14, p[0], p[1], 2), LUGS, top)).hull()
        });
        union(&pieces.collect::<Vec<_>>())
    });
    let body = &body + &union(&slopes);
    let openings = [
        prism(&lugs(), -1., 1.1),
        bar(-2.1, 5.55, 4., 0.7, 2.),
        bar(-5.4, -2., 3.8, 0.7, 2.),
        bar(-9.5, -6.3, 1.35, -1., 2.),
        bar(-12., -9.4, 0.95, -1., 0.22),
        // Room for the lip of the leaf.
        bar(8.5, 10.1, 4.25, 3.4, 5.),
    ];
    let body = &body - &union(&openings);

    // Minus: a tab, a step up through the floor and a spring like a frame, drawn a little straighter than it is.
    let sheet = |way: &[[f64; 2]]| {
        let way: Vec<_> = way.iter().map(|&[x, z]| dvec3(x, 0., z)).collect();
        let legs = way
            .windows(2)
            .map(|p| between(p[0], p[1], 0.2, 20).scale(1., 40., 1.));
        union(&legs.collect::<Vec<_>>())
    };
    let outer = even(&[
        [-7.5, -0.9],
        [-6.4, -0.9],
        [-6.3, -2.2],
        [-5.3, -2.2],
        [-5.3, -3.7],
        [-2.95, -3.7],
        [-2.95, -2.2],
        [-1.7, -2.2],
        [-0.6, -3.],
        [0.2, -3.55],
        [5., -3.55],
    ]);
    let hole = even(&[
        [-5.3, -1.38],
        [-2.4, -1.38],
        [-1.1, -2.2],
        [0., -2.76],
        [4.1, -2.76],
    ]);
    let frame = prism(&(&outer - &hole), 0., 5.);
    let minus = &bar(-11.85, -7.4, 0.9, 0., 0.2) - &pin(0.7, -8.9);
    // It ends just short of the spring, which turns there.
    let foot = sheet(&[[-7.45, 0.1], [-6.4, 0.86], [-2.4, 0.86], SPRING]);
    let minus = &minus + &(&(&foot ^ &frame) ^ &bar(-9., -0.54, 5., 0., 5.));
    let rise = [SPRING, [1., 1.43], [2.4, 1.99], [3.7, 2.59], [4.9, 3.25]];
    let spring = &sheet(&rise) ^ &frame;

    // Plus: a tab, a plate that stands in the housing, and the leaf. Its lip is hollow like the edge of the cell.
    let tip = even(&[
        [12., -1.4],
        [13.35, -1.4],
        [13.9, -1.16],
        [14.17, -0.8],
        [14.25, -0.4],
    ]);
    let tab = &(&bar(10.2, 13.2, 1.4, 0., 0.2) + &prism(&tip, 0., 0.2)) - &pin(0.9, 13.16);
    let plus = [
        tab,
        bar(11.95, 12.15, 4.9, 0., 4.6),
        bar(10.2, 12.1, 3., 0., 0.2),
    ];
    let edge = linspace(4., -4., 17).map(|y| [8.8 - 0.4 * (y / 3.6_f64).powi(2).min(1.), y]);
    let lip: Vec<_> = edge.chain([[10.2, -4.], [10.2, 4.]]).collect();
    let root = M::cylinder(7.8, 0.1, 0.1, 12, true).rotate(90., 0., 0.);
    let leaf = [
        root.translate(LEAF[0], 0., LEAF[1]),
        bar(10., 10.2, 3.9, LEAF[1], 4.45),
        prism(&C::from_simple_polygon(&lip), 4.37, 4.57),
    ];
    [
        ("Body", body),
        ("Contacts", &minus + &union(&plus)),
        ("Spring", spring),
        ("Leaf", union(&leaf)),
    ]
}

/// The largest cell the standard allows.
pub fn cell() -> M {
    let half = [
        [0., 1.15],
        [8.7, 1.15],
        [8.7, 1.285],
        [9.28, 1.345],
        [10., 1.345],
        [10., 4.362],
        [0., 4.362],
    ];
    M::revolve(&C::from_simple_polygon(&half), 128, 360.)
}

/// Out of the holder: time, tilt in degrees about the lugs, then the shift to the + contact and out. The + side
/// comes up first; when it is over the wall the cell slides out from under the lugs.
pub const WAY: [[f64; 4]; 13] = [
    [0., 0., 0., 0.],
    [0.10, 4., -0.08, 0.03],
    [0.20, 8., -0.13, 0.03],
    [0.28, 11., -0.10, 0.08],
    [0.32, 12.5, -0.03, 0.11],
    [0.335, 13., 0., 0.12],
    [0.34, 13.2, 0.055, 0.135],
    [0.35, 13.5, 0.16, 0.15],
    [0.38, 15., 0.40, 0.20],
    [0.40, 15., 0.65, 0.22],
    [0.44, 15., 1.00, 0.65],
    [0.48, 15., 1.35, 1.20],
    [1., 15., 1.35, 13.],
];
/// About this edge, as x and z.
const EDGE: [f64; 2] = [-7.5, 4.35];
/// The contacts bend no farther than this, or the leaf meets the plate behind it.
const MOST: f64 = 25.;

fn turned(q: &M, [x, z]: [f64; 2], angle: f64) -> M {
    q.translate(-x, 0., -z)
        .rotate(0., angle, 0.)
        .translate(x, 0., z)
}
/// A cell somewhere on its way.
pub fn placed(cell: &M, [_, tilt, x, z]: [f64; 4]) -> M {
    turned(cell, EDGE, -tilt).translate(x, 0., z)
}
/// The cell at each of these poses where the holder opens down, its solder side at `seat` and its + contact turned
/// away from +x by `turn`. For checks of what stands round the holder.
pub fn out(seat: DVec3, turn: f64) -> impl Fn(&[f64; 4]) -> (String, M) + Sync {
    let cell = cell();
    move |&pose| {
        let q = placed(&cell, pose).rotate(180., 0., turn);
        let what = format!("cell out, {:.1} degrees, {:.2} up", pose[1], pose[3]);
        (what, q.translate(seat.x, seat.y, seat.z))
    }
}
/// The least turn of a contact that lets the cell pass.
fn given(cell: &M, contact: &M, root: [f64; 2]) -> Result<f64> {
    let hit = |angle: f64| (cell ^ &turned(contact, root, angle)).volume() > 1e-5;
    let first = linspace(0., MOST, 51).find(|&a| !hit(a));
    let mut free = first.context("a contact cannot give way")?;
    if free > 0. {
        let mut held = free - 0.5;
        for _ in 0..6 {
            let middle = (held + free) / 2.;
            *(if hit(middle) { &mut held } else { &mut free }) = middle;
        }
    }
    Ok((free * 100.).ceil() / 100.)
}

/// The tracks of the cell and of both contacts for the guides and the website, where the holder opens to -z and
/// its solder side stays on z = 0. The height is that of the leaf, by which they find the solder side.
pub fn tracks() -> Result<Value> {
    let (cell, parts) = (cell(), holder());
    // Every half degree, and the corners of the way.
    let legs = WAY.windows(2).flat_map(|p| {
        let n = ((p[1][1] - p[0][1]) / 0.5).ceil().max(1.) as usize;
        (0..n).map(move |i| sweep::between(p[0], p[1], i as f64 / n as f64))
    });
    let poses: Vec<_> = legs.chain([WAY[WAY.len() - 1]]).collect();
    let bends = poses.par_iter().map(|&pose| {
        let q = placed(&cell, pose);
        let [spring, leaf] = [(&parts[2].1, SPRING), (&parts[3].1, LEAF)]
            .map(|(contact, root)| given(&q, contact, root));
        Ok([pose[0], spring?, leaf?])
    });
    let bends: Vec<[f64; 3]> = bends.collect::<Result<_>>()?;
    let short = |v: f64| (v * 1e5).round() / 1e5 + 0.;
    let contact = |k: usize, [x, z]: [f64; 2]| {
        // Straight stretches need no keys.
        let same = |i: usize| {
            i > 0 && i + 1 < bends.len() && (i - 1..=i + 1).all(|j| bends[j][k] == bends[i][k])
        };
        let keys = (0..bends.len()).filter(|&i| !same(i));
        let keys = keys.map(|i| json!([short(bends[i][0]), short(-bends[i][k]), 0, 0, 0]));
        json!({"pivot": [x, 0, -z], "axis": [0, 1, 0], "keys": keys.collect::<Vec<_>>()})
    };
    let keys = WAY.map(|[t, tilt, x, z]| json!([t, tilt, x, 0, short(-z)]));
    Ok(json!({
        "cell": {"pivot": [EDGE[0], 0, -EDGE[1]], "axis": [0, 1, 0], "keys": keys},
        "spring": contact(1, SPRING),
        "leaf": contact(2, LEAF),
        "height": sweep::high(&parts[3].1)?[2],
    }))
}

/// Where the tracks are kept.
pub const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../hardware/common/cell.json"
);

/// Moves the cell in and out past the housing and both contacts as the file says. Returns the largest overlap of
/// all that moves with all that stands still, those of the cell with the contacts, in mm3, and the widest gap of a bent
/// contact.
pub fn check(tracks: &Value) -> Result<[f64; 4]> {
    let track = |name: &str| -> Result<Vec<[f64; 5]>> {
        Ok(serde_json::from_value(tracks[name]["keys"].clone())?)
    };
    let at = |keys: &[[f64; 5]], t: f64| {
        let next = keys.iter().position(|k| k[0] > t).unwrap_or(keys.len());
        let (a, b) = (keys[next.max(1) - 1], keys[next.min(keys.len() - 1)]);
        let way = if b[0] > a[0] {
            (t - a[0]) / (b[0] - a[0])
        } else {
            0.
        };
        sweep::between(a, b, way)
    };
    let (way, spring, leaf) = (track("cell")?, track("spring")?, track("leaf")?);
    let (cell, parts) = (cell(), holder());
    let fixed = &parts[0].1 + &parts[1].1;
    let poses: Vec<f64> = linspace(0., 0.5, 201).chain([0.6, 0.8, 1.]).collect();
    let found = poses.into_par_iter().map(|t| {
        let [_, tilt, x, _, z] = at(&way, t);
        let q = placed(&cell, [t, tilt, x, -z]);
        let [a, b] = [(&spring, 2, SPRING), (&leaf, 3, LEAF)].map(|(keys, part, root)| {
            let angle = -at(keys, t)[1];
            let contact = turned(&parts[part].1, root, angle);
            let gap = if angle > 0.2 {
                contact.min_gap(&q, 1.)
            } else {
                0.
            };
            let still = [&q, &contact].map(|m| (m ^ &fixed).volume());
            ([still[0].max(still[1]), (&q ^ &contact).volume()], gap)
        });
        [a.0[0].max(b.0[0]), a.0[1], b.0[1], a.1.max(b.1)]
    });
    Ok(found.reduce(|| [0.; 4], |a, b| std::array::from_fn(|k| a[k].max(b[k]))))
}

/// The cell passes the housing freely. Between two keys a contact may lag behind it by a few hundredths.
pub fn passes([housing, spring, leaf, gap]: [f64; 4]) -> Result<()> {
    ensure!(
        housing < 1e-3,
        "the cell or a contact cuts {housing:.4} mm3 into the holder"
    );
    ensure!(
        spring < 0.05 && leaf < 0.05,
        "a contact lags by {spring:.3} or {leaf:.3} mm3"
    );
    ensure!(gap < 0.1, "a contact runs {gap:.2} mm ahead of the cell");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_way_passes() {
        let file: Value = serde_json::from_slice(&std::fs::read(FILE).unwrap()).unwrap();
        assert!(file == tracks().unwrap(), "cargo run --release -p cad");
        let found = check(&file).unwrap();
        println!("{found:.4?}");
        passes(found).unwrap();
    }

    #[test]
    fn straight_down_is_found() {
        let mut file = tracks().unwrap();
        file["cell"]["keys"] = json!([[0, 0, 0, 0, 0], [1, 0, 0, 0, -13]]);
        assert!(passes(check(&file).unwrap()).is_err());
    }

    #[test]
    fn stiff_leaf_is_found() {
        let mut file = tracks().unwrap();
        file["leaf"]["keys"] = json!([[0, 0, 0, 0, 0], [1, 0, 0, 0, 0]]);
        assert!(
            passes(check(&file).unwrap())
                .unwrap_err()
                .to_string()
                .contains("lags")
        );
    }
}
