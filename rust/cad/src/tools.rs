//! Tools and parts with leads for the lists in the assembly guides of both products, drawn from
//! var/manual/common.glb. All lie on top of each other, as each figure shows one. The tools are a
//! little shorter and thicker than real ones, so that they can be told apart in a small picture.
use crate::{
    C, M, block,
    glb::{Mesh, Meshes},
    leaded::{between, can, cylinder, pillow, to92, tube},
    prism, rect, union,
};
use glam::{DVec3, dvec3};

struct Kit(Meshes);

impl Kit {
    fn put(&mut self, name: impl Into<String>, q: M) {
        self.0.insert(name.into(), (&q).into());
    }
    fn cord(&mut self, name: impl Into<String>, way: &[[f64; 3]], d: f64) {
        self.0.insert(name.into(), tube(&curve(way), d));
    }
}

/// A round body along x from [x, radius] pairs.
fn lathe(profile: &[[f64; 2]]) -> M {
    turned(profile, 48)
}
fn turned(profile: &[[f64; 2]], sides: i32) -> M {
    let mut half = vec![[0., profile[0][0]]];
    half.extend(profile.iter().map(|&[x, r]| [r, x]));
    half.push([0., profile[profile.len() - 1][0]]);
    M::revolve(&C::from_simple_polygon(&half), sides, 360.).rotate(0., 90., 0.)
}

/// A smooth way through the points.
fn curve(points: &[[f64; 3]]) -> Vec<DVec3> {
    let mut p: Vec<_> = points.iter().copied().map(DVec3::from).collect();
    let n = p.len();
    p.push(2. * p[n - 1] - p[n - 2]);
    p.insert(0, 2. * p[0] - p[1]);
    let mut out = vec![];
    for q in p.windows(4) {
        let (a, b, c, d) = (q[0], q[1], q[2], q[3]);
        out.extend((0..16).map(|i| {
            let t = i as f64 / 16.;
            let (square, cube) = (2. * a - 5. * b + 4. * c - d, 3. * b - a - 3. * c + d);
            0.5 * (2. * b + (c - a) * t + square * t.powi(2) + cube * t.powi(3))
        }));
    }
    out.push(p[n]);
    out
}

fn ring(outer: f64, inner: f64, z: f64, top: f64) -> M {
    &cylinder(top - z, 2. * outer, 96).translate(0., 0., z)
        - &cylinder(top - z + 2., 2. * inner, 96).translate(0., 0., z - 1.)
}

/// A flat bar along the points, each [x, y, half width], from -z to z.
fn stroke(points: &[[f64; 3]], z: f64) -> M {
    let discs: Vec<_> = points
        .iter()
        .map(|&[x, y, r]| C::circle(r, 24).translate(x, y))
        .collect();
    let bars: Vec<_> = discs.windows(2).map(C::batch_hull).collect();
    prism(&C::batch_union(&bars), -z, z)
}

/// `n` turns of a round wire at radius `r`.
fn turn(r: f64, d: f64, sides: i32, z: f64) -> M {
    M::revolve(&C::circle(d / 2., sides).translate(r, 0.), 96, 360.).translate(0., 0., z)
}

fn iron(kit: &mut Kit) {
    kit.put("Iron/Tip", lathe(&[[0., 0.3], [12., 2.4]]));
    kit.put("Iron/Barrel", lathe(&[[12., 3.2], [46., 3.2]]));
    kit.put("Iron/Collar", lathe(&[[46., 5.5], [52., 5.5]]));
    let handle = [
        [52., 6.],
        [58., 8.5],
        [64., 8.5],
        [74., 6.5],
        [120., 8.],
        [126., 6.],
    ];
    kit.put("Iron/Handle", lathe(&handle));
    let way = [
        [126., 0., 0.],
        [140., 0., 0.],
        [152., 8., -2.],
        [150., 24., -4.],
        [132., 30., -4.],
    ];
    kit.cord("Iron/Cord", &way, 3.4);
}

