//! The designs side by side, as a table and two pictures. Run power life split-pair --compare --out <folder>.
use super::{Design, Kind, PARTS, Pace, Pattern, Waits, one, range, typical};
use anyhow::Result;
use plotters::{prelude::*, style::text_anchor::HPos};
use sim_core::draw::{bx, put};
use std::path::Path;

const INK: RGBColor = RGBColor(25, 25, 25);
const SOFT: RGBColor = RGBColor(102, 102, 102);
const GRID: RGBColor = RGBColor(228, 228, 228);
const PAPER: RGBColor = WHITE;
const HUES: [RGBColor; 6] = [
    RGBColor(37, 125, 224),
    RGBColor(244, 114, 48),
    RGBColor(0, 184, 148),
    RGBColor(242, 166, 0),
    RGBColor(238, 127, 172),
    RGBColor(0, 138, 23),
];

fn paces(rows: &[(f64, f64, f64)]) -> Vec<Pace> {
    rows.iter()
        .map(|&(ms, answer_ms, after)| Pace {
            ms,
            answer_ms,
            after,
        })
        .collect()
}
/// The designs of the pictures: both sizes of cells are tried with each.
pub fn designs() -> Vec<(&'static str, Design)> {
    let slow = |steps: &[(f64, f64, f64)]| Design {
        halves: paces(steps),
        ..Default::default()
    };
    vec![
        ("Today: 15 ms all the time", Design::default()),
        (
            "Slow link: 100 ms after 5 s",
            slow(&[(15., 465., 0.), (100., 500., 5.)]),
        ),
        (
            "Resting link: 120 ms after 1.5 s, 240 ms after 30 s",
            slow(&[(15., 480., 0.), (120., 480., 1.5), (240., 480., 30.)]),
        ),
        (
            "USB receiver: both halves only answer",
            Design {
                waits: Waits::Receiver,
                ..Default::default()
            },
        ),
    ]
}

pub fn compare(out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let list = designs();
    println!("days, heavy day of 8 h and 20,000 presses: 1 in 10 below, median, 1 in 10 above");
    let mut rows = Vec::new();
    for (name, design) in &list {
        for kind in [Kind::Cr2032, Kind::Cr2450] {
            let d = Design {
                cell: kind,
                ..design.clone()
            };
            let spread = range(&d, Pattern::Heavy, &[]);
            let pack = d.pack();
            print!("{name:52} {} x {}", d.count, pack.cell.name);
            for (h, side) in [(1, "right"), (0, "left")] {
                print!(
                    " | {side} {:4.0} {:4.0} {:4.0}",
                    spread[h][0], spread[h][1], spread[h][2]
                );
            }
            let zmk = range(
                &Design {
                    event: Some(1.48),
                    ..d
                },
                Pattern::Heavy,
                &[],
            );
            println!(
                " | ZMK's charge per event: right {:.0}, left {:.0}",
                zmk[1][1], zmk[0][1]
            );
            rows.push((*name, pack.cell.name, spread, [zmk[0][1], zmk[1][1]]));
        }
    }
    println!("\nmedian days of the right half by slow interval and start");
    print!("{:8}", "");
    let starts = [1., 1.5, 3., 5.];
    starts.iter().for_each(|s| print!("  after {s} s"));
    println!();
    for ms in [100., 150., 200.] {
        print!("{ms:.0} ms  ");
        for after in starts {
            let d = Design {
                halves: paces(&[(15., 465., 0.), (ms, 3. * ms, after)]),
                ..Default::default()
            };
            print!("{:11.0}", range(&d, Pattern::Heavy, &[])[1][1]);
        }
        println!();
    }
    println!("\nother ways, right and left, 1 in 10 below and median");
    let base = Design::default;
    for (name, d) in [
        (
            "today, MOSFETs instead of diodes",
            Design {
                mosfet: true,
                ..base()
            },
        ),
        (
            "today, computer allows no skipping",
            Design {
                computer: Pace {
                    answer_ms: 15.,
                    ..base().computer
                },
                ..base()
            },
        ),
        (
            "today, 7.5 ms",
            Design {
                halves: paces(&[(7.5, 232.5, 0.)]),
                ..base()
            },
        ),
        (
            "today, 30 ms",
            Design {
                halves: paces(&[(30., 480., 0.)]),
                ..base()
            },
        ),
        (
            "today, off after 5 min",
            Design {
                off_after: 5.,
                ..base()
            },
        ),
        (
            "today, left half keeps the link",
            Design {
                waits: Waits::Left,
                ..base()
            },
        ),
        (
            "today, without DC/DC",
            Design {
                ldo: true,
                ..base()
            },
        ),
        (
            "today, 2 x CR2477",
            Design {
                cell: Kind::Cr2477,
                ..base()
            },
        ),
        (
            "today, 2 AAA in series, MOSFET",
            Design {
                cell: Kind::Aaa,
                count: 1,
                mosfet: true,
                ..base()
            },
        ),
    ] {
        let s = range(&d, Pattern::Heavy, &[]);
        println!(
            "{name:40} {:4.0} {:4.0} | {:4.0} {:4.0}",
            s[1][0], s[1][1], s[0][0], s[0][1]
        );
    }
    days(&rows, &out.join("days.png"))?;
    charge(&list, &out.join("charge.png"))
}

