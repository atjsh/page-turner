//! A long print comes out up to 0.4 % too long or too short. The board and the switches do not.
use super::hit;
use crate::case::Unit;
use cad::{M, union};
use rayon::prelude::*;

/// Name of a part, the part, and what it meets.
type Print<'a> = (&'a str, &'a M, &'a Vec<(String, M)>);

/// Less than this in common gives way, as the foot of a door post does in the long case.
const GIVES: f64 = 0.30;
/// The tongues of the deck at a switch that lies turned are made to give way.
const TONGUES: f64 = 1.70;

/// The deck or the base came out too long or too short.
pub fn check(u: &Unit) -> Vec<String> {
    let mid = u.site.case.width / 2.;
    let grown = |q: &M, by: f64| {
        let q = q.translate(-mid, 0., 0.).scale(1. + by, 1., 1.);
        q.translate(mid, 0., 0.)
    };
    let of = |n: &str| (n.to_owned(), u.bought[n].clone());
    let caps = union(&u.caps.iter().map(|c| c.1.clone()).collect::<Vec<_>>());
    let mut hard = vec![
        ("board".into(), u.board.clone()),
        of("switches"),
        of("sockets"),
        of("stabilisers"),
        of("wire arms"),
        of("parts"),
        of("screws"),
        of("nuts"),
    ];
    // XIAO and holders lie in the base and move with it.
    let base: Vec<_> = hard
        .iter()
        .cloned()
        .chain([("deck".into(), u.deck.clone())])
        .collect();
    hard.extend(["holders", "inboard", "inshield", "inshell"].map(of));
    hard.push(("base".into(), u.base.clone()));
    hard.push(("pressed caps".into(), caps.translate(0., 0., -4.)));
    hard.push(("caps".into(), caps));
    let turned = u.site.real().any(|k| k.turn % 180 != 0);
    let prints = [("deck", &u.deck, &hard), ("base", &u.base, &base)];
    let runs = prints.map(|p| [0.004, -0.004].map(|by| (p, by))).concat();
    let check = |&((name, print, others), by): &(Print, f64)| {
        let print = grown(print, by);
        let hits = others.iter().filter_map(|(n, q)| {
            let tongues = turned && name == "deck" && n == "switches";
            let most = if tongues { TONGUES } else { GIVES };
            hit(
                &format!("{name} {:+.1} % and {n}", by * 100.),
                &print,
                q,
                most,
            )
        });
        hits.collect::<Vec<_>>()
    };
    runs.par_iter().flat_map(check).collect()
}
