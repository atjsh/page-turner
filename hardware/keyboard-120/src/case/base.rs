//! The base: floor, walls and the posts under the board.
use super::*;
use crate::board::foot::socket::{BODY, SOCKET};
use keyboard::{cyl, fasteners, seats};

/// Thicker floor between the cells and the XIAO: from y, to y, thickness.
const FLOOR: [f64; 3] = [34., 70., 1.5];
/// Air under the body of the USB socket.
const UNDER: f64 = 0.17;

/// Lip of the base between the wall and the deck.
fn lip(case: &Case) -> M {
    &shell::ring(case, 1.41, -1.0, LIP_TOP, 1.51) - &shell::ring(case, 2.24, -2., 1., 0.9)
}

pub fn base(site: &Site) -> M {
    let (design, case, w) = (site.design, &site.case, site.case.width);
    let frame = &case.frame;
    let mut base = shell::pan(case, &[]);
    let thick = block(1.5, w - 1.5, FLOOR[0], FLOOR[1], 0.5, FLOOR[2]);
    base.add(&frame.from_floor(&thick));
    let mut rim = lip(case);
    rim.cut(&all_swept(site));
    base.add(&rim);
    base = base.trim_by_plane([0., 0., -1.], -RIM);
    // Room for the band behind the rim.
    let room =
        &joint(case, 0.31, LIP_TOP) + &shell::ring(case, caps::APRON - 0.31, RIM - 0.001, 9., 1.51);
    base.cut(&(&room - &shell::ring(case, 2.7, -9., 10., 0.4)));

    let inner = shell::ring(case, 1.7, -20., 20., 1.);
    let floor = frame.from_floor(&block(-9., w + 9., -9., 120., 0.5, 40.));
    base.add(&(&(&union(&stands(site)) ^ &inner) ^ &floor));
    for (&[x, y], turn) in design.screws.iter().zip(TURNS) {
        base.cut(&cyl(x, y, 1.0, HEAD - 5.35, 9.));
        if y < 40. {
            // Too little room over the floor: the nut goes in from below.
            let across = 3.5 / 3f64.sqrt();
            let hex = M::cylinder(20., across, across, 6, false);
            base.cut(&hex.translate(x, y, NUT + 1.4 - 20.));
        } else {
            let nut = fasteners::nut(3.62, 1.5).hull();
            let slot = &block(-1.0, 6., -1.81, 1.81, NUT - 0.1, NUT + 1.4)
                + &nut.translate(0., 0., NUT - 0.1);
            base.cut(&slot.rotate(0., 0., turn).translate(x, y, 0.));
        }
    }
    for &x in design.hooks {
        let [_, ledge] = fasteners::hook(x);
        base.add(&ledge);
    }
    for b in &site.bays {
        base.cut(&b.opening);
        base.cut(&b.slot);
        base.add(&b.ledge);
    }

    // Openings of the rear wall.
    let (x, axis, end) = (design.module, BOARD_LOW - PORT, Y + 3.);
    base.cut(&port(x, axis, 10.36, 4.22, 91.5, end, 1.72));
    let behind = |x: f64, x2: f64, z: f64, top: f64| {
        let (z, top) = (BOARD_LOW + z, BOARD_LOW + top);
        block(x, x2, 90., 93.65, z, top)
    };
    // The end of the module needs room when the board sits 0.3 too far to the rear.
    base.cut(&behind(x - 9.3, x + 9.3, -1.7, 0.1));
    let x = design.switch;
    base.cut(&behind(x - 0.3, x + 1.8, -1.6, 0.1));
    base.cut(&knob::opening(x, axis, 91., end));
    if let Some(x) = design.outlet {
        base.cut(&port(x, BOARD_LOW - SOCKET, 10.36, 4.22, 91.5, end, 1.72));
        base.cut(&behind(x - 5.35, x + 5.35, -BODY - UNDER, 0.));
        base.cut(&behind(x - 6.3, x + 6.3, -0.1, BOARD));
        base.cut(&frame.from_floor(&block(x - 5.45, x + 5.45, 86.2, 90.3, 0.8, 3.)));
    }
    base.simplify(0.001)
}
/// Side to which the slot of each nut opens.
const TURNS: [f64; 8] = [0., 180., 90., 0., 180., 180., 0., 180.];

/// What the board and the XIAO rest on.
fn stands(site: &Site) -> Vec<M> {
    let design = site.design;
    let mut stands = vec![];
    // A post under every dome.
    for k in site.real() {
        let [x, y] = design.dome(k);
        let under = |a: f64, half: f64| (x - a).abs() < half && y > 70.;
        if under(design.module, 13.) || design.outlet.is_some_and(|a| under(a, 10.)) {
            continue;
        }
        let y = if y > 80. { y - 1.2 } else { y };
        stands.push(seats::post(&site.case, x, y, BOARD_LOW));
    }
    let mut add = |x: f64, x2: f64, y: f64, y2: f64, deep: f64| {
        stands.push(block(x, x2, y, y2, -20., BOARD_LOW - deep));
    };
    // Under the shield of the XIAO, and a rib that takes the push of a plug.
    let x = design.module;
    add(x - 4., x + 4., 78., 84., 3.3);
    add(x - 7., x + 7., 70.6, 71.95, 0.);
    add(x - 7., x + 7., 70.8, 74., 3.5);
    if let Some(x) = design.outlet {
        // A seat on each side of the socket takes the push of a plug from the side and from above.
        add(x - 7.45, x - 5.95, 86., 91., 0.);
        add(x + 6.15, x + 7.95, 86., 91., 0.);
        // Under its front, so that the case takes the pull of a hanging cable.
        add(x - 4.35, x + 4.35, 90.8, 93., BODY + UNDER);
    }
    let posts = design.screws.iter();
    stands.extend(posts.map(|&[x, y]| cyl(x, y, 3.1, -20., BOARD_LOW)));
    stands
}
