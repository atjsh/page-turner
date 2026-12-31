//! The published prints, and what is in the closed case: walls, overlaps, gaps, screws and wires.
use super::*;
use cad::walls::{self, Grid};
use glam::dvec3;
use keyboard::{D, U, cyl, seats, shell};

/// The walls are measured along the axes of the keys, which slope against the file.
const WALLS: Grid = Grid {
    tilt: 3.,
    step: 0.10,
    slope: 0.085,
    least: 0.9999,
};

/// Every diode with its leads against the bodies, pins and tabs of all sockets, without the joint on its
/// own tab.
pub fn diodes(m: &Model) -> Result<Vec<Report>> {
    let sockets: Vec<_> = m
        .keys()
        .map(|k| {
            let ([x, y], up) = (k.stem, lift(k));
            let tabs = [2, 3].map(|i| {
                let [a, end, b, rear] = seats::rects(k.turn)[i];
                block(x + a, x + end, y + b, y + rear, -2.5 + up, -2.2 + up)
            });
            (&k.id, seats::socket(x, y, k.turn, up), tabs)
        })
        .collect();
    let nearest = |d: &Diode| -> Option<Result<(f64, String)>> {
        let (_, _, tabs) = sockets.iter().find(|(id, ..)| **id == d.key)?;
        let (at, way) = (dvec3(d.x, d.y, d.z), dvec3(d.way_x, d.way_y, 0.));
        let rod = |a: f64, b: f64, thick| leaded::between(at + way * a, at + way * b, thick, 20);
        // DO-35 at its largest, 2.0 across and 3.9 long.
        let body = &rod(-1.95, 1.95, 2.0) + &rod(-1.9, -3.4, 0.5);
        let end = dvec3(d.tab_x, d.tab_y, -2.8);
        let lead = leaded::wire(&[at + way * 1.9, at + way * 3., end], 0.5);
        let corner = [d.tab_x - 1.3, d.tab_y - 1.3];
        let mut own = tabs.iter().filter(|tab| {
            let [x, y, _] = low(tab).expect("a tab");
            (x - corner[0]).hypot(y - corner[1]) < 0.01
        });
        let (Some(own), None) = (own.next(), own.next()) else {
            return Some(Err(anyhow::anyhow!(
                "the lead of diode {} misses the tab",
                d.key
            )));
        };
        let gaps = sockets.iter().map(|(id, q, _)| {
            let rest = if **id == d.key { &(q - own) } else { q };
            let gap = body.min_gap(q, 1.).min(lead.min_gap(rest, 1.));
            (gap, format!("{} diode to {id} socket", d.key))
        });
        gaps.min_by(|a, b| a.0.total_cmp(&b.0)).map(Ok)
    };
    let found = m.diodes.par_iter().filter_map(nearest);
    let found: Vec<_> = found.collect::<Result<_>>()?;
    let least = found.iter().min_by(|a, b| a.0.total_cmp(&b.0));
    let (least, what) = least.context("no diodes")?;
    let mut report = Report::new(format!("Smallest gap of {} diodes", found.len()));
    report.expect(found.len() == sockets.len(), "a key without its diode");
    note(&mut report, what, *least, 0.40);
    Ok(vec![report])
}

/// Each published file is one closed solid without thin walls, the same as case.rs draws it.
pub fn files(m: &Model) -> Result<Vec<Report>> {
    let mut drawn = printed(m.r, &m.half);
    if m.r == 1 {
        // The print for both inner doors must also fit here, with the seat of its screw.
        let aside = CELLS[0][1] - CELLS[1][0];
        let door = m.half.bays[0].door.translate(aside, 0., 0.);
        drawn.insert("left-door-2-x2".into(), door);
    }
    let drawn: Vec<_> = drawn.iter().collect();
    drawn
        .into_par_iter()
        .map(|(name, q)| file(m, name, q))
        .collect()
}

