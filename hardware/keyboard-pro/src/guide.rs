//! Parts of the assembly and user guides, in the floor frame. The wiring views look at the
//! underside of the deck with the XIAO lying in front of its pads, port towards the front.
use crate::{
    Design,
    board::{MODULE, foot},
    case::{self, Unit},
    mx::{self, BOARD, THICK},
    web::{tag, unit},
};
use anyhow::{Result, ensure};
use cad::{M, block, leaded::tube, union};
use glam::{DVec3, dvec3};
use keyboard::{
    PORT_Z, cyl, fasteners,
    guide::{
        Guide, blob, desk, placed,
        wires::{WIRE, rounded},
    },
    web::model::Model,
};

const LOW: f64 = BOARD - THICK;
const SHORT: u8 = 40;
const LONG: u8 = 60;
type Cuts = csv::Writer<Vec<u8>>;

/// A joint at each end. Draw the way to the pad without the slack.
fn lead(
    g: &mut Guide,
    cuts: &mut Cuts,
    id: &str,
    net: &str,
    points: &[DVec3],
    cut: u8,
) -> Result<()> {
    let name = format!("{id}/Wire/{net}");
    let way = rounded(points, 1.5);
    let length: f64 = way.windows(2).map(|p| p[0].distance(p[1])).sum();
    ensure!(
        length + 3. <= f64::from(cut),
        "{name}: {length:.2} mm plus stripped ends exceeds {cut} mm"
    );
    cuts.serialize((id, net, cut))?;
    g.course(&name, &way, WIRE);
    g.wire(name, points);
    g.floor(format!("{id}/Start/{net}"), &blob(points[0], 1.05));
    g.floor(
        format!("{id}/Joint/{net}"),
        &blob(*points.last().unwrap(), 1.25),
    );
    Ok(())
}

fn bench(g: &mut Guide, name: &str, transform: impl Fn(DVec3) -> DVec3) {
    let ids: Vec<_> = g
        .parts
        .keys()
        .filter(|n| n.starts_with(name) && !n.ends_with("/Solder finish"))
        .cloned()
        .collect();
    for id in ids {
        let mut mesh = g.parts[&id].clone();
        for p in &mut mesh.points {
            *p = transform((*p).into()).to_array();
        }
        g.insert(format!("Bench/{id}"), mesh);
    }
}

