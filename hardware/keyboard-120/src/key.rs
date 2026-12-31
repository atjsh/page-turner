//! The key: an eight-sided tube of the deck round the dome guides the cap, which slides on the outside of it with a
//! sleeve. Four legs of the sleeve reach through the deck to the sheet beside the dome, two tongues hook into the
//! tube. A collar in the tube holds the ring of the cap.
use crate::{measured::*, stack::*};
use cad::*;
use keyboard::U;

/// Half of the sleeve inside and the cut of its corners. The tube is smaller by the gap, so that every cap goes on
/// every guide.
const SLIDE: f64 = 6.0;
const CORNER: f64 = 1.5;
/// Half of the tube inside, and its wall.
const BORE: f64 = 4.8;
const WALL: f64 = 0.9;
/// Half of the sleeve outside.
pub const SLEEVE: f64 = 6.9;
/// The legs begin here, beside the middle of a side.
const LEG: f64 = 3.8;
/// Half width of a tongue and the room beside it.
const TONGUE: f64 = 1.25;
const SLIT: f64 = 0.40;
/// The tongue hangs from the roof inside the crown, so that it is long enough to bend. The tube steps back for it.
const SPRING: f64 = 0.80;
const FACE: f64 = 4.90;
/// How far a hook reaches under the bridge of the tube.
const HOOK: f64 = 0.40;
/// Room round the legs in the deck: more than the gap, so that a leaning cap does not meet the deck first.
pub const ROOM: f64 = 0.50;
/// Top of the return walls' lower end, over the slope of the dome.
const STEP: f64 = 2.4;
/// Hole of the collar, and how far the guide steps back over the legs.
const COLLAR: f64 = 6.0;
const BACK: f64 = 0.3;
/// Where the corners of the tube reach highest under the dish.
pub const CORNERS: f64 = 5.7;
/// Radius of the dish of a cap of one unit at its edge.
const DISH: f64 = 6.85;

/// A square of half `h` with its corners cut by `c`.
fn eight(h: f64, c: f64) -> Vec<[f64; 2]> {
    let k = h - c;
    vec![
        [h, -k],
        [h, k],
        [k, h],
        [-k, h],
        [-h, k],
        [-h, -k],
        [-k, -h],
        [k, -h],
    ]
}
fn octagon(h: f64, c: f64) -> C {
    C::from_simple_polygon(&eight(h, c))
}
/// The sleeve inside, larger by `by`.
fn slide(by: f64) -> C {
    octagon(SLIDE + by, CORNER + by * (2. - 2f64.sqrt()))
}
fn both(q: &M) -> M {
    q + &q.rotate(0., 0., 180.)
}
fn four(q: &M) -> M {
    union(&[0., 90., 180., 270.].map(|a| q.rotate(0., 0., a)))
}
fn wide(half: f64, z: f64, top: f64) -> M {
    block(-half, half, -half, half, z, top)
}

/// A cylinder along y that touches z with its lowest line and rises by `sag` at `half`.
pub fn dish(half: f64, sag: f64, z: f64) -> M {
    let r = half * half / (2. * sag) + sag / 2.;
    M::cylinder(80., r, r, 360, true)
        .rotate(90., 0., 0.)
        .translate(0., 0., z + r)
}
/// Height of the dish of a cap of one unit at x over its middle.
pub fn rise(x: f64) -> f64 {
    let r = DISH.powi(2) / (2. * SAG) + SAG / 2.;
    r - (r * r - x * x).sqrt()
}

