// Split Keyboard supply checks. Run power visit split-left, power usb split-pair or power life split-pair.
use crate::{
    link::{COLD, EMPTY, FAST, FRESH, Link, PC, Pulse, Wave},
    parts::{U6, half, step},
    solve::{Trace, raw, solve},
};
use anyhow::{Result, ensure};
use rayon::prelude::*;
use sim_core::{
    charge,
    cli::{Part, Product},
    life::{days, radio_ma},
    supply::{CPU, Supply, closes, load, plug, pwl},
};
use std::fmt::Write;

/// Charge a cell may take from one event, as for the half in parts.rs.
const ACCEPTED_UC: f64 = 25.;
const CELLS: [(f64, f64); 3] = [FRESH, (2.9, 45.), (2.7, 80.)];

/// Boot, then typing. 10.1 uC events spread over 1.5 ms on a 15 ms link.
/// The central has a second link to the host. Offset those events by half an interval.
pub fn trace(
    right: bool,
    cell: (f64, f64),
    weak: bool,
    usb: bool,
    air: Option<&str>,
) -> Result<Trace> {
    let board = half(weak, 3e6, 0.1);
    let cable = if usb {
        plug(300., 900.)
    } else {
        vec![(0., 0.)]
    };
    let supply = Supply {
        board: &board,
        u6: U6::default(),
        volt: cell.0,
        ohm: cell.1,
        slider: &closes(10.),
        contact: &[],
        usb: &cable,
        rail_v: 0.,
    };
    let mut deck = supply.netlist();
    if right {
        deck += &crate::link::idle_outlet();
    }
    let draw = if usb {
        writeln!(
            deck,
            "Vusbload draw 0 {}",
            pwl(&sim_core::supply::usb_load(&cable))
        )?;
        "1m*v(draw)".to_owned()
    } else {
        writeln!(
            deck,
            "Vcpu cpu 0 {}",
            pwl(&[(0., 0.), (80., 0.), (80.01, CPU), (250., CPU), (250.01, 0.)])
        )?;
        let radio = if let Some(file) = air {
            let events = sim_core::supply::air(std::path::Path::new(file), 300., 1200.)?;
            sim_core::supply::replay(&mut deck, &events)?
        } else {
            writeln!(
                deck,
                "Vrf rf 0 PULSE(0 {}m 300m 1u 1u 1.499m {}m)",
                10.1 / 1.5,
                if right { 7.5 } else { 15. }
            )?;
            "v(rf)".to_owned()
        };
        deck += "Vkey key 0 PULSE(0 1 450m 1u 1u 100m 200m)\n";
        format!("1m*v(cpu)+{radio}+v(key)*.315m")
    };
    deck += &load(&draw, &step("v(vdd)-1.6", 10.));
    let w = solve(&deck, if usb { 1500. } else { 1200. }, 0.1)?;
    ensure!(
        w.cell_ma
            .iter()
            .zip(w.other_ma.as_ref().unwrap())
            .all(|(a, b)| (a - b).abs() < 1e-6),
        "asymmetric cell currents"
    );
    Ok(w)
}

pub fn single(
    product: Product,
    hard: bool,
    usb: bool,
    part: Part,
    air: Option<&str>,
) -> Result<bool> {
    let right = product == Product::SplitRight;
    let cases = part.slice(&CELLS)?;
    let traces: Vec<_> = cases
        .par_iter()
        .map(|&cell| trace(right, cell, hard, usb, air))
        .collect();
    println!(
        "Split Keyboard {} | replace both cells together | matched CR2032 | BAT85S {}",
        if right { "right" } else { "left" },
        if hard { "high VF" } else { "typical" }
    );
    let mut failed = false;
    for (&(v, r), w) in cases.iter().zip(traces) {
        let w = w?;
        let (uc, ua) = charge(&w.t_ms, &w.cell_ma);
        let min = |a, b| {
            w.vdd_v[w.at(a)..w.at(b)]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min)
        };
        let low = if usb {
            min(900., 1500.)
        } else {
            min(300., 1200.)
        };
        println!(
            "{v:.2} V {r:2} ohm | boot {:.3} V | {} {low:.3} V | into each {ua:.3} uA {uc:.6} uC{}",
            min(90., 299.),
            if usb { "unplug" } else { "typing" },
            if low < 1.9 { " | below 1.9 V" } else { "" }
        );
        // The high forward voltage of the diodes is a look at the edge, not a limit.
        failed |= !hard && low < 1.9 || uc > ACCEPTED_UC;
    }
    Ok(failed)
}

