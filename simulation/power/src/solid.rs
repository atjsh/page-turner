//! Supply and days of the Solid Keyboard Air: two CR2032, one XIAO nRF52840 Plus. Run power solid.
use crate::{
    battery,
    parts::{U6, half, step},
    solve::{Trace, raw, solve},
};
use anyhow::{Context, Result};
use rayon::prelude::*;
use sim_core::{
    charge,
    supply::{CPU, Supply, closes, event, plug, pwl, sources, usb_load},
};
use std::fmt::Write;

/// Rested voltage and ohms of both cells. The last two pairs are not matched, or one holder is empty.
const CELLS: [(&str, [(f64, f64); 2]); 5] = [
    ("fresh", [(3.2, 15.); 2]),
    ("half used", [(2.9, 45.); 2]),
    ("old, cold", [(2.7, 80.); 2]),
    ("fresh + old", [(3.2, 15.), (2.7, 80.)]),
    ("half used + none", [(2.9, 45.), (0., 1e9)]),
];

const NAME: &str = "2 BAT85S, MOSFET, 270 ohm, C1, C2";

/// 3V3 and GND from the board to the XIAO: 170 mm of AWG30 each, 0.34 ohm/m, about 1 uH/m for the loop.
const WIRES: &str = "Rwire board mid .116\nLwire mid vdd .17u\n";

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    /// Boot, pairing and a radio event of 10.1 uC every 7.5 ms with a key held, more than any computer asks for.
    Use,
    /// USB in at 300 ms and out at 900 ms, with a radio packet 4.5 ms later.
    Usb,
}

fn trace(weak: bool, cells: [(f64, f64); 2], scene: Scene) -> Result<Trace> {
    let board = half(weak, 3e6, 0.1);
    let usb = if scene == Scene::Usb {
        plug(300., 900.)
    } else {
        vec![(0., 0.)]
    };
    let (volt, ohm) = cells[0];
    let supply = Supply {
        board: &board,
        u6: U6::default(),
        volt,
        ohm,
        slider: &closes(10.),
        contact: &[],
        usb: &usb,
        rail_v: 0.,
    };
    let mut deck = String::new();
    // The second cell, and the wires between C2 and the XIAO. The XIAO's own parts come after its regulator.
    let all = supply.netlist();
    let at = all.find("Bens ").context("regulator")?;
    let (ours, module) = all.split_at(at);
    for line in ours.lines() {
        let line = if line.starts_with("Vbat2 ") {
            format!("Vbat2 zc2 0 {}", cells[1].0)
        } else if line.starts_with("Rcell2 ") {
            format!("Rcell2 zc2 anode2 {}", cells[1].1)
        } else {
            line.replace(" vdd ", " board ")
                .replace("v(vdd,", "v(board,")
        };
        writeln!(deck, "{line}")?;
    }
    deck += WIRES;
    deck += module;
    let draw = if scene == Scene::Usb {
        let load = usb_load(&usb);
        writeln!(deck, "Vusbload draw 0 {}\nVrf rf 0 {}", pwl(&load), {
            let mut p = vec![(0., 0.)];
            p.extend(event(904.5, 10.1));
            pwl(&p)
        })?;
        "1m*v(draw)+1m*v(rf)/1.5".to_owned()
    } else {
        let cpu = [
            (0., 0.),
            (80., 0.),
            (80.01, CPU),
            (250., CPU),
            (250.01, 0.),
            (300., 0.),
            (300.01, CPU),
            (577., CPU),
            (577.01, 0.),
        ];
        writeln!(
            deck,
            "Vcpu cpu 0 {}\nVrf rf 0 PULSE(0 {}m 300m 1u 1u 1.499m 7.5m)",
            pwl(&cpu),
            10.1 / 1.5
        )?;
        "1m*v(cpu)+v(rf)+.365m".to_owned()
    };
    deck += &sim_core::supply::load(&draw, &step("v(vdd)-1.6", 10.));
    solve(&deck, 1200., 0.1)
}

/// uA into each cell for good: on USB with 3V3 at its upper limit, and between the cells without it.
fn steady(cells: [(f64, f64); 2], usb: bool, temp: f64) -> Result<[f64; 2]> {
    let board = half(false, 3e6, 0.1);
    let mut deck = String::from("Steady current\n");
    for line in sources(cells[0].0, cells[0].1, board.pair, &[]).lines() {
        let line = if line.starts_with("Vbat2 ") {
            format!("Vbat2 zc2 0 {}", cells[1].0)
        } else if line.starts_with("Rcell2 ") {
            format!("Rcell2 zc2 anode2 {}", cells[1].1)
        } else {
            line.into()
        };
        writeln!(deck, "{line}")?;
    }
    writeln!(
        deck,
        "Rslide batp a .1\nVbus vbus 0 {}",
        if usb { 5 } else { 0 }
    )?;
    deck += &board.blocker.netlist();
    deck += if usb {
        "Vrail vdd 0 3.3825\n"
    } else {
        "Iload vdd 0 10u\n"
    };
    writeln!(
        deck,
        ".temp {temp}\n.options gmin=1e-15 abstol=1e-12\n.save i(vbat) i(vbat2)\n.op\n.end"
    )?;
    let plot = raw(&deck)?;
    let of = |n: &str| -> Result<f64> { Ok((1e6 * plot.values(n)?[0]).max(0.)) };
    Ok([of("vbat")?, of("vbat2")?])
}

pub fn run(studio: &battery::Studio) -> Result<bool> {
    let jobs: Vec<_> = [false, true]
        .into_iter()
        .flat_map(|weak| CELLS.map(|c| (weak, c)))
        .collect();
    let rows: Vec<Result<String>> = jobs
        .par_iter()
        .map(|&(weak, (name, cells))| {
            let used = trace(weak, cells, Scene::Use)?;
            let usb = trace(weak, cells, Scene::Usb)?;
            let second = charge(&usb.t_ms, usb.other_ma.as_ref().unwrap());
            let into = usb.charge_into_cell().0.max(second.0);
            let between = charge(&used.t_ms, used.other_ma.as_ref().unwrap()).1;
            Ok(format!(
                "{NAME:34} {:7} {name:17} | boot {:.2} radio {:.2} unplug {:.2} V | USB into a cell {into:.2} uC | cell to cell {between:.2} uA",
                if weak { "limit" } else { "typical" },
                used.vdd_min(90., 299.),
                used.vdd_min(300., 1200.),
                usb.vdd_min(899., 1200.),
            ))
        })
        .collect();
    for row in rows {
        println!("{}", row?);
    }
    println!(
        "\nuA into a cell for good, typical diodes, 25 and 40 C: cell of 2.7 V on USB, cell of 2.7 V beside 3.2 V"
    );
    print!("{NAME:34}");
    for temp in [25., 40.] {
        let usb = steady([(2.7, 80.); 2], true, temp)?;
        let pair = steady([(3.2, 15.), (2.7, 80.)], false, temp)?;
        print!(" | {temp} C {:.4} {:.4}", usb[0], pair[1]);
    }
    println!("\n");
    battery::solid(NAME, studio)?;
    Ok(false)
}
