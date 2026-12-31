// Render the two links and host keyboard reports. Run radio view <split-wake.run> --out <folder>.
use super::{GRID, LEFT, RIGHT, RX, TX};
use crate::{
    parse::FaultKind,
    split::{Recording, read},
};
use anyhow::{Result, ensure};
use plotters::{prelude::*, style::text_anchor::HPos::*};
use sim_core::draw::{Area, put, video};
use std::path::Path;

const SIZE: (u32, u32) = (1440, 810);
const INK: RGBColor = RGBColor(19, 35, 54);
const SUB: RGBColor = RGBColor(79, 94, 114);
const X: i32 = 190;
const WIDTH: i32 = 1190;
const END: f64 = 30000.;
fn x(t: f64) -> i32 {
    X + (WIDTH as f64 * (t / END).clamp(0., 1.)) as i32
}

fn timeline(a: &Area, r: &Recording, name: &str) -> Result<()> {
    a.fill(&WHITE)?;
    put(
        a,
        "Split Keyboard Air   /   Bluetooth",
        (52, 59),
        46,
        INK,
        Left,
    )?;
    put(a, name, (1380, 59), 30, SUB, Right)?;
    let summary = format!(
        "Subscribed     host {:.1} ms      halves {:.1} ms      left disconnected {:.1} ms",
        r.host_ms, r.halves_ms, r.sleep_ms
    );
    put(a, &summary, (52, 121), 26, SUB, Left)?;
    for sec in (0..=30).step_by(5) {
        let u = x(sec as f64 * 1000.);
        a.draw(&PathElement::new(vec![(u, 177), (u, 620)], GRID))?;
        put(a, &format!("{sec} s"), (u, 651), 24, SUB, Center)?;
    }
    for (i, lane) in r.lanes.iter().enumerate() {
        let y = 218 + 110 * i as i32;
        let (label, c) = [("Right", RIGHT), ("Left", LEFT), ("Host", INK)][i];
        put(a, label, (52, y), 30, c, Left)?;
        for p in lane.iter().filter(|p| p.start < END * 1000.) {
            let (l, h, col) = if !p.receive {
                (y - 32, y - 3, TX)
            } else if p.heard {
                (y + 3, y + 32, RX)
            } else {
                (y + 3, y + 32, GRID)
            };
            a.draw(&Rectangle::new(
                [(x(p.start * 0.001), l), (x(p.end * 0.001) + 1, h)],
                col.filled(),
            ))?;
        }
    }
    put(a, "HID", (52, 562), 30, INK, Left)?;
    for &(t, key) in &r.reports {
        let (l, h, col) = if key == 0 {
            (566, 596, SUB)
        } else {
            (529, 559, INK)
        };
        a.draw(&Rectangle::new([(x(t), l), (x(t) + 2, h)], col.filled()))?;
    }
    for (label, c, u) in [
        ("Transmit", TX, 52),
        ("Receive", RX, 239),
        ("Unheard", SUB, 417),
    ] {
        put(a, label, (u, 735), 26, c, Left)?;
    }
    Ok(())
}
fn cursor(a: &Area, r: &Recording, time: Option<f64>) -> Result<()> {
    let t = time.unwrap_or(END);
    let count = r.reports.partition_point(|p| p.0 <= t);
    let last = if count == 0 {
        "waiting".to_owned()
    } else {
        let v = r.reports[count - 1].1;
        format!("modifier {:02X}    key {:02X}", v >> 8, v & 255)
    };
    if time.is_some() {
        a.draw(&PathElement::new(
            vec![(x(t), 162), (x(t), 623)],
            INK.stroke_width(2),
        ))?;
    }
    put(
        a,
        &format!("{:.2} s      {count} reports      {last}", t / 1000.),
        (1380, 735),
        27,
        INK,
        Right,
    )
}

pub(super) fn draw(run: &Path, out: &Path, name: &str, fault: Option<FaultKind>) -> Result<()> {
    let mut r = read(run, false)?;
    ensure!(!r.reports.is_empty(), "no HID reports");
    let mid = r.reports.len() / 2;
    match fault {
        Some(FaultKind::Lost) => {
            r.reports.remove(mid);
        }
        Some(FaultKind::Late) => {
            r.reports[mid].0 += 60.;
            r.reports.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        None => (),
    }
    let mut background = vec![0u8; (SIZE.0 * SIZE.1 * 3) as usize];
    timeline(
        &BitMapBackend::with_buffer(&mut background, SIZE).into_drawing_area(),
        &r,
        name,
    )?;
    let png = out.join("taps.png");
    let root = BitMapBackend::new(&png, SIZE).into_drawing_area();
    timeline(&root, &r, name)?;
    cursor(&root, &r, None)?;
    root.present()?;
    video(&out.join("presses.mp4"), SIZE, 20, 201, |buf, i| {
        buf.copy_from_slice(&background);
        cursor(
            &BitMapBackend::with_buffer(buf, SIZE).into_drawing_area(),
            &r,
            Some(END * i as f64 / 200.),
        )
    })
}
