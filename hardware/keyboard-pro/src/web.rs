//! The website model of a Pro keyboard: var/manual/<product>-web.glb. See keyboard::web.
use crate::{
    Design,
    board::{
        self, Part, SWITCH,
        foot::{self, Kind, Socket},
        socket,
    },
    caps::{self, SLOTS},
    case::{self, GROW, Unit, fittings},
    mx::{self, BOARD, PLATE, THICK},
};
use anyhow::{Context, Result};
use cad::{BoardSolid as _, M, Shape as _, artwork, block, glb::Mesh, port, union};
use glam::dvec3;
use keyboard::{
    Frame, PORT_Z,
    keys::Key,
    web::{
        Pieces, STEEL,
        board::flat,
        level,
        model::{Holder, Model, NUT, NYLON, beside, part, pieces, tilted, usb},
    },
};
use std::fs;

/// Lower side of the board.
const LOW: f64 = BOARD - THICK;
pub const SOLDER: &str = "Solder finish";
const PLASTIC: &str = "Socket plastic";

/// Bodies of a part on the underside, from z 0 down.
fn bodies(under: &[foot::Body]) -> M {
    let one = |&[a, b, c, d, high]: &foot::Body| block(a, b, c, d, -high, 0.);
    union(&under.iter().map(one).collect::<Vec<_>>())
}

fn switch() -> Pieces {
    let lower = union(&[
        mx::lower(),
        mx::flange(0.),
        mx::pegs(0.).translate(0., 0., LOW),
    ]);
    let collar = block(-3.5, 3.5, -2.9, 2.9, PLATE + 2., mx::HOUSING + 1.);
    pieces([
        ("Switch stem", lower.light(0.06)),
        ("Switch top", (&mx::upper([0.; 2]) - &collar).light(0.06)),
        ("Pink stem", mx::stem()),
        ("Gold flash", mx::pins().light(0.06)),
    ])
}

pub(super) fn socket_body() -> M {
    bodies(&foot::mx(Socket::Usual).under[..3])
}

fn socket() -> Pieces {
    let mut tabs = foot::mx(Socket::Usual).under.split_off(3);
    for tab in &mut tabs {
        tab[4] = 0.3;
    }
    pieces([(PLASTIC, socket_body()), ("Nickel", bodies(&tabs))])
}

