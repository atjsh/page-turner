//! What holds each part in the closed case exists, and a deck that comes out longer or shorter still fits.
use crate::assembly::Model;
use crate::case::*;
use anyhow::Result;
use cad::{M, TOUCH, block, overlap, sweep::*};
use keyboard::{D, seats};

/// A box in the key frame round x and y, with all heights.
fn near([x, end]: [f64; 2], [y, rear]: [f64; 2]) -> M {
    block(x, end, y, rear, -20., 20.)
}

/// Pushed `by` that much, each part must meet what holds it in every one of these places.
fn held(what: &str, q: &M, by: [f64; 3], holder: &M, places: &[M]) -> Report {
    let mut report = Report::new(format!("{what} held in {} places", places.len()));
    let hit = &q.translate(by[0], by[1], by[2]) ^ holder;
    for (i, place) in places.iter().enumerate() {
        let ok = overlap(&hit, place) > TOUCH;
        report.expect(ok, format!("{what}: nothing holds place {}", i + 1));
    }
    report
}

pub fn holds(m: &Model) -> Result<Vec<Report>> {
    let (base, deck) = (&m.all["base"], &m.all["deck"]);
    let w = m.case.width;
    let hooks = HOOKS.map(|x| near([x - 3., x + 3.], [88., 95.]));
    let mut reports = vec![held("deck up", deck, [0., 0., 1.], base, &hooks)];
    // The lip inside the wall, on each side at a place without lands and hooks.
    for (what, by, place) in [
        ("deck right", [1.4, 0., 0.], near([w - 5., w], [36., 48.])),
        ("deck left", [-1.4, 0., 0.], near([0., 5.], [36., 48.])),
        ("deck back", [0., 0.6, 0.], near([58., 70.], [D - 5., D])),
        ("deck forward", [0., -0.6, 0.], near([150., 190.], [0., 5.])),
    ] {
        reports.push(held(what, deck, by, base, &[place]));
    }
    let y = |from: f64, to: f64| {
        let f = m.case.frame.rear();
        [f + from, f + to]
    };
    let side = |s: f64, [a, b]: [f64; 2]| {
        let (a, b) = (PORT + s * a, PORT + s * b);
        [a.min(b), a.max(b)]
    };
    let both = |x: [f64; 2], y: [f64; 2]| [-1., 1.].map(|s| near(side(s, x), y));
    let module = &m.all["XIAO"];
    let shield = both([4.8, 6.8], y(-9., -4.));
    let front = both([4.8, 6.8], y(-25., -21.5));
    let feet = [
        both([4.3, 6.3], y(-23., -16.)),
        both([1.8, 3.5], y(-8., -1.5)),
    ];
    reports.push(held("XIAO up", module, [0., 0., 0.6], deck, &shield));
    reports.push(held("XIAO forward", module, [0., -0.6, 0.], deck, &front));
    let down = held("XIAO down", module, [0., 0., -0.4], base, &feet.concat());
    reports.push(down);
    for (what, by, holder, count) in [("board up", 0.6, deck, 4), ("board down", -0.3, base, 7)] {
        let hit = &m.all["board"].translate(0., 0., by) ^ holder;
        let found = hit
            .decompose()
            .iter()
            .filter(|q| q.volume() > TOUCH)
            .count();
        let mut report = Report::new(format!("{what} held in {count} places"));
        report.expect(found == count, format!("{what}: {found} places"));
        reports.push(report);
    }
    let mut sockets = Report::new("sockets and stabilisers on their feet");
    for key in m.keys() {
        let [x, y] = key.stem;
        // The key over the USB port has no foot.
        if (x - PORT).abs() < 10. && y > 75. {
            continue;
        }
        let q = seats::socket(x, y, key.turn, lift(key)).translate(0., 0., -0.6);
        sockets.expect(overlap(&q, base) > TOUCH, format!("socket of {}", key.id));
        for u in key.stabiliser.into_iter().flatten() {
            let q = m.all["stabilisers"].translate(0., 0., -0.4);
            let place = near([u - 4., u + 4.], [y - 12., y + 12.]);
            let ok = overlap(&(&q ^ &place), base) > TOUCH;
            sockets.expect(ok, format!("stabiliser of {} at {u:.1}", key.id));
        }
    }
    reports.push(sockets);
    let mut posts = Report::new("Posts under the deck");
    for [x, y] in POSTS {
        let place = near([x - 3., x + 3.], [y - 2.4, y + 2.4]);
        let post = base ^ &place;
        let gap = post.min_gap(&(deck ^ &place), 2.);
        posts.notes.push(format!("{x} {y}: {gap:.3} mm"));
        posts.expect(
            (0.30..0.45).contains(&(gap + 1e-5)),
            format!("post at x{x}: {gap:.3} mm"),
        );
    }
    reports.push(posts);
    Ok(reports)
}

/// A long print can shrink more or less than its partner. The deck is fixed in the middle.
pub fn length(m: &Model) -> Result<Vec<Report>> {
    let mut report = Report::new("Deck 0.45 % longer and shorter than the base");
    let still = joined(&only(&m.all, &["base", "screws", "nuts", "slider"]));
    let deck = &m.all["deck"];
    for s in [-0.0045, 0.0045] {
        let q = deck.translate(-PORT, 0., 0.).scale(1. + s, 1., 1.);
        let volume = overlap(&q.translate(PORT, 0., 0.), &still);
        report.expect(
            volume < TOUCH,
            format!("{:+.2} %: {volume:.4} mm³", 100. * s),
        );
    }
    Ok(vec![report])
}

/// The slider covers its opening in the rear wall at both ends of its way.
pub fn opening(m: &Model) -> Result<Vec<Report>> {
    let mut report = Report::new("Opening of the slider covered");
    let f = m.case.frame.rear();
    let x = low(&m.floor["slider"])?[0];
    let wall = block(x - 6., x + 18., f - 0.6, f - 0.5, 2.5, 7.);
    let hole = &wall - &m.floor["base"];
    let slider = &m.floor["slider"];
    let (front, rear) = (low(slider)?[1], high(slider)?[1]);
    for way in [0., 1.5] {
        // One flat face of the slider behind the wall covers the whole hole.
        let open = cad::linspace(front, rear.min(f - 1.), 40).map(|y| {
            let hole = hole.translate(-way, y + 0.05 - (f - 0.6), 0.);
            (&hole - slider).volume() / 0.1
        });
        let open = open.fold(f64::MAX, f64::min);
        report.expect(open < 0.001, format!("{open:.3} mm² open at {way}"));
    }
    Ok(vec![report])
}