pub fn file(m: &Model, name: &str, drawn: &M) -> Result<Report> {
    let (frame, path) = (&m.case.frame, m.prints.join(format!("{name}.stl")));
    let mut report = Report::new(format!("{name}.stl"));
    match walls::check(&path, &WALLS) {
        Err(fault) => report.faults.push(fault.to_string()),
        Ok((shell, _)) => {
            let [x, y, z] = shell.size;
            report.what += &format!(
                ": 1 closed oriented shell, {} triangles, {x:.3} x {y:.3} x {z:.3} mm, {:.5} cm3",
                shell.count(),
                shell.volume / 1000.
            );
        }
    }
    let part = match read(&path) {
        Ok(part) if part.status().is_ok() && part.decompose().len() == 1 => part,
        Ok(_) => {
            report.expect(false, "not one closed solid");
            return Ok(report);
        }
        Err(fault) => {
            report.expect(false, format!("{fault:#}"));
            return Ok(report);
        }
    };
    let (from, to) = (low(&part)?, high(&part)?);
    let kind = name.split_once('-').map_or("", |(_, kind)| kind);
    report.expect(from[2] >= -0.01, format!("{:.3} below the desk", from[2]));
    if starts(kind, &["base", "door"]) {
        report.expect(from[2] < 0.01, format!("{:.3} above the desk", from[2]));
    }
    // Every print must fit one of the two smallest sizes of the maker.
    let mut size = [0, 1, 2].map(|k| to[k] - from[k]);
    size.sort_by(f64::total_cmp);
    let [w, _, h] = size;
    report.expect(
        w >= 5. || (w >= 2. && h >= 10.),
        format!("too small: {size:.2?}"),
    );
    let drawn = frame.world(drawn);
    let ends = [(from, low(&drawn)?), (to, high(&drawn)?)];
    let near = ends
        .iter()
        .all(|(a, b)| (0..3).all(|k| (a[k] - b[k]).abs() < 2e-5));
    report.expect(near, "other bounds than in case.rs");
    let apart = (&drawn - &part).volume().abs() + (&part - &drawn).volume().abs();
    report.expect(apart < 0.02, format!("{apart:.3} mm³ apart from case.rs"));

    if kind == "base" {
        ring_pocket(m, &part, &mut report);
    }
    if let Some((_, beam)) = covers::BEAMS.iter().find(|(name, _)| *name == kind) {
        let deck = frame.local(&part);
        for key in m.covers() {
            // 0 if there is none.
            let found = keyboard::moves::beam(key, &deck).unwrap_or(0.);
            let ok = (found - beam).abs() < 1e-5;
            report.expect(
                ok,
                format!("beam under {}: {found:.3} mm, not {beam}", key.id),
            );
        }
        for bay in &m.half.bays {
            report.faults.extend(door_post(frame, bay, &part));
        }
        let line = "Both door posts pass the 1.00 mm horizontal section check.";
        report.notes.push(line.into());
    }
    Ok(report)
}

/// Room for the magnet ring in the base, which is given in the desk frame, and a roof over it.
fn ring_pocket(m: &Model, base: &M, report: &mut Report) {
    let ([x, y], deep) = (RING[m.r], m.case.frame.pocket);
    let room = cyl(x, y, 31., -1., deep - 1e-3);
    let roof = cyl(x, y, 31., deep + 1e-3, deep + 1. - 1e-3);
    let ok = overlap(&room, base) < TOUCH && (&roof - base).volume() < TOUCH;
    report.expect(ok, "ring pocket");
    let pocket = pocket(&m.case, m.r);
    for bay in &m.half.bays {
        gap(
            report,
            "Ring pocket to door opening",
            &pocket,
            &bay.opening,
            1.5,
        );
    }
}

/// The wall round the keys, with the spring catches free and lifted.
pub fn neck(m: &Model) -> Result<Vec<Report>> {
    let (wall, w) = (shell::wall(&m.case), m.case.width);
    let inside = rr(2.05, w - 2.05, 2.05, D - 2.05, [0.95; 4]);
    let visible = &block(0., w, 0., D, 0.42001, 4.3) - &loft(&[(&inside, 0.), (&inside, 5.)]);
    let mut report = Report::new("1 mm continuous neck at z0.42–4.50");
    let free = with_hooks(m.r, &m.half.bare, 0., covers::BEAMS[0].1);
    for (state, deck) in [("free", &free), ("latched", &m.all["deck"])] {
        report.expect(
            (&wall - deck).volume().abs() < TOUCH,
            format!("gap in it, {state}"),
        );
        report.expect(
            overlap(&visible, deck) < TOUCH,
            format!("deck outside it, {state}"),
        );
    }
    Ok(vec![report])
}