/// The tube with its windows, and what it needs cut from the deck round it.
pub struct Guide {
    pub tube: M,
    pub cut: M,
}
/// Lower edge of the bridge above a window.
fn bridge(f: &Fit) -> f64 {
    f.guide() - 1.12
}
pub fn guide(f: &Fit) -> Guide {
    let top = f.guide();
    let outside = slide(-f.gap);
    let w = TONGUE + SLIT;
    let back = FACE - f.gap;
    let notch =
        |x: f64, w: f64| &rect(9., 2. * w, x + 4.5, 0., 0.) + &rect(9., 2. * w, -x - 4.5, 0., 0.);
    let behind = notch(back - WALL, w + WALL);
    let inside = &octagon(BORE, 0.8) - &behind;
    let mut tube =
        &prism(&(&outside - &notch(back, w)), SHEET_TOP, top) - &prism(&inside, STEP, 20.);
    tube.cut(&prism(&octagon(BORE, 0.8), -9., STEP));
    // Stepped back above, and thicker inside, where the dome is narrow.
    let narrow = slide(-f.gap - BACK);
    let lining = &prism(&narrow, SHEET_TOP + 3.6, top)
        - &prism(&(&octagon(BORE - BACK - 0.05, 0.75) + &behind), 0., 20.);
    tube.add(&lining);
    tube.cut(&(&prism(&octagon(9., 1.), SHEET_TOP + 4.1, 20.) - &prism(&narrow, 0., 21.)));
    // The rim follows the dish of the cap, so that the corners reach higher than the middle.
    let low = top - rise(CORNERS);
    tube.cut(&(&wide(9., low, 20.) ^ &dish(DISH, SAG, low)));
    // Lead for the cap.
    let half = SLIDE - f.gap;
    let lead = loft(&[
        (eight(half, CORNER), top - 0.3),
        (eight(half - 0.2, CORNER), top),
        (eight(half - 0.2, CORNER), top + 1.),
    ]);
    tube.cut(&(&prism(&octagon(9., 1.), top - 0.3, 20.) - &lead));
    // Room for the foot of the dome, which may stand off the middle.
    let foot = FOOT.mm / 2. + PLACE;
    tube.cut(&union(&[
        rod(0., 0., 2. * foot, -9., DECK),
        M::cylinder(0.9, foot, BORE, 72, false).translate(0., 0., DECK),
    ]));
    let window = &block(BORE - 1., 20., -w, w, -9., STEP)
        + &block(back - WALL - 1., 20., -w, w, STEP, bridge(f));
    tube.cut(&both(&window));
    tube.add(&collar(f, w));

    let edge = SLEEVE + ROOM;
    let (a, b, up) = (LEG - ROOM, SLIDE - f.gap, DECK + 0.1);
    let leg = &block(a, edge, a, edge, -9., up)
        + &union(&[
            block(b, edge, a, edge, -9., up),
            block(a, edge, b, edge, -9., up),
        ]);
    let slot = block(BORE - 1., edge, -w, w, -9., up);
    // The air channels of the sheet run crosswise under the deck, in pairs, and stay free.
    let air = block(-U / 2., U / 2., -2.2, 2.2, -9., SHEET_TOP + 0.3);
    let air = &air + &air.rotate(0., 0., 90.);
    tube.cut(&air);
    let cut = union(&[four(&leg), both(&slot), prism(&outside, -9., up), air]);
    Guide { tube, cut }
}
/// The collar on its webs, open where the hooks of the cap pass.
fn collar(f: &Fit, w: f64) -> M {
    let (z, end) = (SHEET_TOP + 4.95, SHEET_TOP + 6.35);
    let bar = block(-0.7, 0.7, -6.2, 6.2, z, end);
    let web = &block(-1.5, 1.5, -5., 5., z, end)
        + &(&bar.rotate(0., 0., 45.) + &bar.rotate(0., 0., -45.));
    let mut collar = &rod(0., 0., 7.8, z, end) + &(&web ^ &prism(&octagon(BORE, 0.8), z, end));
    let hole = COLLAR - 2. * f.tight;
    collar.cut(&both(&block(3.8, 9., -w, w, 0., 20.)));
    let lead = M::cylinder(0.41, hole / 2., hole / 2. + 0.4, 72, false);
    collar.cut(&(&rod(0., 0., hole, 0., 20.) + &lead.translate(0., 0., end - 0.4)));
    collar
}

/// Keys of this width have a wall of the deck outside the sleeve on both sides, `SIDES` long to front and rear.
/// It holds the cap when it is pressed at its end.
pub const SIDED: f64 = 1.5;
pub const SIDES: f64 = 4.0;
pub fn sides(f: &Fit) -> M {
    let (a, b, top) = (
        SLEEVE + f.gap - f.tight,
        SLEEVE + f.gap + 1.0,
        f.guide() - 0.05,
    );
    let low = SHEET_TOP + 1.;
    let wall = [[a, low], [b, low], [b, top], [a + 0.2, top], [a, top - 0.3]];
    both(&along_y(&wall, -SIDES, SIDES))
}

/// The sleeve of a cap inside.
pub fn slot(f: &Fit) -> C {
    slide(-f.tight)
}
/// Sleeve, legs, tongues and ring of a cap up to `top`, not yet cut by the roof.
pub fn inside(f: &Fit, top: f64) -> M {
    &sleeve(f, top) + &hooks(f, top)
}
fn sleeve(f: &Fit, top: f64) -> M {
    let outer = octagon(SLEEVE, 1.5);
    let inner = prism(&slot(f), -9., top + 1.);
    let sleeve = &prism(&outer, f.skirt(), top) - &inner;
    // The four corners of the sleeve go on as legs.
    let span = |s: f64| [(s * LEG).min(s * 9.), (s * LEG).max(s * 9.)];
    let beside = union(&[-1., 1.].map(|s| {
        let [a, b] = span(s);
        block(a, b, -9., 9., -9., 20.)
    }));
    let behind = union(&[-1., 1.].map(|s| {
        let [a, b] = span(s);
        block(-9., 9., a, b, -9., 20.)
    }));
    let leg = &(&(&prism(&outer, f.leg(), top) - &inner) ^ &beside) ^ &behind;
    let mut q = &sleeve + &leg;
    // Room for the tongues.
    let w = TONGUE + SLIT;
    q.cut(&both(&block(5., 6.1, -w, w, -9., f.over() - 0.1)));
    q.cut(&both(&block(5., 9., -w, w, -9., f.guide() + 1.1)));
    let ring = &rod(0., 0., RING.mm, f.ring(), top) - &rod(0., 0., 3.2, -9., top + 1.);
    q.add(&ring);
    q
}
/// Tongues with a hook that lets go by a pull.
fn hooks(f: &Fit, top: f64) -> M {
    let (z, tip) = (bridge(f) - 0.05, FACE - FIT.gap - HOOK);
    let end = z - HOOK - 0.15;
    // Anticlockwise.
    let tongue = [
        [FACE, top],
        [FACE, z],
        [tip + HOOK, z],
        [tip, z - HOOK],
        [tip, end],
        [FACE, end - (FACE - tip)],
        [FACE + SPRING, end - (FACE - tip)],
        [FACE + SPRING, top],
    ];
    both(&along_y(&tongue, -TONGUE, TONGUE))
}