fn wires(g: &mut Guide, cuts: &mut Cuts, u: &Unit) -> Result<()> {
    let d = u.site.design;
    let (s, frame, m) = (tag(d), g.frame, &d.module);
    let pin = |name| {
        let [x, y] = foot::pin(name);
        dvec3(m.x + x, frame.rear() - 11.88 + y, 2.78)
    };
    let wires = foot::wires(m);
    // On the left the module lies beside the long outer column, in front of the two inner ones.
    let first = wires
        .iter()
        .filter(|w| s != "L" || w.2[0] > 0.)
        .map(|w| w.2[1] + MODULE)
        .fold(MODULE, f64::min);
    let shift = if s == "L" { 12. } else { 0. };
    let front = g.parts[&format!("controller-{s}/XIAO black")].bounds()[0][1];
    let turn = |p: DVec3| frame.level(dvec3(p.x + shift, first - 5. + front - p.y, LOW - 1. - p.z));
    bench(g, &format!("controller-{s}/"), turn);
    for (n, label, [x, y], _) in wires {
        let net = match label {
            "G" => "GND".into(),
            "3V" => "3V3".into(),
            "5V" => "5V".into(),
            _ => format!("D{label}"),
        };
        let p = pin(n);
        g.floor(format!("{s}/Pin/{net}"), &blob(p, 1.03));
        let a = turn(p);
        let b = frame.level(dvec3(m.x + x, MODULE + y, LOW - 0.2));
        // Leave 1.5 mm stripped at each end also while the deck is lifted off the rim.
        let lifted = b + DVec3::Z * 25.;
        ensure!(
            p.distance(lifted) + 3. <= f64::from(SHORT),
            "{s} {net}: deck lifted"
        );
        let above = frame.level(dvec3(m.x + x, MODULE + y, LOW - 3.8));
        let spread = match net.as_str() {
            "5V" => 2.,
            "GND" => 0.,
            "3V3" => -2.,
            _ => 0.,
        };
        let path = |lift: f64| {
            let out = a + dvec3(0., 1.2, -lift);
            let middle = out.lerp(above, 0.5) + dvec3(spread, 0., 0.);
            [a, out, middle, above, b]
        };
        lead(g, cuts, s, &net, &path(1.1), SHORT)?;
        // Finished leads lie against the XIAO, below the next wire at crossings.
        if s == "S" {
            let laid = rounded(&path(0.15), 1.5);
            g.floor(format!("{s}/Before/{net}"), tube(&laid, 0.2));
        }
    }
    for (i, c) in d.cells.iter().enumerate() {
        let id = format!("BT{}", i + 1);
        let pads = &u
            .site
            .board
            .parts
            .iter()
            .find(|p| p.id == id)
            .unwrap()
            .foot
            .pads;
        let holder = format!("holder-{s}{i}/");
        let back = g.parts[&format!("{holder}Brown PPA")].centre()[1];
        let place = |p: DVec3| frame.level(dvec3(p.x, p.y - back + 12., LOW - 2. - p.z));
        bench(g, &holder, place);
        for (pad, (net, tab)) in pads.iter().zip([("+", 13.2), ("G", -10.6)]) {
            let x = c.x + c.side * tab;
            let end = c.wires[0] + pad.x;
            let a = place(dvec3(x, back, 6.86));
            let b = frame.level(dvec3(end, c.wires[1], LOW - 0.2));
            let far = (x - c.x) * (end - c.x) < 0.;
            let y = if far { 22. } else { 14. };
            let high = |x, y| frame.level(dvec3(x, y, LOW - 9.));
            let way = [a, high(x, y), high(end, y), b];
            lead(
                g,
                cuts,
                &format!("{s}/{id}"),
                net,
                &way,
                if far { LONG } else { SHORT },
            )?;
        }
    }
    if let Some(x) = d.outlet {
        let part = |id| u.site.board.parts.iter().find(|p| p.id == id).unwrap();
        let usb = part("J2");
        let turn = |p: DVec3| {
            frame.level(dvec3(
                p.x,
                usb.at[1] - 8. + frame.rear() - 17. - p.y,
                LOW - p.z,
            ))
        };
        bench(g, "outlet-R/", turn);
        for (pad, net) in usb.foot.pads.iter().zip(["V", "A5", "B5", "G"]) {
            let a = turn(dvec3(x + pad.x, frame.rear() - 15.6, 5.16));
            let b = frame.level(dvec3(x + pad.x, usb.at[1], LOW - 0.2));
            lead(g, cuts, "USB", net, &[a, b], SHORT)?;
        }
        let relay = part("K1");
        let [x, y] = relay.place([-2., -1.27]);
        g.key("K1/Pin one", &cyl(x, y, 0.45, LOW - 3.1, LOW - 3.));
    }
    Ok(())
}

/// For the insertion paths keep seating faces at full precision and open the sockets and stems.
fn moving(g: &mut Guide, u: &Unit) {
    let s = tag(u.site.design);
    for (name, q) in [("base", &u.base), ("deck", &u.deck)] {
        let id = format!("{name}-{s}/White nylon");
        g.parts.shift_remove(&id);
        g.key(id, q);
    }
    let collar = block(-3.5, 3.5, -2.9, 2.9, 0., mx::HOUSING + 1.);
    let pegs = mx::pegs(0.).translate(0., 0., LOW);
    let lower = union(&[mx::lower(), mx::flange(0.), pegs.clone()]);
    let socket = &crate::web::socket_body().translate(0., 0., LOW) - &(&pegs + &mx::pins());
    let parts = [
        ("switch", "Switch stem", &lower - &collar),
        ("switch", "Gold flash", mx::pins()),
        ("switch", "Switch top", &mx::upper([0.; 2]) - &collar),
        (
            "switch",
            "Pink stem",
            mx::stem().trim_by_plane([0., 0., 1.], 4.2),
        ),
        ("socket", "Socket plastic", socket),
    ];
    for k in u.site.real() {
        let [x, y] = k.stem;
        for (kind, material, q) in &parts {
            let id = format!("{kind}-{}/{material}", k.id);
            g.parts.shift_remove(&id);
            g.key(id, placed(q, dvec3(x, y, 0.), k.turn.into()));
        }
    }
}