/// Solder on its reel.
fn reel(kit: &mut Kit) {
    kit.put(
        "Solder/Flanges",
        &ring(26., 7., 0., 2.5) + &ring(26., 7., 21.5, 24.),
    );
    kit.put("Solder/Core", ring(8., 7., 2., 22.));
    for i in 0..6 {
        kit.put(
            format!("Solder/Turn {i}"),
            turn(19., 3.4, 20, 4.2 + 3.1 * i as f64),
        );
    }
    let way = [
        [0., -20.5, 16.],
        [14., -21., 17.],
        [30., -24., 14.],
        [44., -18., 8.],
    ];
    kit.cord("Solder/End", &way, 1.7);
}

/// Wire in a ring.
fn coil(kit: &mut Kit) {
    for (i, (r, z)) in [(25., 1.), (27.5, 2.4), (25.5, 4.6), (28., 5.6)]
        .into_iter()
        .enumerate()
    {
        kit.put(format!("Wire/Turn {i}"), turn(r, 2.2, 16, z));
    }
    for (i, a) in [70f64, 250.].into_iter().enumerate() {
        let (y, x) = a.to_radians().sin_cos();
        let tie = block(-4., 4., -1.5, 1.5, -1., 8.).rotate(0., 0., a);
        kit.put(
            format!("Wire/Tie {i}"),
            tie.translate(26.5 * x, 26.5 * y, 0.),
        );
    }
    let way = [
        [0., -28., 5.6],
        [14., -27., 6.],
        [30., -28., 4.],
        [42., -20., 2.],
    ];
    kit.cord("Wire/End", &way, 2.2);
}

fn cutters(kit: &mut Kit) {
    let half = [
        [-4., 6., 5.],
        [-22., 10., 5.],
        [-50., 17., 5.],
        [-80., 15., 5.],
        [-92., 12., 5.],
    ];
    let jaw = [[-6., 0.], [26., 0.], [26., 1.6], [10., 10.], [-6., 11.]];
    let jaw = C::from_simple_polygon(&jaw);
    for (side, up) in [(1, 1.), (2, -1.)] {
        let way = half.map(|[x, y, r]| [x, y * up, r]);
        kit.put(format!("Cutters/Grip {side}"), stroke(&way[1..], 5.));
        let jaw = if up > 0. {
            jaw.clone()
        } else {
            jaw.mirror(0., 1.)
        };
        let neck = [way[0], way[1]].map(|[x, y, _]| [x, y, 3.5]);
        let q = &prism(&jaw, -3.5, 3.5) + &stroke(&neck, 3.5);
        kit.put(format!("Cutters/Jaw {side}"), q);
    }
    kit.put("Cutters/Pivot", M::cylinder(9., 6., 6., 48, true));
}

fn knife(kit: &mut Kit) {
    let body = prism(&rect(104., 17., 0., 0., 5.), -4., 4.);
    kit.put("Knife/Handle", &body - &block(-36., 40., -2.2, 2.2, 3., 5.));
    kit.put("Knife/Slider", block(8., 24., -3.6, 3.6, 3.2, 6.6));
    let blade = [[51., -5.], [92., -5.], [83., 5.], [51., 5.]];
    let blade = prism(&C::from_simple_polygon(&blade), -0.5, 0.5);
    let cuts = [58., 67., 76.].map(|x| {
        block(-0.2, 0.2, -9., 9., 0.35, 1.)
            .rotate(0., 0., 42.)
            .translate(x, 0., 0.)
    });
    kit.put("Knife/Blade", &blade - &union(&cuts));
}

fn tweezers(kit: &mut Kit) {
    let way = [
        [-60., 0.8, 4.5],
        [-46., 1.6, 4.5],
        [-10., 7., 4.5],
        [18., 6.5, 3.6],
        [52., 1.3, 1.],
    ];
    for (side, up) in [(1, 1.), (2, -1.)] {
        let slabs = way.map(|[x, y, h]| block(x - 0.1, x + 0.1, y * up - 0.7, y * up + 0.7, -h, h));
        let hulls: Vec<_> = slabs.windows(2).map(M::batch_hull).collect();
        kit.put(format!("Tweezers/{side}"), union(&hulls));
    }
}

