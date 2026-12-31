//! The blank: skirt and crown, the hollow, the grip of the switch and the sockets of the
//! stabiliser. Values that are kept in a variable stay alive until the last boolean is done:
//! Manifold joins shapes still in use as a whole, others by their pieces, which changes the
//! triangles of the print files.
use crate::{SEAT, SKIRT, SLOTS, Shape, Top, lips};
use cad::{C, M, Shape as _, block, stabiliser::BEHIND, union};

const SHOULDER: f64 = 9.20;
const GRIP: f64 = SLOTS[0].1 / 2.;
const RELIEF: f64 = 0.17;
/// Between the springs on an arm of the stabiliser, 1.00 wide.
const PINCH: f64 = 0.60;

type Outline = Vec<[f64; 2]>;

fn cylinder(height: f64, low: f64, high: f64, sides: i32) -> M {
    M::cylinder(height, low, high, sides, false)
}
fn round(radius: f64, z: f64, top: f64) -> M {
    cylinder(top - z, radius, radius, 64).translate(0., 0., z)
}

/// A rounded rectangle; radii are right rear, left rear, left front, right front.
fn rr(x0: f64, x1: f64, y0: f64, y1: f64, r: [f64; 4]) -> Outline {
    let corners = [
        (r[0], x1 - r[0], y1 - r[0], 0.),
        (r[1], x0 + r[1], y1 - r[1], 90.),
        (r[2], x0 + r[2], y0 + r[2], 180.),
        (r[3], x1 - r[3], y0 + r[3], 270.),
    ];
    let points = corners.into_iter().flat_map(|(r, cx, cy, t)| {
        (0..9).map(move |i| {
            let a = f64::to_radians(t + 90. * i as f64 / 8.);
            [cx + r * a.cos(), cy + r * a.sin()]
        })
    });
    points.collect()
}
fn square(half: f64, radius: f64) -> Outline {
    rr(-half, half, -half, half, [radius; 4])
}

/// Hulls each successive pair of (outline, z) rings.
fn loft(rings: &[(Outline, f64)]) -> M {
    let hulls = rings.windows(2).map(|pair| {
        let points: Vec<_> = pair
            .iter()
            .flat_map(|(p, z)| p.iter().map(|&[x, y]| [x, y, *z]))
            .collect();
        M::hull_pts(&points)
    });
    union(&hulls.collect::<Vec<_>>())
}

/// A polygon in x and z, from y = `v` to `to`.
pub(crate) fn prism(poly: &[[f64; 2]], v: f64, to: f64) -> M {
    let section = C::from_simple_polygon(poly);
    M::extrude(&section, to - v)
        .rotate(90., 0., 0.)
        .translate(0., to, 0.)
}

fn outside(half: f64, edges: &str, flat: bool) -> M {
    let ring = |inset: f64, radius: [f64; 4], z: f64| {
        let (x, y) = (half - inset, 9. - inset);
        (rr(-x, x, -y, y, radius), z)
    };
    let corners = |small: f64, large: f64| {
        ["rb", "lb", "lf", "rf"].map(|pair| {
            let lower = pair.chars().all(|c| edges.contains(c));
            if lower { large } else { small }
        })
    };
    let skirt = loft(&[
        ring(0.10, corners(0.50, 2.20), SKIRT),
        ring(0., corners(0.60, 2.30), 4.42),
        ring(0., corners(0.60, 2.30), 8.90),
        ring(0.09, corners(0.60, 2.20), 9.11),
        ring(0.30, corners(0.60, 2.00), SHOULDER),
    ]);
    let crown = loft(
        &[
            (1.4, 2.6, 9.19),
            (1.7, 2.3, 9.29),
            (1.91, 2.09, 9.50),
            (2., 2., 9.8),
            (2.12, 1.88, 11.25),
            (2.2, 1.8, 11.5),
            (2.42, 1.58, 11.65),
            (2.7, 1.3, 11.70),
        ]
        .map(|(inset, radius, z)| ring(inset, [radius; 4], z)),
    );
    // Trim the crown to the taper. Retain the curved foot around the shoulder.
    let mut taper = (&block(-half + 2., half - 2., -7., 7., 9.19, 9.192)
        + &block(-half + 2.15, half - 2.15, -6.85, 6.85, 11.698, 11.70))
        .hull();
    if !flat {
        // A cylindrical dish with 0.80 sag across the top of each width.
        let r = (half - 2.15).powi(2) / 1.6 + 0.4;
        taper.cut(
            &cylinder(60., r, r, 256)
                .rotate(90., 0., 0.)
                .translate(0., 30., 10.9 + r),
        );
    }
    let foot = &block(-half, half, -9., 9., 9.19, 9.80)
        - &block(-half + 2.5, half - 2.5, -6.5, 6.5, 9., 12.);
    &skirt + &(&crown ^ &(&taper + &foot))
}

