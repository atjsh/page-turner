//! Parts for the two guides and the website viewer, in the frames and with the names of the wireless Pro keyboards.
use crate::{
    board::Board,
    case::{self, JACK_Z, LOW, USB_Z, along},
    places::*,
};
use anyhow::Result;
use cad::{M, Shape as _, block, port, union};
use glam::dvec3;
use keyboard::{
    guide::{Guide, desk},
    web::{
        Pieces, level,
        model::{Model, pieces, tilted},
    },
};
use keyboard_pro::{
    board::socket,
    case::{Unit, fittings, frame},
    guide::{extras, moving, stabilisers},
    mx::THICK,
    web::{self, SOLDER, tag},
};

const PAD: f64 = 0.03;

/// The USB-C socket with its mouth where the board has it.
fn usb(r: usize) -> Pieces {
    let body = |z: f64, _| {
        let end = socket::MOUTH;
        port(0., z, 8.94, 3.26, end - 7.35, end, 1.3)
    };
    let turn = if r == 0 { -90. } else { 0. };
    let solids = web::mouth(&frame(), LOW, 0., LOW - USB_Z, body).map(|(name, q)| {
        let q = q.translate(0., -socket::MOUTH, 0.).rotate(0., 0., turn);
        (name, q.translate(USB[r], MOUTH[r], 0.))
    });
    pieces(solids)
}

/// The round jack.
fn jack(r: usize) -> Pieces {
    let x = LINK[r];
    let body = block(x - 3.35, x + 2.95, RIM - 14., RIM - 1.9, LOW - 3.7, LOW);
    let nose = along(x, 2.5, RIM - 2.8, RIM);
    pieces([(
        "Package",
        &(&body + &nose) - &along(x, 1.8, RIM - 13., RIM + 1.),
    )])
}

/// Pads of all parts on the underside and the small parts themselves.
fn fitted(b: &Board) -> Vec<(&'static str, M)> {
    let mut all = vec![];
    for p in &b.parts {
        let ([x, y], [w, d, high]) = (p.at, p.body);
        let pads = p.pads.iter().filter(|q| !q.n.is_empty()).map(|q| {
            let ([u, v], [a, b]) = (q.at, q.size.map(|n| n / 2.));
            // A leg goes through the board, and solder fills its slot.
            let top = if q.drill.is_some() { THICK + PAD } else { 0. };
            block(
                x + u - a,
                x + u + a,
                y + v - b,
                y + v + b,
                LOW - PAD,
                LOW + top,
            )
        });
        all.push((SOLDER, union(&pads.collect::<Vec<_>>())));
        if w == 0. || p.id.starts_with(['J', 'S']) {
            continue;
        }
        // Two ends of solder, unless it has terminals all round.
        let long = w.max(d);
        let [a, b] = [long / 2., w.min(d) / 2.];
        let body = block(-a, a, -b, b, -high, 0.);
        let turn = if d > w { 90. } else { 0. };
        let parts = if p.id.starts_with(['U', 'Y']) {
            vec![("Package", body)]
        } else {
            web::soldered(&p.id, &body, [-a, a, -b, b]).into()
        };
        let place = |q: M| q.rotate(0., 0., turn).translate(x, y, LOW);
        all.extend(parts.into_iter().map(|(name, q)| (name, place(q))));
    }
    all
}

/// The board with everything the factory puts on it, but the sockets of the keys. `apart` keeps the ports as parts of their own.
fn board(model: &mut Model, b: &Board, side: &str, apart: bool) -> Result<()> {
    let drawing = pcb_check::Board::read(&b.file(&format!("{side}.kicad_pcb")), [20., 120.])?;
    let mut all = web::plain(&drawing, LOW, fitted(b).into_iter());
    let s = tag(design(b.r));
    let mut ports = vec![("USB", usb(b.r))];
    if b.r != SOLID {
        ports.push(("Jack", jack(b.r)));
    }
    for (name, solids) in ports {
        if apart {
            let id = format!("{}-{s}", name.to_lowercase());
            model.add("Port", id.clone(), &id, tilted([0.; 3], 0.), solids);
            continue;
        }
        for (material, mesh) in solids {
            match all.iter_mut().find(|(known, _)| *known == material) {
                Some((_, sum)) => *sum = cad::glb::Mesh::joined([sum.clone(), mesh]),
                None => all.push((material, mesh)),
            }
        }
    }
    let id = format!("board-{s}");
    model.add("Board", id.clone(), &id, tilted([0.; 3], 0.), all);
    Ok(())
}

