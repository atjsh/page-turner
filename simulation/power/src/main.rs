//! Simulate the XIAO supply. Run cargo run -p power -- --help.
mod battery;
mod cells;
mod check;
mod circuit;
mod judge;
mod level;
mod life;
mod link;
mod parts;
mod port;
mod restart;
mod scenes;
mod solid;
mod split;
mod usb;
mod view;

use anyhow::Result;
use circuit::{CELLS, Case, HARD, Use, visit};
use clap::{CommandFactory, FromArgMatches, Parser, error::ErrorKind, parser::ValueSource};
use judge::{PART, POF, phases};
use parts::{Board, PAGE_TURNER, SM, TH_HIGH, TH_HOT, TH_LOW, TH_TYPICAL};
use rayon::prelude::*;
use sim_core::{
    cli::{Part, Product, Product::*},
    solve,
};
use split::Scene;
use std::{ffi::OsString, process::ExitCode};

#[derive(Parser)]
#[command(
    name = "power",
    about = "Coin cell and USB supply of all three products",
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
    /// What each half of the Split Keyboard Air reads at every charge of its cells.
    Level,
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
    /// Days of cell life. The options are for the Split Keyboard Air, by default its present firmware.
    Life {
        product: Option<Product>,
        #[command(flatten)]
        firmware: battery::Firmware,
    },
    /// What the right half reads on its inner outlet for every kind of cable.
    Port,
    /// Solid Keyboard Air: the supply from its two cells, and their days.
    Solid {
        #[command(flatten)]
        studio: battery::Studio,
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
        None => PAGE_TURNER.to_vec(),
    }
}

/// True if 3V3 falls below the firmware's stop on an ordinary cell, or a run fails.
fn visits(boards: &[Board], hard: bool, air: Option<&str>, part: Part) -> Result<bool> {
    let mut base = visit();
    if let (Some(name), Use::Visit { first, again }) = (air, &mut base.doing) {
        *again = format!("again_stock-{name}");
        let recorded = format!("first_stock-{name}");
        if std::fs::exists(format!("{}{recorded}.txt", circuit::AIR))? {
            *first = recorded;
        }
    }
    let cells = if hard { &HARD[..] } else { &CELLS };
    let mut cases = Vec::new();
    for &board in boards {
        for &(volt, ohm) in cells {
            cases.push(Case {
                board,
                volt,
                ohm,
                ..base.clone()
            });
        }
    }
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
                let uc = t.charge_into_cell().0;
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
        Command::Level => level::run(),
        Command::Port => port::run(),
        Command::Solid { studio } => solid::run(&studio),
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
        Command::Life { product, firmware } => {
            match product {
                Some(p @ (SplitPair | SplitLeft | SplitRight)) => battery::life(p, &firmware)?,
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
                    _ => "split-keyboard-air",
                })
            });
            match product {
                Prod2Sm => view::run(SM, fault, &dir, part)?,
                Prod2Th => view::run(TH_HIGH, fault, &dir, part)?,
                _ => {
                    anyhow::ensure!(fault.is_none(), "fault requires a Page Turner scene");
                    view::split::render(&dir, product)?;
                }
            }
            Ok(false)
        }
    }
}

/// Options that a command knows but does not use for this product.
fn unused(command: &Command) -> &'static [&'static str] {
    let split = |p: &Option<Product>| matches!(p, Some(SplitPair | SplitLeft | SplitRight));
    match command {
        Command::Level | Command::Port | Command::Solid { .. } | Command::Check { .. } => &["part"],
        Command::Life {
            product: Some(SplitLeft),
            ..
        } => &["part", "studio_ua", "studio_key_us"],
        Command::Life { product, .. } if split(product) => &["part"],
        Command::Life { .. } => &[
            "part",
            "halves",
            "computer",
            "off_after",
            "event",
            "air",
            "studio_ua",
            "studio_key_us",
        ],
        Command::View { product, .. } if split(&Some(*product)) => &["part"],
        Command::Visit {
            product: Some(SplitPair),
            ..
        } => &["hard"],
        Command::Restart {
            product: Some(SplitPair),
            ..
        } => &["volt", "ohm", "leak"],
        _ => &[],
    }
}

/// Reads the command line. An option without effect is an error, so that nobody trusts a result
/// that did not use it.
fn read(args: impl IntoIterator<Item = OsString>) -> clap::error::Result<Cli> {
    let mut app = Cli::command();
    let all = app.try_get_matches_from_mut(args)?;
    let cli = Cli::from_arg_matches(&all)?;
    let (name, given) = all.subcommand().expect("a command is required");
    let typed = |id: &&&str| given.value_source(id) == Some(ValueSource::CommandLine);
    if let Some(id) = unused(&cli.command).iter().find(typed) {
        let option = id.replace('_', "-");
        let text = format!("--{option} has no effect on {name} for this product");
        return Err(app.error(ErrorKind::ArgumentConflict, text));
    }
    Ok(cli)
}

fn main() -> ExitCode {
    let cli = read(std::env::args_os()).unwrap_or_else(|error| error.exit());
    sim_core::cli::finish(run(cli))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(line: &str) -> bool {
        read(line.split(' ').map(OsString::from)).is_ok()
    }

    #[test]
    fn options_without_effect_are_refused() {
        for line in [
            "power level --part 1/2",
            "power --part 1/2 port",
            "power solid --part 1/2",
            "power check prod2-th --part 1/2",
            "power life split-pair --part 1/2",
            "power life --off-after 10",
            "power life prod2-th --studio-ua 646",
            "power life split-left --studio-key-us 50",
            "power solid --studio-ua -1",
            "power life prod2-sm --halves 15/480",
            "power view split-pair --part 1/2",
            "power visit split-pair --hard",
            "power restart split-pair --volt 2.8",
            "power restart split-pair --leak 0",
        ] {
            assert!(!ok(line), "{line}");
        }
    }

    #[test]
    fn options_with_effect_are_taken() {
        for line in [
            "power level",
            "power life",
            "power life split-pair --off-after 10 --computer 15/15",
            "power life split-pair --studio-ua 646",
            "power solid --studio-key-us 50",
            "power view prod2-sm --part 2/10",
            "power visit split-left --hard --part 1/2",
            "power visit --hard",
            "power usb split-pair --part 1/6",
            "power restart split-pair --part 1/2",
            "power restart prod2-th --volt 2.8 --ohm 60 --leak 0,0.55 --part 1/48",
        ] {
            assert!(ok(line), "{line}");
        }
    }

    #[test]
    fn command_line_is_sound() {
        Cli::command().debug_assert();
    }
}