/// Follows the sloped housing. The flat ceiling at 8.398 retains a 0.802 ledge.
fn pocket() -> M {
    let mut rings = vec![(square(7.25, 1.2), 5.), (square(7.25, 1.2), 6.70)];
    for deg in [24f64, 35., 46., 57., 68., 79., 90.] {
        let a = deg.to_radians();
        let off = 0.045 + 0.298 * a.cos();
        rings.push((square(6.23 + off, 0.40 + off), 8.10 + 0.298 * a.sin()));
    }
    &loft(&rings) + &cylinder(1.345, 4.56, 4.43, 64).translate(0., 0., 7.88)
}

/// Elliptic fillets on the two slot faces stay inside the relief above the grip.
fn roots(seat: f64, x0: f64, y0: f64, outer: f64) -> M {
    let rings: Vec<_> = (0..=90)
        .step_by(15)
        .map(|deg| {
            let a = (deg as f64).to_radians();
            let w = 0.12 * (1. - a.cos());
            let points = [x0 - w, outer]
                .into_iter()
                .flat_map(|x| [y0 - w, outer].map(|y| [x, y]));
            (points.collect(), seat - 0.30 * (1. - a.sin()))
        })
        .collect();
    let corner = loft(&rings);
    let four = [-1., 1.]
        .into_iter()
        .flat_map(|x| [-1., 1.].map(|y| corner.scale(x, y, 1.)));
    union(&four.collect::<Vec<_>>())
}

/// Four square posts grip only at the ends. The disc bears on the switch ring.
fn stem(slot: f64, roots: &M) -> M {
    let mut pieces = vec![round(3.05, SEAT, 9.93), roots.clone()];
    for x in [-1f64, 1.] {
        for y in [-1f64, 1.] {
            for (a, z, end) in [(slot / 2., 6.30, 7.10), (GRIP + RELIEF, 7.10, 8.65)] {
                let (p, q) = (a * x, 1.815 * x);
                let (r, s) = (a * y, 1.815 * y);
                pieces.push(block(p.min(q), p.max(q), r.min(s), r.max(s), z, end));
            }
        }
    }
    union(&pieces)
}

/// Keeps a 1.01 mm return over each open side of the skirt.
fn guard(q: M, half: f64) -> M {
    let low = block(-40., 40., -40., 40., 3., 8.098);
    let inner = block(-half + 1.01, half - 1.01, -7.99, 7.99, 3., 13.);
    &q ^ &(&low + &inner)
}

