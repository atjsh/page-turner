//! Days of cell life of the Split Keyboard Air. Run power life split-pair.
//! A day is a list of key presses. It decides how long each half is on, how fast the link runs and when it rests.
use crate::cells::{START_MC, mean_volt, usable};
use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use day::{Dice, Lived, live};
use sim_core::{
    cli::Product,
    event::{self, COMPUTER_KEY, Event, HALF_KEY, KEY_IN, UNANSWERED, answer},
};
use std::path::PathBuf;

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

#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Pattern {
    /// 2.6 hours of an office day.
    Light,
    /// 8 hours with the pauses of 571 office workers, 8,200 presses. Off in long breaks.
    Office,
    /// The target: 20,000 presses and never off in 8 hours.
    Heavy,
}

/// Extra battery load of USB Studio on Solid and Split right. The RPC thread blocks on
/// rpc_rx_sem (ZMK studio/rpc.c), but recovery can add CPU work to each local matrix scan.
#[derive(Clone, clap::Args)]
pub struct Studio {
    /// Extra current in uA while on, including pauses. 646 simulates a stuck HFXO and 1 MHz TIMER
    /// (nRF52840 PS v1.5, 5.2.1.9). Zero assumes no extra wakes or clock requests after unplug.
    #[arg(long, default_value_t = 0)]
    studio_ua: u32,
    /// Extra CPU time per local key in us, including scans until release. Zero for the baseline.
    #[arg(long, default_value_t = 0)]
    studio_key_us: u32,
}

impl Studio {
    fn mc(&self, on: f64, keys: f64, more: f64) -> f64 {
        (on * f64::from(self.studio_ua)
            + keys * f64::from(self.studio_key_us) * event::CPU * more / 1e3)
            / 1e3
    }
}

/// The defaults are the firmware: rest.c, computer.c, and both halves off after 15 minutes.
#[derive(Clone, clap::Args)]
pub struct Firmware {
    /// Link between the halves: interval/answer in ms, @ seconds since the last key. Without rest: 15/465.
    /// After 30 s it rests for 240 ms, but Zephyr's encryption ping keeps it at 5.2 to 6.3 events per second.
    #[arg(
        long,
        value_delimiter = ',',
        default_value = "15/480,120/480@1.5,175/480@30"
    )]
    pub halves: Vec<Pace>,
    /// Link to the computer. 15/15 if it allows no skipping.
    #[arg(long, default_value = "15/465")]
    pub computer: Pace,
    /// Minutes without a key until a half switches off.
    #[arg(long, default_value_t = 15.)]
    pub off_after: f64,
    /// Charge per radio event over the datasheet's sum, once measured. ZMK's 490 uA mean 1.48.
    #[arg(long)]
    pub event: Option<f64>,
    /// Radio of one half while nobody types, recorded with radio air. One file per pace of --halves.
    #[arg(long, value_delimiter = ',')]
    pub air: Vec<PathBuf>,
    #[command(flatten)]
    pub studio: Studio,
}

/// What nobody has measured on this keyboard: low, typical, high, and how to settle it.
type Guess = (&'static str, [f64; 3], &'static str);
const EVENT: usize = 0;
const AWAKE: usize = 1;
const PRESS: usize = 2;
const SUPPLY: usize = 3;
const SHARE: usize = 4;
const LOWEST: usize = 5;
const ONE_HAND: usize = 6;
const OFF: usize = 7;
const LOST: usize = 8;
const GUESSES: [Guess; 9] = [
    // Six measurements of similar boards lie between 1.17 and 1.48, 1.34 on average. Nobody has measured the bare sum.
    (
        "charge per radio event / datasheet sum",
        [1.05, 1.34, 1.6],
        "mean current of the right half, connected and idle",
    ),
    // Chip and clock 3.2 (p. 59). ZMK's whole quiet half takes 20 with its link, RMK's about 20 without.
    (
        "current between radio events, uA",
        [3.2, 6., 20.],
        "the same measurement on the left half",
    ),
    // ZMK: 0.365 mA while a key is held. 116 ms per press in 136 million keystrokes (Dhakal 2018).
    (
        "scanning per key press, uC",
        [25., 42., 70.],
        "mean current with one key held",
    ),
    (
        "losses of the supply all day, uA",
        [3., 5.1, 16.2],
        "current of a half that is switched off",
    ),
    // 12 or more cells per brand in TI SWRA349: no-name and one brand 50 to 54 %, the others 83 to 101 %.
    (
        "cell capacity / Energizer's curve",
        [0.55, 0.93, 1.05],
        "one set of the cells in real use",
    ),
    (
        "lowest voltage that still starts, V",
        [1.75, 1.9, 2.1],
        "start on a bench supply that is turned down",
    ),
    (
        "share of bursts typed with one hand",
        [0., 0.2, 0.5],
        "a log of the time and side of each key",
    ),
    (
        "chip switched off, uA",
        [0.4, 0.6, 5.],
        "current of a half that is switched off",
    ),
    (
        "radio events repeated after a loss",
        [0., 0.03, 0.2],
        "error counter of the radio in real use",
    ),
];
type World = [f64; GUESSES.len()];
fn typical() -> World {
    GUESSES.map(|g| g.1[1])
}
/// Everything at the end that shortens the life.
fn worst() -> World {
    std::array::from_fn(|i| GUESSES[i].1[if i == SHARE { 0 } else { 2 }])
}

