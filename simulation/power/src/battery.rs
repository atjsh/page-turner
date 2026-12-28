//! Days of cell life of the Split Keyboard. Run power life split-pair, or --compare for the designs side by side.
//! A day is a list of key presses. It decides how long each half is on, how fast the links run and when they sleep.
use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use day::{Dice, Lived, live};
use sim_core::{
    cells::{AAA, CR2032, CR2450, CR2477, Cell, Pack},
    cli::Product,
    event::{COMPUTER_KEY, Chip, DCDC, Event, HALF_KEY, KEY_IN, LDO, UNANSWERED, answer},
};
use std::path::PathBuf;

pub mod chart;
mod day;

/// Interval of a link in ms, how often the other side answers, and seconds since the last key from which it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    pub ms: f64,
    pub answer_ms: f64,
    pub after: f64,
}
impl std::str::FromStr for Pace {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        let (rate, after) = s.split_once('@').unwrap_or((s, "0"));
        let (ms, answer) = rate
            .split_once('/')
            .context("expected INTERVAL/ANSWER[@SECONDS]")?;
        let (ms, answer_ms, after) = (ms.parse()?, answer.parse()?, after.parse()?);
        ensure!(
            ms >= 7.5 && answer_ms >= ms && after >= 0.,
            "7.5 <= INTERVAL <= ANSWER required"
        );
        Ok(Self {
            ms,
            answer_ms,
            after,
        })
    }
}

/// Which side opens every event of the link between the halves and so pays for it.
#[derive(Clone, Copy, PartialEq, Debug, ValueEnum)]
pub enum Waits {
    Right,
    Left,
    /// A receiver in the computer. Both halves only answer, and there is no separate link to the computer.
    Receiver,
}
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Kind {
    Cr2032,
    Cr2450,
    Cr2477,
    /// Two in series count as one.
    Aaa,
}
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Pattern {
    /// 2.6 hours of an office day.
    Light,
    /// 8 hours with the pauses of 571 office workers, 8,200 presses. Off in long breaks.
    Office,
    /// The target: 20,000 presses and never off in 8 hours.
    Heavy,
}

#[derive(Clone, clap::Args)]
pub struct Design {
    /// Link between the halves, or to the receiver: interval/answer in ms, @ seconds since the last key.
    /// A link that rests: 15/480,120/480@1.5,240/480@30
    #[arg(long, value_delimiter = ',', default_value = "15/465")]
    pub halves: Vec<Pace>,
    /// Link to the computer. 15/15 if it allows no skipping.
    #[arg(long, default_value = "15/465")]
    pub computer: Pace,
    /// Minutes without a key until a half switches off.
    #[arg(long, default_value_t = 15.)]
    pub off_after: f64,
    #[arg(long, value_enum, default_value = "right")]
    pub waits: Waits,
    #[arg(long, value_enum, default_value = "cr2032")]
    pub cell: Kind,
    /// Cells per half.
    #[arg(long, default_value_t = 2)]
    pub count: u32,
    /// A MOSFET per cell instead of the diode.
    #[arg(long)]
    pub mosfet: bool,
    /// Without the chip's DC/DC converter.
    #[arg(long)]
    pub ldo: bool,
    /// Charge per radio event over the datasheet's sum, once measured. ZMK's 490 uA mean 1.48.
    #[arg(long)]
    pub event: Option<f64>,
    /// Radio of one half while nobody types, recorded with radio air. One file per pace of --halves.
    #[arg(long, value_delimiter = ',')]
    pub air: Vec<PathBuf>,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            halves: vec![Pace {
                ms: 15.,
                answer_ms: 465.,
                after: 0.,
            }],
            computer: Pace {
                ms: 15.,
                answer_ms: 465.,
                after: 0.,
            },
            off_after: 15.,
            waits: Waits::Right,
            cell: Kind::Cr2032,
            count: 2,
            mosfet: false,
            ldo: false,
            event: None,
            air: Vec::new(),
        }
    }
}
impl Design {
    fn pack(&self) -> Pack {
        let cell: &'static Cell = match self.cell {
            Kind::Cr2032 => &CR2032,
            Kind::Cr2450 => &CR2450,
            Kind::Cr2477 => &CR2477,
            Kind::Aaa => &AAA,
        };
        Pack {
            cell,
            count: self.count,
            mosfet: self.mosfet,
        }
    }
    fn chip(&self) -> &'static Chip {
        if self.ldo { &LDO } else { &DCDC }
    }
    /// Index of the half that keeps the link: 0 left, 1 right.
    fn keeper(&self) -> Option<usize> {
        match self.waits {
            Waits::Left => Some(0),
            Waits::Right => Some(1),
            Waits::Receiver => None,
        }
    }
}

