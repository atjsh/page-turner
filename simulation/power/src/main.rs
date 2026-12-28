//! Simulate the XIAO supply. Run cargo run -p power -- --help.
mod battery;
mod check;
mod circuit;
mod judge;
mod level;
mod life;
mod link;
mod parts;
mod restart;
mod scenes;
mod split;
mod usb;
mod view;

use anyhow::Result;
use circuit::{CELLS, Case, HARD, Use, visit};
use clap::Parser;
use judge::{PART, POF, into_cell, phases};
use parts::{Board, SM, TH_HIGH, TH_HOT, TH_LOW, TH_TYPICAL};
use rayon::prelude::*;
use sim_core::{
    cli::{Part, Product, Product::*},
    solve,
};
use split::Scene;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "power",
    about = "Coin cell and USB supply of both products",
    after_help = "Short sweeps on two CPUs (use every index from 1 through the total)\n  power restart prod2-th --part 1/48\n  power usb prod2-th --part 1/12\n  power visit prod2-th --part 1/5\n  power usb split-pair --part 1/6\n  power view prod2-sm --part 2/10\n\nReplay one half\n  radio air split-wake.1 again 900 --offset 17800 --device right > events.txt\n  power visit split-right --air events.txt"
)]
struct Cli {
    /// Run one slice of a sweep. See power --help for suggested sizes.
    #[arg(long, global = true, default_value = "1/1")]
    part: Part,
    #[command(subcommand)]
    command: Command,
}

