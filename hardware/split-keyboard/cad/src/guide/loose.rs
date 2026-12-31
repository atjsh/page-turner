//! Parts beside the keyboard: the lists at the start, one socket for each diode shape, and what the user guide shows
//! around the finished keyboard.
use super::{
    Diode, Guide, Kit, RIGHT, blob, controller, diode, on_floor, placed, socket, wires::*,
};
use crate::case::*;
use anyhow::{Context, Result};
use cad::{
    glb::Mesh,
    leaded::{between, skin, tapered, tube},
    stabiliser::BEHIND,
    *,
};
use glam::{DVec2, DVec3, dvec2, dvec3};
use keyboard::{
    board::{PCB, top},
    fasteners::screw,
    keys::Key,
};

fn key(id: &str) -> Result<&'static Key> {
    KEYS.iter()
        .find(|k| k.id == id)
        .with_context(|| format!("no key {id}"))
}

/// PTR060V0010 upright: a dipped disc whose skin runs down onto the leads. The middle of the disc is at 0.
pub fn fuse() -> M {
    let ball = M::sphere(1.5, 48);
    let ring: Vec<_> = linspace(0., 2. * std::f64::consts::PI, 72)
        .map(|t| ball.translate(2.2 * t.cos(), 0., 2.2 * t.sin()))
        .collect();
    let ends = [-1., 1.].map(|s| {
        (&M::sphere(1.35, 48).translate(s * 2.1, 0., -1.2)
            + &M::sphere(0.5, 48).translate(s * 2.5, 0., -8.5))
            .hull()
    });
    &M::batch_hull(&ring) + &union(&ends)
}

/// One socket for each of the three shapes, as on the deck: 1 = A, 2 = Space, 3 = Esc of the left half. Then the
/// first one again, with a wire whose insulation is pushed aside at the diode.
pub fn bare(g: &mut Guide, diodes: &[Diode]) -> Result<()> {
    for (shape, id) in [("1", "L21"), ("2", "L44"), ("3", "L00")] {
        let (d, k) = (super::of(diodes, id)?, key(id)?);
        // Turned back to one position, with the diode at the front. A socket looks the same after half a turn.
        let back = |x: f64, y: f64| DVec2::from(keyboard::rot([x, y], 360 - k.turn));
        let [x, y] = k.stem;
        let mut tab = back(d.tab_x - x, d.tab_y - y);
        let mut at = back(d.x - x, d.y - y);
        let mut way = back(d.way_x, d.way_y);
        if tab.y > 2.5 {
            let middle = dvec2(-9.7, 5.);
            (tab, at, way) = (middle - tab, middle - at, -way);
        }
        let end = socket(g, &format!("Bare/{shape}"), 0, tab, DVec3::ZERO);
        let at = at.extend(d.z - lift(k));
        diode(g, &format!("Bare/{shape}/Diode"), at, way, end, 5.);
        g.key(format!("Bare/{shape}/Tab joint"), &blob(end, 1.3));
    }

    for (name, mut mesh) in g.parts.clone() {
        if let Some(rest) = name.strip_prefix("Bare/1/") {
            mesh.shift([-90., 0., 0.]);
            g.insert(format!("Bare/4/{rest}"), mesh);
        }
    }
    g.parts.shift_remove("Bare/4/Diode/Ring lead");
    // Of the cut lead on the side of the ring, for the first shape.
    let end = dvec3(1.3, -4.08, -3.0);
    g.key(
        "Bare/4/Diode/Cut lead",
        &between(end - dvec3(1.5, 0., 0.), end, 0.5, 20),
    );
    let way = [
        (-9., 1.2),
        (-5., 0.4),
        (-0.75, 0.),
        (0.75, 0.),
        (5., 0.4),
        (9., 1.2),
    ]
    .map(|(v, w)| end + dvec3(-0.35, v, w - 0.42));
    for (name, some) in [("1", &way[..3]), ("2", &way[3..])] {
        g.key(
            format!("Bare/4/Insulation/{name}"),
            tube(&smooth(some), 0.62),
        );
    }
    g.key("Bare/4/Copper", &between(way[2], way[3], 0.3, 20));
    let [x, y, z] = (end + dvec3(-0.25, 0., -0.25)).to_array();
    let joint = M::sphere(0.4, 24).scale(1.2, 0.9, 1.).translate(x, y, z);
    g.key("Bare/4/Joint", &joint);
    Ok(())
}

