//! Diodes between the sockets, and the size of the wires.
use crate::{keys::Key, moves::note, seats};
use anyhow::{Context, Result};
use cad::{M, block, leaded, sweep::*};
use glam::dvec3;
use key_table::Diode;
use rayon::prelude::*;

/// AWG30 with its insulation.
pub const WIRE: f64 = 0.55;

/// The body of a diode with its striped lead, and the lead to the tab. DO-35 at its largest, 2.0 across and
/// 3.9 long.
pub fn diode(d: &Diode) -> [M; 2] {
    let (at, way) = (dvec3(d.x, d.y, d.z), dvec3(d.way_x, d.way_y, 0.));
    let rod = |a: f64, b: f64, thick| leaded::between(at + way * a, at + way * b, thick, 20);
    let end = dvec3(d.tab_x, d.tab_y, -2.8);
    [
        &rod(-1.95, 1.95, 2.0) + &rod(-1.9, -3.4, 0.5),
        leaded::wire(&[at + way * 1.9, at + way * 3., end], 0.5),
    ]
}

/// Every diode of these keys with its leads against the bodies, pins and tabs of all sockets, without the
/// joint on its own tab. `lift` is the height of a switch.
pub fn diodes(
    keys: &[&Key],
    lift: impl Fn(&Key) -> f64,
    diodes: &[Diode],
    least: f64,
) -> Result<Report> {
    let sockets: Vec<_> = keys
        .iter()
        .map(|k| {
            let ([x, y], up) = (k.stem, lift(k));
            let tabs = [2, 3].map(|i| {
                let [a, end, b, rear] = seats::rects(k.turn)[i];
                block(x + a, x + end, y + b, y + rear, -2.5 + up, -2.2 + up)
            });
            (&k.id, seats::socket(x, y, k.turn, up), tabs)
        })
        .collect();
    let nearest = |d: &Diode| -> Option<Result<(f64, String)>> {
        let (_, _, tabs) = sockets.iter().find(|(id, ..)| **id == d.key)?;
        let [body, lead] = diode(d);
        let corner = [d.tab_x - 1.3, d.tab_y - 1.3];
        let mut own = tabs.iter().filter(|tab| {
            let [x, y, _] = low(tab).expect("a tab");
            (x - corner[0]).hypot(y - corner[1]) < 0.01
        });
        let (Some(own), None) = (own.next(), own.next()) else {
            return Some(Err(anyhow::anyhow!(
                "the lead of diode {} misses the tab",
                d.key
            )));
        };
        let gaps = sockets.iter().map(|(id, q, _)| {
            let rest = if **id == d.key { &(q - own) } else { q };
            let gap = body.min_gap(q, 1.).min(lead.min_gap(rest, 1.));
            (gap, format!("{} diode to {id} socket", d.key))
        });
        gaps.min_by(|a, b| a.0.total_cmp(&b.0)).map(Ok)
    };
    let found: Vec<_> = diodes
        .par_iter()
        .filter_map(nearest)
        .collect::<Result<_>>()?;
    let closest = found.iter().min_by(|a, b| a.0.total_cmp(&b.0));
    let (gap, what) = closest.context("no diodes")?;
    let mut report = Report::new(format!("Smallest gap of {} diodes", found.len()));
    report.expect(found.len() == sockets.len(), "a key without its diode");
    note(&mut report, what, *gap, least);
    Ok(report)
}