/// Full skirt on visible faces. Hidden rails that would leave a fin are left out.
fn rails(k: &Shape) -> M {
    let (half, edges) = (k.half(), k.edges);
    let has = |c: char| edges.contains(c);
    let mut keep = vec![];
    for (side, h, d) in [
        ('l', half, -k.dx),
        ('r', half, k.dx),
        ('f', 9., -k.dy),
        ('b', 9., k.dy),
    ] {
        let visible = has(side);
        if !visible && h - d < 8.998 {
            continue;
        }
        let vertical = "lr".contains(side);
        let cross = if vertical { 9. } else { half };
        let [first, last] = if vertical { ['f', 'b'] } else { ['l', 'r'] };
        let lo = -cross + if has(first) && !visible { 3.10 } else { 0. };
        let hi = cross - if has(last) && !visible { 3.10 } else { 0. };
        // Extra relief above the positive terminal clip on the Command caps.
        let command = k.units == 1.5 && has('f') && vertical;
        let z = if visible {
            SKIRT
        } else if command {
            6.75
        } else {
            6.32
        };
        let s = if "lf".contains(side) { -1. } else { 1. };
        let thick = if visible { 1.01 } else { 1.02 };
        let (a, b): (f64, f64) = (s * (h - thick), s * h);
        let (p, q) = (a.min(b), a.max(b));
        keep.push(if vertical {
            block(p, q, lo, hi, z, 8.21)
        } else {
            block(lo, hi, p, q, z, 8.21)
        });
    }
    for (sx, sy, pair) in [
        (-1f64, -1f64, "lf"),
        (1., -1., "rf"),
        (-1., 1., "lb"),
        (1., 1., "rb"),
    ] {
        if pair.chars().all(has) {
            let (x, y): (f64, f64) = (sx * (half - 2.30), sy * 6.70);
            let (a, b): (f64, f64) = (sx * half, sy * 9.);
            let corner = block(x.min(a), x.max(a), y.min(b), y.max(b), SKIRT, 8.21);
            keep.push(&corner - &round(1.29, 3., 9.).translate(x, y, 0.));
        }
    }
    let cut = guard(block(-half - 1., half + 1., -10., 10., 7.95, 8.192), half);
    let ends = &block(-half, half, -9., 9., 8.098, 8.205) - &cut;
    keep.push(&block(-half, half, -9., 9., 8.19, 12.) + &ends);
    union(&keep)
}

/// Relieves only the open ends of the front skirt.
fn end_relief(k: &Shape) -> M {
    const SIDES: [char; 4] = ['f', 'r', 'b', 'l'];
    let mut cuts = vec![];
    for (side, h, t) in [('f', 9., k.half()), ('r', k.half(), 9.)] {
        if !k.edges.contains(side) {
            continue;
        }
        let i = SIDES.iter().position(|&c| c == side).unwrap_or(0);
        for s in [-1i32, 1] {
            if k.edges
                .contains(SIDES[(i as i32 + s).rem_euclid(4) as usize])
            {
                continue;
            }
            let s = s as f64;
            let mut points = vec![];
            for a in [-0.04, 0.35] {
                for b in [-h + 1.405, -h + 3.1] {
                    for z in [8.05, 8.305 - 0.16 * a] {
                        points.push([s * (t - a), b, z]);
                    }
                }
            }
            let mut tool = M::hull_pts(&points);
            let (a, b): (f64, f64) = (s * (t - 1.38), s * t);
            tool.add(&block(
                a.min(b),
                a.max(b),
                -h + 1.405,
                -h + 3.1,
                8.05,
                8.249,
            ));
            cuts.push(tool.rotate(0., 0., 90. * i as f64));
        }
    }
    union(&cuts)
}

/// Side of the anchor of a socket at x: away from the switch. Under the long bar only the other
/// side has room.
pub(crate) fn anchor(k: &Shape, x: f64) -> f64 {
    if (x > k.dx) == ((x - k.dx).abs() < 20.) {
        1.
    } else {
        -1.
    }
}

/// Room for the rear springs under a Space bar, which stand nearer to the wall. It follows the
/// wall, 1.05 inside.
fn behind(k: &Shape, stems: [f64; 2]) -> M {
    let rings = [(2.30, 8.10), (2.85, 9.00), (3.05, 9.25), (3.10, 9.80)].map(|(inset, z)| {
        let (x, y) = (k.half() - inset, 9. - inset);
        (rr(-x, x, -y, y, [f64::max(4. - inset, 0.90); 4]), z)
    });
    let spans = stems.map(|x| {
        let (a, b) = (x - anchor(k, x) * 3.30, x + anchor(k, x) * 4.50);
        block(a.min(b), a.max(b), 3.50, 9., 8., 10.)
    });
    &loft(&rings) ^ &union(&spans)
}

