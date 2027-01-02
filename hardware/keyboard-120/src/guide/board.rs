//! The fitted underside, hand pads and controller.
use super::*;
use crate::{Wireless, board::pcb};
use cad::{artwork, bought, glb::Mesh};
use keyboard::{guide::blob, web::board::flat};

pub fn parts(g: &mut Guide, u: &Unit, bought: &Meshes) -> Result<()> {
    let site = &u.site;
    let d = site.design;
    let s = tag(d);
    let path = d.file(&format!("{}.kicad_pcb", d.name));
    let drawing = cad::Board::read(&path, pcb::sheet([0.; 2]))?;
    g.key(format!("{s}/PCB"), &u.others["board"]);
    g.key(format!("{s}/Gold"), web::contacts(site));
    for (i, print) in artwork(&drawing, BOARD_LOW, "silkscreen")?
        .iter()
        .enumerate()
    {
        if !print.faces.is_empty() {
            g.key(
                format!("{s}/Letters/{i}"),
                flat(print, &print.faces, i == 0, 0.03),
            );
        }
    }
    let mut small = vec![];
    for p in &site.board.parts {
        let id = p.id.as_str();
        for pad in &p.foot.pads {
            let ([x, y], [w, h]) = (p.place(pad.at), pad.size.map(|v| v / 2.));
            let q = block(x - w, x + w, y - h, y + h, BOARD_LOW - 0.03, BOARD_LOW);
            if p.foot.hand {
                let name = format!("{id} {}", pad.n);
                g.key(format!("{s}/fine/Pad {name}"), &q);
                if let Some(w) = d.wireless().filter(|_| id == "A1") {
                    let p = dvec3(w.module + pad.at[0].signum() * 8.95, y, BOARD_LOW - 0.17);
                    g.key(format!("{s}/Joint/{name}"), &blob(p, 0.85));
                }
            } else {
                small.push(Mesh::from(&q));
            }
        }
        if let (Some([a, b, c, e]), Some((_, h))) = (p.body(), p.foot.body)
            && !matches!(id, "SW1" | "A1" | "A3")
            && !(d.wired().is_some() && id.starts_with('J'))
        {
            let q = block(a, b, c, e, BOARD_LOW - h, BOARD_LOW);
            if id == "K1" {
                let [x, y] = p.place(p.foot.pads[0].at);
                g.key(format!("{s}/K1"), &q);
                g.key(
                    format!("{s}/Pin1"),
                    &rod(x - 1.2, y, 1., BOARD_LOW - h - 0.02, BOARD_LOW - h),
                );
            } else {
                small.push(Mesh::from(&q));
            }
        }
        if id == "SW1" && d.wireless().is_some() {
            for (n, q) in ["Body", "Lever"]
                .into_iter()
                .zip(bought::slide_switch(BOARD_LOW))
            {
                g.key(
                    format!("{s}/Switch/{n}"),
                    &q.translate(p.at[0], p.at[1], 0.),
                );
            }
        }
        if id == "A3" {
            g.key(format!("{s}/Socket"), &u.others["outlet"]);
        }
    }
    g.key(format!("{s}/Fitted"), Mesh::joined(small));
    if let Some(w) = d.wired() {
        let parts = crate::board::wired::bought(w);
        let button = parts.iter().find(|p| p.id == crate::se::BUTTON);
        let solids = crate::button::solids(button.context("no BOOT button")?, BOARD_LOW);
        for (n, q) in ["Button", "Stem"].into_iter().zip(solids) {
            g.key(format!("{s}/{n}"), &q);
        }
    }
    for (name, part) in [("USB", "socket"), ("USB", "service"), ("Jack", "link")] {
        if let Some(q) = u.others.get(part) {
            g.key(format!("{s}/{name}"), q);
        }
    }
    let Some(Wireless { module, .. }) = d.wireless() else {
        return Ok(());
    };
    let board = &bought["XIAO board"];
    let z = board.bounds()[1][2];
    let middle = site.board.parts.iter().find(|p| p.id == "A1").unwrap().at[1];
    let at = dvec3(
        module - board.centre()[0],
        middle - board.centre()[1],
        BOARD_LOW - z - 0.05,
    );
    for n in leaded::XIAO {
        let mut part = placed(bought[n].clone(), at, 0.);
        // The lands meet the pads. Their two drawing skins together exceed the joint by 0.01 mm.
        for point in &mut part.points {
            point[2] = point[2].min(BOARD_LOW - 0.03);
        }
        g.key(format!("{s}/XIAO/{n}"), part);
    }
    Ok(())
}