/// Nothing in the closed case overlaps, and all switches go in.
pub fn overlaps(m: &Model) -> Result<Vec<Report>> {
    let all: Vec<_> = m.all.iter().collect();
    let pairs = (0..all.len()).flat_map(|i| (i + 1..all.len()).map(move |j| (i, j)));
    let pairs: Vec<_> = pairs.collect();
    let hit = |&(i, j): &(usize, usize)| {
        let ((a, p), (b, q)) = (all[i], all[j]);
        // The leads of a holder are its own.
        if [a, b]
            .iter()
            .all(|n| matches!(n.as_str(), "wire" | "holder"))
        {
            return None;
        }
        let volume = overlap(p, q);
        (volume >= TOUCH).then(|| format!("{a} and {b} overlap {volume:.4} mm³"))
    };
    let mut report = Report::new(format!("{} parts without overlap", all.len()));
    report.faults = pairs.par_iter().filter_map(hit).collect();

    let keys: Vec<_> = m.keys().collect();
    let mut switches = Report::new(format!("{} switches", keys.len()));
    // Only the two catches flex. The rigid section below them goes through the whole deck.
    let skirt = switch::housing(0.).slice_to_cross_section(0.1).hull();
    let throat = prism(&skirt, 0., high(&m.all["deck"])?[2]);
    let seated = |key: &&&Key| {
        let [x, y] = key.stem;
        let body = switch::housing(key.turn.into()).translate(x, y, 0.);
        let near = all.iter().filter(|(_, q)| overlap(&body, q) >= TOUCH);
        let mut faults: Vec<_> = near
            .map(|(name, _)| format!("{} in {name}", key.id))
            .collect();
        if overlap(&throat.translate(x, y, 0.), &m.all["deck"]) >= TOUCH {
            faults.push(format!("{} does not go into the deck", key.id));
        }
        faults
    };
    switches.faults = keys.par_iter().flat_map_iter(|k| seated(&k)).collect();
    Ok(vec![report, switches])
}

pub fn screws(m: &Model) -> Result<Vec<Report>> {
    let (base, deck) = (&m.all["base"], &m.all["deck"]);
    let mut reports = vec![slots()];
    reports.extend(BOSSES[m.r].iter().map(|&at| case_screw(at, base, deck)));
    let bays = m.half.bays.iter();
    reports.extend(bays.map(|bay| door_screw(&m.case.frame, bay, base, deck)));
    Ok(reports)
}

/// The two flat blades of each switch enter the contacts of its socket even at the lowest tray, and stop
/// above its floor.
fn sockets(m: &Model) -> Result<Report> {
    let mut report = Report::new("Sockets and the pins in them");
    let pins = switch::parts()["Pins"].trim_by_plane([0., 0., -1.], 0.);
    let tip = low(&pins)?[2];
    // The socket has room for two pins of 0.90.
    let gauges = union(&switch::PINS.map(|[x, y]| cyl(x, y, 0.45, tip, 0.)));
    report.expect((&pins - &gauges).volume() < TOUCH, "the pins are too thick");
    let keys: Vec<_> = m.keys().collect();
    report.expect(
        keys.len() == [28, 34][m.r],
        format!("{} sockets", keys.len()),
    );
    for key in &keys {
        let up = lift(key);
        let ok = up - 3.4 < tip && tip <= up - 1.60 - 1.0;
        report.expect(ok, format!("pins of {}", key.id));
    }
    let socket = |k: &&Key| seats::socket(k.stem[0], k.stem[1], k.turn, lift(k));
    let all: Vec<_> = keys.iter().map(socket).collect();
    let closest = |i: usize| {
        let others = all[i + 1..].iter().map(|q| all[i].min_gap(q, 1.));
        others.fold(1., f64::min)
    };
    let least = (0..all.len()).into_par_iter().map(closest);
    let least = least.reduce(|| 1., f64::min);
    note(&mut report, "Socket pair minimum", least, ERROR);
    Ok(report)
}