pub fn life(product: Product) {
    // 20,000 daily presses including 10,000 relayed by the left half. Four wakes.
    println!(
        "Split Keyboard | 15 ms links | hours include the idle timeout | days per matched pair"
    );
    for (mah, e, key, supply, off) in [
        (180., 10.1, 31.5, 0.00508, 0.0004),
        (110., 20.2, 63., 0.016175, 0.005),
    ] {
        for h in [8., 9.5, 24.] {
            let fixed = 24. * supply + (24. - h) * off + 4. * 5. / 3600.;
            let keys = 10000. * (key + e) / 3.6e6;
            let use_day = |ma, k| days(mah, 2, fixed + h * (0.022 + ma) + k * keys);
            let radio = radio_ma(e, 15., 0);
            let host = radio_ma(e, 15., 3);
            print!("{mah:.0} mAh {e:.1} uC {h:4.1} h");
            if product != Product::SplitLeft {
                // While typing, the simulated radio uses every fourth interval of the computer's link.
                print!(
                    " | right busy {:.1} host latency 3 {:.1}",
                    use_day(2. * radio, 2.),
                    use_day(radio + host, 2.)
                );
            }
            if product != Product::SplitRight {
                print!(
                    " | left busy {:.1} idle latency 30 {:.1}",
                    use_day(radio, 1.),
                    use_day(radio_ma(e, 15., 30), 1.)
                );
            }
            println!();
        }
    }
}

