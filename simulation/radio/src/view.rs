use std::{fs, io::Read, io::Write, ops::Range, path::Path, thread};

use anyhow::{Context, Result, anyhow, bail};
use ffmpeg_sidecar::command::FfmpegCommand;
use plotters::coord::types::RangedCoordf64;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use plotters::{coord::Shift, prelude::*};

use crate::parse::{
    ADVERTISING, FaultKind, KEY_LEFT, KEY_RIGHT, RunData, apply_fault, interval_changes, load_run,
    match_taps,
};

const LEFT: RGBColor = RGBColor(29, 111, 216);
const RIGHT: RGBColor = RGBColor(220, 105, 26);
const TX: RGBColor = RGBColor(20, 142, 102);
const RX: RGBColor = RGBColor(108, 76, 224);
const MISS: RGBColor = RGBColor(214, 48, 49);
const INTV: RGBColor = RGBColor(15, 118, 110);
const GRID: RGBColor = RGBColor(222, 228, 238);

/// A part of the run in ms, seen from one press.
struct Focus {
    title: &'static str,
    which: &'static str,
    start: f64,
    end: f64,
    press: f64,
    down: Option<f64>,
    key: u32,
    /// Arrival and delay of every press in the window.
    delays: Vec<(f64, f64)>,
    /// Connection, and the key numbers of the run.
    case: String,
    numbers: [String; 3],
}

type Area<'a> = DrawingArea<BitMapBackend<'a>, Shift>;
type Chart<'a, 'b> =
    ChartContext<'a, BitMapBackend<'b>, Cartesian2d<RangedCoordf64, RangedCoordf64>>;

fn st(sz: i32, col: RGBColor, h: HPos, v: VPos) -> TextStyle<'static> {
    let font = FontDesc::new(FontFamily::SansSerif, f64::from(sz), FontStyle::Bold);
    TextStyle {
        font,
        color: col.to_backend_color(),
        pos: Pos::new(h, v),
    }
}

fn kcol(k: u32) -> RGBColor {
    if k == KEY_LEFT { LEFT } else { RIGHT }
}

fn put(c: &mut Chart<'_, '_>, s: &str, p: (f64, f64), sz: i32, col: RGBColor) -> Result<()> {
    c.draw_series([Text::new(
        s.to_owned(),
        p,
        st(sz, col, HPos::Center, VPos::Bottom),
    )])?;
    Ok(())
}

fn rect(x0: f64, x1: f64, y0: f64, y1: f64, col: RGBColor) -> Rectangle<(f64, f64)> {
    Rectangle::new([(x0, y0), (x1, y1)], col.filled())
}

fn radio_spans(run: &RunData, div: f64) -> [Vec<(f64, f64)>; 3] {
    let mut sp: [Vec<(f64, f64)>; 3] = Default::default();
    for u in &run.uses {
        let p = (u.start / div, u.end / div);
        if !u.receive {
            sp[0].push(p);
        } else if u.heard {
            sp[1].push(p);
        }
    }
    for e in &run.events {
        if e.address != ADVERTISING && !e.heard {
            sp[2].push((e.start / div, e.end / div));
        }
    }
    sp
}

