//! Air SE wired verification.
//! Run `cargo run -p wired -- DIR` on KiCad 10 kicadsexpr exports
//! left.net, right.net and their routed .kicad_pcb files in DIR. Requires ngspice.
//! With DIR solid, test the 8×8 matrix from solid.net and solid.kicad_pcb.
//! Writes CSVs in DIR. Append 120 to compare 120-left.net and 120-right.net ID networks.
mod fault;
mod input;
mod layout;
mod link;
mod misuse;
mod model;
mod net;
mod stress;
use anyhow::{Context, Result, ensure};
use model::{Corner, Stim, half};
use net::Board;
use sim_core::solve::{self, RawPlot};
use std::{fmt::Write, fs, path::Path};

fn run(mut deck: String, end: f64, dt: f64) -> Result<RawPlot> {
    let mut save = ".save all".to_string();
    for line in deck.lines().skip(1) {
        let Some(id) = line.split_whitespace().next() else {
            continue;
        };
        if matches!(id.as_bytes()[0], b'B' | b'D' | b'R' | b'C' | b'S') && !line.contains(" V=") {
            let attr = if id.starts_with('D') { "id" } else { "i" };
            write!(save, " @{id}[{attr}]")?;
        }
    }
    writeln!(deck, "{save}\n.tran {dt}u {end}u 0 {dt}u\n.end")?;
    let p = solve::raw(&deck).and_then(|p| {
        ensure!(
            p.values("time")?.last().unwrap() * 1e6 >= end - 1e-5,
            "incomplete transient"
        );
        Ok(p)
    });
    if p.is_err() {
        fs::write("failed.cir", &deck)?;
    }
    let p = p?;
    stress::collect(&deck, &p)?;
    Ok(p)
}
fn trace(name: &str, p: &RawPlot, nodes: &[&str]) -> Result<()> {
    let mut csv = format!("us,{}\n", nodes.join(","));
    let ys = nodes
        .iter()
        .map(|n| p.values(n))
        .collect::<Result<Vec<_>>>()?;
    for (i, t) in p.values("time")?.iter().enumerate() {
        write!(csv, "{:.6}", t * 1e6)?;
        for y in &ys {
            write!(csv, ",{:.6}", y[i])?;
        }
        csv.push('\n');
    }
    fs::write(format!("{name}.csv"), csv)?;
    Ok(())
}
fn peak(x: &[f64]) -> f64 {
    x.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}
