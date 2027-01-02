//! Runs the wired Air firmware on one or two emulated RP2040s. `firmware --help`.
mod chip;
mod files;
mod flash;
mod judge;
mod plot;
mod rig;
mod scenarios;
mod studio;
mod uart;
mod usb;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use files::Images;
use judge::{Verdict, quantile};
use rayon::prelude::*;
use rig::Rig;
use scenarios::*;
use std::{fs, path::PathBuf, process::ExitCode, sync::Arc};

/// Time is counted in picoseconds.
pub const US: u64 = 1_000_000;
pub const MS: u64 = 1000 * US;

#[derive(Parser)]
#[command(
    about = "Air SE firmware on emulated hardware with a USB host and keys",
    after_help = "RAYON_NUM_THREADS limits the processors. Each repetition of typing takes about two minutes of one processor."
)]
struct Cli {
    /// ELF file of the boot ROM, B2, from the releases of raspberrypi/pico-bootrom-rp2040.
    rom: PathBuf,
    /// Folder with air_right-zmk.uf2, air_right-zmk.elf and the same for the left half.
    images: PathBuf,
    /// Treat images as the UF2 file of the one-piece keyboard.
    #[arg(long)]
    solid: bool,
    /// Treat images as the UF2 file of Page Turner Pro SE.
    #[arg(long)]
    page: bool,
    /// Images with the wired transport as ZMK has it. Here keys must get stuck.
    #[arg(long)]
    stock: Option<PathBuf>,
    /// Folder for the pictures.
    #[arg(long)]
    out: Option<PathBuf>,
    /// Repetitions of the random parts.
    #[arg(long, default_value_t = 4)]
    seeds: u64,
    /// All of them without a choice.
    #[arg(long, value_delimiter = ',')]
    only: Vec<Part>,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Part {
    Start,
    Keys,
    Typing,
    Fault,
    Device,
    Restart,
    Sleep,
    Studio,
    Erase,
    Update,
}

struct Row(bool, String);

fn ms(t: u64) -> f64 {
    t as f64 / MS as f64
}

fn row(good: bool, text: String) -> Row {
    Row(good, text)
}

/// Least, median, 99 % and most of the delays of a half.
fn delays(v: &Verdict, left: bool) -> String {
    let mut d: Vec<u64> = v
        .delays
        .iter()
        .filter(|d| d.0 == left)
        .map(|d| d.2)
        .collect();
    let q: Vec<String> = [0., 0.5, 0.99, 1.]
        .iter()
        .map(|q| format!("{:.1}", quantile(&mut d, *q)))
        .collect();
    q.join(" / ")
}

fn start_rows(images: &Arc<Images>, seeds: u64) -> Vec<Row> {
    let values = each(256, |v| first_byte(images, v as u8));
    let good = values.iter().filter(|v| **v).count();
    let first = row(
        good == 256,
        format!("first byte of RAM 0 to 255 at power on, the rest random: {good} of 256 starts"),
    );
    let slowest = [(6.5e6, 1, 2), (12e6, 1, 2), (1.8e6, 1, 2), (1.8e6, 10, 10)];
    slowest
        .into_par_iter()
        .map(|(ring, crystal, rise)| {
            let times: Vec<_> = (1..=seeds).map(|s| start(images, ring, crystal * MS, rise * MS, true, s)).collect();
            let worst = times.iter().flatten().max().copied().unwrap_or(0);
            let good = times.iter().all(Option::is_some) && 2 * worst < 250 * MS;
            row(good, format!("start, ring {} MHz, crystal {crystal} ms, supply {rise} ms: first frame after {:.1} ms of 250", ring / 1e6, ms(worst)))
        })
        .chain([first])
        .collect()
}

fn key_rows(ready: &Rig) -> Vec<Row> {
    let v = every_key(ready);
    let (held, free) = many(ready);
    vec![
        row(
            v.clean(),
            format!(
                "{} keys alone, both layers: {} changes, lost {}, extra {}",
                ready.keys().len() - 1,
                v.typed,
                v.lost,
                v.extra
            ),
        ),
        row(
            held == 6 && free,
            format!("8 letters at once: {held} at the computer, none left: {free}"),
        ),
    ]
}

fn typing_rows(ready: &Rig, seeds: u64, out: &Option<PathBuf>) -> Result<Vec<Row>> {
    let mut rows = vec![];
    for (name, events, gap, together, bounce) in [
        ("10 keys/s, clean contacts", 1000, 50, 4, 0),
        ("10 keys/s, bounce up to 4 ms", 500, 50, 4, 4),
        ("40 keys/s, up to 5 at once", 1000, 12, 5, 4),
        ("40 keys/s, up to 6 at once", 1000, 12, 6, 4),
    ] {
        let runs = each(seeds, |s| {
            typing(ready, s, events, gap * MS, together, bounce * MS)
        });
        let (mut all, mut queued, mut overruns) = (Verdict::default(), [0; 2], 0);
        for (v, rig) in runs {
            all.add(v);
            queued = [queued[0].max(rig.queued[0]), queued[1].max(rig.queued[1])];
            overruns += rig.right.io.uart.overruns;
        }
        rows.push(row(
            (all.clean() || together == 6 && all.lost == 2 * all.full && all.extra == 0) && overruns == 0,
            format!(
                "{name}: {} changes, lost {} ({} of the presses with six keys down), extra {}, wrong order up to {:.2} ms apart, left {} ms, right {} ms, waiting bytes {queued:?}",
                all.typed, all.lost, all.full, all.extra, ms(all.swapped), delays(&all, true), delays(&all, false)
            ),
        ));
        if let (0, Some(out)) = (bounce, out) {
            plot::delays(&out.join("firmware-delay.png"), &all)?;
        }
    }
    let mut rig = ready.clone();
    let before = rig.right.io.uart.received;
    rig.run(1000 * MS);
    let load = (rig.right.io.uart.received - before) as f64 * 10. / 1152.;
    rows.push(row(
        load < 50.,
        format!("line from left to right without typing: {load:.0} % in use"),
    ));
    Ok(rows)
}

fn fault_rows(ready: &Rig, seeds: u64) -> Vec<Row> {
    let mut rows = vec![];
    for down in [true, false] {
        let times: Vec<_> = (0..62)
            .into_par_iter()
            .filter(|p| ready.keys()[*p].left)
            .map(|p| lost_change(ready, p, down))
            .collect();
        let worst = times.iter().flatten().max().copied().unwrap_or(0);
        let good = times.len() == 28 && times.iter().all(Option::is_some);
        rows.push(row(
            good && worst < 120 * MS,
            format!(
                "lost {} of each left key: right again after {:.1} ms at most",
                if down { "press" } else { "release" },
                ms(worst)
            ),
        ));
    }
    for bounce in [false, true] {
        let all = each(25 * seeds, |s| pulled(ready, s, bounce));
        let worst = all.iter().filter_map(|l| l.release).max().unwrap_or(0);
        let good = all.iter().all(|l| l.release.is_some() && l.recovered) && worst <= 40 * MS;
        let back = all.iter().map(|l| l.back).max().unwrap_or(0);
        rows.push(row(good, format!("lead pulled{}, key held, {} times: released after {:.1} ms at most, back {:.0} ms after the plug", if bounce { " with bounce" } else { "" }, all.len(), ms(worst), ms(back))));
    }
    for (fault, name) in [
        (Fault::Bits(10.), "10 wrong bits/s".to_string()),
        (Fault::Bits(100.), "100 wrong bits/s".into()),
        (Fault::Lost(0.01), "1 % of the characters lost".into()),
        (Fault::Burst(5 * MS), "5 ms of noise, 3 a second".into()),
        (Fault::Burst(40 * MS), "40 ms of noise, 3 a second".into()),
    ] {
        let all = each(3 * seeds, |s| disturbed(ready, s, fault));
        let worst = all.iter().map(|d| d.wrong).max().unwrap_or(0);
        let good = all.iter().all(|d| !d.stuck && d.recovered && d.ghosts == 0);
        rows.push(row(
            good,
            format!(
                "{name}: wrong for {:.0} ms at most, other keys {}, power cuts {}",
                ms(worst),
                all.iter().map(|d| d.ghosts).sum::<usize>(),
                all.iter().map(|d| d.cuts).sum::<usize>()
            ),
        ));
    }
    rows
}

/// Counts of the circuit at the edges of all tolerances, from simulation/wired: PROBE low, PROBE high.
const GENUINE: [[f64; 2]; 5] = [
    [412., 1127.],
    [412., 1846.],
    [837., 1846.],
    [837., 1235.],
    [729., 1127.],
];
const WRONG: [(&str, [f64; 2]); 12] = [
    ("headphones", [0., 0.]),
    ("headphones", [159., 0.]),
    ("headphones", [0., 159.]),
    ("headset with swapped ground", [850., 1089.]),
    ("headset with swapped ground", [811., 1050.]),
    ("headset with swapped ground", [890., 1128.]),
    ("headset with swapped ground", [2151., 2151.]),
    ("line output", [104., 104.]),
    ("second right half", [1244., 1244.]),
    ("second right half", [1244., 1908.]),
    ("second right half", [2204., 2204.]),
    ("open end", [1396., 1903.]),
];

fn device_rows(images: &Arc<Images>, seeds: u64, out: &Option<PathBuf>) -> Result<Vec<Row>> {
    const NOISE: f64 = 8.; // 1.3 counts of noise, six times.
    let mut rows = vec![];
    let good: Vec<bool> = (0..GENUINE.len() as u64 * 5 * seeds)
        .into_par_iter()
        .map(|i| {
            identified(
                images,
                [134., 162.],
                GENUINE[i as usize % GENUINE.len()],
                NOISE,
                i,
            )
        })
        .collect();
    rows.push(row(
        good.iter().all(|g| *g),
        format!(
            "genuine left half at the edges of the circuit with noise: {} of {} starts",
            good.iter().filter(|g| **g).count(),
            good.len()
        ),
    ));
    let wrong: Vec<_> = WRONG
        .into_par_iter()
        .map(|(name, high)| {
            (
                name,
                high,
                device(images, [0.; 2], high, NOISE, 1500 * MS, 1),
            )
        })
        .collect();
    for (name, high, (starts, _)) in wrong {
        rows.push(row(
            starts == 0,
            format!("{name} {high:?}: link power on {starts} times"),
        ));
    }
    let mut charger = Rig::new(images, 1);
    charger.run(1500 * MS);
    rows.push(row(
        power_times(&charger, 0).0 == 0,
        "charger without data: link power stays off".into(),
    ));
    let (starts, on, recovered) = three_poles(images);
    rows.push(row(starts == 1 && recovered, format!("three-pole lead between the halves: {starts} try of {:.0} ms in 4 s, genuine lead works afterwards: {recovered}", ms(on))));
    if let Some(out) = out {
        let alone = Rig::alone(images, 3);
        let points: Vec<[f64; 2]> = (0..32)
            .flat_map(|y| {
                (0..22).map(move |x| [f64::from(x) * 50. + 25., f64::from(y) * 75. + 37.])
            })
            .collect();
        let map: Vec<_> = points
            .into_par_iter()
            .map(|p| (p, accepted(&alone, p)))
            .collect();
        plot::devices(&out.join("firmware-devices.png"), &map, &GENUINE, &WRONG)?;
    }
    Ok(rows)
}

fn restart_rows(ready: &Rig, seeds: u64) -> Vec<Row> {
    let mut rows = vec![];
    for (half, name) in [(Half::Left, "left"), (Half::Right, "right")] {
        let all = each(15 * seeds, |s| restarted(ready, half, s));
        let longest = all.iter().map(|r| r.1).max().unwrap_or(0);
        rows.push(row(all.iter().all(|r| r.0 && r.2), format!("{name} half starts again with keys held, {} times: no key left, works after {:.0} ms at most", all.len(), ms(longest))));
    }
    let (works, time) = host_reset(ready);
    rows.push(row(
        works,
        format!(
            "computer resets the bus with a left key held: works after {:.0} ms",
            ms(time)
        ),
    ));
    for (interval, pause, name) in [
        (1, 0, "asks every 1 ms"),
        (10, 0, "asks every 10 ms"),
        (1, 25, "silent for 25 ms"),
    ] {
        let v = slow_host(ready, interval, pause * MS);
        rows.push(row(
            v.clean(),
            format!("computer {name}: lost {}, extra {}", v.lost, v.extra),
        ));
    }
    rows
}

fn sleep_rows(ready: &Rig) -> Vec<Row> {
    let mut rows = vec![];
    for (position, allowed, name) in [
        (1, true, "left key"),
        (21, true, "right key"),
        (21, false, "right key, computer forbids it"),
    ] {
        let s = sleep(ready, position, allowed);
        rows.push(row(
            s.woke.is_some() == allowed && s.works && s.power_in_suspend,
            format!("sleep, {name}: wakes after {:?} ms, types itself: {}, processors busy {:.0} % right, {:.0} % left, works: {}", s.woke.map(ms), s.first_key_typed, 100. * s.awake[0], 100. * s.awake[1], s.works),
        ));
    }
    for (sleeping, name) in [
        (true, "during sleep"),
        (false, "while the computer does not ask for 200 ms"),
    ] {
        let down = released_unseen(ready, sleeping);
        rows.push(row(
            true,
            format!("note: key released {name} is still down at the computer: {down}"),
        ));
    }
    rows
}

fn part(part: Part, cli: &Cli, images: &Arc<Images>, ready: &Rig) -> Result<Vec<Row>> {
    Ok(match part {
        Part::Start => start_rows(images, cli.seeds),
        Part::Keys => key_rows(ready),
        Part::Typing => typing_rows(ready, cli.seeds, &cli.out)?,
        Part::Fault => fault_rows(ready, cli.seeds),
        Part::Device => device_rows(images, cli.seeds, &cli.out)?,
        Part::Restart => restart_rows(ready, cli.seeds),
        Part::Sleep => sleep_rows(ready),
        Part::Studio => {
            let kept = change_key(ready)?;
            let held = held_at_start(images)?;
            vec![
                row(held, format!("Studio: M held at power on opens it without typing M: {held}")),
row(kept, format!("Studio: unlock with Fn and M, Q becomes F12, save, power off and on, still there: {kept}"))]
        }
        Part::Erase => [false, true]
            .into_par_iter()
            .map(|slow| {
                let w = erase(ready, slow)?;
                let name = if slow { "longest" } else { "typical" };
                Ok(row(w.works, format!("erase while saving, {name} time, after {} saves: power cuts {}, held key released {} times, characters lost {}, works: {}", w.saves, w.cuts, w.released, w.overruns, w.works)))
            })
            .collect::<Result<_>>()?,
        Part::Update => {
            let mut rows: Vec<Row> = [47, 48]
                .into_iter()
                .map(|p| {
                    let time = right_update(ready, p);
                    row(time.is_some(), format!("Fn and B at {p} for 3 s: drive of the boot ROM after {:?} ms", time.map(ms)))
                })
                .collect();
            let time = left_update(images, &fs::read(cli.images.join("air_left-zmk.uf2"))?)?;
            rows.push(row(true, format!("left half, BOOT held, empty flash, UF2 copied: runs after {time:.0} ms")));
            rows
        }
    })
}

/// The old transport has to fail here, otherwise the emulator proves nothing.
fn stock_rows(
    folder: &std::path::Path,
    cli: &Cli,
    root: &std::path::Path,
    ready: &Rig,
) -> Result<Vec<Row>> {
    let images = Arc::new(Images::read(root, &cli.rom, folder)?);
    let stock = Rig::ready(&images)?;
    let pulls = each(8, |s| pulled(&stock, s, false));
    let lost = (0..28)
        .filter(|p| lost_change(&stock, *p, false).is_some())
        .count();
    if let Some(out) = &cli.out {
        plot::story(
            &out.join("firmware-pulled.png"),
            &story(ready),
            &story(&stock),
        )?;
    }
    let stuck = pulls.iter().filter(|l| l.release.is_none()).count();
    Ok(vec![
        row(
            stuck == pulls.len(),
            format!(
                "control, stock transport: key stuck after {stuck} of {} pulls",
                pulls.len()
            ),
        ),
        row(
            lost == 0,
            format!("control, stock transport: {lost} lost releases repaired"),
        ),
    ])
}

fn run() -> Result<bool> {
    let cli = Cli::parse();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    if cli.page {
        page::run(&cli.rom, &cli.images, cli.seeds)?;
        return Ok(false);
    }
    if cli.solid {
        let images = Arc::new(Images::solid(&root, &cli.rom, &cli.images)?);
        let ready = Rig::alone(&images, 1);
        anyhow::ensure!(ready.right.io.host.configured, "no enumeration");
        for Row(good, text) in key_rows(&ready) {
            println!("{text}");
            anyhow::ensure!(good);
        }
        anyhow::ensure!(change_key(&ready)?, "saved remapping lost");
        println!("Studio locked, Fn+M unlock, Q to F12 retained after restart");
        anyhow::ensure!(held_at_start(&images)?, "M at startup");
        let wake = sleep(&ready, 16, true);
        anyhow::ensure!(wake.woke.is_some() && wake.works, "USB wake");
        println!("M at startup, USB wake in {:.2} ms", ms(wake.woke.unwrap()));
        anyhow::ensure!(right_update(&ready, 47).is_some(), "Fn+B");
        println!(
            "Fn+B boot ROM, BOOTSEL UF2 in {:.1} ms",
            left_update(&images, &fs::read(&cli.images)?)?
        );
        return Ok(false);
    }
    let images = Arc::new(Images::read(&root, &cli.rom, &cli.images)?);
    let ready = Rig::ready(&images);
    let mut failed = false;
    let mut print = |rows: Vec<Row>| {
        for Row(good, text) in rows {
            println!("{} {text}", if good { "ok  " } else { "FAIL" });
            failed |= !good;
        }
    };
    for p in Part::value_variants() {
        if !cli.only.is_empty() && !cli.only.contains(p) {
            continue;
        }
        match (&ready, p) {
            (Err(e), Part::Start) => print(vec![row(false, format!("{e}"))]),
            (Err(_), _) => continue,
            (Ok(ready), _) => print(part(*p, &cli, &images, ready)?),
        }
    }
    if let (Some(folder), Ok(ready)) = (&cli.stock, &ready) {
        print(stock_rows(folder, &cli, &root, ready)?);
    }
    Ok(failed)
}

fn main() -> ExitCode {
    sim_core::cli::finish(run())
}