fn build_lanes<'a, 'b>(
    area: &'a Area<'b>,
    xr: Range<f64>,
    yr: Range<f64>,
    cap: &str,
    sz: i32,
) -> Result<Chart<'a, 'b>> {
    const NAMES: [&str; 10] = ["", "Host", "", "Unheard", "", "RX", "", "TX", "", "Key"];
    let big = sz > 30;
    let mut b = ChartBuilder::on(area);
    b.margin(14)
        .margin_right(34)
        .y_label_area_size(if big { 185 } else { 135 });
    b.x_label_area_size(if big { 100 } else { 8 });
    if !cap.is_empty() {
        b.caption(cap, ("sans-serif", 28));
    }
    let y_ticks = ((yr.end - yr.start) * 2.0).round() as usize + 1;
    let mut c = b.build_cartesian_2d(xr, yr)?;
    let mut m = c.configure_mesh();
    m.y_labels(y_ticks).y_max_light_lines(0);
    m.y_label_style(("sans-serif", sz))
        .light_line_style(TRANSPARENT)
        .bold_line_style(GRID);
    m.y_label_formatter(&|&v| {
        let n = (v * 2.0).round() as i32;
        if n > 0 && n < 10 {
            NAMES[n as usize].into()
        } else {
            String::new()
        }
    });
    if big {
        m.x_labels(6)
            .x_desc("Time (ms). Bars widened, packets may overlap. Unheard: by the keyboard. A report the host misses is sent again.")
            .axis_desc_style(("sans-serif", 38));
        m.x_label_style(("sans-serif", 36))
            .x_label_formatter(&|v| format!("{v:.0}"));
    } else {
        m.disable_x_axis();
    }
    m.draw()?;
    Ok(c)
}

pub fn run_view(dir: &Path, fault: Option<FaultKind>) -> Result<()> {
    let mut run = load_run(dir)?;
    if let Some(f) = fault {
        apply_fault(&mut run, f)?;
    }
    let (matched, extra) = match_taps(&run.presses, &run.reports);
    let name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("run");
    let folder = if fault.is_some() {
        "radio-fault"
    } else {
        "radio"
    };
    let out = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../var/view")
        .join(folder)
        .join(name);
    fs::create_dir_all(&out).with_context(|| format!("create {}", out.display()))?;

    // From the fastest press to the slowest. One that never arrived counts as slowest.
    let delay =
        |i: usize| matched[i].map_or(f64::INFINITY, |r| run.reports[r].0 - run.presses[i].0);
    let mut order: Vec<usize> = (0..matched.len()).collect();
    order.sort_by(|&a, &b| delay(a).total_cmp(&delay(b)));
    let slowest = *order.last().context("no presses")?;
    let median = order[order.len() / 2];
    let slow = focus(
        &run,
        &matched,
        name,
        "Slowest press",
        slowest,
        0,
        delay(median),
    );
    let usual = focus(
        &run,
        &matched,
        name,
        "Ordinary presses",
        median,
        1,
        delay(median),
    );

    draw_taps(&out.join("taps.png"), name, &run, &matched, &extra)?;
    let zoom = out.join("zoom.png");
    let root = BitMapBackend::new(&zoom, (1920, 1080)).into_drawing_area();
    draw_window(&root, &run, &slow, None)?;
    root.present()?;
    render_mp4(&out.join("presses.mp4"), &run, &usual)?;
    render_mp4(&out.join("slowest.mp4"), &run, &slow)
}