#[derive(clap::Subcommand)]
enum Command {
    /// Recovered VDD and state-of-charge estimates for the central.
    Level {
        #[arg(default_value = "split-right")]
        product: Product,
    },
    /// Exercise component models and compare against reference values.
    Check { product: Option<Product> },
    /// Boot, pairing, keys, the fastest radio interval and USB on cells from fresh to nearly empty.
    Visit {
        product: Option<Product>,
        /// Cells with the resistance of a cold or worn one, for information.
        #[arg(long)]
        hard: bool,
        /// Page Turner recording name or a 900 ms radio air output file for one half.
        #[arg(long)]
        air: Option<String>,
    },
    /// USB plugged in, pulled, sagging and stuck low: charge into the cell and lowest 3V3.
    Usb { product: Option<Product> },
    /// Starts that leave the XIAO's regulator draining the cell, without and with the firmware's P0.31 rule.
    Restart {
        product: Option<Product>,
        #[arg(long, default_value_t = 3.)]
        volt: f64,
        #[arg(long, default_value_t = 20.)]
        ohm: f64,
        /// Leakage at the regulator's input on top of its typical 0.75 uA. Its own maximum is 0.55 more.
        #[arg(long, value_delimiter = ',', default_value = "0,0.55")]
        leak: Vec<f64>,
    },
    /// Days of cell life. The options describe the Split Keyboard's design, by default the present one.
    Life {
        product: Option<Product>,
        #[command(flatten)]
        design: battery::Design,
        /// Compare the designs of the Split Keyboard and draw them.
        #[arg(long)]
        compare: bool,
        /// Directory for the pictures of --compare.
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// Attach the second half and measure the dip at the first.
    Plug {
        #[arg(default_value = "split-pair")]
        product: Product,
    },
    /// Pull either cable after the cell nodes have reached DC equilibrium.
    Unplug {
        #[arg(default_value = "split-pair")]
        product: Product,
    },
    /// Pictures and videos in var/view/power. For Page Turner, part 1/10 makes
    /// the stills. Parts 2 through 10 make one movie each.
    View {
        #[arg(default_value = "prod2-sm")]
        product: Product,
        /// Draws a made-up fault, to see that the pictures would show one.
        #[arg(long, value_enum)]
        fault: Option<view::Fault>,
        /// Directory for pictures and videos.
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
}

fn boards(product: Option<Product>) -> Vec<Board> {
    match product {
        Some(Product::Prod2Sm) => vec![SM],
        Some(Product::Prod2Th) => vec![TH_HIGH, TH_TYPICAL, TH_LOW],
        Some(_) => vec![parts::half(false, 3e6, 0.1)],
        None => vec![SM, TH_HIGH, TH_TYPICAL, TH_LOW],
    }
}

/// True if 3V3 falls below the firmware's stop on an ordinary cell, or a run fails.
fn visits(boards: &[Board], hard: bool, air: Option<&str>, part: Part) -> Result<bool> {
    let mut doing = visit().doing;
    if let (Some(name), Use::Visit { first, again }) = (air, &mut doing) {
        *again = format!("again_stock-{name}");
        let recorded = format!("first_stock-{name}");
        if std::fs::exists(format!("{}{recorded}.txt", circuit::AIR))? {
            *first = recorded;
        }
    }
    let cells = if hard { &HARD[..] } else { &CELLS };
    let cases: Vec<_> = boards
        .iter()
        .flat_map(|&board| {
            cells.iter().map(move |&(volt, ohm)| Case {
                board,
                volt,
                ohm,
                ..visit()
            })
        })
        .map(|c| Case {
            doing: doing.clone(),
            ..c
        })
        .collect();
    let cases = part.slice(&cases)?;
    let rows: Vec<_> = cases
        .par_iter()
        .map(|c| c.netlist().and_then(|n| solve::solve(&n, c.end, 0.1)))
        .collect();
    let mut bad = false;
    println!("lowest 3V3 in V. The firmware switches off below {POF} V");
    for (c, r) in cases.iter().zip(rows) {
        let head = format!("{:26} {:.1} V {:3} ohm", c.board.name, c.volt, c.ohm);
        match r {
            Ok(t) => {
                let low = phases(&t);
                bad |= !hard && low.iter().any(|v| *v < POF);
                let low: Vec<_> = PART
                    .iter()
                    .zip(low)
                    .filter(|(p, _)| **p != "pairing" || c.pairs())
                    .map(|(p, v)| format!("{p} {v:.2}"))
                    .collect();
                let uc = into_cell(&t).0;
                println!("{head} | {} | into the cell {uc:.1} uC", low.join("  "));
            }
            Err(e) => {
                bad = true;
                println!("{head} | ERROR {e:#}");
            }
        }
    }
    Ok(bad)
}

fn run(cli: Cli) -> Result<bool> {
    let part = cli.part;
    match cli.command {
        Command::Level {
            product: SplitRight,
        } => level::run(part),
        Command::Level { .. } => anyhow::bail!("the right half reports battery level"),
        Command::Check { product } => {
            if matches!(product, Some(SplitPair | SplitLeft | SplitRight)) {
                split::check()
            } else {
                check::run()
            }
        }
        Command::Visit { product, hard, air } => match product {
            Some(p @ (SplitPair | SplitLeft | SplitRight)) => {
                if p == SplitPair {
                    anyhow::ensure!(
                        air.is_none(),
                        "choose a single half for recorded radio loads"
                    );
                    split::pair(Scene::Visit, part)
                } else {
                    split::single(p, hard, false, part, air.as_deref())
                }
            }
            _ => visits(&boards(product), hard, air.as_deref(), part),
        },
        Command::Plug { product: SplitPair } => split::pair(Scene::Plug, part),
        Command::Unplug { product: SplitPair } => split::pair(Scene::Unplug, part),
        Command::Plug { .. } | Command::Unplug { .. } => {
            anyhow::bail!("outlet requires split-pair")
        }
        Command::Usb {
            product: Some(SplitPair),
        } => split::pair(Scene::Usb, part),
        Command::Usb {
            product: Some(p @ (SplitLeft | SplitRight)),
        } => split::single(p, false, true, part, None),
        Command::Usb { product } => {
            let mut list = boards(product);
            if product != Some(Prod2Sm) {
                list.push(TH_HOT);
            }
            usb::run(&list, part)
        }
        Command::Restart {
            product: Some(SplitPair),
            ..
        } => split::pair(Scene::Cold, part),
        Command::Restart {
            product,
            volt,
            ohm,
            leak,
        } => restart::restarts(&boards(product), volt, ohm, &leak, part),
        Command::Life {
            product,
            design,
            compare,
            out,
        } => {
            match product {
                Some(SplitPair | SplitLeft | SplitRight) if compare => {
                    let folder = || sim_core::draw::folder("battery", false);
                    battery::chart::compare(&out.unwrap_or_else(folder))?;
                }
                Some(p @ (SplitPair | SplitLeft | SplitRight)) => battery::life(p, &design)?,
                _ => life::run(product),
            }
            Ok(false)
        }
        Command::View {
            product,
            fault,
            out,
        } => {
            let dir = out.unwrap_or_else(|| {
                sim_core::draw::folder("power", fault.is_some()).join(match product {
                    Prod2Sm => "prod2-sm",
                    Prod2Th => "prod2-th",
                    _ => "split-keyboard",
                })
            });
            match product {
                Prod2Sm | Prod2Th => view::run(boards(Some(product))[0], fault, &dir, part)?,
                _ => {
                    anyhow::ensure!(fault.is_none(), "fault requires a Page Turner scene");
                    view::split::render(&dir, product)?;
                }
            }
            Ok(false)
        }
    }
}
fn main() -> ExitCode {
    sim_core::cli::finish(run(Cli::parse()))
}