/// Lowest and highest corner of all parts whose names start with `old`, turned by `way`.
fn bounds(g: &Guide, old: &str, way: DVec3) -> (DVec3, DVec3) {
    let points = g
        .parts
        .iter()
        .filter(|(n, _)| n.starts_with(old))
        .flat_map(|(_, mesh)| &mesh.points)
        .map(|&p| DVec3::from(p) * way);
    let (low, high) = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    points.fold((low, high), |(low, high), p| (low.min(p), high.max(p)))
}

const AS_IS: DVec3 = DVec3::ONE;
/// Upside down.
const OVER: DVec3 = dvec3(1., -1., -1.);

/// Copies the parts whose names start with `old` to Loose/. Their middle comes to x and y, on the desk.
fn copy(g: &mut Guide, old: &str, new: &str, x: f64, y: f64, way: DVec3) {
    let (low, high) = bounds(g, old, way);
    let by = dvec3(x, y, 0.) - ((low + high) / 2.).with_z(low.z);
    for (name, mut mesh) in g.parts.clone() {
        if let Some(rest) = name.strip_prefix(old) {
            for p in &mut mesh.points {
                *p = (DVec3::from(*p) * way + by).to_array();
            }
            g.floor(format!("Loose/{new}{rest}"), mesh);
        }
    }
}

/// How far the first point of a part lies from that of another.
fn shift_of(g: &Guide, new: &str, old: &str) -> DVec3 {
    DVec3::from(g.parts[new].points[0]) - DVec3::from(g.parts[old].points[0])
}