/// The window around a press and `more` presses on either side.
fn focus(
    run: &RunData,
    matched: &[Option<usize>],
    name: &str,
    title: &'static str,
    tap: usize,
    more: usize,
    median: f64,
) -> Focus {
    let (press, key) = run.presses[tap];
    let arrival = |i: usize| matched[i].map(|r| run.reports[r].0);
    let (first, last) = (
        tap.saturating_sub(more),
        (tap + more).min(matched.len() - 1),
    );
    let mut start = run.presses[first].0;
    // Presses that arrive in the window belong into it as well.
    while let Some(i) =
        (0..first).find(|&i| run.presses[i].0 < start && arrival(i).is_some_and(|t| t >= start))
    {
        start = run.presses[i].0;
    }
    let start = (start - 20.0).max(0.0);
    let window = arrival(last).map_or(0.0, |d| d + 20.0).max(start + 120.0);
    // Every arrival in the window shows its delay, and every press inside the window also arrives in it.
    let delays: Vec<(f64, f64)> = (0..matched.len())
        .filter_map(|i| arrival(i).map(|t| (t, run.presses[i].0)))
        .filter(|&(t, p)| t >= start && p <= window)
        .map(|(t, p)| (t, t - p))
        .collect();
    let end = delays.iter().fold(window, |m, d| m.max(d.0 + 20.0));

    // The host reports interval (1.25 ms units), latency and timeout.
    let units = run.param_updates.iter().rfind(|u| u.0 <= press);
    let mut units = units.map_or("", |u| &u.1).split_whitespace();
    let interval = units.next().and_then(|v| v.parse().ok()).unwrap_or(0.0) * 1.25;
    let skips = units.nth(1).unwrap_or("0");
    let heard: Vec<bool> = run
        .events
        .iter()
        .filter(|e| e.address != ADVERTISING)
        .map(|e| e.heard)
        .collect();
    let slowest = (0..matched.len()).filter_map(|i| arrival(i).map(|t| t - run.presses[i].0));
    let lost = matched.iter().filter(|m| m.is_none()).count();
    let unheard = heard.iter().filter(|h| !**h).count();
    Focus {
        title,
        which: if more > 0 { "median press " } else { "" },
        start,
        end,
        press,
        down: arrival(tap),
        key,
        delays,
        case: format!("{name}  |  {interval:.1} ms interval, may skip {skips}"),
        numbers: [
            format!(
                "Median {median:.1} ms, slowest {:.1} ms",
                slowest.fold(0.0, f64::max)
            ),
            format!(
                "{} of {} presses arrived",
                matched.len() - lost,
                matched.len()
            ),
            format!(
                "Keyboard heard nothing in {unheard} of {} events, {:.0} %",
                heard.len(),
                100.0 * unheard as f64 / heard.len().max(1) as f64
            ),
        ],
    }
}