fn ruler(kit: &mut Kit) {
    kit.put("Ruler/Body", block(0., 104., 0., 24., 0., 2.));
    let mark = |i: i32| {
        let (x, long) = (2. + 5. * i as f64, if i % 2 == 0 { 11. } else { 6. });
        block(x - 0.25, x + 0.25, 24. - long, 24., 2., 2.1)
    };
    kit.put("Ruler/Marks", union(&(0..21).map(mark).collect::<Vec<_>>()));
}

fn meter(kit: &mut Kit) {
    let body = &prism(&rect(70., 112., 0., 0., 8.), 0., 18.)
        + &prism(&rect(64., 106., 0., 0., 6.), 18., 22.);
    kit.put("Meter/Body", body.hull());
    kit.put("Meter/Display", block(-26., 26., 22., 46., 22., 22.4));
    let dial = M::cylinder(5., 17., 16., 64, false).translate(0., -4., 22.);
    kit.put("Meter/Dial", &dial - &block(-1., 1., 0., 14., 26., 28.));
    for (i, x) in [-20., 0., 20.].into_iter().enumerate() {
        kit.put(
            format!("Meter/Socket {i}"),
            ring(5., 3., 0., 1.).translate(x, -40., 22.),
        );
    }
    let grip = lathe(&[
        [0., 3.],
        [4., 4.2],
        [44., 4.2],
        [47., 6.],
        [50., 4.],
        [58., 2.4],
    ]);
    let probe = &grip + &lathe(&[[58., 1.], [78., 0.8], [82., 0.2]]);
    for (i, (x, end)) in [(0., 62.), (20., 82.)].into_iter().enumerate() {
        kit.put(
            format!("Meter/Plug {i}"),
            cylinder(14., 8., 32).translate(x, -40., 22.),
        );
        let way = [
            [x, -40., 36.],
            [x + 4., -46., 44.],
            [x + 22., -58., 24.],
            [end - 6., -62., 6.],
            [end, -44., 4.],
        ];
        kit.cord(format!("Meter/Lead {i}"), &way, 3.);
        kit.put(
            format!("Meter/Probe {i}"),
            probe.rotate(0., 0., 90.).translate(end, -44., 4.),
        );
    }
}

fn driver(kit: &mut Kit) {
    let handle = lathe(&[
        [0., 6.],
        [3., 9.],
        [44., 9.],
        [52., 6.5],
        [58., 7.5],
        [62., 5.],
    ]);
    let grooves = [0f64, 60., 120., 180., 240., 300.].map(|a| {
        let (s, c) = a.to_radians().sin_cos();
        cylinder(44., 4.8, 24)
            .rotate(0., 90., 0.)
            .translate(-1., 10.2 * c, 10.2 * s)
    });
    kit.put("Driver/Handle", &handle - &union(&grooves));
    let tip = lathe(&[[62., 2.6], [122., 2.6], [130., 0.8]]);
    let corners =
        [0., 90., 180., 270.].map(|a| block(121., 133., 0.55, 5., 0.55, 5.).rotate(a, 0., 0.));
    kit.put("Driver/Blade", &tip - &union(&corners));
}

fn tape(kit: &mut Kit) {
    kit.put("Tape/Roll", ring(30., 21., 0., 14.));
    kit.put("Tape/Core", ring(21., 18.5, 0., 14.));
    let way = curve(&[
        [0., -30.3, 0.],
        [16., -31., 0.],
        [32., -35., 0.],
        [46., -32., 0.],
    ]);
    let at = |z: f64| way.iter().map(move |p| [p.x, p.y, z]);
    let n = way.len() as u32;
    let mut faces: Vec<_> = (0..n - 1).map(|i| [i, i + 1, i + 1 + n]).collect();
    faces.extend((0..n - 1).map(|i| [i, i + 1 + n, i + n]));
    let mesh = Mesh {
        points: at(0.01).chain(at(13.99)).collect(),
        faces,
    };
    kit.0.insert("Tape/End".into(), mesh);
}