const PARTS: [&str; 7] = [
    "link between halves",
    "link to computer",
    "searching and starting",
    "keys",
    "clock and memory",
    "supply losses",
    "Studio",
];
type Uses = [[f64; PARTS.len()]; 2];
/// The right half looks for the left one 30 ms out of every 62, as recorded in split-wake, for 10 s. Then 11.25 ms
/// out of every 640.
const SEARCH: [f64; 2] = [0.48, 11.25 / 640.];
/// The left half waits to be found with 13.3 uC (DevZone 80728, estimated with DC/DC) about every 125 ms.
const CALLING_MA: f64 = 13.3 / 125.;
/// Processor for one report of a press or release, estimated 1 ms each.
const REPORTS_MS: f64 = 2.;

/// mAh per day of the left and right half by PARTS.
fn uses(firmware: &Firmware, w: &World, l: &Lived, air: &[f64]) -> Uses {
    let more = event::at(mean_volt(usable(w[LOWEST])));
    let factor = firmware.event.unwrap_or(w[EVENT]);
    let uc = |e: Event| e.charge() * factor * more;
    let again = 1. + w[LOST];
    // A press and a release: two events with data and two that confirm the answer.
    let sent = |e| (2. * uc(e) + 2. * uc(answer(15.))) * again;
    // Without keys. A recording holds both links of the right half.
    let link = |right: bool| {
        firmware.halves.iter().enumerate().map(move |(k, p)| {
            let ma = air.get(k).map(|recorded| recorded * factor * more);
            l.linked[k]
                * ma.unwrap_or_else(|| {
                    if right {
                        uc(UNANSWERED) / p.ms
                    } else {
                        uc(answer(p.answer_ms)) * again / p.answer_ms
                    }
                })
        })
    };
    let computer = if air.is_empty() {
        let ms = firmware.computer.answer_ms;
        l.on[1] * uc(answer(ms)) * again / ms
    } else {
        0.
    };
    let [left, right] = l.keys;
    let own = |h: usize, handled: f64| {
        [
            (l.keys[h] * w[PRESS] + handled * REPORTS_MS * event::CPU) / 1e3 * more,
            (l.on[h] * w[AWAKE] + (86_400. - l.on[h]) * w[OFF]) / 1e3,
            86.4 * w[SUPPLY],
        ]
    };
    let search = l.search[0] * SEARCH[0] + l.search[1] * SEARCH[1];
    let mc = [
        [
            link(false).sum::<f64>() + left * sent(HALF_KEY) / 1e3,
            0.,
            l.calling * CALLING_MA * more + l.starts[0] * START_MC,
        ],
        [
            link(true).sum::<f64>() + 2. * left * (uc(KEY_IN) - uc(UNANSWERED)) * again / 1e3,
            computer + (left + right) * sent(COMPUTER_KEY) / 1e3,
            search * event::LISTEN * more + l.starts[1] * START_MC,
        ],
    ];
    std::array::from_fn(|h| {
        let ([a, b, c], [d, e, f]) = (mc[h], own(h, l.keys[h] + if h == 1 { left } else { 0. }));
        let studio = if h == 1 {
            firmware.studio.mc(l.on[h], right, more)
        } else {
            0.
        };
        [a, b, c, d, e, f, studio].map(|c| c / 3600.)
    })
}
/// Lithium coin cells lose about 1 % a year on the shelf (Energizer handbook). Taken as 2 % in use.
const AGEING: f64 = 0.02 / 365.;
fn days(w: &World, used: &[f64]) -> f64 {
    let mah = 2. * usable(w[LOWEST]) * w[SHARE];
    mah / (used.iter().sum::<f64>() + mah * AGEING)
}

