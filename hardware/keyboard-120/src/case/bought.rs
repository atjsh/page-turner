//! Board and bought parts in the case, and the printed slider of the power switch.
use super::*;
use crate::{
    board::foot::socket::{self, BODY, SOCKET},
    cut,
    measured::{FOIL, FOOT},
};
use keyboard::{cyl, fasteners};

/// XIAO nRF52840, soldered flat with its face down, its port in the rear wall.
fn module(x: f64) -> [(&'static str, M); 3] {
    let z = BOARD_LOW;
    [
        ("module", prism(&rect(17.8, 21., x, 82.8, 1.9), z - 1.3, z)),
        (
            "shield",
            block(x - 6.3, x + 6.3, 75.7, 86.3, z - 3.3, z - 1.3),
        ),
        ("shell", port(x, z - PORT, 9., 3.2, 87.2, 94.55, 1.5)),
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
    let axis = BOARD_LOW - PORT;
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
    let mut others = Parts::new();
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
    if let Some(w) = design.wireless() {
        for (n, q) in module(w.module) {
            put(n.into(), q);
        }
        let x = w.switch;
        put("slider".into(), slider(x));
        let switch = &block(x - 3.35, x + 3.35, 90., 92.1, z - 1.4, z)
            + &block(x + 0.1, x + 1.4, 92., 93.3, z - 1.2, z - 0.1);
        put("switch".into(), switch);
        if let Some(x) = w.outlet {
            put("outlet".into(), outlet(x));
        }
    }
    if let Some(w) = design.wired() {
        if let Some(x) = w.computer {
            put("socket".into(), wired::socket(x));
        }
        put("link".into(), wired::link(w.link));
    }
    for k in site.real() {
        if let Some(q) = wire(&site.cap(k), [k.x, k.y], 0.) {
            put(format!("wire {}", k.id), q);
        }
    }
    others
}
