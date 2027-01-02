//! Parts for the two guides and the website viewer, in the same frames as the Air.
use crate::{
    board::electronics,
    button,
    case::{self, Half},
    places::*,
    plan,
    se::BUTTON,
};
use anyhow::Result;
use cad::{glb::Mesh, *};
use keyboard::{
    U, cyl,
    guide::{Guide, Kit, unit::Layout},
    web::{
        Scene, Stand,
        model::{STEEL, pieces, tilted},
    },
};

const RIGHT: f64 = 7.25 * U + 5.;
const TAG: [&str; 3] = ["L", "R", "S"];

fn layout(r: usize, h: &Half) -> Layout<'_> {
    Layout {
        tag: TAG[r],
        case: &h.case,
        deck: &h.deck,
        base: &h.base,
        keys: real(r).collect(),
        both: r == SOLID,
        lift: |_| 0.,
        dot: |_| None,
    }
}

/// Socket and contacts in the local frame of the switch.
fn socket() -> [M; 2] {
    let [a, b, c, d] = plan::socket(&keyboard::keys::Key::default());
    let slab = |[x, u, y, v]: plan::Rect, z, h| block(x, u, y, v, z, h);
    let mut body = vec![slab(a, -3.40, -THICK), slab(b, -3.40, -THICK)];
    body.extend(
        plan::PINS.map(|[x, y]| &cyl(x, y, 1.45, -1.7, -0.25) - &cyl(x, y, 0.55, -3.5, 0.)),
    );
    let tab =
        |[x, u, y, v]: plan::Rect| slab([x + 0.35, u - 0.35, y + 0.25, v - 0.25], -2., -THICK);
    [union(&body).light(0.08), union(&[tab(c), tab(d)])]
}

fn board(r: usize) -> Vec<(&'static str, M)> {
    let opening =
        |w, h, a, b, radius| port(USB[r], PORT_Z, w, h, MOUTH[r] + a, MOUTH[r] + b, radius);
    let mut pads = vec![];
    let mut parts = vec![];
    for k in real(r) {
        let [x, y, turn] = plan::diode(r, k);
        parts.push(
            block(-0.9, 0.9, -0.65, 0.65, -THICK - 1.1, -THICK)
                .rotate(0., 0., turn)
                .translate(x, y, 0.),
        );
        for &[a, b, c, d] in &plan::socket(k)[2..] {
            pads.push(block(a, b, c, d, -THICK - 0.04, -THICK));
        }
    }
    let mut press = vec![];
    for p in electronics(r) {
        let ([x, y], [w, d, h]) = (p.at, p.body);
        if p.id == BUTTON {
            press.extend(
                ["Button", "Stem"]
                    .into_iter()
                    .zip(button::solids(&p, -THICK)),
            );
        } else if !p.id.starts_with('J') && h > 0. {
            parts.push(block(
                x - w / 2.,
                x + w / 2.,
                y - d / 2.,
                y + d / 2.,
                -THICK - h,
                -THICK,
            ));
        }
        for q in p.pads.into_iter().filter(|q| q.drill.is_none()) {
            let (u, v) = (x + q.at[0], y + q.at[1]);
            let [a, b] = q.size.map(|n| n / 2.);
            pads.push(block(u - a, u + a, v - b, v + b, -THICK - 0.04, -THICK));
        }
    }
    let mut all = vec![
        ("Board", plan::board(r).light(0.06)),
        ("Pads", union(&pads)),
        ("USB", &plan::shell(r) - &opening(8.48, 2.72, -5., 1., 1.28)),
        ("Tongue", opening(6.55, 0.68, -5., -0.65, 0.32)),
        ("Components", union(&parts)),
    ];
    all.extend(press);
    if r != SOLID {
        all.push(("Jack", plan::link(r)));
    }
    all
}