/// What nobody has measured on this keyboard: low, typical, high, and how to settle it.
pub struct Guess {
    pub name: &'static str,
    pub at: [f64; 3],
    pub settle: &'static str,
}
const fn guess(name: &'static str, at: [f64; 3], settle: &'static str) -> Guess {
    Guess { name, at, settle }
}
const EVENT: usize = 0;
const AWAKE: usize = 1;
const PRESS: usize = 2;
const SUPPLY: usize = 3;
const SHARE: usize = 4;
const LOWEST: usize = 5;
const ONE_HAND: usize = 6;
const OFF: usize = 7;
const LOST: usize = 8;
pub const GUESSES: [Guess; 9] = [
    // Low and high from the crystal types on p. 99 and 275 to 700 us of processor time. Others measured 1.2 to 1.5.
    guess(
        "charge per radio event / datasheet sum",
        [0.85, 1., 1.5],
        "mean current of the right half, connected and idle",
    ),
    // Chip and clock 3.2 (p. 59). ZMK's whole quiet half takes 20 with its link, RMK's about 20 without.
    guess(
        "current between radio events, uA",
        [3.2, 6., 20.],
        "the same measurement on the left half",
    ),
    // ZMK: 0.365 mA while a key is held. 116 ms per press in 136 million keystrokes (Dhakal 2018).
    guess(
        "scanning per key press, uC",
        [25., 42., 70.],
        "mean current with one key held",
    ),
    guess(
        "losses of the supply all day, uA",
        [3., 5.1, 16.2],
        "current of a half that is switched off",
    ),
    // 12 or more cells per brand in TI SWRA349: no-name and one brand 50 to 54 %, the others 83 to 101 %.
    guess(
        "cell capacity / Energizer's curve",
        [0.55, 0.93, 1.05],
        "one set of the cells in real use",
    ),
    guess(
        "lowest voltage that still starts, V",
        [1.75, 1.9, 2.1],
        "start on a bench supply that is turned down",
    ),
    guess(
        "share of bursts typed with one hand",
        [0., 0.2, 0.5],
        "a log of the time and side of each key",
    ),
    guess(
        "chip switched off, uA",
        [0.4, 0.6, 5.],
        "current of a half that is switched off",
    ),
    guess(
        "radio events repeated after a loss",
        [0., 0.03, 0.2],
        "error counter of the radio in real use",
    ),
];
pub type World = [f64; GUESSES.len()];
pub fn typical() -> World {
    std::array::from_fn(|i| GUESSES[i].at[1])
}
/// Everything at the end that shortens the life.
fn worst() -> World {
    std::array::from_fn(|i| GUESSES[i].at[if i == SHARE { 0 } else { 2 }])
}

pub const PARTS: [&str; 6] = [
    "link between halves",
    "link to computer",
    "searching and starting",
    "keys",
    "clock and memory",
    "supply losses",
];
/// ZMK looks for the other half 30 ms out of every 62, as recorded in split-wake after the left half went off.
const SEARCH: f64 = 0.48;
/// A half that waits to be found sends 13.3 uC (DevZone 80728, estimated with DC/DC) about every 125 ms.
const CALLING_MA: f64 = 13.3 / 125.;
/// Boot, search and connect: 6.3 mA for half a second and about a second of radio. Estimate.
const START_MC: f64 = 5.;
/// Processor for one report of a press or release, estimated 1 ms each.
const REPORTS_MS: f64 = 2.;

