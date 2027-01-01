//! How the keys move, and how the parts go together.
use super::{hit, parts};
use crate::{
    Module,
    case::Unit,
    mx::{self, TRAVEL},
};
use cad::{M, TOUCH, block, overlap, union};
use keyboard::D;
use rayon::prelude::*;

/// Every cap on its way down, on its own stem and beside its neighbours, which stay up.
pub fn keys(u: &Unit) -> Vec<String> {
    let still = ["switches", "stabilisers"].map(|n| u.bought[n].clone());
    let still = union(&[
        u.base.clone(),
        u.deck.clone(),
        u.board.clone(),
        union(&still),
    ]);
    let real: Vec<_> = u.site.real().collect();
    let check = |i: usize| {
        let (id, cap) = &u.caps[i];
        let mut bad = vec![];
        for down in [0., 2., TRAVEL, TRAVEL + 0.15] {
            let what = format!("cap {id} pressed by {down}");
            bad.extend(hit(&what, &cap.translate(0., 0., -down), &still, TOUCH));
        }
        // The arms are pressed into a narrower slot: only more than that counts.
        let grip = if real[i].stabiliser.is_some() {
            3.6
        } else {
            1.2
        };
        bad.extend(hit(
            &format!("cap {id} and its stem"),
            cap,
            &u.stems[i],
            grip,
        ));
        for (j, (other, q)) in u.caps.iter().enumerate() {
            let meets = |down: f64| overlap(&cap.translate(0., 0., -down), q) > TOUCH;
            if j != i && [0., TRAVEL].into_iter().any(meets) {
                bad.push(format!("cap {id} and cap {other}"));
            }
        }
        bad
    };
    (0..real.len()).into_par_iter().flat_map(check).collect()
}

/// The caps also clear the housing of another make, 0.2 wider on all sides and 0.3 higher.
pub fn housings(u: &Unit) -> Vec<String> {
    let collar = block(-3.5, 3.5, -2.9, 2.9, mx::PLATE, 20.);
    let housing = &mx::upper([0.2, 0.3]) - &collar;
    let check = |(k, (id, cap)): (_, &(String, M))| {
        let k: &keyboard::keys::Key = k;
        let q = housing
            .rotate(0., 0., k.turn.into())
            .translate(k.stem[0], k.stem[1], TRAVEL);
        hit(
            &format!("cap {id} pressed and a larger housing"),
            cap,
            &q,
            0.06,
        )
    };
    u.site.real().zip(&u.caps).filter_map(check).collect()
}

/// Caps lean on their stems by 1.5 degrees to eight sides.
pub fn lean(u: &Unit) -> Vec<String> {
    let still = ["switches", "stabilisers"].map(|n| u.bought[n].clone());
    let still = union(&[u.base.clone(), u.deck.clone(), union(&still)]);
    let real: Vec<_> = u.site.real().collect();
    let check = |i: usize| {
        let [x, y] = real[i].stem;
        let (id, cap) = &u.caps[i];
        let mut bad = vec![];
        for a in (0..8).map(|n| f64::from(n) * 45.) {
            // A stabiliser holds the long direction.
            if real[i].stabiliser.is_some() && a % 180. != 90. {
                continue;
            }
            for down in [0., 2., 3.8] {
                let q = cap
                    .translate(-x, -y, -9.)
                    .rotate(0., 0., -a)
                    .rotate(0., 1.5, 0.);
                let q = q.rotate(0., 0., a).translate(x, y, 9. - down);
                let what = format!("cap {id} leaning to {a} degrees, pressed by {down}");
                bad.extend(hit(&what, &q, &still, TOUCH));
                for (j, (other, p)) in u.caps.iter().enumerate() {
                    if j != i && overlap(&q, p) > TOUCH {
                        bad.push(format!("{what}, and cap {other}"));
                    }
                }
            }
        }
        bad
    };
    (0..real.len()).into_par_iter().flat_map(check).collect()
}

/// The deck with the board and all it carries turns into the base, rear edge first, past the XIAO.
pub fn unit(u: &Unit) -> Vec<String> {
    let all = parts(u);
    let module = ["inboard", "inshield", "inshell", "base", "slider"].map(|n| all[n].clone());
    let still = union(&module);
    let moving = [
        "deck",
        "board",
        "switches",
        "sockets",
        "stabilisers",
        "wire arms",
        "outlet",
        "parts",
        "power switch",
    ];
    // The upper half of the deck never comes near the base.
    let low = |q: &M| q.trim_by_plane([0., 0., -1.], -1.6);
    let moving: Vec<_> = moving.iter().filter_map(|n| all.get(*n)).map(low).collect();
    let (y, z) = (D - 1.6, 0.42);
    let check = |&a: &f64| {
        // A small free slide towards the front and up.
        let slides = [0., 0.15, 0.3, 0.45, 0.6];
        let lifts = [0., 0.3, 0.6, 1.0, 1.5];
        let free = slides.iter().any(|s| {
            lifts.iter().any(|up| {
                moving.iter().all(|q| {
                    let q = q.translate(0., -y, -z).rotate(-a, 0., 0.);
                    overlap(&q.translate(0., y - s, z + up), &still) < 0.01
                })
            })
        });
        (!free).then(|| format!("the deck does not pass the base at {a} degrees"))
    };
    let angles = [14., 10., 7., 5., 4., 3., 2., 1., 0.5];
    angles.par_iter().filter_map(check).collect()
}

/// The module goes into the base alone, front end high, and then stays in its seat.
pub fn module(u: &Unit) -> Vec<String> {
    let site = &u.site;
    let Module { x, low, .. } = site.design.module;
    let floor = |q: &M| site.case.frame.world(q);
    let q = floor(&union(
        &["inboard", "inshield", "inshell"].map(|n| u.bought[n].clone()),
    ));
    let f = site.case.frame.rear();
    // Only what is near: whole parts make each cut slow.
    let near = block(x - 13., x + 13., f - 28., f + 3., -3., 16.);
    let base = &floor(&u.base) ^ &near;
    let mut bad = vec![];
    for a in [14f64, 10., 7., 5., 4., 3., 2., 1., 0.5] {
        let steps = (-7..=5).flat_map(|s| (-3..=12).map(move |up| [s, up]));
        let mut steps = steps.map(|v| v.map(|v| f64::from(v) * 0.2));
        let free = steps.any(|[s, up]| {
            let p = q.translate(-x, 1.5 - f, low - 1.12).rotate(-a, 0., 0.);
            overlap(&p.translate(x, f - 1.5 + s, 1.12 - low + up), &base) < TOUCH
        });
        if !free {
            bad.push(format!("the XIAO does not go into its seat at {a} degrees"));
        }
    }
    let all = &base + &(&floor(&(&u.deck + &u.board)) ^ &near);
    for (way, [a, b, c]) in [
        ("pushed", [0., -1., 0.]),
        ("pulled", [0., 1., 0.]),
        ("moved right", [1., 0., 0.]),
        ("moved left", [-1., 0., 0.]),
        ("lifted", [0., 0., 1.]),
    ] {
        let most = 0.50;
        if overlap(&q.translate(a * most, b * most, c * most), &all) < 0.002 {
            bad.push(format!("the XIAO can be {way} by {most}"));
        }
    }
    bad
}