/// Take both leads round the rear of the holder and down through the board cut-out.
pub fn wires(g: &mut Guide, u: &Unit, out: &mut csv::Writer<fs::File>) -> Result<()> {
    use anyhow::ensure;
    use cad::overlap;
    use keyboard::guide::wires::rounded;
    const WIRE: f64 = 0.32;
    let d = u.site.design;
    let s = tag(d);
    let frame = crate::frame();
    let seat = g.parts[&format!("{s}/Cell/0/positive case")].centre()[1];
    let below = |q: &cad::M| frame.to_floor(q);
    let base = below(&u.base);
    let deck = below(&u.deck);
    let pcb = below(&u.others["board"]);
    let mut wires = Vec::<(String, cad::M)>::new();
    for (i, c) in d.cells().iter().enumerate() {
        let id = format!("BT{}", i + 1);
        let joint = u.site.board.parts.iter().find(|p| p.id == id).unwrap();
        let holder = below(&u.others[&format!("holder {i}")]);
        let cell = below(&u.others[&format!("cell {i}")]);
        let door = below(&u.doors[i]);
        for pad in &joint.foot.pads {
            let plus = pad.n == "1";
            let [x, y] = joint.place(pad.at);
            let at = g.frame.level(dvec3(x, y, BOARD_LOW - 0.25));
            let side = (x - c.x).signum();
            let start = c.x - c.side * if plus { 13.2 } else { -10.2 };
            let top = dvec3(start, seat, 7.05);
            let tip = x - side * 2.;
            let (lane, low) = if plus { (22.4, at.z) } else { (21.7, 1.38) };
            let mut points = vec![top];
            if side == c.side {
                // Beside the narrow tab the deck leaves no room. Both wires go down behind the cell, over the door tabs.
                let (back, rear, y) = if plus {
                    (5.6, 22.3, 17.2)
                } else {
                    (7.7, 21.6, 15.2)
                };
                let (back, out) = (c.x + side * back, c.x + side * 11.2);
                points.extend([
                    dvec3(back, y, top.z),
                    dvec3(back, rear, top.z),
                    dvec3(back, rear, 2.8),
                    dvec3(out, lane, 2.8),
                    dvec3(out + side * 0.6, lane, low),
                ]);
            } else {
                let back = c.x + side * if plus { 13.2 } else { 11.95 };
                points.extend([
                    dvec3(back, seat + if plus { 4. } else { 2. }, top.z),
                    dvec3(back, 20.3, top.z),
                    dvec3(back, 20.3, low),
                    dvec3(back, lane, low),
                ]);
            }
            points.extend([dvec3(tip, lane, low), dvec3(tip, at.y, low), at]);
            let name = format!("{s}/Wire/{id} {}/1", joint.nets[pad.n]);
            let path = rounded(&points, 0.7);
            let mm = path.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
            // Strip 2 mm at each end, with half of it past the centre of each joint.
            out.serialize((
                s,
                &id,
                if plus { "+" } else { "-" },
                (mm + 2.).ceil() as usize,
            ))?;
            // A straight piece without a length would leave the solid empty.
            let mut ways = path.clone();
            ways.dedup_by(|a, b| a.distance(*b) < 1e-6);
            let wire = leaded::wire(&ways, WIRE);
            ensure!(wire.volume() > 1., "{name} has no solid");
            let check = |part: &str, q: &cad::M| -> Result<()> {
                let hit = overlap(&wire, q);
                ensure!(hit < cad::TOUCH, "{name} touches {part}: {hit:.4} mm³");
                Ok(())
            };
            for (part, q) in [
                ("base", &base),
                ("deck", &deck),
                ("board", &pcb),
                ("holder", &holder),
                ("cell", &cell),
                ("door", &door),
            ] {
                check(part, q)?;
            }
            for (part, q) in &wires {
                check(part, q)?;
            }
            for (id, q, _) in &u.caps {
                check(id, &below(&q.translate(0., 0., -STROKE)))?;
            }
            wires.push((name.clone(), wire));
            g.course(&name, &path, WIRE);
            g.floor(&name, leaded::tube(&path, WIRE));
            g.floor(format!("{s}/Tab/{id} {}", pad.n), &blob(top, 0.65));
            g.floor(format!("{s}/Joint/{id} {}", pad.n), &blob(at, 1.));
        }
    }
    Ok(())
}