/// The model of a stand includes the screw head. It goes in separately, from underneath.
fn stabilisers(g: &mut Guide, u: &Unit) {
    for k in u.site.real() {
        let Some(ends) = k.stabiliser else { continue };
        let y = k.stem[1];
        if y < 15. {
            continue;
        }
        let [body, ..] = mx::stabiliser(ends, y);
        let hole = foot::stabiliser(false).pads[1].y + y;
        let heads = ends.map(|x| cyl(x, hole, 2., LOW - 2., LOW + 0.05));
        let id = format!("stabiliser-{}/Socket plastic", k.id);
        g.parts.shift_remove(&id);
        g.key(id, &(&body - &union(&heads)));
        for (i, x) in ends.into_iter().enumerate() {
            let head = fasteners::screw(x, hole, LOW).trim_by_plane([0., 0., -1.], -BOARD);
            let washer = cyl(x, hole, 1.9, LOW - 0.18, LOW);
            g.key(format!("fastener-{}/{i}", k.id), &(&head + &washer));
        }
    }
}

fn extras(g: &mut Guide, u: &Unit) {
    let d = u.site.design;
    let s = tag(d);
    for k in u
        .site
        .real()
        .filter(|k| matches!(k.name.as_str(), "Fn" | "N" | "B"))
    {
        g.key(
            format!("Name/{s}/{}", k.name),
            &cyl(k.x, k.y, 0.2, 14., 15.),
        );
    }
    for i in 0..2 {
        let [x, y, _] = g.parts[&format!("cell-{s}{i}/Nickel")].centre();
        let plus =
            &block(-2., 2., -0.28, 0.28, 2.46, 2.52) + &block(-0.28, 0.28, -2., 2., 2.46, 2.52);
        g.floor(
            format!("cell-{s}{i}/Plus"),
            placed(&plus, dvec3(x, y, 0.), 0.),
        );
    }
    if let Some([x, y]) = d.ring {
        let disc = |r, h, z| M::cylinder(h, r, r, 96, false).translate(0., 0., z);
        let ring = &disc(28., 0.49, 0.) - &disc(23., 1., -0.1);
        let at = dvec3(x, y, 0.);
        g.floor(format!("Ring-{s}"), placed(&ring, at, 0.));
        let head = &disc(29., 5.99, -6.) + &disc(6., 9., -14.);
        let head = &head + &M::sphere(9., 32).translate(0., 0., -19.);
        g.floor(format!("Stand-{s}"), placed(&head, at, 0.));
    }
}

pub fn write(designs: &[Design], product: &str, twin: &str) -> Result<()> {
    let mut cuts = csv::Writer::from_writer(Vec::new());
    cuts.write_record(["part", "wire", "mm"])?;
    let mut all = Guide::new(case::frame(), |_| 0.);
    let mut left = 0.;
    for d in designs {
        let mut g = Guide::new(case::frame(), |_| 0.);
        let mut model = Model::new(tag(d), g.frame, 0.);
        let u = case::build(d)?;
        unit(&mut model, &u, twin)?;
        model.draw(&mut g);
        moving(&mut g, &u);
        stabilisers(&mut g, &u);
        wires(&mut g, &mut cuts, &u)?;
        extras(&mut g, &u);
        if left > 0. {
            for mesh in g.parts.values_mut() {
                mesh.shift([left, 0., 0.]);
            }
            for route in g.routes.values_mut() {
                for point in &mut route.points {
                    point[0] += left;
                }
            }
        }
        let port = |x| dvec3(x, g.frame.rear() + 0.01, PORT_Z);
        if d.side != "L" {
            desk::computer(&mut all, port(left + d.module.x));
        }
        if let Some(x) = d.outlet {
            let a = port(left + x);
            let b = port(designs[0].module.x);
            desk::cable(
                &mut all,
                "Use/Between the halves",
                vec![a, dvec3(a.x, 141., 1.75), dvec3(b.x, 141., 1.75), b],
                [0., 0.],
            );
        }
        all.extend(g);
        left += d.width() + 6.;
    }
    let manual = std::path::Path::new(designs[0].root).join("manual");
    std::fs::write(manual.join("wires.csv"), cuts.into_inner()?)?;
    all.write(product)
}
