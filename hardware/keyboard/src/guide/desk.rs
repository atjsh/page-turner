//! What the user guide shows around a finished keyboard: a computer and USB-C cables on the desk.
use super::{Guide, placed, wires::rounded};
use cad::{
    leaded::{skin, tapered},
    *,
};
use glam::{DVec3, dvec3};

/// A USB-C cable along the points, with a plug at the first and at the last one: the way it points.
pub fn cable(g: &mut Guide, name: &str, mut points: Vec<DVec3>, plugs: [f64; 2]) {
    let last = points.len() - 1;
    for (i, (k, way)) in [0, last].into_iter().zip(plugs).enumerate() {
        let at = points[k];
        let sleeve = tapered(dvec3(0., 18., 0.), dvec3(0., 27., 0.), 5., 3.8, 24);
        let grip = &block(-5.8, 5.8, 0., 19., -2.9, 2.9) + &sleeve;
        let nose = block(-4.15, 4.15, -0.9, 0., -1.25, 1.25);
        let q = (&grip + &nose)
            .rotate(0., 0., way)
            .translate(at.x, at.y, at.z);
        g.floor(format!("{name}/Plug {}", i + 1), &q);
        let (s, c) = way.to_radians().sin_cos();
        points[k] = at + 26. * dvec3(-s, c, 0.);
    }
    g.floor(
        format!("{name}/Cable"),
        skin(&rounded(&points, 14.), 3.4, 16),
    );
}

/// The cable between two wired halves with its plugs: `ends` are their middles from left to right, the mouths of both
/// jacks at [`rim`, `z`] on the plane of the keys.
pub fn link(g: &mut Guide, ends: [f64; 2], [rim, z]: [f64; 2]) {
    for (i, &x) in ends.iter().enumerate() {
        let along = |r: [f64; 2], from: f64, to: f64| {
            M::cylinder(to - from, r[0], r[1], 96, false)
                .rotate(-90., 0., 0.)
                .translate(x, rim + from, z)
        };
        let grip = &along([4.; 2], 0., 18.) + &along([2.5, 1.9], 18., 26.);
        g.key(format!("Link/Plug {i}"), &grip);
        // The four contacts of the pin, with a ring between each two. The last one is the tip.
        let pin = [
            along([1.75; 2], -3.6, 0.),
            along([1.75; 2], -6.9, -4.1),
            along([1.75; 2], -10.2, -7.4),
            &along([0.7, 1.65], -14., -12.8)
                + &(&along([1.65, 1.2], -12.8, -11.6) + &along([1.2, 1.75], -11.6, -10.7)),
        ];
        for (k, contact) in pin.iter().enumerate() {
            g.key(format!("Link/Pin {i}{k}"), contact);
        }
        g.key(format!("Link/Rings {i}"), &along([1.5; 2], -10.8, 0.));
    }
    // The cable lies on the desk in a loop, the same to both sides.
    let plug = |x, y| g.frame.level(dvec3(x, rim + y, z));
    let desk = |x, y| dvec3(x, y, 1.75 - g.frame.pocket);
    let way = [
        plug(ends[0], 25.),
        plug(ends[0], 32.),
        desk(ends[0] - 2.5, 140.),
        desk(ends[0] - 2.5, 153.),
        desk(ends[1] + 2.5, 153.),
        desk(ends[1] + 2.5, 140.),
        plug(ends[1], 32.),
        plug(ends[1], 25.),
    ];
    g.floor("Link/Cable", skin(&rounded(&way, 13.), 3.4, 16));
}

/// Closes the gaps between the rear keycaps, or a plug behind them would show through as black dots.
pub fn gaps(g: &mut Guide, tag: &str, x: [f64; 2]) {
    g.floor(
        format!("{tag}/Use/Gaps"),
        &block(x[0] + 2., x[1] - 2., 93.2, 93.8, 10.3, 18.3),
    );
}

/// A computer behind the keyboard and the cable that comes from the port at `from`.
pub fn computer(g: &mut Guide, from: DVec3) {
    let desk = -g.frame.pocket;
    // The cable lies on the desk.
    let low = 1.75 + desk;
    let way = vec![
        from,
        dvec3(from.x, 150., low),
        dvec3(345., 150., low),
        dvec3(345., 235., low),
        dvec3(302., 235., 5.5),
    ];
    cable(g, "Use/To the computer", way, [0., -90.]);

    let plate = |x, end, y, rear, z: f64, top: f64, r| {
        M::extrude(
            &C::from_simple_polygon(&rr(x, end, y, rear, [r; 4])),
            top - z,
        )
        .translate(0., 0., z)
    };
    let screen = &plate(0., 302., 0., 205., 0., 5., 8.) + &plate(8., 294., 8., 197., 4.9, 5.2, 3.);
    for (name, q) in [
        ("Body", plate(0., 302., 175., 385., 0., 10., 8.)),
        ("Keys", plate(18., 284., 262., 365., 9.95, 10.4, 3.)),
        ("Pad", plate(101., 201., 184., 250., 9.95, 10.1, 3.)),
        (
            "Screen",
            screen.rotate(105., 0., 0.).translate(0., 385., 11.),
        ),
    ] {
        g.floor(
            format!("Use/Computer/{name}"),
            placed(&q, dvec3(0., 0., desk), 0.),
        );
    }
}