type Row = (&'static str, &'static str, [[f64; 3]; 2], [f64; 2]);
fn days(rows: &[Row], path: &Path) -> Result<()> {
    const W: i32 = 1600;
    const H: i32 = 1010;
    let area = BitMapBackend::new(path, (W as u32, H as u32)).into_drawing_area();
    area.fill(&PAPER)?;
    put(
        &area,
        "Days per change of cells, simulated",
        (60, 50),
        34,
        INK,
        HPos::Left,
    )?;
    let sub = "8 h a day with 20,000 key presses. Dot: median. Bar: 8 of 10 cases, as the unmeasured assumptions vary.";
    put(&area, sub, (60, 92), 21, SOFT, HPos::Left)?;
    for (i, (side, col)) in [("right half", HUES[0]), ("left half", HUES[1])]
        .iter()
        .enumerate()
    {
        let x = 60 + 170 * i as i32;
        area.draw(&Circle::new((x + 8, 132), 8, col.filled()))?;
        put(&area, side, (x + 26, 132), 21, INK, HPos::Left)?;
    }
    area.draw(&Rectangle::new([(404, 122), (408, 142)], INK.filled()))?;
    put(
        &area,
        "median if a radio event costs what ZMK measured",
        (420, 132),
        21,
        INK,
        HPos::Left,
    )?;
    // A log scale: the ranges differ by factors, not by days.
    let (left, right) = (620, W - 90);
    let x = |d: f64| {
        left + ((d.clamp(30., 2000.) / 30.).ln() / (2000f64 / 30.).ln() * f64::from(right - left))
            as i32
    };
    let (top, bottom) = (180, H - 70);
    for d in [30., 50., 120., 200., 365., 730., 1500.] {
        let goal = d == 50. || d == 120.;
        let line = if goal { SOFT } else { GRID };
        area.draw(&PathElement::new(
            [(x(d), top), (x(d), bottom)],
            line.stroke_width(if goal { 2 } else { 1 }),
        ))?;
        put(
            &area,
            &format!("{d:.0}"),
            (x(d), bottom + 22),
            20,
            SOFT,
            HPos::Center,
        )?;
    }
    put(
        &area,
        "goal, bad case",
        (x(50.), top - 16),
        18,
        SOFT,
        HPos::Center,
    )?;
    put(
        &area,
        "goal, typical",
        (x(120.), top - 16),
        18,
        SOFT,
        HPos::Center,
    )?;
    put(
        &area,
        "days, log scale",
        (right, bottom + 50),
        18,
        SOFT,
        HPos::Right,
    )?;
    for (i, (name, cell, spread, zmk)) in rows.iter().enumerate() {
        let y = top + 40 + 90 * i as i32 + 6 * (i as i32 / 2);
        if i % 2 == 0 {
            let (first, rest) = name.split_once(": ").unwrap_or((name, ""));
            put(&area, first, (60, y), 23, INK, HPos::Left)?;
            put(&area, rest, (60, y + 30), 18, SOFT, HPos::Left)?;
        }
        put(
            &area,
            &format!("2 x {cell}"),
            (left - 20, y + 14),
            20,
            INK,
            HPos::Right,
        )?;
        for (n, (h, col)) in [(1, HUES[0]), (0, HUES[1])].into_iter().enumerate() {
            let y = y + 30 * n as i32;
            let s = spread[h];
            area.draw(&PathElement::new(
                [(x(s[0]), y), (x(s[2]), y)],
                col.stroke_width(4),
            ))?;
            let mark = x(zmk[h]);
            area.draw(&Rectangle::new(
                [(mark - 2, y - 10), (mark + 2, y + 10)],
                INK.filled(),
            ))?;
            area.draw(&Circle::new((x(s[1]), y), 10, PAPER.filled()))?;
            area.draw(&Circle::new((x(s[1]), y), 8, col.filled()))?;
            put(
                &area,
                &format!("{:.0}", s[1]),
                (x(s[2]) + 12, y),
                20,
                INK,
                HPos::Left,
            )?;
        }
    }
    area.present()?;
    Ok(())
}