fn colour(id: &str) -> &'static str {
    match id.as_bytes()[0] {
        b'C' => "Ceramic",
        b'K' => "Silkscreen",
        _ => "Package",
    }
}
/// The ends and the rest of a small part on the underside, whose largest body goes from a to b in x and c to d in y.
pub fn soldered(id: &str, whole: &M, [a, b, c, d]: [f64; 4]) -> [(&'static str, M); 2] {
    let end = 0.22 * (b - a).min(4.);
    let body = whole ^ &block(a + end, b - end, c, d, -9., 0.);
    // The legs are lower than the body where it is a moulded one.
    let low = if id.starts_with(['D', 'Q', 'K']) {
        -0.6
    } else {
        -9.
    };
    let ends = &(whole - &body) ^ &block(a, b, c + 0.1, d - 0.1, low, 0.);
    [(SOLDER, ends), (colour(id), body)]
}

/// The pads of a part and, if it is a small one, its body between two soldered ends.
fn fitted(p: &Part) -> [(&'static str, M); 2] {
    let up = |q: M| q.rotate(0., 0., p.turn).translate(p.at[0], p.at[1], LOW);
    let thin = 0.03;
    let pads = p.foot.pads.iter().filter_map(|pad| {
        let [a, b, c, d] = pad.rect();
        let (hole, square, through) = match pad.kind {
            Kind::Bare => return None,
            Kind::Smd => (0., true, false),
            Kind::Under(hole) => (hole, false, false),
            Kind::Hole(hole, square) => (hole, square, true),
            Kind::Slot(..) => (0., true, true),
        };
        let top = if through { THICK + thin } else { 0. };
        let mut q = if square {
            block(a, b, c, d, -thin, top)
        } else {
            M::cylinder(top + thin, pad.w / 2., pad.w / 2., 16, false)
                .translate(pad.x, pad.y, -thin)
        };
        if hole > 0. {
            let r = hole / 2.;
            q.cut(&M::cylinder(4., r, r, 12, false).translate(pad.x, pad.y, -1.));
        }
        Some(q)
    });
    let mut metal: Vec<_> = pads.collect();
    let mut body = (colour(&p.id), M::empty());
    if p.foot.small() {
        let [a, b, c, d, _] = p.foot.under[0];
        let [ends, rest] = soldered(&p.id, &bodies(&p.foot.under), [a, b, c, d]);
        metal.push(ends.1);
        body = rest;
    }
    [(SOLDER, up(union(&metal))), (body.0, up(body.1))]
}

/// A board without its print, its lower side at `low`, with these solids.
pub fn plain(
    drawing: &cad::Board,
    low: f64,
    solids: impl Iterator<Item = (&'static str, M)>,
) -> Pieces {
    let mut all = vec![("Green resist", drawing.drilled(low, 12))];
    for (material, q) in solids.filter(|(_, q)| !q.is_empty()) {
        match all.iter_mut().find(|(known, _)| *known == material) {
            Some((_, sum)) => *sum = &*sum + &q,
            None => all.push((material, q)),
        }
    }
    all.iter().map(|(name, q)| (*name, q.into())).collect()
}

/// And with its white print.
pub fn printed(
    drawing: &cad::Board,
    low: f64,
    solids: impl Iterator<Item = (&'static str, M)>,
) -> Result<Pieces> {
    let mut out = plain(drawing, low, solids);
    for (print, front) in artwork(drawing, low, "silkscreen")?
        .iter()
        .zip([true, false])
    {
        if !print.faces.is_empty() {
            let print = flat(print, &print.faces, front, 0.03);
            match out.iter_mut().find(|(name, _)| *name == "Silkscreen") {
                Some((_, mesh)) => *mesh = Mesh::joined([mesh.clone(), print]),
                None => out.push(("Silkscreen", print)),
            }
        }
    }
    Ok(out)
}

fn board(unit: &Unit) -> Result<Pieces> {
    let site = &unit.site;
    let path = site.design.file(&format!("{}.kicad_pcb", site.design.name));
    let drawing = pcb_check::Board::read(&path, board::pcb::sheet([0.; 2]))?;
    // Sockets, module, switch and outlet are parts of their own, the pads of the module are lands for wires.
    printed(&drawing, LOW, site.board.parts.iter().flat_map(fitted))
}

/// Cap, switch, socket and stabiliser of a key.
pub fn key(model: &mut Model, k: &Key) -> Result<()> {
    let id = &k.id;
    let named = |name, word: &str| part(name, format!("{word}-{id}"));
    let (shape, cap) = (format!("cap-{}", k.cap), caps::shape(&k.cap)?);
    model.shape(&shape, || {
        pieces([(NYLON, caps::build(&cap, SLOTS[0].1).light(0.05))])
    });
    let at = tilted([k.x, k.y, 0.], keycaps::turn(k.turned));
    model.put(named("Keycap", "keycap").of(id), &shape, at, &[]);
    let ([x, y], turn) = (k.stem, k.turn.into());
    model.shape("switch", switch);
    model.put(
        named("Switch", "switch").of(id),
        "switch",
        tilted([x, y, 0.], turn),
        &[],
    );
    model.shape("socket", socket);
    model.put(
        named("Socket", "socket"),
        "socket",
        tilted([x, y, LOW], turn),
        &[],
    );
    if let Some([a, b]) = k.stabiliser {
        let half = (b - a) / 2.;
        // In the front row it stands without its front screws.
        let row = if y < 15. { "front" } else { "row" };
        let shape = format!("stabiliser-{row}-{half:.3}");
        model.shape(&shape, || {
            let [stands, wire, stems, arms] = mx::stabiliser([-half, half], y);
            let q = [
                (PLASTIC, stands),
                (STEEL, (&wire + &arms).light(0.06)),
                ("Switch stem", stems),
            ];
            pieces(q.map(|(name, q)| (name, q.translate(0., -y, 0.))))
        });
        model.put(
            named("Stabiliser", "stabiliser"),
            &shape,
            tilted([a + half, y, 0.], 0.),
            &[],
        );
    }
    Ok(())
}

fn controller(model: &mut Model, unit: &Unit) {
    let (site, module) = (&unit.site, &unit.site.design.module);
    let middle = site.case.frame.rear() - 11.88;
    let place = |name: &str| {
        let [x, y] = foot::pin(name);
        [module.x + x, middle + y]
    };
    let used = module.columns.iter().flat_map(|c| c.pins);
    let lands = used
        .clone()
        .filter(|name| name.starts_with('D'))
        .map(|name| {
            let [x, y] = place(name);
            block(x - 0.45, x + 0.45, y - 0.55, y + 0.55, 2.70, 2.78)
        });
    let lands = union(&lands.collect::<Vec<_>>());
    let solder: Vec<_> = used
        .map(|name| {
            let [x, y] = place(name);
            dvec3(x - (x - module.x).signum() * 0.3, y, 2.78)
        })
        .collect();
    model.controller([module.x, 0.], &site.case, &lands, &solder);
}

/// A USB port that lies with a board whose lower side is at `low`, its axis `under` it and its mouth at the rear
/// end of the case.
pub fn mouth(
    frame: &Frame,
    low: f64,
    x: f64,
    under: f64,
    body: impl Fn(f64, f64) -> M,
) -> [(&'static str, M); 3] {
    let (y, z) = (socket::MOUTH - frame.rear(), low - under - PORT_Z);
    let body = body(low - under, low).translate(0., -y, -z);
    usb(frame, x, &body).map(|(name, q)| (name, q.translate(-x, y, z)))
}

/// The USB socket under the board.
fn outlet(model: &mut Model, unit: &Unit, x: f64) {
    let solids = mouth(&unit.site.case.frame, LOW, x, socket::SOCKET, |axis, z| {
        let [half, long, out] = socket::SIZE;
        let (y, rear) = (socket::MOUTH - long, socket::MOUTH - out);
        let body = block(x - half, x + half, y, rear, z - socket::BODY, z);
        &body + &port(x, axis, 8.94, 3.2, rear - 0.05, socket::MOUTH, 1.5)
    });
    let id = format!("outlet-{}", unit.site.design.side);
    let at = tilted([x, 0., 0.], 0.);
    model.add("USB-C outlet", id, "outlet", at, pieces(solids));
}

pub(super) fn unit(model: &mut Model, unit: &Unit, twin: &str) -> Result<()> {
    let (site, design) = (&unit.site, unit.site.design);
    let frame = site.case.frame;
    let here = || tilted([0.; 3], 0.);
    model.print("Deck", "deck", here(), unit.deck.light(0.035));
    let base = frame.to_floor(&unit.base).light(0.04);
    model.print("Base", "base", level([0.; 3], 0.), base);
    for k in site.real() {
        key(model, k)?;
    }
    for (i, &[x, y]) in design.screws.iter().enumerate() {
        model.screw(i, [x, y, fittings::HEAD], [x, y, fittings::NUT], 0.);
    }
    for (i, (cell, bay)) in design.cells.iter().zip(&site.bays).enumerate() {
        let holder = Holder {
            x: cell.x,
            turn: if cell.side < 0. { 180. } else { 0. },
            back: case::BACK,
            door: design.doors[i].unwrap_or(twin),
            solder: &[-10.6, 13.2].map(|x| dvec3(x * cell.side, 0., 0.)),
            nut: NUT,
        };
        model.bay(i, &bay.door, bay.xy, &holder);
    }
    controller(model, unit);
    let at = tilted([design.switch, SWITCH, LOW], 0.);
    model.power(design.switch, &unit.slider, case::power(), at);
    if let Some(x) = design.outlet {
        outlet(model, unit, x);
    }
    let shape = format!("board-{}", design.side);
    model.add(
        "Main board",
        format!("board-{}", tag(design)),
        &shape,
        here(),
        board(unit)?,
    );
    Ok(())
}

/// Name of a case in the names of its parts.
pub fn tag(design: &Design) -> &'static str {
    if design.side.is_empty() {
        "S"
    } else {
        design.side
    }
}

/// x of the left ends of cases that stand side by side round the middle, in the frame of their keys.
pub fn lefts(widths: &[f64]) -> Vec<f64> {
    // The caps end 0.525 inside the pitch and stand out by the growth of the case.
    let edge = 0.525 - GROW;
    let widths: Vec<_> = widths.iter().map(|w| w - 2. * edge).collect();
    let left = |x| x - edge;
    beside(&widths).into_iter().map(left).collect()
}

pub fn write(designs: &[Design], guide: bool) -> Result<()> {
    let first = designs.first().context("no case")?;
    let folder = fs::canonicalize(first.root)?;
    let product = folder.file_name().context("no folder")?.to_string_lossy();
    // A door that another half has is the one with two copies.
    let mut doors = designs.iter().flat_map(|d| d.doors).flatten();
    let twin = doors.find(|name| name.ends_with("-x2")).unwrap_or("");
    if guide {
        return crate::guide::write(designs, &product, twin);
    }
    let widths: Vec<_> = designs.iter().map(Design::width).collect();
    let lefts = lefts(&widths);
    let mut model = Model::new(tag(first), case::frame(), lefts[0]);
    for (design, left) in designs.iter().zip(lefts) {
        model.next(tag(design), case::frame(), left);
        unit(&mut model, &case::build(design)?, twin)?;
    }
    model.write(&product)
}