/// The parts for the lists at the start.
pub fn loose(g: &mut Guide, kit: &Kit) -> Result<()> {
    controller(g, "Loose/XIAO", &kit.xiao, dvec3(0., 10.5, 1.25), false);
    g.floor("Loose/F1/Body", &fuse());
    let leads = [-2.5, 2.5].map(|x| keyboard::cyl(x, 0., 0.25, -16.6, -8.8));
    g.floor("Loose/F1/Leads", &union(&leads));
    // The screw with its thread, on its head.
    let turn = &M::cylinder(0.175, 0.62, 0.8, 32, false)
        + &M::cylinder(0.175, 0.8, 0.62, 32, false).translate(0., 0., 0.175);
    let thread: Vec<_> = (0..14)
        .map(|i| turn.translate(0., 0., 0.05 + 0.35 * i as f64))
        .collect();
    let head = &screw(0., 0., 0.) ^ &block(-3., 3., -3., 3., -3., 0.05);
    g.floor("Loose/Screw", &(&head + &union(&thread)));
    controller(
        g,
        "Loose/XIAO Plus",
        &kit.xiao,
        dvec3(34., 10.5, 1.25),
        true,
    );
    copy(g, "Outlet/", "4396/", 66., 0., AS_IS);
    g.parts.retain(|n, _| !n.starts_with("Loose/4396/Joint"));
    copy(g, "Port/Board", "board/Board", 40., -26., AS_IS);
    let by = shift_of(g, "Loose/board/Board", "Port/Board").to_array();
    for (name, mut mesh) in g.parts.clone() {
        if let Some(rest) = name.strip_prefix("Port/fine/") {
            mesh.shift(by);
            g.insert(format!("Loose/board/fine/{rest}"), mesh);
        }
    }
    copy(g, "R/Switch/J/", "Switch/", 0., -48., AS_IS);
    copy(g, "R/Socket/J/", "Socket/", 22., -48., AS_IS);
    copy(g, "R/Stab/Enter/", "Stabiliser/", 53., -48., AS_IS);
    copy(g, "R/Stab/Space/", "Stabiliser long/", 42., -80., AS_IS);
    // Grease where the ends of the wire go into the stems.
    let enter = rows(1).find(|k| k.name == "Enter").context("no Enter")?;
    let by = shift_of(g, "Loose/Stabiliser/Wire", "R/Stab/Enter/Wire");
    let side = if enter.wire_rear() { 3.5 } else { -3.5 };
    for (i, x) in enter.stabiliser.into_iter().flatten().enumerate() {
        let entry = on_floor(dvec3(x, enter.stem[1] + side, 3.0));
        let at = entry + by + dvec3(RIGHT + 240., 0., 0.);
        g.floor(format!("Loose/Grease/{}", i + 1), &blob(at, 1.6));
    }
    copy(g, "R/Holder/2/", "Holder/", 88., -48., OVER);
    let f = &PCB.parts["SW1"];
    for (name, mesh) in &kit.power {
        let mut mesh = mesh.clone();
        mesh.shift([88. - f.x, -f.y, 1.4 - top()]);
        g.floor(format!("Loose/Power switch/{name}"), mesh);
    }

    // All covers, and a small and a large keycap.
    let mut lids: Vec<_> = g
        .parts
        .keys()
        .filter(|n| n.contains("/Cover/"))
        .map(|n| {
            let (low, high) = bounds(g, n, AS_IS);
            (n.clone(), high.x - low.x)
        })
        .collect();
    lids.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (i, row) in [&lids[..2], &lids[2..5], &lids[5..]]
        .into_iter()
        .enumerate()
    {
        let mut x = 0.;
        for (name, wide) in row {
            let id = name.rsplit('/').next().unwrap();
            copy(
                g,
                name,
                &format!("Covers/{id}"),
                x + wide / 2.,
                60. + 24. * i as f64,
                AS_IS,
            );
            x += wide + 6.;
        }
    }
    // Upside down, side by side.
    for (id, x) in [("L26", 0.), ("R20", 20.), ("L40", 56.), ("R44", 96.)] {
        let (cover, pair) = (format!("{}/Cover/{id}", &id[..1]), format!("Pair/{id}"));
        copy(g, &cover, &pair, x, 200., OVER);
        if let Some(mut dots) = g.parts.get(&cover.replace("Cover", "Cover dots")).cloned() {
            let from = DVec3::from(g.parts[&cover].points[0]) * OVER;
            let by = DVec3::from(g.parts[&format!("Loose/{pair}")].points[0]) - from;
            for p in &mut dots.points {
                *p = (DVec3::from(*p) * OVER + by).to_array();
            }
            g.insert(format!("Loose/Pair dots/{id}"), dots);
        }
    }
    copy(g, "R/Cap/K", "Caps/K", 0., 150., AS_IS);
    copy(g, "R/Cap/Enter", "Caps/Enter", 34., 150., AS_IS);
    clear(g, kit)
}

/// Left Shift printed on an FDM printer, upside down: the support above each spring, and a blade that pushes it out.
fn clear(g: &mut Guide, kit: &Kit) -> Result<()> {
    let row = key("L30")?;
    let k = keycaps::shape(&row.cap)?.placed(row.turned);
    let stems = k.stems.context("Shift has a stabiliser")?;
    let cap = kit.cap(row).0;
    let high = cap.bounding_box().context("no cap")?.max()[2];
    let mut solids = vec![("Cap".to_owned(), cap)];
    for x in stems {
        let s = if x > k.dx { 1. } else { -1. };
        for way in [-1., 1.] {
            let strip = block(-2.04, 2.94, 2.31, 3.39, 9.01, 9.79).scale(s, way, 1.);
            solids.push((
                format!("Strip/{}", solids.len()),
                strip.translate(x, k.dy + BEHIND, 0.),
            ));
        }
    }
    let blade = C::from_simple_polygon(&[[0., 0.], [9., 15.6], [9., 25.], [0., 25.]]);
    let blade = M::extrude(&blade, 0.4)
        .rotate(90., 0., 0.)
        .rotate(180., 0., 0.)
        .rotate(25., 0., 0.);
    let blade = blade.translate(stems[0] - 2.3, k.dy + BEHIND - 2.30, 9.4);
    solids.push(("Blade".into(), blade));
    for (name, q) in solids {
        let q = placed(&q.rotate(180., 0., 0.), dvec3(0., 250., high), 0.);
        g.floor(format!("Loose/Clear/{name}"), q);
    }
    Ok(())
}

/// Of the stand in the drawing, degrees.
const TILT: f64 = 20.;