fn unit(model: &mut Model, b: &Board, u: &Unit, apart: bool) -> Result<()> {
    let at = || tilted([0.; 3], 0.);
    model.print("Deck", "deck", at(), u.deck.light(0.035));
    let base = u.site.case.frame.to_floor(&u.base).light(0.04);
    model.print("Base", "base", level([0.; 3], 0.), base);
    for k in u.site.real() {
        web::key(model, k)?;
    }
    for (i, &[x, y]) in SCREWS[b.r].iter().enumerate() {
        model.screw(i, [x, y, fittings::HEAD], [x, y, fittings::NUT], 0.);
    }
    board(model, b, side(b.r), apart)
}

/// The website model: var/manual/<product>-web.glb.
pub fn write(sides: &[usize]) -> Result<()> {
    let widths: Vec<_> = sides.iter().map(|&r| design(r).width()).collect();
    let lefts = web::lefts(&widths);
    let mut model = Model::new(tag(design(sides[0])), frame(), lefts[0]);
    for (&r, left) in sides.iter().zip(lefts) {
        model.next(tag(design(r)), frame(), left);
        let b = Board::new(r)?;
        unit(&mut model, &b, &case::build(&b)?.0, false)?;
        if r != 0 {
            model.port("usb", [USB[r], MOUTH[r], USB_Z]);
        }
        if r != SOLID {
            model.port("halves", [LINK[r], RIM, JACK_Z]);
        }
    }
    model.write(product(sides[0]))
}

/// Parts for the drawings of both guides.
pub fn guide(sides: &[usize]) -> Result<()> {
    let mut all = Guide::new(frame(), |_| 0.);
    let mut left = 0.;
    for &r in sides {
        let d = design(r);
        let mut g = Guide::new(frame(), |_| 0.);
        let mut model = Model::new(tag(d), g.frame, 0.);
        let b = Board::new(r)?;
        let (u, _) = case::build(&b)?;
        weigh(&b, &u)?;
        unit(&mut model, &b, &u, true)?;
        model.draw(&mut g);
        moving(&mut g, &u);
        stabilisers(&mut g, &u);
        extras(&mut g, &u);
        for p in b
            .parts
            .iter()
            .filter(|p| matches!(&p.id[..], "TP1" | "TP6"))
        {
            let ([x, y], [a, c]) = (p.at, p.pads[0].size.map(|n| n / 2.));
            let pad = block(x - a, x + a, y - c, y + c, LOW - 2. * PAD, LOW);
            g.key(format!("{}/{}", tag(d), p.id), &pad);
        }
        // Closes the gaps between the rear keycaps, or a plug behind them would show through.
        let gaps = block(2., d.width() - 2., 93.2, 93.8, 10.3, 24.);
        g.floor(format!("{}/Use/Gaps", tag(d)), &gaps);
        if r != 0 {
            let at = g.frame.level(dvec3(left + USB[r], MOUTH[r], USB_Z));
            desk::computer(&mut all, at);
        }
        if left > 0. {
            for mesh in g.parts.values_mut() {
                mesh.shift([left, 0., 0.]);
            }
        }
        all.extend(g);
        if r == 1 {
            desk::link(&mut all, [LINK[0], left + LINK[1]], [RIM, JACK_Z]);
        }
        left += d.width() + 6.;
    }
    all.write(product(sides[0]))
}

/// PA12, FR4 and steel in g/mm³, a switch of 1.8 g, and 18 g for sockets, stabilisers and electronics, 21 g of a Split.
fn weigh(b: &Board, u: &Unit) -> Result<()> {
    let keys = u.caps.len() as f64;
    let nylon: f64 =
        u.base.volume() + u.deck.volume() + u.caps.iter().map(|c| c.1.volume()).sum::<f64>();
    let steel = u.bought["screws"].volume() + u.bought["nuts"].volume();
    let small = if b.r == SOLID { 18. } else { 21. * keys / 62. };
    let grams = nylon * 0.00095 + u.board.volume() * 0.00185 + steel * 0.00785 + keys * 1.8 + small;
    println!("{}: {grams:.1} g", side(b.r));
    Ok(())
}