fn charge(list: &[(&str, Design)], path: &Path) -> Result<()> {
    const W: i32 = 1600;
    let height = 280 + 130 * list.len() as i32;
    let area = BitMapBackend::new(path, (W as u32, height as u32)).into_drawing_area();
    area.fill(&PAPER)?;
    put(
        &area,
        "Where the charge goes in a day, simulated",
        (60, 50),
        34,
        INK,
        HPos::Left,
    )?;
    let sub = "mAh per half, 8 h with 20,000 key presses, all assumptions at their typical value";
    put(&area, sub, (60, 92), 21, SOFT, HPos::Left)?;
    let mut at = 60;
    for (k, part) in PARTS.iter().enumerate() {
        area.draw(&Rectangle::new(
            [(at, 126), (at + 18, 144)],
            HUES[k].filled(),
        ))?;
        put(&area, part, (at + 26, 135), 19, INK, HPos::Left)?;
        at += 60 + 10 * part.len() as i32;
    }
    let used: Vec<_> = list
        .iter()
        .map(|(_, d)| one(d, Pattern::Heavy, &typical(), &[]).1)
        .collect();
    let most = used
        .iter()
        .flatten()
        .map(|u| u.iter().sum::<f64>())
        .fold(0., f64::max);
    let (left, right) = (620, W - 130);
    let x = |mah: f64| left + (mah / most * f64::from(right - left)) as i32;
    let bottom = height - 70;
    for i in 0..=(most / 0.5) as i32 {
        let mah = 0.5 * f64::from(i);
        area.draw(&PathElement::new(
            [(x(mah), 175), (x(mah), bottom)],
            GRID.stroke_width(1),
        ))?;
        put(
            &area,
            &format!("{mah:.1}"),
            (x(mah), bottom + 22),
            20,
            SOFT,
            HPos::Center,
        )?;
    }
    put(
        &area,
        "mAh per day",
        (right, bottom + 48),
        18,
        SOFT,
        HPos::Right,
    )?;
    for (i, ((name, _), used)) in list.iter().zip(&used).enumerate() {
        let y = 195 + 130 * i as i32;
        let (first, rest) = name.split_once(": ").unwrap_or((name, ""));
        put(&area, first, (60, y + 14), 23, INK, HPos::Left)?;
        put(&area, rest, (60, y + 44), 18, SOFT, HPos::Left)?;
        for (n, (h, side)) in [(1, "right"), (0, "left")].into_iter().enumerate() {
            let y = y + 44 * n as i32;
            put(&area, side, (left - 16, y + 14), 20, INK, HPos::Right)?;
            let mut sum = 0.;
            for (part, hue) in used[h].iter().zip(HUES) {
                let (a, b) = (x(sum), x(sum + part));
                sum += part;
                if b - a > 2 {
                    bx(&area, (a, y), (b - 2, y + 28), hue.to_rgba(), hue.filled())?;
                }
            }
            put(
                &area,
                &format!("{sum:.2}"),
                (x(sum) + 12, y + 14),
                20,
                INK,
                HPos::Left,
            )?;
        }
    }
    area.present()?;
    Ok(())
}