pub fn gaps(m: &Model) -> Result<Vec<Report>> {
    let (all, floor, frame) = (&m.all, &m.floor, &m.case.frame);
    let mut report = Report::new("Clearances                       nominal   adverse");
    let out = &mut report;
    let mut between = |a: &str, b: &str, least| {
        gap(out, &format!("{a} to {b}"), &all[a], &all[b], least);
    };
    between("socket", "base", 0.36);
    between("controller", "peg", 0.55);
    between("controller", "socket", 0.33);
    between("button", "lever", 0.31);
    between("switch", "deck", 0.33);
    between("stab", "base", 0.15);
    between("holder", "deck", 0.30);
    between("holder", "door", 0.35);
    between("packages", "lids", ERROR);
    between("stab", "socket", 0.30);
    between("stab", "door", 0.34);
    between("stab", "holder", 0.30);
    between("screw", "socket", 1.40);
    between("door bolts", "coin", 1.8);
    for (i, bay) in m.half.bays.iter().enumerate() {
        let what = format!("bay {} max holder", i + 1);
        gap(
            out,
            &format!("{what} to deck"),
            &bay.high,
            &all["deck"],
            0.30,
        );
        gap(out, &format!("{what} to door"), &bay.high, &bay.door, 0.35);
    }
    for (name, least) in [
        ("deck", 0.33),
        ("peg", 0.33),
        ("socket", 0.58),
        ("base", ERROR),
    ] {
        let what = format!("carrier parts to {name}");
        gap(out, &what, &all["packages"], &all[name], least);
    }
    gap(out, "PCB to post", &all["pcb"], &all["peg"], 2.0);
    gap(out, "PCB to deck", &all["pcb"], &all["deck"], ERROR);
    if m.r == 1 {
        let outlet = &all["outlet"];
        gap(out, "7 socket to 4396 tack", &all["socket"], outlet, 0.37);
        let corner = lid(m.covers().next().context("no covers")?);
        gap(out, "corner cover to 4396", &corner, outlet, 6.94);
    }
    // z = 1 is the top of the floor.
    let tails = low(&floor["packages"])?[2] - 1.0;
    let after = tails - ERROR;
    let line = format!("Clipped tails to floor {tails:.3} mm, {after:+.3} after error");
    out.notes.push(line);
    out.expect(tails + 1e-5 >= ERROR, "the clipped tails are too low");
    let under = low(&floor["controller"])?[2] - 1.0;
    let after = under - ERROR;
    let line = format!("XIAO underside (before solder) {under:.3} mm, {after:+.3} after error");
    out.notes.push(line);
    out.expect(under >= 0.119, "the XIAO lies too low");
    // The side wall at the height of its board, without the floor.
    let (x, end) = [(0., 4.), (162., 167.)][m.r];
    let wall = &floor["base"] ^ &block(x, end, 71., 93., 1.01, 3.0);
    gap(out, "XIAO side to base", &floor["controller"], &wall, 0.07);

    // The whole stroke of 1.50 with the play of 0.33 on either side of the lever.
    let knob: Vec<_> = linspace(-0.33, 1.83, 5)
        .map(|x| all["button"].translate(x, 0., 0.))
        .collect();
    let knob = union(&knob);
    gap(out, "Knob sweep to base", &knob, &all["base"], ERROR);
    gap(out, "Knob sweep to deck", &knob, &all["deck"], ERROR);
    let board = &all["pcb"] + &all["switch"];
    gap(out, "Knob sweep to board", &knob, &board, ERROR);
    let f = frame.rear();
    let knob = frame.to_floor(&knob).trim_by_plane([0., 1., 0.], f);
    let mut ports = vec![PORT];
    ports.extend((m.r == 1).then(|| controller(1)));
    for x in ports {
        // The grip of the plug is 12.4 x 6.5 and ends 0.12 behind the port.
        let plug = block(x - 6.20, x + 6.20, f + 0.12, f + 18.12, 1.075, 7.575);
        gap(
            out,
            &format!("USB {x:.2} grip to rear"),
            &plug,
            &floor["base"],
            0.045,
        );
        let above = low(&plug)?[2] + frame.pocket;
        out.notes.push(format!("Grip to desk {above:.3} mm"));
        gap(out, "Plug to knob sweep", &plug, &knob, 11.0);
    }
    Ok(vec![sockets(m)?, report])
}

fn wire(m: &Model, name: &str, step: usize) -> Result<M> {
    let mut wires = m.wires.iter();
    let found = wires.find(|w| w.name == name && w.step == step);
    let found = found.with_context(|| format!("no wire {name} {step}"))?;
    Ok(leaded::wire(&found.route, wires::WIRE))
}

/// The wires that leave the board to the front at J1. Only the right half has them.
const J1: [&str; 5] = ["D12", "D4", "D5", "5V", "G"];