/// Days of the left and right half: one in ten worlds is below the first, half and nine in ten below the others.
fn range(firmware: &Firmware, pattern: Pattern, air: &[f64]) -> [[f64; 3]; 2] {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    let mut all = [Vec::new(), Vec::new()];
    for _ in 0..500 {
        let w = dice.world();
        let lived = live(firmware, pattern, w[ONE_HAND], 2, &mut dice);
        for (days_of, used) in all.iter_mut().zip(uses(firmware, &w, &lived, air)) {
            days_of.push(days(&w, &used));
        }
    }
    all.map(|mut v| {
        v.sort_by(f64::total_cmp);
        [0.1, 0.5, 0.9].map(|q| v[(q * v.len() as f64) as usize])
    })
}
/// Days and mAh per day of both halves in one world.
fn one(firmware: &Firmware, pattern: Pattern, w: &World, air: &[f64]) -> ([f64; 2], Uses, Lived) {
    let l = live(firmware, pattern, w[ONE_HAND], 60, &mut Dice(7));
    let used = uses(firmware, w, &l, air);
    (used.map(|u| days(w, &u)), used, l)
}

/// Mean mA at 3 V of a recording made with radio air while nobody typed.
fn recorded(path: &std::path::Path) -> Result<f64> {
    let events = sim_core::supply::air(path, 0., f64::INFINITY)?;
    let span = events.last().map_or(0., |e| e.0) - events.first().map_or(0., |e| e.0);
    ensure!(span > 1000., "record more than a second");
    let uc: f64 = events[1..].iter().map(|e| e.1).sum();
    Ok(uc / span / event::at(2.7))
}

/// Days of one half with each guess alone at its low and high end, the largest effect first.
fn weigh(firmware: &Firmware, h: usize, air: &[f64]) -> Vec<(String, [f64; 2], &'static str)> {
    let at = |f: &Firmware, w: &World| one(f, Pattern::Heavy, w, air).0[h];
    let mut rows: Vec<_> = GUESSES
        .iter()
        .enumerate()
        .map(|(i, (name, range, settle))| {
            let ends = [0, 2].map(|e| {
                let mut w = typical();
                w[i] = range[e];
                at(firmware, &w)
            });
            (
                format!("{name} {} to {}", range[0], range[2]),
                ends,
                *settle,
            )
        })
        .collect();
    if h == 1 && air.is_empty() {
        let mut strict = firmware.clone();
        strict.computer.answer_ms = strict.computer.ms;
        rows.push((
            "computer allows no skipping".into(),
            [&strict, firmware].map(|f| at(f, &typical())),
            "latency that the computer grants, in the log",
        ));
    }
    let size = |r: &(String, [f64; 2], &str)| (r.1[1] / r.1[0]).ln().abs();
    rows.sort_by(|a, b| size(b).total_cmp(&size(a)));
    rows
}