fn draw_taps(
    path: &Path,
    name: &str,
    run: &RunData,
    matched: &[Option<usize>],
    extra: &[usize],
) -> Result<()> {
    let root = BitMapBackend::new(path, (1920, 1080)).into_drawing_area();
    root.fill(&WHITE)?;
    let (top, bot) = root.split_vertically(650);

    let changes = interval_changes(&run.param_updates);
    let t_min = changes
        .first()
        .map_or(f64::INFINITY, |c| c.0)
        .min(run.presses.first().map_or(0.0, |p| p.0));
    let t_max = run
        .presses
        .last()
        .map_or(0.0, |p| p.0)
        .max(run.reports.last().map_or(0.0, |r| r.0));
    let (t0, t1) = (
        (t_min - 500.0).max(0.0) / 1e3,
        ((t_max + 500.0) / 1e3).max(1.0),
    );
    let t1 = t1 + (t1 - t0) * 0.07; // room for the legend
    let bw = (t1 - t0) / 900.0;

    let (mut miss_x, mut worst) = (Vec::new(), 50.0_f64);
    for (i, &r) in matched.iter().enumerate() {
        if let Some(ri) = r {
            worst = worst.max(run.reports[ri].0 - run.presses[i].0);
        } else {
            miss_x.push(run.presses[i].0 / 1e3);
        }
    }
    let mut lane = build_lanes(&top, t0..t1, 0.0..5.4, name, 22)?;
    let ymax = worst * 1.2;
    let mut dc = ChartBuilder::on(&bot)
        .margin(14)
        .margin_right(34)
        .x_label_area_size(52)
        .y_label_area_size(135)
        .build_cartesian_2d(t0..t1, 0.0..ymax)?;
    dc.configure_mesh()
        .x_desc("Simulated time (s)")
        .y_desc("Tap delay (ms)")
        .axis_desc_style(("sans-serif", 22))
        .label_style(("sans-serif", 19))
        .light_line_style(TRANSPARENT)
        .bold_line_style(GRID)
        .draw()?;

    let mut last_x = t0 - 10.0;
    for &(ms, iv, lat) in &changes {
        let (x, ims) = (ms / 1e3, f64::from(iv) * 1.25);
        lane.draw_series(DashedLineSeries::new(
            vec![(x, 0.0), (x, 5.0)],
            6,
            5,
            INTV.stroke_width(2),
        ))?;
        dc.draw_series(DashedLineSeries::new(
            vec![(x, 0.0), (x, ymax)],
            6,
            5,
            INTV.stroke_width(2),
        ))?;
        let lx = x.max(last_x + (t1 - t0) * 0.06);
        let lbl = if lat > 0 {
            format!("{ims:.1}ms(l{lat})")
        } else {
            format!("{ims:.1}ms")
        };
        put(&mut lane, &lbl, (lx, 5.08), 17, INTV)?;
        last_x = lx;
    }

    let [tx, rx, ms] = radio_spans(run, 1e6);
    let (mut lp, mut rp, mut up) = (Vec::new(), Vec::new(), Vec::new());
    for &(t, k) in &run.presses {
        (if k == KEY_LEFT { &mut lp } else { &mut rp }).push((t / 1e3, t / 1e3));
    }
    for &(t, k) in &run.reports {
        if k == 0 {
            up.push((t / 1e3, t / 1e3));
        }
    }
    let ex_x: Vec<_> = extra.iter().map(|&i| run.reports[i].0 / 1e3).collect();
    for (lbl, col, y0, y1, pts) in [
        ("Left", LEFT, 4.54, 4.90, lp),
        ("Right", RIGHT, 4.10, 4.46, rp),
        ("TX", TX, 3.16, 3.84, tx),
        ("RX", RX, 2.16, 2.84, rx),
        ("Unheard", MISS, 1.16, 1.84, ms),
        ("Up", BLACK, 0.10, 0.44, up),
    ] {
        let rs = pts
            .into_iter()
            .map(|(s, e)| rect(s, e.max(s + bw), y0, y1, col));
        let leg = move |(x, y)| Rectangle::new([(x, y - 5), (x + 14, y + 5)], col.filled());
        lane.draw_series(rs)?.label(lbl).legend(leg);
    }
    let dn = run
        .reports
        .iter()
        .enumerate()
        .filter(|(i, r)| r.1 != 0 && !extra.contains(i));
    lane.draw_series(dn.map(|(_, &(t, k))| rect(t / 1e3, t / 1e3 + bw, 0.54, 0.90, kcol(k))))?;
    let mx = miss_x
        .iter()
        .map(|&x| Cross::new((x, 0.72), 8, MISS.stroke_width(3)));
    lane.draw_series(mx)?
        .label("Missing")
        .legend(|(x, y)| Cross::new((x + 7, y), 6, MISS.stroke_width(3)));
    let ex = ex_x
        .iter()
        .map(|&x| TriangleMarker::new((x, 0.72), 8, MAGENTA.filled()));
    lane.draw_series(ex)?
        .label("Extra")
        .legend(|(x, y)| TriangleMarker::new((x + 7, y), 6, MAGENTA.filled()));
    lane.configure_series_labels()
        .position(SeriesLabelPosition::UpperRight)
        .background_style(WHITE.mix(0.9))
        .border_style(GRID)
        .label_font(("sans-serif", 17))
        .draw()?;

    let dots = matched.iter().enumerate().filter_map(|(i, &r)| {
        let (p, k) = run.presses[i];
        Some(Circle::new(
            (p / 1e3, run.reports[r?].0 - p),
            6,
            kcol(k).filled(),
        ))
    });
    dc.draw_series(dots)?;
    dc.draw_series(
        miss_x
            .iter()
            .map(|&x| Cross::new((x, ymax * 0.92), 8, MISS.stroke_width(3))),
    )?;
    dc.draw_series(
        ex_x.iter()
            .map(|&x| TriangleMarker::new((x, ymax * 0.08), 8, MAGENTA.filled())),
    )?;
    Ok(root.present()?)
}

