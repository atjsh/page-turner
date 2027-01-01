//! How the wire of a wide key is bent, with that of Control as the example. The bar lies along x and its legs point to
//! the viewer. The pliers hold the bar between the insides of both legs, so its width does not depend on the bend.
use super::*;
use cad::{C, M, glb::Mesh, leaded::cylinder, prism, union};

/// Diameter of the wire.
const D: f64 = 1.2;
/// A leg before it is cut, from the inside of the bar, and after that from the outside of the bar.
const LEG: f64 = 15.;
const CUT: f64 = 10.9;
/// Width of the jaws of the pliers.
const JAW: f64 = 7.;

/// A piece of wire with round ends, so that two of them meet without an edge.
fn piece(a: [f64; 2], b: [f64; 2]) -> M {
    let end = |[x, y]: [f64; 2]| M::sphere(D / 2., 32).translate(x, y, 0.);
    (&end(a) + &end(b)).hull()
}
/// Cut straight across.
fn cut(x: f64, y: f64) -> M {
    cylinder(-y, D, 32).rotate(90., 0., 0.).translate(x, 0., 0.)
}

/// Flat-nose pliers that hold a wire at the origin. Their sides are straight as far as a leg reaches.
fn pliers() -> Vec<(&'static str, M)> {
    let half = |up: f64| {
        let slab = |w: f64, y: f64, high: f64| {
            let (a, b) = (up * D / 2., up * (D / 2. + high));
            block(-w, w, y - 0.05, y, a.min(b), a.max(b))
        };
        let jaw = JAW / 2.;
        let nose = [slab(jaw, 1.4, 1.6), slab(jaw, -21., 4.5)];
        let back = [
            slab(jaw, -21., 4.5),
            slab(8., -33., 6.),
            slab(8.5, -42., 6.),
        ];
        let arms = [
            [8.5, -42., 3.5],
            [6., -56., 8.],
            [6., -74., 13.],
            [6., -102., 14.],
        ];
        let arm = arms.map(|[w, y, z]| {
            let z = up * z;
            block(-w, w, y - 0.05, y, z - 3.5, z + 3.5)
        });
        let hulls = |all: &[M]| union(&all.windows(2).map(M::batch_hull).collect::<Vec<_>>());
        (&hulls(&nose) + &hulls(&back), hulls(&arm))
    };
    let ((a, c), (b, d)) = (half(1.), half(-1.));
    let pin = M::cylinder(20., 4., 4., 48, true).rotate(0., 90., 0.);
    vec![
        ("Jaw/1", a),
        ("Jaw/2", b),
        ("Arm/1", c),
        ("Arm/2", d),
        ("Pin", pin.translate(0., -38., 0.)),
    ]
}
/// Callipers that lie behind the bar, their jaws from there along the outsides of the legs.
fn callipers(wide: f64) -> Vec<(&'static str, M)> {
    let flat = |q: &[[f64; 2]], z: f64, top: f64| prism(&C::from_simple_polygon(q), z, top);
    let jaw = |x: f64, s: f64| {
        let q = [[0., -9.], [2.5, -9.], [9., 8.], [9., 26.], [0., 26.]];
        let mut q = q.map(|[a, y]| [x + s * a, y]);
        if s < 0. {
            q.reverse();
        }
        flat(&q, -1.6, 1.6)
    };
    let (l, r) = (-wide / 2., wide / 2.);
    let slide = &jaw(r, 1.) + &block(r, r + 34., 8., 26., -2.6, 3.4);
    vec![
        ("Jaw", jaw(l, -1.)),
        ("Beam", block(l - 9., r + 62., 11., 23., -1.6, 1.6)),
        ("Slide", slide),
        ("Display", block(r + 5., r + 29., 12., 21., 3.4, 3.7)),
    ]
}
/// Cutters from the right, their edges at y.
fn cutters(x: f64, y: f64) -> Vec<(String, M)> {
    let mut out = vec![];
    for (i, up) in [(1, 1.), (2, -1.)] {
        // The blades meet at the wire: a wedge, flat toward the bar.
        let slab = |x: f64, d: f64, high: f64| {
            let (a, b) = (up * D / 2. * 0.9, up * (D / 2. + high));
            block(x - 0.05, x, -d, 0., a.min(b), a.max(b))
        };
        let way = [slab(-3., 1.5, 1.5), slab(6., 4., 5.), slab(20., 6., 7.)];
        let way = way.windows(2).map(M::batch_hull).collect::<Vec<_>>();
        out.push((format!("Jaw/{i}"), union(&way).translate(x, y, 0.)));
        let arm = [[19., 3.5], [34., 8.], [54., 13.], [84., 14.]].map(|[x, z]| {
            let z = up * z;
            block(x - 0.05, x, -7., 1., z - 3.5, z + 3.5)
        });
        let arm = arm.windows(2).map(M::batch_hull).collect::<Vec<_>>();
        out.push((format!("Arm/{i}"), union(&arm).translate(x, y, 0.)));
    }
    let pin = M::cylinder(10., 4., 4., 48, true).rotate(90., 0., 0.);
    out.push(("Pin".into(), pin.translate(x + 16., y - 3., 0.)));
    out
}

pub fn wire(g: &mut Guide, wide: f64) {
    let (mid, inner) = (wide / 2., (wide - D) / 2.);
    let end = inner + LEG;
    let mut put = |name: &str, q: &M| g.floor(format!("Bend/{name}"), Mesh::from(q));
    let straight = cylinder(2. * end, D, 32).rotate(0., 90., 0.);
    put("Piece/Wire", &straight.translate(-end, 0., 0.));
    for (i, x) in [-inner, inner].into_iter().enumerate() {
        let ring = cylinder(0.5, D + 0.1, 32).rotate(0., 90., 0.);
        put(&format!("Mark/{i}"), &ring.translate(x - 0.25, 0., 0.));
    }
    let leg = |x: f64| piece([x, 0.], [x, -LEG]);
    put("Left/Leg", &leg(-mid));
    put("Left/Bar", &piece([-mid, 0.], [end, 0.]));
    put("Right/Leg", &leg(mid));
    put("Right/Bar", &(&piece([-mid, 0.], [mid, 0.]) + &leg(-mid)));
    for (name, side) in [("Left", -1.), ("Right", 1.)] {
        for (part, q) in pliers() {
            let q = q.translate(side * (inner - JAW / 2.), 0., 0.);
            put(&format!("{name}/Pliers/{part}"), &q);
        }
    }
    put(
        "U/Wire",
        &(&(&piece([-mid, 0.], [mid, 0.]) + &leg(-mid)) + &leg(mid)),
    );
    for (part, q) in callipers(wide + D) {
        put(&format!("Callipers/{part}"), &q);
    }
    let short = CUT - D / 2.;
    let bar = piece([-mid, 0.], [mid, 0.]);
    let done = &bar + &cut(-mid, -short);
    put("Cut/Wire", &(&done + &leg(mid)));
    for (part, q) in cutters(mid, -short) {
        put(&format!("Cutters/{part}"), &q);
    }
    put(
        "Done/Wire",
        &(&done + &cut(mid, -short)).translate(0., 0., D / 2.),
    );
    put("Table", &block(-26., 26., -24., 14., -4., 0.));
}
