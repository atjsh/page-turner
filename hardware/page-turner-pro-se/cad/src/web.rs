//! Parts for the two guides and the website viewer, in the frame of Page Turner Air.
use crate::{
    button,
    case::{self, BEARING, KEY, LIFT, LOW, MOUTH, NUT, PORT_Z, SCREWS, TOP},
    fitted::fitted,
    parts,
    se::BUTTON,
};
use anyhow::Result;
use cad::{M, Shape as _, block, port, union};
use keyboard::{
    D, Frame,
    fasteners::{nut, screw},
    guide::Guide,
    slope,
    web::{
        Pieces, STEEL, level,
        model::{At, Model, NYLON, part, pieces},
    },
};
use keyboard_pro::{
    board::socket,
    case::frame,
    guide::open_switch,
    web::{self, SOLDER},
};
use page_turner_air_cad::{
    case::{OPENING, POST},
    cord::lanyards,
};

const PRODUCT: &str = "page-turner-pro-se";
/// The model of the keyboards has its middle at half their depth.
fn middle() -> f64 {
    D * slope().0 / 2.
}
fn at([x, y, z]: [f64; 3]) -> At {
    level([x, y + middle(), z], 0.)
}
/// From the underside of a board at z 0 to the upper side of this one.
fn above(q: M) -> M {
    q.mirror([0., 0., 1.]).translate(0., 0., TOP)
}

fn usb() -> Pieces {
    let body = |z: f64, _| {
        let end = socket::MOUTH;
        port(0., z, 8.94, 3.26, end - 7.35, end, 1.3)
    };
    let solids = web::mouth(&frame(), PORT_Z, 0., 0., body);
    pieces(solids.map(|(name, q)| (name, q.translate(0., MOUTH - socket::MOUTH, 0.))))
}

fn press() -> Pieces {
    let all = parts::all();
    let part = all.iter().find(|p| p.id == BUTTON).expect("a button");
    let [cover, stem] = button::solids(part, 0.).map(above);
    pieces([("Connector shield", cover), ("Gold flash", stem)])
}

/// The two lands for a socket, with their side and number.
fn lands() -> Vec<(String, crate::se::Pad)> {
    let of = |(word, id)| {
        let all = parts::switch(id).into_iter().filter(|q| !q.n.is_empty());
        all.enumerate()
            .map(move |(i, q)| (format!("{word} {i}"), q))
            .collect::<Vec<_>>()
    };
    [("left", "SW2"), ("right", "SW3")]
        .into_iter()
        .flat_map(of)
        .collect()
}

/// A plate over a part of a land, from one height to another.
fn plate(q: &crate::se::Pad, share: f64, from: f64, to: f64) -> M {
    let ([x, y], [w, d]) = (q.at, q.size.map(|n| n * share / 2.));
    block(x - w, x + w, y - d, y + d, from, to)
}

/// The bare land on the lower side of the board.
fn land(q: &crate::se::Pad) -> M {
    plate(q, 1., LOW - 0.03, LOW)
}

/// Solder from a land over the tab of a socket.
fn joint(q: &crate::se::Pad) -> M {
    (&plate(q, 1., LOW - 0.05, LOW) + &plate(q, 0.6, LOW - 0.65, LOW - 0.5)).hull()
}

/// The board with the small parts that the factory puts on it, and the pads for probes underneath.
fn board(lands: &M) -> Pieces {
    let mut all = vec![("Green resist", case::board().light(0.02))];
    let small = fitted(&parts::all(), 0.)
        .into_iter()
        .map(|(name, q)| (name, above(q)));
    for (name, q) in small
        .chain(fitted(&parts::probes(), LOW))
        .chain([(SOLDER, lands.clone())])
    {
        match all.iter_mut().find(|(known, _)| *known == name) {
            _ if q.is_empty() => {}
            Some((_, sum)) => *sum = &*sum + &q,
            None => all.push((name, q)),
        }
    }
    all.iter().map(|(name, q)| (*name, q.into())).collect()
}