/// Grip and metal of a plug that points along x, its cable at 0.
fn plug(wide: bool) -> [M; 2] {
    let slab = |w, d, r, z, top| prism(&rect(w, d, 0., 0., r), z, top);
    let (grip, metal) = if wide {
        let shell = &slab(4.5, 12., 0., 24., 37.) - &slab(3.7, 11.2, 0., 26., 38.);
        (
            slab(8., 15.5, 2., 0., 24.),
            &shell + &block(-1.6, 0., -5.4, 5.4, 25., 36.6),
        )
    } else {
        let grip = &slab(6., 10., 2., 0., 20.) + &slab(5., 9., 2., 0., 21.);
        (
            grip.hull(),
            &slab(2.6, 8.4, 1.29, 21., 28.) - &slab(1.8, 7.6, 0.89, 23., 29.),
        )
    };
    let neck = M::cylinder(7., 2.2, 3., 32, false).translate(0., 0., -6.);
    [&grip + &neck, metal].map(|q| q.rotate(0., 90., 0.))
}

fn cables(kit: &mut Kit) {
    let way = [
        [26., 0., 0.],
        [12., 0., 0.],
        [-14., 2., 0.],
        [-32., 18., 0.],
        [-14., 34., 0.],
        [10., 22., 1.],
        [-6., 6., 4.],
        [-34., 0., 4.],
        [-52., 14., 1.],
        [-44., 36., 0.],
        [-14., 42., 0.],
        [12., 40., 0.],
        [26., 40., 0.],
    ];
    for (name, wide) in [("Cable A-C", true), ("Cable C-C", false)] {
        kit.cord(format!("{name}/Cable"), &way, 3.4);
        for (end, wide, y) in [("C", false, 0.), ("Other", wide, 40.)] {
            for (part, q) in ["Grip", "Metal"].into_iter().zip(plug(wide)) {
                kit.put(format!("{name}/{end}/{part}"), q.translate(30., y, 0.));
            }
        }
    }
}

fn epoxy(kit: &mut Kit) {
    let flat = block(-1., 0., -13., 13., -0.6, 0.6).translate(-40., 0., 0.);
    let tube = (&flat + &lathe(&[[14., 9.5], [15., 9.5]])).hull();
    let tube = &tube + &lathe(&[[15., 9.5], [18., 5.], [22., 5.]]);
    let fold = block(-46., -40., -13., 13., -1.4, 1.4);
    let cap = lathe(&[[22., 6.], [34., 5.]]);
    for (i, y) in [-15., 15.].into_iter().enumerate() {
        for (name, q) in [("Tube", &tube), ("Fold", &fold), ("Cap", &cap)] {
            kit.put(format!("Epoxy/{name} {i}"), q.translate(0., y, 0.));
        }
    }
}

fn nut(kit: &mut Kit) {
    let chamfer = [[-6.5, 14.4], [-4.7, 18.5], [4.7, 18.5], [6.5, 14.4]];
    let chamfer = turned(&chamfer, 96).rotate(0., 90., 0.);
    let six = &M::cylinder(13., 18.5, 18.5, 6, true) ^ &chamfer;
    kit.put("Nut", &six - &M::cylinder(20., 7.4, 7.4, 64, true));
}

fn sticks(kit: &mut Kit) {
    let stick = turned(&[[-33., 0.1], [-25., 1.1], [25., 1.1], [33., 0.1]], 20);
    for (i, (y, a)) in [(0., 4.), (7., -3.), (13., 2.)].into_iter().enumerate() {
        kit.put(
            format!("Toothpick/{i}"),
            stick.rotate(0., 0., a).translate(0., y, 0.),
        );
    }
}

fn pencil(kit: &mut Kit) {
    let cone = lathe(&[[-1., 4.6], [74., 4.6], [96., 0.1]]);
    let rod = cylinder(96., 8.4, 6).rotate(0., 90., 0.);
    let tip = block(91., 99., -5., 5., -5., 5.);
    let [wood, lead] = [&(&rod ^ &cone) - &tip, &(&rod ^ &cone) ^ &tip];
    kit.put("Pencil/Wood", wood);
    kit.put("Pencil/Lead", lead);
    kit.put("Pencil/Band", lathe(&[[-10., 4.3], [0., 4.3]]));
    kit.put(
        "Pencil/Rubber",
        lathe(&[[-19., 3.2], [-17., 4.], [-10., 4.]]),
    );
}