pub fn guide(sides: &[usize]) -> Result<()> {
    let kit = Kit::new(&root(0).join("../keyboard/key-names.json"))?;
    let mut g = Guide::new(case(sides[0]).frame, |name| {
        if name.starts_with("R/") { RIGHT } else { 0. }
    });
    for &r in sides {
        let (h, s) = (case::half(r), TAG[r]);
        let unit = layout(r, &h);
        let mut nylon = h.base.volume() + h.deck.volume();
        for k in &unit.keys {
            nylon += keycaps::cap(&k.cap, k.turned)?.volume();
        }
        // PA12 and FR4 in g/mm³, 1.4 g per switch and 18 g for all sockets, stabilisers and electronics.
        let grams = nylon * 0.00095
            + h.parts["board"].volume() * 0.00185
            + unit.keys.len() as f64 * (1.4 + 18. / 62.)
            + SCREWS[r].len() as f64 * 0.26;
        println!("{s}: {grams:.2} g, {nylon:.0} mm³ nylon");
        g.key(format!("{s}/Deck"), &h.deck);
        g.key(format!("{s}/Base"), &h.base);
        let socket = socket();
        keyboard::guide::desk::gaps(&mut g, s, [0.725, h.case.width - 0.725]);
        let [x, y] = ring(r);
        if r == 1 {
            // The right half tilts 20° around the centre of the ring.
            let (sin, cos) = 20_f64.to_radians().sin_cos();
            let dx = -19. * sin;
            let head = &cyl(0., 0., 29., -6.50, -0.51) + &cyl(0., 0., 6., -14., -6.);
            let foot = &cyl(dx, 0., 6., -52., -22.) + &cyl(dx, 0., 42., -57., -52.);
            for (name, shape) in [
                ("Head", head.rotate(0., 20., 0.)),
                ("Ball", M::sphere(9., 64).translate(dx, 0., -19. * cos)),
                ("Foot", foot),
            ] {
                g.floor(format!("R/Use/Stand/{name}"), &shape.translate(x, y, 0.));
            }
        }
        if r != SOLID {
            g.floor(
                format!("{s}/Ring"),
                &(&cyl(x, y, 28., -0.48, 0.) - &cyl(x, y, 23., -1., 1.)),
            );
        }
        for k in &unit.keys {
            for (i, &[a, b, c, d]) in plan::socket(k)[2..].iter().enumerate() {
                let tag = format!("{} {i}", k.id);
                g.key(
                    format!("{s}/fine/Pad {tag}"),
                    &block(a, b, c, d, -THICK - 0.04, -THICK),
                );
                g.key(
                    format!("{s}/Joint/{tag}"),
                    &block(
                        a + 0.13,
                        b - 0.13,
                        c + 0.13,
                        d - 0.13,
                        -THICK - 0.60,
                        -THICK,
                    ),
                );
            }
            unit.key(&mut g, k, None, &kit)?;
            for (name, part) in ["Body", "Tabs"].into_iter().zip(&socket) {
                g.key(
                    format!("{s}/Socket/{}/{name}", k.id),
                    &part
                        .rotate(0., 0., k.turn.into())
                        .translate(k.stem[0], k.stem[1], 0.),
                );
            }
        }
        for (name, q) in board(r) {
            g.key(format!("{s}/PCB/{name}"), &q);
        }
        for (i, &at) in SCREWS[r].iter().enumerate() {
            let [screw, nut] = case::bolt(at);
            g.key(format!("{s}/Screw/{i}"), &screw);
            g.key(format!("{s}/Case nut/{i}"), &nut);
        }
    }
    let (main, left) = if sides[0] == SOLID {
        (SOLID, 0.)
    } else {
        (1, RIGHT)
    };
    let usb = g
        .frame
        .level([left + USB[main], MOUTH[main], PORT_Z].into());
    keyboard::guide::desk::computer(&mut g, usb);
    if sides[0] != SOLID {
        link(&mut g);
    }
    g.write(product(sides[0]))
}

/// The cable between the halves with its two plugs.
fn link(g: &mut Guide) {
    let ends = [LINK[0], RIGHT + LINK[1]];
    for (i, &x) in ends.iter().enumerate() {
        let along =
            |r: [f64; 2], from: f64, to: f64| case::along(x, LINK_Z, r, RIM + from, RIM + to);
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
    let plug = |x, y| g.frame.level([x, RIM + y, LINK_Z].into());
    let desk = |x, y| [x, y, 1.75 - g.frame.pocket].into();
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
    let cable = cad::leaded::skin(&keyboard::guide::wires::rounded(&way, 13.), 3.4, 16);
    g.floor("Link/Cable", cable);
}

pub fn write(sides: &[usize]) -> Result<()> {
    let left = -(16. * U - 2.10 + 6.) / 2. - 0.525;
    let stand = |r: usize| Stand {
        from: [0., RIGHT, 0.][r],
        to: [left, left + 7.25 * U - 1.05 + 6., -WIDTH[SOLID] * U / 2.][r],
        board: ("PCB", false),
        shift: [0.; 2],
    };
    let halves: Vec<_> = sides.iter().map(|&r| case::half(r)).collect();
    let units: Vec<_> = sides
        .iter()
        .zip(&halves)
        .map(|(&r, h)| layout(r, h))
        .collect();
    let product = product(sides[0]);
    let mut scene = Scene::new(product, &units[0], stand(sides[0]))?;
    for (&r, unit) in sides.iter().zip(&units) {
        let s = TAG[r];
        scene.layout(unit, stand(r), &Default::default())?;
        scene.model.shape("socket", || {
            let [body, tabs] = socket();
            pieces([("Socket plastic", body), ("Gold flash", tabs)])
        });
        for key in &unit.keys {
            scene.model.put(
                keyboard::web::model::part("Socket", format!("socket-{}", key.id)),
                "socket",
                tilted([key.stem[0], key.stem[1], 0.], key.turn.into()),
                &[],
            );
        }
        let q = |name| scene.source(&format!("{s}/PCB/{name}"));
        let black: Vec<_> = ["Jack", "Tongue", "Components"]
            .into_iter()
            .filter(|&name| r != SOLID || name != "Jack")
            .map(q)
            .collect();
        let parts = vec![
            ("Green resist", q("Board")),
            ("Solder finish", q("Pads")),
            ("Package", Mesh::joined(black)),
            (
                "Connector shield",
                Mesh::joined(vec![q("USB"), q("Button")]),
            ),
            ("Gold flash", q("Stem")),
        ];
        let id = format!("board-{s}");
        scene.model.add(
            "Board",
            id.clone(),
            &id,
            keyboard::web::level([0.; 3], 0.),
            parts,
        );
        if r != 0 {
            scene.model.port("usb", [USB[r], MOUTH[r], PORT_Z]);
        }
        if r != SOLID {
            scene.model.port("halves", [LINK[r], RIM, LINK_Z]);
        }
        for (i, &[x, y, turn]) in SCREWS[r].iter().enumerate() {
            let [screw, nut] = case::bolt([x, y, 0.]);
            for (name, part) in [("Screw", screw), ("Nut", nut)] {
                let id = format!("{}-{s}{i}", name.to_lowercase());
                let z = part.bounding_box().unwrap().min()[2];
                scene.model.add(
                    name,
                    id,
                    name,
                    tilted([x, y, z], turn),
                    pieces([(STEEL, part.translate(-x, -y, -z).simplify(0.025))]),
                );
            }
        }
    }
    scene.model.write(product)
}