fn low(x: &[f64]) -> f64 {
    x.iter().copied().fold(f64::INFINITY, f64::min)
}
fn relative(p: &RawPlot, s: &str, n: &str) -> Result<Vec<f64>> {
    Ok(p.values(&format!("{s}{n}"))?
        .iter()
        .zip(p.values(&format!("{s}gnd"))?)
        .map(|(x, g)| x - g)
        .collect())
}
fn hot(b: &Board, s: &str, c: Corner) -> Result<()> {
    let mut d = c.header();
    writeln!(d, "Vref lgnd 0 0")?;
    half(
        &mut d,
        b,
        s,
        c,
        Stim {
            usb: Some(c.usb),
            hot: true,
            ..Stim::default()
        },
    )?;
    let p = run(d, 800., 0.4)?;
    stress::pins(&p, b, s)?;
    if s == "l" && c.usb == 5.5 && c.uh == 2. && c.temp == 30. && c.cap == 0.35 {
        trace("service", &p, &["lvbus1", "l5v", "l3v3", "vlusb"])?;
    }
    let t = p.values("time")?;
    let current = p.scaled(&format!("v{s}usb"), -1.)?;
    let v = |n: &str| relative(&p, s, n);
    let rail = v("3v3")?;
    let i = t.partition_point(|x| *x < 0.0004);
    let charge = t
        .windows(2)
        .zip(current.windows(2))
        .map(|(t, y)| (t[1] - t[0]) * ((y[0] + y[1]) / 2. - 0.1).max(0.))
        .sum::<f64>()
        * 1e6;
    println!(
        "hot {s} {:.2}V R{:.2} L{:.2} C{:.2} T{:.1} socket {:.4} vin {:.4} Ipk {:.4} excess_uC {:.3} active_mA {:.3} rail {:.4} core {:.4} t3ms {:.4}",
        c.usb,
        c.r,
        c.uh,
        c.cap,
        c.temp,
        peak(&v("vbus1")?),
        peak(&v("5v")?),
        peak(&current),
        charge,
        peak(&current[i..]) * 1e3,
        low(&rail[i..]),
        low(&v("1v1")?[i..]),
        1e3 * t[rail.iter().position(|x| *x > 3.).context("startup")?]
    );
    Ok(())
}
fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    std::env::set_current_dir(args.get(1).context("supply DIR")?)?;
    let path = Path::new(".");
    if args.get(2).is_some_and(|x| x == "solid") {
        let board = net::parse(&path.join("solid.net"))?;
        let matrix = layout::check(&path.join("solid.kicad_pcb"), &board)?;
        for c in [
            Corner::LOW,
            Corner::NOM,
            Corner {
                cap: 1.1,
                ..Corner::HIGH
            },
        ]
        .into_iter()
        .chain((1..=24).map(Corner::random))
        {
            input::matrix(c, matrix, 8)?;
        }
        return Ok(());
    }
    let mut l = net::read(&path.join("left.net"), false)?;
    let mut r = net::read(&path.join("right.net"), true)?;
    println!("L {} R {}  ILIM {:?}", l.len(), r.len(), model::limits(&r)?);
    let left = layout::check(&path.join("left.kicad_pcb"), &l)?;
    let right = layout::check(&path.join("right.kicad_pcb"), &r)?;
    let matrix = [0, 1].map(|i| left[i].max(right[i]));
    // The key switches and diodes belong to the separate matrix transient.
    for board in [&mut l, &mut r] {
        board.retain(|_, p| !p.pins.values().any(|n| n.starts_with("k_")));
    }
    if args.get(2).is_some_and(|x| x == "120") {
        let k = net::parse(Path::new("120-left.net"))?;
        let h = net::parse(Path::new("120-right.net"))?;
        for (a, b, ids) in [
            (&l, &k, "R8 R9 R24 R25 D91 D92 U4 U6 U8 J1"),
            (
                &r,
                &h,
                "R8 R9 R12 R13 R14 R15 R16 R17 C19 C20 D90 D91 D92 U4 U6 U8 J2",
            ),
        ] {
            for id in ids.split_whitespace() {
                let nets = |p: &net::Part| {
                    let mut n = p.pins.values().cloned().collect::<Vec<_>>();
                    n.sort();
                    n
                };
                ensure!(nets(&a[id]) == nets(&b[id]), "different ID net {id}");
                if a[id].value != b[id].value {
                    println!("120 {id} {} vs Air {}", b[id].value, a[id].value);
                }
            }
        }
        return input::identify(&k, &h);
    }
    input::identify(&l, &r)?;
    for c in [
        Corner::LOW,
        Corner::NOM,
        Corner {
            cap: 1.1,
            ..Corner::HIGH
        },
    ] {
        input::matrix(c, matrix, 6)?;
        fault::trs(&l, &r, c)?;
    }
    misuse::test(
        &l,
        &r,
        Corner {
            cap: 1.1,
            ..Corner::HIGH
        },
    )?;

    for uh in [0.2, 0.5, 1., 1.5, 2.] {
        for temp in [0., 30.] {
            for cap in [0.35, 1.1] {
                hot(
                    &l,
                    "l",
                    Corner {
                        uh,
                        temp,
                        cap,
                        ..Corner::HIGH
                    },
                )?;
                hot(
                    &l,
                    "l",
                    Corner {
                        uh,
                        temp,
                        cap,
                        ..Corner::LOW
                    },
                )?;
            }
        }
    }
    for c in [Corner::NOM, Corner::LOW, Corner::HIGH]
        .into_iter()
        .chain((1..=24).map(Corner::random))
    {
        hot(&l, "l", c)?;
        hot(&r, "r", c)?;
        link::start(&l, &r, c, false)?;
        link::start(&l, &r, c, true)?;
        link::uart(&l, &r, c)?;
        link::hosts(&l, &r, c, 9.9 - c.usb)?;
        if c.seed != 0 {
            input::matrix(c, matrix, 6)?;
            fault::trs(&l, &r, c)?;
        }
    }
    // Distinguish a 4.40 V loaded socket from a 4.40 V source ahead of USB lead losses.
    for load in [0.060, 0.067] {
        link::start(
            &l,
            &r,
            Corner {
                load,
                r: 0.0001,
                ..Corner::LOW
            },
            false,
        )?;
    }
    for load in [0.04, 0.05, 0.055, 0.065, 0.067] {
        link::start(
            &l,
            &r,
            Corner {
                load,
                ..Corner::LOW
            },
            false,
        )?;
    }
    fault::slide(
        &l,
        &r,
        Corner {
            cap: 1.1,
            ..Corner::HIGH
        },
    )?;
    fault::slide(&l, &r, Corner::LOW)?;
    stress::report(path)
}
