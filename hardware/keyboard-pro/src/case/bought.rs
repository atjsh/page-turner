//! Board and bought parts in the case, and the printed slider of the power switch.
use super::*;
use crate::board::{
    SWITCH,
    foot::Kind,
    socket::{self, BODY, LEGS, MOUTH, SIZE, SOCKET},
};
use cad::{C, Shape as _, knob, loft, port, prism, rr, union};
use keyboard::{PORT_Z, cyl, xiao};

/// The bare board.
pub fn board(site: &Site) -> M {
    let mut edge = site.board.edge.clone();
    edge.reverse(); // anticlockwise
    let mut q = prism(&C::from_simple_polygon(&edge), LOW, BOARD);
    let holes = site.board.parts.iter().flat_map(|p| {
        let bare = p.foot.pads.iter().filter(|q| q.kind == Kind::Bare);
        bare.map(|q| (p.place([q.x, q.y]), q.w / 2.))
    });
    for ([x, y], r) in holes {
        q.cut(&cyl(x, y, r, -9., 0.));
    }
    // The joints of a USB socket fill its slots.
    for p in &site.board.parts {
        let slots = p.foot.pads.iter();
        for pad in slots.filter(|pad| matches!(pad.kind, Kind::Slot(..))) {
            let [x, x2, y, y2] = p.rect(pad.rect());
            q.cut(&block(x, x2, y, y2, -9., 0.));
        }
    }
    for &[x, x2, y, y2] in &site.board.slots {
        let ring = rr(x, x2, y, y2, [0.5; 4]);
        q.cut(&loft(&[(&ring, -5.), (&ring, 0.)]));
    }
    q
}

/// All bought parts, and the stems of the keys.
pub fn bought(site: &Site, wired: bool) -> (Parts, Vec<M>) {
    let (design, bays) = (site.design, &site.bays);
    let (mut housings, mut below, mut stems) = (vec![], vec![], vec![]);
    let (mut stands, mut arms) = (vec![], vec![]);
    for k in site.real() {
        let [x, y] = k.stem;
        let [housing, mut stem, low] = switch(k.turn).map(|q| q.translate(x, y, 0.));
        housings.push(housing);
        below.push(low);
        if let Some(at) = k.stabiliser {
            let [fixed, wire, up, arm] = stabiliser(at, y);
            stands.extend([fixed, wire]);
            arms.push(arm);
            stem.add(&up);
        }
        stems.push(stem);
    }
    let screws: Vec<_> = design
        .screws
        .iter()
        .map(|&p| fittings::screw(site, p))
        .collect();
    let bolts: Vec<_> = screws.iter().map(|s| s.bolt.clone()).collect();
    let nuts: Vec<_> = screws.iter().map(|s| s.nut.clone()).collect();
    let of = |part: fn(&Bay) -> &M| union(&bays.each_ref().map(|b| part(b).clone()));
    let mut bought: Parts = Parts::new();
    bought.extend(
        [
            ("switches", union(&housings)),
            ("sockets", union(&below)),
            ("stabilisers", union(&stands)),
            ("wire arms", union(&arms)),
            ("screws", union(&bolts)),
            ("nuts", union(&nuts)),
        ]
        .map(|(n, q)| (n.to_owned(), q)),
    );
    if wired {
        return (bought, stems);
    }
    bought.extend(xiao::xiao(&site.case, design.module.x));
    bought.extend(
        [
            ("holders", of(|b| &b.holder)),
            ("cells", of(|b| &b.coin)),
            ("door screws", of(|b| &b.screw)),
            ("door nuts", of(|b| &b.nut)),
        ]
        .map(|(n, q)| (n.to_owned(), q)),
    );
    let under = site.board.under().into_iter();
    let under = under.map(|[x, x2, y, y2, high]| block(x, x2, y, y2, LOW - high, LOW));
    bought.insert("parts".into(), union(&under.collect::<Vec<_>>()));
    let power = union(&power()).translate(design.switch, SWITCH, LOW);
    bought.insert("power switch".into(), power);
    if let Some(x) = design.outlet {
        bought.insert("outlet".into(), outlet(x));
    }
    (bought, stems)
}

/// The USB socket under the board: its body, its mouth, and the joints of its legs.
pub fn outlet(x: f64) -> M {
    let (y, rear) = (MOUTH - SIZE[2], socket::place() + socket::rear());
    let mut all = vec![
        block(
            x - SIZE[0],
            x + SIZE[0],
            MOUTH - SIZE[1],
            y,
            LOW - BODY,
            LOW,
        ),
        block(
            x - 4.,
            x + 4.,
            MOUTH - SIZE[1] - 0.8,
            MOUTH - SIZE[1] + 0.1,
            LOW - 0.5,
            LOW,
        ),
        port(x, LOW - SOCKET, 8.94, 3.2, y - 0.05, MOUTH, 1.5),
    ];
    for (a, b) in [(-1., 0.), (-1., 1.), (1., 0.), (1., 1.)] {
        let (x, y) = (x + a * LEGS[2], rear - b * LEGS[1]);
        all.push(block(
            x - 0.7,
            x + 0.7,
            y - 1.05,
            y + 1.05,
            LOW - 0.5,
            BOARD + 0.3,
        ));
    }
    union(&all)
}

/// The power switch under the board at z 0, and its lever at ON.
pub fn power() -> [M; 2] {
    [
        block(-3.35, 3.35, -0.97, 1.63, -1.4, 0.),
        block(-1.4, -0.1, 1.65, 3.13, -1.2, 0.),
    ]
}

/// The slider hangs behind the board: it takes the lever above and carries the knob below.
/// It is drawn in the floor frame with the lever at ON.
pub fn slider(frame: &Frame, switch: f64) -> M {
    let (c, s) = slope();
    let f = frame.rear();
    let y = f - 3.05;
    let x = switch - 0.75;
    let up = HEIGHT + (LOW - PLATE) * c + SWITCH * s - 7.856;
    let mut q = block(x - 5.2, x + 5.2, y + 0.15, y + 1.4, 1.9, 7.75 + up);
    q.add(&block(
        x - 2.1,
        x + 2.1,
        y - 0.75,
        y + 0.5,
        6.3 + up,
        7.70 + up,
    ));
    q.cut(&block(
        x - 0.98,
        x + 0.98,
        y - 2.,
        y + 0.7,
        6.5 + up,
        9. + up,
    ));
    q.add(&knob::knob(x, PORT_Z, y + 1.4, f + 1.20));
    frame.from_floor(&q)
}