const HALVES: [&str; 2] = ["left", "right"];
pub fn life(product: Product, firmware: &Firmware) -> Result<()> {
    let paces = &firmware.halves;
    ensure!(
        paces[0].after == 0. && paces.windows(2).all(|w| w[0].after < w[1].after),
        "the first pace starts at once, the others in order"
    );
    let air = firmware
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
        air.is_empty() || air.len() == paces.len() && sides.len() == 1,
        "choose one half and a recording per pace"
    );
    println!(
        "Split Keyboard Air | 2 x CR2032 per half, {:.0} mAh usable of each | days per change: 1 in 10 below, median, 1 in 10 above",
        usable(1.9)
    );
    for (name, pattern) in [
        ("light", Pattern::Light),
        ("office", Pattern::Office),
        ("heavy", Pattern::Heavy),
    ] {
        let (days, _, l) = one(firmware, pattern, &typical(), &air);
        let bad = one(firmware, pattern, &worst(), &air).0;
        let spread = range(firmware, pattern, &air);
        for &h in sides {
            let [low, middle, high] = spread[h];
            println!(
                "{name:6} {:5} {low:4.0} {middle:4.0} {high:4.0} | all typical {:4.0}, all bad {:3.0} | {:.1} h on, {:.1} starts, {:.0} keys",
                HALVES[h],
                days[h],
                bad[h],
                l.on[h] / 3600.,
                l.starts[h],
                l.keys[h]
            );
        }
    }
    let (base, used, _) = one(firmware, Pattern::Heavy, &typical(), &air);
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
        for (name, [low, high], settle) in weigh(firmware, h, &air) {
            println!("{low:4.0} {high:4.0}  {name:58} {settle}");
        }
    }
    Ok(())
}

/// One person at one keyboard with both hands: seconds on, starts and keys per day.
fn alone(pattern: Pattern, off_after: f64, days: u32, dice: &mut Dice) -> [f64; 3] {
    let off = off_after * 60.;
    let mut sum = [0.; 3];
    for _ in 0..days {
        let (mut until, mut last) = (0., 0.);
        for (t, _) in day::day(pattern, 0., off, dice) {
            sum[0] += f64::min(until, t) - f64::min(until, last);
            // The press that switches the keyboard on is not sent.
            if until > t {
                sum[2] += 1.
            } else {
                sum[1] += 1.
            }
            (until, last) = (t + off, t);
        }
        sum[0] += off;
    }
    sum.map(|s| s / f64::from(days))
}
/// Days of the Solid Keyboard Air: the right half without its link to the left one.
pub fn solid(name: &str, studio: &Studio) -> Result<()> {
    const NAMES: [&str; 6] = [
        "link",
        "starts",
        "keys",
        "clock and memory",
        "supply losses",
        "Studio",
    ];
    let answer_ms = 465.;
    let one = |w: &World, [on, starts, keys]: [f64; 3], answer_ms: f64| {
        let mah = usable(w[LOWEST]);
        let more = event::at(mean_volt(mah));
        let again = 1. + w[LOST];
        let uc = |e: Event| e.charge() * w[EVENT] * more * again;
        let used = [
            on * uc(answer(answer_ms)) / answer_ms,
            starts * START_MC,
            keys * (2. * uc(COMPUTER_KEY)
                + 2. * uc(answer(15.))
                + (w[PRESS] + REPORTS_MS * event::CPU) * more)
                / 1e3,
            (on * w[AWAKE] + (86_400. - on) * w[OFF]) / 1e3,
            86.4 * w[SUPPLY],
            studio.mc(on, keys, more),
        ]
        .map(|mc| mc / 3600.);
        (days(w, &used), used, mah)
    };
    let (_, _, mah) = one(&typical(), [0.; 3], answer_ms);
    println!(
        "{name}: {mah:.0} mAh usable of each cell | days: 1 in 10 below, median, 1 in 10 above"
    );
    for (label, pattern) in [
        ("light", Pattern::Light),
        ("office", Pattern::Office),
        ("heavy", Pattern::Heavy),
    ] {
        let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
        let mut all: Vec<f64> = (0..500)
            .map(|_| {
                let w = dice.world();
                let l = alone(pattern, 15., 2, &mut dice);
                one(&w, l, answer_ms).0
            })
            .collect();
        all.sort_by(f64::total_cmp);
        let l = alone(pattern, 15., 60, &mut Dice(7));
        let (days, used, _) = one(&typical(), l, answer_ms);
        println!(
            "  {label:6} {:4.0} {:4.0} {:4.0} days | all typical {days:4.0}, no skipping {:4.0}, all bad {:4.0} | {:.1} h on, {:.1} starts, {:.0} keys | {}",
            all[50],
            all[250],
            all[450],
            one(&typical(), l, 15.).0,
            one(&worst(), l, answer_ms).0,
            l[0] / 3600.,
            l[1],
            l[2],
            NAMES
                .iter()
                .zip(used)
                .map(|(n, u)| format!("{n} {u:.2}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
