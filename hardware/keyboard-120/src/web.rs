//! The website model of a keyboard of the 120 line: var/manual/<product>-web.glb. See keyboard::web.
use crate::{
    Design, P,
    board::foot::{field::OPEN, jack, round, socket},
    case::{self, Site, Unit, cell, heights},
    measured::*,
    prints,
    stack::*,
};
use anyhow::{Context, Result};
use cad::{C, M, block, bought, glb::Mesh, port, prism, rect, triangulate_polygons, union};
use glam::dvec3;
use keyboard::{
    keys::Key,
    web::{
        STEEL, level,
        model::{Holder, Model, NYLON, bead, beside, part, pieces, tilted},
    },
};
use keyboard_pro::web::{SOLDER, printed, soldered};
use std::fs;

/// The caps end this far inside the pitch at an edge of the case.
const EDGE: f64 = 0.525;
/// Pads and contacts stand out of the board by this.
const THIN: f64 = 0.03;

/// A rubber dome with its foot on the sheet at z = 0, pressed a little by the ring of its cap. Its sizes are measured,
/// its shape is plain.
pub(crate) fn dome() -> M {
    let [foot, top, dimple] = [FOOT, TOP, DIMPLE].map(|d| d.mm / 2.);
    let (high, low) = (FIT.ring() - SHEET_TOP, -SHEET.mm);
    let hole = case::HOLE / 2.;
    let half = [
        [0., 2.4],
        [top - 0.5, 2.4],
        [hole - 0.7, 0.2],
        [hole - 0.7, low],
        [hole, low],
        [hole, 0.],
        [foot, 0.],
        [foot, 0.25],
        [hole, 0.55],
        [top + 0.4, high - 0.6],
        [top, high],
        [dimple, high],
        [dimple - 0.2, high - 0.3],
        [0., high - 0.3],
    ];
    M::revolve(&C::from_simple_polygon(&half), 28, 360.)
}

/// The gold that the mask leaves open under a dome, only its upper face.
pub(crate) fn contacts(site: &Site) -> Mesh {
    let dot = |[x, y]: P, r: f64| C::circle(r, 6).translate(x, y);
    let parts = site.board.parts.iter();
    let fields = parts.filter_map(|p| Some((p.at, p.foot.field.as_ref()?)));
    let fields = fields.map(|([x, y], field)| {
        let lines = field.combs.iter().flatten().flat_map(|line| {
            let r = line.width / 2.;
            let one = move |w: &[P]| (&dot(w[0], r) + &dot(w[1], r)).hull();
            line.path.windows(2).map(one).collect::<Vec<_>>()
        });
        let figure = lines.reduce(|a, b| &a + &b).expect("a figure");
        (&figure ^ &C::circle(OPEN, 32))
            .simplify(0.02)
            .translate(x, y)
    });
    let plan = fields.reduce(|a, b| &a + &b).expect("a field");
    let plan = plan.to_polygons();
    let points = plan.concat();
    Mesh {
        points: points
            .iter()
            .map(|&[x, y]| [x, y, BOARD_TOP + THIN])
            .collect(),
        faces: triangulate_polygons(&plan, -1.).expect("a figure"),
    }
}

/// The board with what JLCPCB places on it, but for the switch and the sockets.
fn board(site: &Site) -> Result<keyboard::web::model::Pieces> {
    let path = site.design.file(&format!("{}.kicad_pcb", site.design.name));
    let origin = crate::board::pcb::sheet([0.; 2]);
    let drawing = pcb_check::Board::read(&path, origin)?;
    let up = |q: M, [x, y]: P| q.translate(x, y, BOARD_LOW);
    let solids = site.board.parts.iter().flat_map(|p| {
        let pads = p.foot.pads.iter().map(|pad| {
            let ([x, y], [w, h]) = (pad.at, pad.size.map(|v| v / 2.));
            block(x - w, x + w, y - h, y + h, -THIN, 0.)
        });
        let mut metal: Vec<_> = pads.collect();
        for &(_, [x, y], long) in &p.foot.legs {
            let [w, h] = socket::ring(long);
            let ring = |z: f64| prism(&rect(w, h, x, y, 0.49), z, z + THIN);
            let [w, h] = [socket::SLOT, long];
            let core = block(
                x - w / 2.,
                x + w / 2.,
                y - h / 2.,
                y + h / 2.,
                -THIN,
                BOARD + THIN,
            );
            metal.extend([ring(-THIN), ring(BOARD), core]);
        }
        let mut body = None;
        if let Some(([a, b, c, d], high)) = p.foot.body.filter(|_| !p.lcsc.is_empty())
            && !["SW1", "A3"].contains(&&p.id[..])
            && !(site.design.wired().is_some() && p.id.starts_with('J'))
        {
            let whole = block(a, b, c, d, -high, 0.);
            let [ends, rest] = soldered(&p.id, &whole, [a, b, c, d]);
            metal.push(ends.1);
            body = Some((rest.0, up(rest.1, p.at)));
        }
        body.into_iter().chain([(SOLDER, up(union(&metal), p.at))])
    });
    let mut gold = contacts(site);
    let mut cover = None;
    if let Some(w) = site.design.wired() {
        let parts = crate::board::wired::bought(w);
        let button = parts.iter().find(|p| p.id == crate::se::BUTTON);
        let [lid, stem] = crate::button::solids(button.expect("a button"), BOARD_LOW);
        gold = Mesh::joined([gold, Mesh::from(&stem)]);
        cover = Some(("Connector shield", lid));
    }
    let mut out = printed(&drawing, BOARD_LOW, solids.chain(cover))?;
    out.push(("Gold flash", gold));
    Ok(out)
}