/// A USB-C cable along the points, with a plug at the first and at the last one: the way it points.
fn cable(g: &mut Guide, name: &str, mut points: Vec<DVec3>, plugs: [f64; 2]) {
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

/// Around the finished keyboard: a computer, cables, and a magnetic stand with its ring.
pub fn stands(g: &mut Guide) {
    let frame = case(0).frame;
    let desk = -frame.pocket;
    for r in [0, 1] {
        let half = ["L", "R"][r];
        let [low, high] = g.parts[&format!("{half}/Base")].bounds();
        let x = [low[0], high[0]].map(|x| x - [0., RIGHT][r]);
        let way = [1., -1.][r];
        let [rx, ry] = RING[r];
        // Closes the gaps between the rear keycaps, or a plug behind them would show through as black dots.
        g.floor(
            format!("{half}/Use/Gaps"),
            &block(x[0] + 2., x[1] - 2., 93.2, 93.8, 10.3, 18.3),
        );
        let disc = |h: f64, r: f64, sides: i32, x: f64, z: f64| {
            M::cylinder(h, r, r, sides, false).translate(x, 0., z)
        };
        let at = |z: f64| dvec3(rx, ry, z);
        // What touches is 0.01 mm apart, more than the model is rounded. The ring lies in its place in the base.
        let ring = &disc(0.49, 28., 96, 0., 0.) - &disc(1., 23., 96, 0., -0.2);
        g.floor(format!("{half}/Use/Ring"), placed(&ring, at(desk), 0.));
        // The head touches the ring of a half that is turned round the middle of the ring.
        let head = &disc(5.99, 29., 96, 0., -6.50) + &disc(8., 6., 48, 0., -14.);
        let (s, c) = TILT.to_radians().sin_cos();
        let (x, z) = (way * s * 19., -19. * c);
        for (part, q) in [
            ("Head", head.rotate(0., -way * TILT, 0.)),
            ("Ball", M::sphere(9., 64).translate(x, 0., z)),
            (
                "Foot",
                &disc(30., 6., 48, x, -52.) + &disc(5., 42., 96, x, -57.),
            ),
        ] {
            g.floor(format!("{half}/Use/Stand/{part}"), placed(&q, at(0.), 0.));
        }
    }
    let rear = frame.rear() + 0.01;
    let outer = dvec3(RIGHT + 155.99, rear, 3.87);
    let inner = dvec3(RIGHT + 11., rear, 4.32);
    let left = dvec3(PORT, rear, 3.87);
    // The cables lie on the desk.
    let low = 1.75 + desk;
    let way = vec![
        outer,
        dvec3(outer.x, 150., low),
        dvec3(345., 150., low),
        dvec3(345., 235., low),
        dvec3(302., 235., 5.5),
    ];
    cable(g, "Use/To the computer", way, [0., -90.]);
    let way = vec![
        inner,
        dvec3(inner.x, 142., low),
        dvec3(left.x, 142., low),
        left,
    ];
    cable(g, "Use/Between the halves", way, [0., 0.]);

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

/// The base of each half behind the deck that lies face down, rear edge to rear edge with 2 mm between them.
pub fn behind(g: &mut Guide, r: usize) {
    let (half, group) = [("L", "Power"), ("R", "Port")][r];
    let mut kept = ["Base", "Knob", "XIAO/", "Joint/XIAO/"]
        .map(|n| format!("{half}/{n}"))
        .to_vec();
    kept.push(format!("{group}/"));
    if r == 1 {
        kept.push("Outlet/".into());
    }
    let left_out = ["/Stub/", "/End/", "/Wire/", "/Leads"];
    for (name, Mesh { points, faces }) in g.parts.clone() {
        if !kept.iter().any(|k| name.starts_with(k)) || left_out.iter().any(|k| name.contains(k)) {
            continue;
        }
        let turned = |[x, y, z]: [f64; 3]| [x - [0., RIGHT][r], BENCH[0] - y, BENCH[1] - z];
        let points = points.into_iter().map(turned).collect();
        let rest = name
            .strip_prefix(&format!("{half}/"))
            .unwrap_or(&name)
            .replace("Power/", "Port/");
        g.key(format!("{half}/Back/{rest}"), Mesh { points, faces });
    }
}