fn draw_window(root: &Area<'_>, run: &RunData, f: &Focus, cursor: Option<f64>) -> Result<()> {
    let (start, end, press, down) = (f.start, f.end, f.press, f.down);
    let u = (end - start) / 120.0;
    let kc = kcol(f.key);
    root.fill(&WHITE)?;
    let (hdr, body) = root.split_vertically(176);
    let (body, foot) = body.split_vertically(836);
    let back = RGBColor(241, 245, 249);
    let dark = RGBColor(28, 34, 42);
    let muted = RGBColor(108, 118, 132);
    hdr.fill(&back)?;
    foot.fill(&back)?;
    let now = match cursor {
        Some(t) => format!("t = {t:.1} ms"),
        None => format!("{start:.1} to {end:.1} ms"),
    };
    let speed = cursor.map_or(String::new(), |_| format!("{:.0}x slower", slower(f)));
    let arrives = match down {
        None => "never arrives".into(),
        Some(d) => format!("{}arrives after {:.1} ms", f.which, d - press),
    };
    let texts = [
        (&hdr, f.title, (24, 38), 52, dark, HPos::Left),
        (&hdr, &*speed, (1896, 38), 46, muted, HPos::Right),
        (&hdr, &*now, (24, 98), 52, LEFT, HPos::Left),
        (&hdr, &*arrives, (1896, 98), 48, RIGHT, HPos::Right),
        (&hdr, &*f.case, (24, 150), 36, dark, HPos::Left),
        (
            &hdr,
            "simulated, not measured",
            (1896, 150),
            34,
            muted,
            HPos::Right,
        ),
        (&foot, &*f.numbers[0], (24, 34), 36, dark, HPos::Left),
        (&foot, &*f.numbers[1], (960, 34), 36, dark, HPos::Center),
        (&foot, &*f.numbers[2], (1896, 34), 36, dark, HPos::Right),
    ];
    for (area, text, at, size, col, side) in texts {
        area.draw(&Text::new(text, at, st(size, col, side, VPos::Center)))?;
    }

    let (lim, yr) = (
        cursor.unwrap_or(end),
        if cursor.is_none() {
            -0.5..5.5
        } else {
            0.0..5.0
        },
    );
    let mut c = build_lanes(&body, start..end, yr, "", 36)?;
    if let Some(t) = cursor {
        c.draw_series([PathElement::new(
            vec![(t, 0.0), (t, 5.0)],
            RED.stroke_width(4),
        )])?;
    }
    for &(t, k) in run.presses.iter().filter(|&&(t, _)| t >= start && t <= lim) {
        let (col, nm) = (kcol(k), if k == KEY_LEFT { "LEFT" } else { "RIGHT" });
        c.draw_series([rect(t - 0.4 * u, t + 0.4 * u, 4.24, 4.70, col)])?;
        put(
            &mut c,
            nm,
            (t.clamp(start + 8.0 * u, end - 8.0 * u), 4.74),
            36,
            col,
        )?;
    }

    for ((y, col), list) in [(3.5, TX), (2.5, RX), (1.5, MISS)]
        .into_iter()
        .zip(radio_spans(run, 1e3))
    {
        let mut last = f64::NEG_INFINITY;
        for (s, e) in list.into_iter().filter(|&(s, e)| e >= start && s <= lim) {
            let (x0, x1) = if e - s < 1.0 {
                (s - 0.4 * u, s + 0.4 * u)
            } else {
                (s, e.min(lim))
            };
            c.draw_series([rect(x0.max(start), x1.min(end), y - 0.24, y + 0.16, col)])?;
            if e - s < 1.0 && s - last >= 16.0 * u {
                let lbl = if e - s < 0.1 {
                    format!("{:.3} ms", e - s)
                } else {
                    format!("{:.2} ms", e - s)
                };
                put(
                    &mut c,
                    &lbl,
                    (s.clamp(start + 9.0 * u, end - 9.0 * u), y + 0.20),
                    36,
                    col,
                )?;
                last = s;
            }
        }
    }

    for (code, y, lbl, col) in [
        (KEY_LEFT, 0.82, "Left down", LEFT),
        (KEY_RIGHT, 0.5, "Right down", RIGHT),
        (0, 0.18, "Up", BLACK),
    ] {
        let mut last = f64::NEG_INFINITY;
        for &(t, _) in run
            .reports
            .iter()
            .filter(|&&(t, k)| k == code && t >= start && t <= lim)
        {
            c.draw_series([Circle::new((t, y), 9, col.filled())])?;
            if t - last >= 16.0 * u {
                // Left of the dot, unless the axis is in the way.
                let (side, x) = if t - start < 16.0 * u {
                    (HPos::Left, t + 1.6 * u)
                } else {
                    (HPos::Right, t - 1.6 * u)
                };
                let style = st(36, col, side, VPos::Center);
                c.draw_series([Text::new(lbl, (x, y), style)])?;
                last = t;
            }
        }
    }

    if let Some(t) = cursor {
        for &(at, ms) in f.delays.iter().filter(|d| d.0 <= t) {
            let x = at.clamp(start + 9.0 * u, end - 9.0 * u);
            put(&mut c, &format!("+{ms:.1} ms"), (x, 1.02), 36, BLACK)?;
        }
    } else {
        let mut prev: Option<f64> = None;
        for e in run.events.iter().filter(|e| e.address != ADVERTISING) {
            let t = e.start / 1e3;
            if t < start || t > end {
                continue;
            }
            if let Some(p) = prev
                && t - p >= 12.0 * u
            {
                c.draw_series([PathElement::new(
                    vec![(p, 5.12), (t, 5.12)],
                    BLACK.stroke_width(3),
                )])?;
                put(
                    &mut c,
                    &format!("{:.1} ms", t - p),
                    (0.5 * (p + t), 5.18),
                    36,
                    BLACK,
                )?;
            }
            prev = Some(t);
        }
        if let Some(d_t) = down {
            c.draw_series([PathElement::new(
                vec![(press, -0.40), (d_t, -0.40)],
                kc.stroke_width(3),
            )])?;
            let lbl = format!("delay {:.1} ms", d_t - press);
            put(&mut c, &lbl, (0.5 * (press + d_t), -0.34), 36, kc)?;
        }
    }
    Ok(())
}