/// mAh per day of each half by PARTS.
fn uses(design: &Design, w: &World, l: &Lived, air: &[f64]) -> [[f64; 6]; 2] {
    let chip = design.chip();
    let pack = design.pack();
    let more = chip.at(pack.volt(pack.usable(BOOT_MA, w[LOWEST])));
    let event = design.event.unwrap_or(w[EVENT]);
    let uc = |e: Event| e.charge(chip) * event * more;
    let again = 1. + w[LOST];
    // A press and a release: two events with data and two that confirm the computer's or the other half's answer.
    let sent = |e| (2. * uc(e) + 2. * uc(answer(15.))) * again;
    std::array::from_fn(|h| {
        let keeps = design.keeper() == Some(h);
        let other = l.keys[1 - h];
        let mut mc = [0.; 6];
        for (k, (p, s)) in design.halves.iter().zip(&l.linked[h]).enumerate() {
            let ma = if let Some(&recorded) = air.get(k) {
                recorded * event * more
            } else if keeps {
                uc(UNANSWERED) / p.ms
            } else {
                uc(answer(p.answer_ms)) * again / p.answer_ms
            };
            mc[0] += s * ma;
        }
        mc[0] += if keeps {
            2. * other * (uc(KEY_IN) - uc(UNANSWERED)) * again
        } else {
            l.keys[h] * sent(HALF_KEY)
        } / 1e3;
        if keeps {
            if air.is_empty() {
                mc[1] = l.on[h] * uc(answer(design.computer.answer_ms)) * again
                    / design.computer.answer_ms;
            }
            mc[1] += (l.keys[h] + other) * sent(COMPUTER_KEY) / 1e3;
            mc[2] = l.alone[h] * SEARCH * chip.listen() * more;
        } else {
            mc[2] = l.alone[h] * CALLING_MA * more;
        }
        let handled = l.keys[h] + if keeps { other } else { 0. };
        mc[3] = (l.keys[h] * w[PRESS] + handled * REPORTS_MS * chip.cpu()) / 1e3 * more;
        mc[4] = (l.on[h] * w[AWAKE] + (86_400. - l.on[h]) * w[OFF]) / 1e3;
        mc[5] = 86.4 * w[SUPPLY];
        mc[2] += l.starts[h] * START_MC;
        mc.map(|c| c / 3600.)
    })
}
/// The bootloader starts at every wake-up without the DC/DC converter. It needs more than the radio's pulses.
const BOOT_MA: f64 = 6.3;
/// Lithium coin cells lose about 1 % a year on the shelf (Energizer handbook). Taken as 2 % in use.
const AGEING: f64 = 0.02 / 365.;
fn days(design: &Design, w: &World, used: &[f64; 6]) -> f64 {
    let pack = design.pack();
    let mah = pack.usable(BOOT_MA, w[LOWEST]) * w[SHARE] * f64::from(design.count);
    mah / (used.iter().sum::<f64>() + mah * AGEING)
}

/// Days of the left and right half: one in ten worlds is below the first, half and nine in ten below the others.
pub fn range(design: &Design, pattern: Pattern, air: &[f64]) -> [[f64; 3]; 2] {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    let mut all = [Vec::new(), Vec::new()];
    for _ in 0..500 {
        let w = dice.world();
        let used = uses(
            design,
            &w,
            &live(design, pattern, w[ONE_HAND], 2, &mut dice),
            air,
        );
        for h in 0..2 {
            all[h].push(days(design, &w, &used[h]));
        }
    }
    all.map(|mut v| {
        v.sort_by(f64::total_cmp);
        [0.1, 0.5, 0.9].map(|q| v[(q * v.len() as f64) as usize])
    })
}
/// Days and mAh per day of both halves in one world.
pub fn one(
    design: &Design,
    pattern: Pattern,
    w: &World,
    air: &[f64],
) -> ([f64; 2], [[f64; 6]; 2], Lived) {
    let l = live(design, pattern, w[ONE_HAND], 60, &mut Dice(7));
    let used = uses(design, w, &l, air);
    ([0, 1].map(|h| days(design, w, &used[h])), used, l)
}

/// Mean mA at 3 V of a recording made with radio air while nobody typed.
fn recorded(path: &std::path::Path) -> Result<f64> {
    let events = sim_core::supply::air(path, 0., f64::INFINITY)?;
    let span = events.last().map_or(0., |e| e.0) - events.first().map_or(0., |e| e.0);
    ensure!(span > 1000., "record more than a second");
    let uc: f64 = events[1..].iter().map(|e| e.1).sum();
    Ok(uc / span / DCDC.at(2.7))
}

