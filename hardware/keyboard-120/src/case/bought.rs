//! Board and bought parts in the case, and the printed slider of the power switch.
use super::*;
use crate::{
    board::foot::socket::{self, BODY, SOCKET},
    cut,
    measured::{FOIL, FOOT},
};
use keyboard::{cyl, fasteners};

/// XIAO nRF52840, soldered flat with its face down, its port in the rear wall.
pub(crate) fn module(x: f64, thickness: f64) -> [(&'static str, M); 3] {
    let z = BOARD_LOW;
    let y = crate::board::MODULE;
    let face = z - thickness;
    [
        ("module", prism(&rect(17.8, 21., x, y, 1.9), face, z)),
        (
            "shield",
            block(x - 6.3, x + 6.3, y - 7.06, y + 3.55, face - 2., face),
        ),
        (
            "shell",
            port(x, face - AXIS, 9., 2. * AXIS, y + 4.64, MOUTH, 1.25),
        ),
    ]
}
/// The USB socket under the board.
fn outlet(x: f64) -> M {
    let z = BOARD_LOW;
    let mut all = vec![
        block(x - 5., x + 5., 86.7, 93.35, z - BODY, z),
        block(x - 4., x + 4., 85.9, 86.8, z - 0.5, z),
        port(x, z - SOCKET, 8.94, 3.2, 93.3, 94.55, 1.5),
    ];
    let legs = socket::legs()
        .into_iter()
        .map(|[a, y]| cyl(x + a, y, 0.7, z - 0.5, BOARD_TOP + 0.3));
    all.extend(legs);
    union(&all)
}
/// The knob of the power switch at x with the lever at ON.
pub fn slider(x: f64) -> M {
    let axis = BOARD_LOW - SWITCH_DROP;
    let q = &knob::knob(x, axis, 93.3, Y + 1.2)
        + &block(x - 5.2, x + 5.2, 92.45, 93.32, axis - 1.9, BOARD_LOW + 0.4);
    let slot = block(
        x - 0.05,
        x + 1.55,
        90.,
        93.4,
        BOARD_LOW - 1.4,
        BOARD_LOW + 0.5,
    );
    &q - &slot
}

/// Holes of the sheet for its domes.
pub const HOLE: f64 = FOOT.mm - 0.5;
/// Foil with its spacer, `air` over the board, and the sheet over them without the feet of its domes, as they are cut.
pub fn layers(site: &Site, air: f64) -> [(&'static str, M); 2] {
    let foil = BOARD_TOP + FOIL.mm;
    let all = cut::sheet(site.design).expect("the keys of the design");
    let all = all.iter().fold(C::empty(), |a, q| &a + q);
    let mut sheet = all.clone();
    for k in site.real() {
        let [x, y] = site.design.dome(k);
        sheet = &sheet - &C::circle(HOLE / 2., 72).translate(x, y);
    }
    [
        ("foil", prism(&all, BOARD_TOP + air, foil)),
        ("sheet", prism(&sheet, foil, SHEET_TOP)),
    ]
}

pub fn bought(site: &Site) -> Parts {
    let (design, z) = (site.design, BOARD_LOW);
    let mut others: Parts = module(design.module, THIN)
        .map(|(n, q)| (n.to_owned(), q))
        .into();
    let mut put = |n: String, q: M| {
        others.insert(n, q);
    };
    put("board".into(), site.board.solid(BOARD_LOW, BOARD_TOP));
    for (n, q) in layers(site, 0.) {
        put(n.into(), q);
    }
    for (i, b) in site.bays.iter().enumerate() {
        for (n, q) in &b.bought {
            put(format!("{n} {i}"), q.clone());
        }
    }
    for (i, &([x, y], pass)) in design.screws.iter().enumerate() {
        let [head, low] = heights(pass);
        let screw = fasteners::screw(0., 0., 0.).rotate(180., 0., 0.);
        put(format!("screw {i}"), screw.translate(x, y, head));
        let nut = fasteners::nut(3.2, 1.3);
        put(format!("nut {i}"), nut.translate(x, y, low));
    }
    let x = design.switch;
    put("slider".into(), slider(x));
    let switch = &block(x - 3.35, x + 3.35, 90., 92.1, z - 1.4, z)
        + &block(x + 0.1, x + 1.4, 92., 93.3, z - 1.2, z - 0.1);
    put("switch".into(), switch);
    if let Some(x) = design.outlet {
        put("outlet".into(), outlet(x));
    }
    for k in site.real() {
        if let Some(q) = wire(&site.cap(k), [k.x, k.y], 0.) {
            put(format!("wire {}", k.id), q);
        }
    }
    others
}