/// A USB port that lies with the board, its axis `under` it and its mouth at the rear end of the case.
fn mouth(x: f64, under: f64, body: impl Fn(f64, f64) -> M) -> [(&'static str, M); 3] {
    keyboard_pro::web::mouth(&crate::frame(), BOARD_LOW, x, under, body)
}

/// The XIAO, soldered flat with its face down.
fn controller(model: &mut Model, site: &Site, x: f64) {
    let z = BOARD_LOW - case::THIN;
    let middle = crate::board::MODULE;
    let [(_, pcb), (_, shield), (_, body)] = case::module(0., case::THIN);
    let rows = || (0..7).flat_map(|i| [-1., 1.].map(|s| (s, middle + 7.62 - 2.54 * f64::from(i))));
    let pins =
        rows().map(|(s, y)| block(s * 8. - 0.7, s * 8. + 0.7, y - 0.75, y + 0.75, z - 0.06, z));
    let solder = rows().map(|(s, y)| bead(dvec3(s * 9.1, y, BOARD_LOW), 0.5));
    let below = block(-20., 20., 0., 99., -20., BOARD_LOW);
    let solder = &union(&solder.collect::<Vec<_>>()) ^ &below;
    // The shared tongue and contacts are drawn at the mouth of the outlet.
    let dy = socket::MOUTH - case::MOUTH;
    let [(steel, shell), package, (gold, tongue)] = mouth(0., case::THIN + case::AXIS, |_, _| {
        body.translate(0., dy, 0.)
    })
    .map(|(name, q)| (name, q.translate(0., -dy, 0.)));
    let solids = [
        (steel, shell),
        package,
        (gold, &tongue + &union(&pins.collect::<Vec<_>>())),
        (SOLDER, solder),
        ("XIAO black", pcb),
        ("Shield steel", shield),
    ];
    let id = format!("controller-{}", tag(site.design));
    let shape = "controller";
    model.shape(shape, || pieces(solids));
    let bare = ["XIAO black", "Shield steel", "Connector shield", "Package"];
    model.put(
        part("Controller", id),
        shape,
        tilted([x, 0., 0.], 0.),
        &bare,
    );
}

fn outlet(model: &mut Model, x: f64) {
    let solids = mouth(x, socket::SOCKET, |_, low| socket::shell(x, low));
    let at = tilted([x, 0., 0.], 0.);
    model.add(
        "USB-C outlet",
        "outlet-R".into(),
        "outlet",
        at,
        pieces(solids),
    );
}

/// A socket of a wired board.
fn inlet(model: &mut Model, x: f64, y: f64, id: &str) {
    let [half, high, deep] = jack::SHELL;
    // The shared tongue and contacts are drawn at the mouth of the outlet.
    let dy = socket::MOUTH - y;
    let solids = mouth(x, jack::AXIS, |axis, _| {
        port(
            x,
            axis,
            2. * half,
            high,
            socket::MOUTH - deep,
            socket::MOUTH,
            1.5,
        )
    })
    .map(|(name, q)| (name, q.translate(0., -dy, 0.)));
    let at = tilted([x, 0., 0.], 0.);
    model.add("USB-C socket", id.into(), "socket", at, pieces(solids));
}

/// The round jack for the other half.
fn round(model: &mut Model, x: f64, id: &str) {
    let solids = [("Package", case::link(0.))];
    let at = tilted([x, 0., 0.], 0.);
    model.add("3.5 mm jack", id.into(), "jack", at, pieces(solids));
}

fn key(model: &mut Model, site: &Site, k: &Key, (id, cap, own): &(String, M, bool)) {
    let named = |name, word: &str| part(name, format!("{word}-{id}")).of(id);
    let drawn = site.cap(k);
    let shape = prints::cap(&drawn).filter(|_| !own);
    let shape = shape.unwrap_or(format!("cap-{id}"));
    model.shape(&shape, || {
        pieces([(NYLON, cap.translate(-k.x, -k.y, 0.).simplify(0.05))])
    });
    model.put(
        named("Keycap", "keycap"),
        &shape,
        tilted([k.x, k.y, 0.], 0.),
        &[],
    );
    let [x, y] = site.design.dome(k);
    model.shape("dome", || pieces([("Rubber", dome())]));
    model.put(
        named("Dome", "dome"),
        "dome",
        tilted([x, y, SHEET_TOP], 0.),
        &[],
    );
    if let Some(wire) = drawn.wire {
        let ([y, z], [a, b]) = (wire.bar(drawn.space), case::hinge(&wire, drawn.space));
        let shape = format!("wire-{}u", drawn.units);
        model.shape(&shape, || {
            let q = case::wire(&drawn, [0., -y], 0.).expect("a wire");
            pieces([(STEEL, q.translate(0., 0., -z).simplify(0.03))])
        });
        let part = named("Wire", "wire").turns([a - y, b - z]);
        model.put(part, &shape, tilted([k.x, k.y + y, z], 0.), &[]);
    }
}

fn unit(model: &mut Model, unit: &Unit) -> Result<()> {
    let (site, design) = (&unit.site, unit.site.design);
    let frame = site.case.frame;
    let here = || tilted([0.; 3], 0.);
    model.print("Deck", "deck", here(), unit.deck.simplify(0.1));
    let base = frame.to_floor(&unit.base).simplify(0.05);
    model.print("Base", "base", level([0.; 3], 0.), base);
    for (k, cap) in site.real().zip(&unit.caps) {
        key(model, site, k, cap);
    }
    for (i, &([x, y], pass)) in design.screws.iter().enumerate() {
        let [head, nut] = heights(pass);
        model.screw(i, [x, y, head], [x, y, nut], 0.);
    }
    for (i, (c, bay)) in design.cells().iter().zip(&site.bays).enumerate() {
        let holder = Holder {
            x: c.x,
            turn: if c.side > 0. { 180. } else { 0. },
            back: cell::YC - cell::AIR_Y,
            door: if c.side > 0. { "right" } else { "left" },
            solder: &[-10.6, 13.2].map(|x| dvec3(-x * c.side, 0., 0.)),
            nut: [cell::DOOR_NUT, 0.],
        };
        model.bay(i, &bay.door, bay.screw, &holder);
    }
    let name = tag(design);
    for ((title, colour), (word, q)) in [("Contact foil", "Foil"), ("Rubber sheet", "Rubber")]
        .into_iter()
        .zip(case::layers(site, THIN))
    {
        let id = format!("{word}-{name}");
        model.add(
            title,
            id.clone(),
            &id,
            here(),
            pieces([(colour, q.simplify(0.1))]),
        );
    }
    let id = format!("board-{name}");
    model.add("Main board", id.clone(), &id, here(), board(site)?);
    if let Some(w) = design.wired() {
        if let Some(x) = w.computer {
            inlet(model, x, jack::MOUTH, &format!("socket-{name}"));
            model.port("usb", [x, jack::MOUTH, BOARD_LOW - jack::AXIS]);
        }
        if let Some(x) = w.service {
            inlet(model, x, jack::INSIDE, &format!("service-{name}"));
        }
        if let Some(x) = w.link {
            round(model, x, &format!("link-{name}"));
            model.port("halves", [x, round::MOUTH, BOARD_LOW - round::AXIS]);
        }
    }
    let Some(w) = design.wireless() else {
        return Ok(());
    };
    controller(model, site, w.module);
    if let Some(x) = w.outlet {
        outlet(model, x);
    }
    let switch = site.board.parts.iter().find(|p| p.id == "SW1");
    let [x, y] = switch.context("no switch")?.at;
    let knob = case::slider(w.switch);
    model.power(
        x,
        &knob,
        bought::slide_switch(0.),
        tilted([x, y, BOARD_LOW], 0.),
    );
    Ok(())
}

/// Name of a case in the names of its parts.
pub(crate) fn tag(design: &Design) -> &'static str {
    match design.side {
        "" => "S",
        side => side,
    }
}

pub fn write(designs: &[Design]) -> Result<()> {
    let first = designs.first().context("no case")?;
    let folder = fs::canonicalize(first.root)?;
    let product = folder.file_name().context("no folder")?.to_string_lossy();
    let widths: Vec<_> = designs.iter().map(|d| d.width() - 2. * EDGE).collect();
    let lefts = beside(&widths);
    let mut model = Model::new(tag(first), crate::frame(), lefts[0] - EDGE);
    model.floor_tilt = Some((crate::PIVOT, first.taper().atan()));
    for (design, left) in designs.iter().zip(lefts) {
        model.next(tag(design), crate::frame(), left - EDGE);
        unit(&mut model, &case::build(design)?)?;
    }
    model.write(&product)
}