/// `apart` keeps the port and the button as parts of their own, and leaves out what is soldered by hand.
fn model(apart: bool) -> Model {
    let still = Frame {
        depth: 0.,
        pocket: -LIFT,
    };
    let mut model = Model::new("", still, 0.);
    let prints = case::prints();
    for (name, file) in [
        ("Left keycap", "cap-left"),
        ("Right keycap", "cap-right"),
        ("Frame", "frame"),
        ("Base", "base"),
    ] {
        let q = pieces([(NYLON, prints[file].light(0.01))]);
        model.add(name, file.into(), file, at([0.; 3]), q);
    }
    model.shape("switch", web::switch);
    model.shape("socket", || {
        let mut all = web::socket();
        if !apart {
            let right = lands()
                .into_iter()
                .filter(|(name, _)| name.starts_with("right"));
            let drops: Vec<_> = right.map(|(_, q)| joint(&q)).collect();
            let drops = union(&drops).translate(-KEY, 0., -LOW);
            all.extend(pieces([(SOLDER, drops)]));
        }
        all
    });
    for (x, name, word) in [
        (-KEY, "Left switch", "left"),
        (KEY, "Right switch", "right"),
    ] {
        model.put(
            part(name, format!("switch-{word}")),
            "switch",
            at([x, 0., 0.]),
            &[],
        );
        let socket = part("Socket", format!("socket-{word}"));
        model.put(
            socket,
            "socket",
            at([x, 0., LOW]),
            &["Socket plastic", "Nickel"],
        );
    }
    for (i, [x, y]) in SCREWS.into_iter().enumerate() {
        let bolt = pieces([(STEEL, screw(0., 0., 0.).light(0.03))]);
        model.add(
            "Screw",
            format!("screw-{i}"),
            "bolt",
            at([x, y, BEARING]),
            bolt,
        );
        let nut = pieces([(STEEL, nut(3.2, 1.30).light(0.02))]);
        model.add("Nut", format!("nut-{i}"), "nut", at([x, y, NUT]), nut);
    }
    let bare: Vec<_> = lands().iter().map(|(_, q)| land(q)).collect();
    let mut all = board(&if apart { M::empty() } else { union(&bare) });
    for (name, solids) in [("usb", usb()), ("button", press())] {
        if apart {
            model.add("Port", name.into(), name, at([0.; 3]), solids);
            continue;
        }
        for (material, mesh) in solids {
            match all.iter_mut().find(|(known, _)| *known == material) {
                Some((_, sum)) => *sum = cad::glb::Mesh::joined([sum.clone(), mesh]),
                None => all.push((material, mesh)),
            }
        }
    }
    model.add("Board", "board".into(), "board", at([0.; 3]), all);
    model
}

/// The website model: var/manual/page-turner-pro-se-web.glb.
pub fn write() -> Result<()> {
    model(false).write(PRODUCT)
}

/// Parts for the drawings of both guides.
pub fn guide() -> Result<()> {
    let still = Frame {
        depth: 0.,
        pocket: -LIFT,
    };
    let mut g = Guide::new(still, |_| 0.);
    model(true).draw(&mut g);
    for mesh in g.parts.values_mut() {
        mesh.shift([0., -middle(), -LIFT]);
    }
    // For the movements the seating faces are exact, and socket and stem are open.
    let mut exact = |id: String, q: &M| {
        g.parts.insert(id, (&q.translate(0., 0., -LIFT)).into());
    };
    let prints = case::prints();
    for name in ["frame", "base"] {
        exact(format!("{name}/{NYLON}"), &prints[name]);
    }
    for (x, word) in [(-KEY, "left"), (KEY, "right")] {
        for (kind, material, q) in &open_switch() {
            exact(format!("{kind}-{word}/{material}"), &q.translate(x, 0., 0.));
        }
    }
    // The sockets are soldered by hand, each tab to its land.
    for (name, q) in lands() {
        exact(format!("solder/fine/Pad {name}"), &land(&q));
        exact(format!("solder/Joint/{name}"), &joint(&q));
    }
    g.parts.extend(lanyards(POST, OPENING[0]));
    g.write(PRODUCT)
}