/// How many times slower than real time: at most 100, and 16 s at most for the whole video.
fn slower(f: &Focus) -> f64 {
    (16_000.0 / (f.end - f.start)).min(100.0)
}

fn render_mp4(path: &Path, run: &RunData, f: &Focus) -> Result<()> {
    let args = "-v error -f rawvideo -pix_fmt rgb24 -s 1920x1080 -r 30 -i pipe:0 -an -c:v libx264 -pix_fmt yuv420p -preset fast -crf 20 -movflags +faststart";
    let mut cmd = FfmpegCommand::new_with_path("ffmpeg");
    cmd.hide_banner()
        .overwrite()
        .args(args.split_whitespace())
        .output(path);
    let mut child = cmd.spawn().context("spawn ffmpeg")?;
    let mut stdin = child.take_stdin().ok_or_else(|| anyhow!("no stdin"))?;
    let err = child.take_stderr().map(|mut e| {
        thread::spawn(move || {
            let mut s = String::new();
            let _ = e.read_to_string(&mut s);
            s
        })
    });
    let mut buf = vec![0u8; 1920 * 1080 * 3];
    let per_ms = slower(f) * 0.03;
    for frame in 0..((f.end - f.start) * per_ms) as u32 {
        let t = f.start + f64::from(frame) / per_ms;
        let root = BitMapBackend::with_buffer(&mut buf, (1920, 1080)).into_drawing_area();
        draw_window(&root, run, f, Some(t))?;
        root.present()?;
        drop(root);
        stdin.write_all(&buf)?;
    }
    drop(stdin);
    if !child.wait()?.success() {
        bail!(
            "ffmpeg failed: {}",
            err.and_then(|h| h.join().ok()).unwrap_or_default()
        );
    }
    Ok(())
}