/// Seats for the crosses of the stabiliser. Two springs pinch one arm of the cross front and
/// back. Sideways it floats, the switch places the cap. The stop above limits how far a hard
/// press can push the cross in.
fn sockets(k: &Shape) -> M {
    let Some(stems) = k.stems else {
        return M::empty();
    };
    let mut q = vec![];
    for x in stems {
        let s = anchor(k, x);
        let mut one = &block(2.95, 4.05, -3.40, 3.40, 6.45, 9.85)
            + &block(-0.35, 4.05, -1.60, 1.60, 8.25, 9.85);
        for j in [-1., 1.] {
            let mut spring = block(-2.05, 4.05, 2.30, 3.40, 6.45, 9.00);
            // The pad reaches in beside the other arm of the cross. Its lower edge leads the
            // cross in.
            let pad = [
                [0.65, 6.45],
                [2.40, 6.45],
                [2.40, 9.00],
                [PINCH / 2., 9.00],
                [PINCH / 2., 6.80],
            ];
            spring.add(&prism(&pad, 0.96, 2.05).rotate(0., 0., 90.));
            let lead = C::from_simple_polygon(&[[2.55, 2.31], [2.96, 1.90], [2.96, 2.31]]);
            spring.add(&M::extrude(&lead, 2.55).translate(0., 0., 6.45));
            one.add(&spring.scale(1., j, 1.));
        }
        q.push(one.scale(s, 1., 1.).translate(x, k.dy + BEHIND, 0.));
    }
    union(&q)
}

/// Low relief on the 9.80 ceiling. The tapered tip clears the switch collar. Empty for a shape
/// without marks.
pub fn dots(k: &Shape) -> M {
    let Some((x, count)) = k.marks else {
        return M::empty();
    };
    let mut dot = cylinder(0.60, 0.50, 0.80, 64);
    dot.add(&cylinder(0.40, 0.80, 0.80, 64).translate(0., 0., 0.60));
    let row = (0..count).map(|i| {
        let y = (i as f64 - (count - 1) as f64 / 2.) * 2.50;
        dot.translate(x, y, 9.00)
    });
    union(&row.collect::<Vec<_>>())
}

/// The printed blank with posts `slot` apart.
pub fn build(k: &Shape, slot: f64) -> M {
    let half = k.half();
    let flat = k.top == Top::Flat;
    let outside = outside(half, k.edges, flat);
    let mut q = &outside ^ &rails(k);

    let hollow = |shrink: f64, z: f64| {
        let x = half - 3.37 - shrink;
        (rr(-x, x, -5.63 + shrink, 5.63 - shrink, [1.30; 4]), z)
    };
    let mut space = loft(&[hollow(-0.08, 7.8), hollow(0., 8.8), hollow(0.12, 9.80)]);
    if flat {
        // A rib beside the switch keeps the long bars straight.
        space.cut(&block(-half, half, -6., -3.60, 8.45, 10.));
        if let Some(stems) = k.stems {
            space.add(&behind(k, stems));
        }
    }
    q.cut(&space);
    let pocket = pocket();
    q.cut(&guard(pocket.translate(k.dx, k.dy, 0.), half));
    if k.edges.contains('f') && k.units > 1. {
        q.cut(&end_relief(k));
    }
    let roots = roots(SEAT, GRIP + RELIEF, GRIP + RELIEF, 1.815);
    let stem = stem(slot, &roots);
    q.add(&stem.translate(k.dx, k.dy, 0.));
    if k.top == Top::Bar {
        q.add(&block(-2.45, 2.45, -5., -4.35, 10.8, 11.32));
    }
    q = q.simplify(0.00001);
    q.add(&sockets(k));
    if k.marks.is_some() {
        q.add(&dots(k));
    }
    let lips = lips(k);
    (&q + &lips).simplify(0.00001)
}