pub fn check() -> Result<bool> {
    // Worst post-trip DC fixture. With bleed at OUT, solve for Vout before cable loss.
    let left = (4.75 - 0.0165 * 0.20 - 0.040 * 8.8) / (1. + 8.8 / 9900.) - 0.040 * 0.50;
    let dc = raw("Post-trip left supply
Vin r 0 4.75
Rfeed r c .20
Icontrol c 0 16.5m
Rptc c t 7.5
Rsw t f .5
Rcu f o .60
Rbleed o 0 9900
Rcable o l .5
Ileft l 0 40m
.op
.end")?("l")?[0];
    println!(
        "post-trip left {dc:.7} V | KCL {left:.7} V | 4.35 V margin {:.1} mV | path 9.3 ohm exceeds 6 ohm",
        1000. * (left - 4.35)
    );
    ensure!((dc - left).abs() < 1e-6, "DC load mismatch");
    for weak in [false, true] {
        let pair = half(weak, 3e6, 0.1).pair;
        for (ma, limit) in [(1., 0.32), (10., 0.40)] {
            let circuit = format!(
                "BAT85S drop\n{}Iload batp 0 {}m\n.op\n.end",
                sim_core::supply::sources(3., 15., pair, &[]),
                2. * ma
            );
            let get = raw(&circuit)?;
            let drop = get("anode")?[0] - get("batp")?[0];
            println!(
                "BAT85S {} {ma:2} mA {drop:.4} V | Vishay max {limit:.2} V",
                if weak { "high VF" } else { "typical" }
            );
            ensure!(
                drop > 0. && drop < limit + 0.01,
                "BAT85S model outside 10 mV fit tolerance"
            );
        }
    }
    Ok(false)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Scene {
    Plug,
    Unplug,
    Cold,
    Visit,
    Usb,
}

fn report(c: Link, w: &Wave) -> Result<()> {
    if c.settled {
        let range = w.range(4., 5.99);
        let hold =
            |i: usize| -1e6 * w.cells[i][range.clone()].iter().sum::<f64>() / range.len() as f64;
        let out = w.range(5.999, 46.);
        let pulse = |i: usize| charge(&w.ms[out.clone()], &w.cells[i][out.clone()]).0 * 1000.;
        println!(
            "{} V {} C {:.0} Mohm {} first | into each settled R/L {:.3}/{:.3} nA | unplug {:.4}/{:.4} nC | release {:.3} ms",
            c.cells.0,
            c.temp,
            c.loss / 1e6,
            if c.host_out { "host" } else { "link" },
            hold(0),
            hold(1),
            pulse(0),
            pulse(1),
            w.release - 6.
        );
        return Ok(());
    }
    // Nordic nRF52840 Product Specification, USB supply range and
    // maximum falling VBUS detect threshold. No pulse-width rejection assumed.
    let a = w.start - 0.02;
    let b = w.start + 3.;
    let r = w.min(&w.right, a, b);
    let i = w.branch[w.range(a, b)].iter().copied().fold(0., f64::max);
    let qr = w.min(&w.qr, a, b);
    let hold = w.min(&w.left, 85., 87.99);
    println!(
        "{} | attach {:.3} ms | right VBUS {r:.6} V | <4.35 {:.3} us <3.90 {:.3} us | 3V3 {qr:.4} V | left settled {hold:.4} V | peak {i:.1} mA{}",
        if c.cold {
            format!("{} link first", c.name)
        } else {
            c.name.to_owned()
        },
        w.start - 45.,
        w.below_us(4.35),
        w.below_us(3.90),
        if r < 3.9 {
            " | USB loss possible"
        } else if r < 4.35 {
            " | below VBUS range"
        } else {
            ""
        }
    );
    ensure!(qr > 1.9 && hold > 4.35, "rail below target");
    if c.live {
        let peak = w.right[w.range(2., 3.5)].iter().copied().fold(0., f64::max);
        let backwards = (-w.min(&w.host, 2., 3.5)).max(0.);
        println!(
            "  live lead, unclamped LC peak {peak:.3} V | transient into host {backwards:.1} mA"
        );
    }
    if c.cells != EMPTY || c.left.is_some() {
        let right = w.min(&w.qr, 88., 128.);
        let left = w.min(&w.ql, 88., 128.);
        if c.cells != EMPTY && right < 1.7 || c.left.unwrap_or(c.cells) != EMPTY && left < 1.7 {
            println!("  below 1.7 V | reset possible");
        }

        let into = |i: usize| charge(&w.ms, &w.cells[i]).0;
        println!(
            "  pull {} first | 3V3 minima R/L {:.4}/{:.4} V | release {:.3} ms | into each R/L {:.5}/{:.5} uC",
            if c.host_out { "host" } else { "link" },
            right,
            left,
            w.release - 88.,
            into(0),
            into(1)
        );
        ensure!(into(0).max(into(1)) <= ACCEPTED_UC, "charge into a cell");
    }
    Ok(())
}
pub fn pair(scene: Scene, part: Part) -> Result<bool> {
    let mut tests = Vec::new();
    if matches!(scene, Scene::Visit | Scene::Plug | Scene::Usb) {
        tests.extend([
            Link {
                name: "PC no cells",
                cells: EMPTY,
                ..PC
            },
            PC,
            Link {
                name: "hub",
                cells: EMPTY,
                input: 4.85,
                source: 0.25,
                esr: 0.1,
                cable: 0.45,
                inductance: 0.70,
                ..PC
            },
            Link {
                name: "reversed CC",
                flip: true,
                ..PC
            },
            Link {
                name: "energised lead",
                live: true,
                ..PC
            },
            FAST,
            Link {
                name: "low source short lead",
                cable: 0.10,
                inductance: 0.15,
                ..FAST
            },
        ]);
    }
    if matches!(scene, Scene::Visit | Scene::Cold) {
        tests.push(COLD);
    }
    if matches!(scene, Scene::Usb | Scene::Unplug) {
        tests.push(Link {
            name: "aged, late packet",
            pulse: Pulse::Late,
            cells: CELLS[2],
            host_out: true,
            ..PC
        });
        for host_out in [true, false] {
            tests.push(Link {
                name: "aged 10 C, simultaneous packet",
                pulse: Pulse::Cold,
                cells: CELLS[2],
                temp: 10.,
                host_out,
                ..PC
            });
            for cold in [false, true] {
                for (name, cells, left) in [
                    ("fresh", FRESH, FRESH),
                    ("no left cells", FRESH, EMPTY),
                    ("no right cells", EMPTY, FRESH),
                ] {
                    tests.push(Link {
                        name,
                        host_out,
                        cold,
                        cells,
                        left: Some(left),
                        ..PC
                    });
                }
            }
        }
        for cells in [FRESH, CELLS[2]] {
            for (temp, loss, leak) in [(25., 3e6, 0.10), (25., 1e8, 0.10), (40., 1e8, 0.40)] {
                for host_out in [false, true] {
                    tests.push(Link {
                        settled: true,
                        cells,
                        temp,
                        loss,
                        leak,
                        host_out,
                        ..PC
                    });
                }
            }
        }
    }
    let cases = part.slice(&tests)?;
    let results: Vec<_> = cases.par_iter().map(|c| c.solve()).collect();
    for (&c, result) in cases.iter().zip(results) {
        report(c, &result?)?;
    }
    Ok(false)
}