const HALVES: [&str; 2] = ["left", "right"];
pub fn life(product: Product, design: &Design) -> Result<()> {
    ensure!(
        design.halves[0].after == 0.,
        "the first pace starts at once"
    );
    ensure!(
        design.halves.windows(2).all(|w| w[0].after < w[1].after),
        "paces in order of their start"
    );
    let air = design
        .air
        .iter()
        .map(|p| recorded(p))
        .collect::<Result<Vec<_>>>()?;
    let sides: &[usize] = match product {
        Product::SplitLeft => &[0],
        Product::SplitRight => &[1],
        _ => &[0, 1],
    };
    ensure!(
        air.is_empty() || air.len() == design.halves.len() && sides.len() == 1,
        "one half, a file per pace"
    );
    let pack = design.pack();
    println!(
        "Split Keyboard | {} x {} per half | {:.0} mAh usable of each at {:.2} V on the board\n\
         radio events: {:.2} uC if unanswered, {:.2} to answer, at 3 V\n\
         days per change: 1 in 10 below, median, 1 in 10 above",
        design.count,
        pack.cell.name,
        pack.usable(BOOT_MA, 1.9),
        pack.volt(pack.usable(BOOT_MA, 1.9)),
        UNANSWERED.charge(design.chip()) * design.event.unwrap_or(1.),
        answer(465.).charge(design.chip()) * design.event.unwrap_or(1.),
    );
    for (name, pattern) in [
        ("light", Pattern::Light),
        ("office", Pattern::Office),
        ("heavy", Pattern::Heavy),
    ] {
        let (days, _, l) = one(design, pattern, &typical(), &air);
        let bad = one(design, pattern, &worst(), &air).0;
        let spread = range(design, pattern, &air);
        for &h in sides {
            println!(
                "{name:6} {:5} {:4.0} {:4.0} {:4.0} | all typical {:4.0}, all bad {:3.0} | {:4.1} h on, {:.1} h alone, {:.1} starts, {:.0} keys",
                HALVES[h],
                spread[h][0],
                spread[h][1],
                spread[h][2],
                days[h],
                bad[h],
                l.on[h] / 3600.,
                l.alone[h] / 3600.,
                l.starts[h],
                l.keys[h]
            );
        }
    }
    let (base, used, _) = one(design, Pattern::Heavy, &typical(), &air);
    println!("\nmAh per day, heavy, all typical");
    for (k, part) in PARTS.iter().enumerate() {
        print!("{part:26}");
        for &h in sides {
            print!(" {:6} {:.2}", HALVES[h], used[h][k]);
        }
        println!();
    }
    for &h in sides {
        println!(
            "\ndays of the {} half if only this changes, heavy, typical {:.0}",
            HALVES[h], base[h]
        );
        for (name, [low, high], settle) in weigh(design, h, &air) {
            println!("{low:4.0} {high:4.0}  {name:58} {settle}");
        }
    }
    Ok(())
}

/// Days of one half with each guess alone at its low and high end, the largest effect first.
fn weigh(design: &Design, h: usize, air: &[f64]) -> Vec<(String, [f64; 2], &'static str)> {
    let at = |d: &Design, w: &World| one(d, Pattern::Heavy, w, air).0[h];
    let mut rows: Vec<_> = GUESSES
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let ends = [0, 2].map(|e| {
                let mut w = typical();
                w[i] = g.at[e];
                at(design, &w)
            });
            (
                format!("{} {} to {}", g.name, g.at[0], g.at[2]),
                ends,
                g.settle,
            )
        })
        .collect();
    let base = at(design, &typical());
    if design.keeper() == Some(h) && air.is_empty() {
        let strict = Design {
            computer: Pace {
                answer_ms: design.computer.ms,
                ..design.computer
            },
            ..design.clone()
        };
        let (_, _, mut l) = one(design, Pattern::Heavy, &typical(), air);
        l.alone[h] += 3600.;
        l.linked[h][0] -= 3600.;
        let alone = days(design, &typical(), &uses(design, &typical(), &l, air)[h]);
        rows.push((
            "left half off or empty for an hour of use a day".into(),
            [alone, base],
            "a log of both halves over some days",
        ));
        rows.push((
            "computer allows no skipping".into(),
            [at(&strict, &typical()), base],
            "latency that the computer grants, in the log",
        ));
    }
    rows.sort_by(|a, b| {
        let size = |r: &(String, [f64; 2], &str)| (r.1[1] / r.1[0]).ln().abs();
        size(b).total_cmp(&size(a))
    });
    rows
}

#[cfg(test)]
mod tests;
