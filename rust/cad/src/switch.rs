//! Kailh Islet CPG1353S01D01-07, seen from the keys with terminals at the left.
use crate::*;
use anyhow::ensure;
use std::sync::LazyLock;

/// From key to key.
pub const PITCH: f64 = 19.05;
pub const SEAT: f64 = 2.20;
pub const HEIGHT: f64 = 8.60;
pub const PINS: [[f64; 2]; 2] = [[-3.80, 5.00], [-5.90, 0.]];
const PEG: f64 = 2.4;
const SIDES: i32 = 16;

fn disc(r: f64, z: f64, end: f64) -> M {
    M::cylinder(end - z, r, r, SIDES, false).translate(0., 0., z)
}
fn rounded(half: f64, r: f64) -> C {
    let w = 2. * (half - r);
    offset(&C::square(w, w, true), r, 8)
}
fn skirt(clips: &M) -> M {
    // Four shoulders on the plate, two spring catches below it.
    let rim = &(&rounded(7.5, 1.05) - &C::square(16., 5., true)) - &C::square(10., 16., true);
    let mut case = &prism(&rounded(6.975, 0.95), 0., 3.) + &prism(&rim, SEAT, 3.);
    let tab = (&block(-1.1, 1.1, 6.75, 7.25, 0.70, 0.85)
        + &block(-1.1, 1.1, 6.75, 6.975, 0.18, 0.20))
        .hull();
    for sign in [-1., 1.] {
        case = &case + &tab.scale(1., sign, 1.)
    }
    case = &case - &block(3.53, 6.33, -2.75, 2.75, -1., 4.);
    &(&case - &disc(3.4, 0.5, 4.)) - clips
}
pub fn peg() -> M {
    M::revolve(
        &C::from_simple_polygon(&[[0., -3.3], [1.70, -3.3], [PEG, -2.5], [PEG, 0.], [0., 0.]]),
        SIDES,
        360.,
    )
}
fn clips() -> M {
    let mut arms = vec![];
    for x in [-2.25, 2.25] {
        let arm = &block(x - 0.9, x + 0.9, 6.64, 6.975, 2.05, 3.)
            - &block(x - 0.57, x + 0.57, 6.6, 7.1, 2.25, 2.81);
        let back = arm.mirror([0., 1., 0.]);
        arms.extend([arm, back]);
    }
    union(&arms)
}
fn cover(clips: &M) -> M {
    let lo = prism(&rounded(6.90, 0.85), 3., 3.8);
    let top = prism(&rounded(6.23, 0.40), 5.29, 5.3);
    let shell = &(&lo + &top).hull()
        + &M::cylinder(5.7 - 5.3, 4.10, 3.86, SIDES, false).translate(0., 0., 5.3);
    let hollow = &shell - &block(-6.05, 6.05, -5.85, 5.85, 2., 4.45);
    &(&hollow - &disc(3.38, 4., 6.)) + clips
}
/// Above the socket tray, turned by `turn` degrees. The peg and terminals below it are left out.
pub fn housing(turn: f64) -> M {
    let arms = clips();
    (&skirt(&arms) + &cover(&arms)).rotate(0., 0., turn)
}
pub fn wall() -> M {
    &disc(3.25, 5., HEIGHT) - &disc(2.85, 4.9, HEIGHT + 0.1)
}
pub fn cross() -> M {
    let mut arm = block(-2., 2., -0.54, 0.54, 5., HEIGHT);
    for x in [-1.2, 1.2] {
        arm = &arm + &block(x - 0.13, x + 0.13, -0.65, 0.65, 5., 8.30)
    }
    &arm + &arm.rotate(0., 0., 90.)
}
fn stem(wall: &M, cross: &M) -> M {
    &(&disc(3.25, 4.65, 5.) + wall) + cross
}
fn pins() -> M {
    let mut contacts = vec![];
    for ([x, y], t) in PINS.into_iter().zip([0.4, 0.2]) {
        let tip = block(-t / 2., t / 2., -0.15, 0.15, -3., -2.95);
        let foot = block(-t / 2., t / 2., -0.4, 0.4, -2.4, -2.3);
        let pin = &(&tip + &foot).hull() + &block(-t / 2., t / 2., -0.4, 0.4, -2.3, 0.);
        contacts.push(pin.translate(x, y, 0.))
    }
    contacts.push(block(-5.95, -5.55, -4.2, 4.8, 3., 3.6));
    contacts.push(block(-4.05, -3.65, 0.7, 5.4, 3., 3.5));
    union(&contacts)
}

static PARTS: LazyLock<Parts> = LazyLock::new(|| {
    // A shape still in use is joined as a whole, otherwise by its pieces. That changes the triangles
    // of the stem, which must be those in page-turner-air.blend, so keep these three to the end.
    let (arms, wall, cross) = (clips(), wall(), cross());
    [
        ("Base", &skirt(&arms) + &peg()),
        ("Cover", cover(&arms)),
        ("Stem", stem(&wall, &cross)),
        ("Pins", pins()),
    ]
    .map(|(name, q)| (name.into(), q.as_original(-1).simplify(0.001)))
    .into()
});
pub fn parts() -> &'static Parts {
    &PARTS
}

pub fn on_board(footprint: &Part, surface: f64) -> Result<Parts> {
    let pad = |n: &str| {
        footprint
            .pads
            .iter()
            .find(|p| p.number == n)
            .context("Missing switch pad")
    };
    let p = pad("2")?;
    let turns = ((footprint.y - p.y).atan2(footprint.x - p.x).to_degrees() / 90.).round() as i32;
    for ([mut x, mut y], p) in PINS.into_iter().zip([pad("1")?, pad("2")?]) {
        for _ in 0..turns.rem_euclid(4) {
            (x, y) = (-y, x)
        }
        ensure!(
            (x + footprint.x - p.x).hypot(y + footprint.y - p.y) < 1e-5
                && !p.drill.is_empty()
                && p.drill.iter().all(|d| *d >= 1.20),
            "Switch terminal does not fit pad {}",
            p.number
        );
    }
    let place = |q: &M| {
        q.rotate(0., 0., turns as f64 * 90.)
            .translate(footprint.x, footprint.y, surface)
    };
    Ok(parts().iter().map(|(k, q)| (k.clone(), place(q))).collect())
}