pub fn board_wires(m: &Model) -> Result<M> {
    let names = if m.r == 1 { &J1[..] } else { &[] };
    let wires = names.iter().map(|pin| wire(m, &format!("board {pin}"), 1));
    Ok(union(&wires.collect::<Result<Vec<_>>>()?))
}

pub fn wires(m: &Model) -> Result<Vec<Report>> {
    let (all, floor, frame) = (&m.all, &m.floor, &m.case.frame);
    let mut report = Report::new("Wires                            nominal   adverse");
    let out = &mut report;
    let stops =
        &board::stops(&m.case, m.r == 1, shift(m.r)) + &board::seat(&m.case, m.r == 1, shift(m.r));
    // Only the part of a wire behind this line can come too close to them.
    let front = low(&stops)?[1] - ERROR - wires::WIRE / 2.;
    let close = |Wire {
                     name,
                     step,
                     route: way,
                     ..
                 }: &Wire| {
        let from = way.iter().position(|p| p.y >= front)?;
        let to = way.iter().rposition(|p| p.y >= front)?;
        let near = &way[from.saturating_sub(1)..(to + 2).min(way.len())];
        let gap = leaded::wire(near, wires::WIRE).min_gap(&stops, 1.);
        (gap < ERROR).then(|| format!("{name}/{step} to a board stop {gap:.3} mm"))
    };
    out.faults.par_extend(m.wires.par_iter().filter_map(close));
    for Wire {
        name, route: way, ..
    } in &m.wires
    {
        if starts(name, &["BT", "GND "]) {
            // The two wires share the roof of the recess, then turn down beside the negative tab.
            let end = way.iter().position(|p| p.y > U);
            let end = end.with_context(|| format!("{name} stays in the front row"))?;
            let bend = leaded::wire(&way[..=end], wires::WIRE);
            for other in ["deck", "base", "holder", "stab"] {
                gap(
                    out,
                    &format!("{name} exit to {other}"),
                    &bend,
                    &all[other],
                    ERROR,
                );
            }
        }
    }
    if m.r == 0 {
        return Ok(vec![report]);
    }

    // Below the seat of the deck the rear stop must miss the raised rim.
    for (x, _) in CARRIER_LANDS.into_iter().filter(|land| land.1) {
        let stop = &all["deck"] ^ &block(x - 0.1, x + 2.1, 91., 93., -3., 0.419);
        gap(
            out,
            &format!("Rear stop x{x} to rim"),
            &stop,
            &all["base"],
            ERROR,
        );
    }
    // Without the floor and the ledge that carries the 4396.
    let (pan, f) = (&floor["base"], frame.rear());
    let sides = pan ^ &block(0., 21.5, f - 16., f - 3., 3.526, 5.2);
    let foot = pan ^ &block(19., 21.5, f - 16., f - 3., 1.001, 5.2);
    gap(out, "4396 to side stops", &floor["outlet"], &sides, ERROR);
    let carrier = &floor["pcb"] + &floor["packages"];
    gap(out, "Carrier and tails to USB stop", &carrier, &foot, ERROR);
    for pin in ["A5", "V", "B5", "G"] {
        let q = frame.to_floor(&wire(m, &format!("outlet {pin}"), 1)?);
        gap(out, &format!("4396 {pin} wire to base"), &q, pan, ERROR);
    }
    // S0 passes over the fuse, R3 and the relay.
    for step in [1, 3, 4] {
        let q = wire(m, "S0", step)?;
        gap(
            out,
            &format!("S0/{step} to carrier parts"),
            &q,
            &all["packages"],
            ERROR,
        );
    }
    let pads = &board::PCB.parts["J1"].pads;
    ensure!(pads.len() == J1.len(), "J1 has {} pads", pads.len());
    for (pin, pad) in J1.iter().zip(pads) {
        let q = wire(m, &format!("board {pin}"), 1)?;
        let rest = &all["packages"] - &frame.from_floor(&board::wire_joint(pad));
        gap(out, &format!("J1 {pin} to deck"), &q, &all["deck"], ERROR);
        gap(out, &format!("J1 {pin} to carrier parts"), &q, &rest, ERROR);
        gap(out, &format!("J1 {pin} to board"), &q, &all["pcb"], ERROR);
    }
    Ok(vec![report])
}