fn pen(kit: &mut Kit) {
    let barrel = [[-58., 4.], [-56., 5.], [14., 5.], [18., 3.6], [22., 3.6]];
    kit.put("Pen/Barrel", lathe(&barrel));
    kit.put("Pen/Tip", lathe(&[[22., 1.6], [28., 1.2]]));
    let cap = lathe(&[[36., 5.6], [62., 5.6], [64., 4.8]]);
    kit.put("Pen/Cap", &cap + &block(36., 58., -1.2, 1.2, 5., 7.));
}

fn grease(kit: &mut Kit) {
    kit.put("Grease/Pot", M::cylinder(15., 21., 22., 96, false));
    let notches = (0..30).map(|i| {
        let (s, c) = (12. * i as f64).to_radians().sin_cos();
        cylinder(12., 2., 12).translate(24.4 * c, 24.4 * s, 14.)
    });
    let lid = cylinder(10., 48., 96).translate(0., 0., 15.);
    kit.put("Grease/Lid", &lid - &union(&notches.collect::<Vec<_>>()));
}

/// Diodes and resistors: length and width of the body, places of the bands from its left end.
fn axial(kit: &mut Kit) {
    let along =
        |x: f64, end: f64, d, sides| between(dvec3(x, 0., 0.), dvec3(end, 0., 0.), d, sides);
    for (name, size, d, bands) in [
        ("1N4148", 3.9, 1.95, &[0.35][..]),
        ("BAT85S", 4.1, 2.0, &[0.5]),
        ("330", 6.3, 2.3, &[0.6, 1.5, 2.4, 3.3, 4.9]),
        ("10k", 3.7, 2.1, &[0.4, 0.95, 1.5, 2.05, 2.7]),
    ] {
        let half = size / 2.;
        kit.put(format!("{name}/Body"), along(-half, half, d, 32));
        let bands = bands
            .iter()
            .map(|v| along(v - half, v - half + 0.45, d + 0.06, 32));
        kit.put(format!("{name}/Bands"), union(&bands.collect::<Vec<_>>()));
        let leads = [-1., 1.].map(|s| along(s * half, s * 9., 0.5, 20));
        kit.put(format!("{name}/Leads"), union(&leads));
    }
}

/// Capacitors and the transistor.
fn radial(kit: &mut Kit) {
    // Straight leads along x, each from [x, y, z] to another x.
    let leads = |ends: &[([f64; 3], f64)]| {
        let lead = |&([x, y, z], end): &([f64; 3], f64)| {
            between(dvec3(x, y, z), dvec3(end, y, z), 0.5, 20)
        };
        union(&ends.iter().map(lead).collect::<Vec<_>>())
    };
    let body = can(DVec3::ZERO, -DVec3::X, 5.2, 11.2);
    let stripe = &can(DVec3::ZERO, -DVec3::X, 5.26, 11.2) - &body;
    kit.put("Can/Body", body);
    kit.put("Can/Stripe", &stripe ^ &block(-10.6, -2., 0.9, 4., 2.6, 6.));
    kit.put(
        "Can/Leads",
        leads(&[([-0.3, -1., 2.6], 9.), ([-0.3, 1., 2.6], 7.)]),
    );
    kit.put("Pillow/Body", pillow());
    kit.put(
        "Pillow/Leads",
        leads(&[-2.5, 2.5].map(|y| ([1., y, 0.], 10.))),
    );
    kit.put("Lens/Body", M::sphere(1., 64).scale(2.75, 2.75, 1.25));
    kit.put(
        "Lens/Leads",
        leads(&[-1.27, 1.27].map(|y| ([1., y, 0.], 10.))),
    );
    // Lying, with its top at -x.
    let lying = [0., 1., 0., 0., 0., -1., -1., 0., 0., 0., 0., 0.];
    kit.put("TO-92/Body", to92().transform(&lying));
    kit.put(
        "TO-92/Leads",
        leads(&[-1.27, 0., 1.27].map(|y| ([-0.5, y, 0.], 9.))),
    );
}

pub fn parts() -> Meshes {
    let mut kit = Kit(Meshes::new());
    for tool in [
        iron, reel, coil, cutters, knife, tweezers, ruler, meter, driver, tape, cables, epoxy, nut,
        sticks, pencil, pen, grease, axial, radial,
    ] {
        tool(&mut kit)
    }
    kit.0
}
