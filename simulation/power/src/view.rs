use crate::circuit::{AGAIN, CAPS, CELLS, END, FAST, PAIR, PLUG, PULL, base, deck};
use crate::judge::{PART, PHASE_FROM, judge, min_supply_from};
use crate::solve::{Trace, solve};
use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use ffmpeg_sidecar::command::FfmpegCommand;
use plotters::coord::Shift;
use plotters::element::DashedPathElement;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, HPos::*, Pos, VPos::Center as VMid};
use rayon::prelude::*;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Fault {
    Reverse,
    Dip,
}

const ORANGE: RGBColor = RGBColor(217, 79, 26);
const DARK: RGBColor = RGBColor(28, 34, 42);
const MUTED: RGBColor = RGBColor(108, 118, 132);
const GRID: RGBColor = RGBColor(226, 232, 240);
const PBG: RGBColor = RGBColor(248, 250, 252);
const SEC_PER_MS: f64 = 1.25; // 1 ms event stays visible for 1.25 s

type Area<'a> = DrawingArea<BitMapBackend<'a>, Shift>;
type Tr<'a> = (&'a Trace, &'a str, RGBColor);
type Wire<'a> = (&'a [(i32, i32)], RGBColor, u32);

fn pick<T>(cond: bool, yes: T, no: T) -> T {
    if cond { yes } else { no }
}

fn tf(sz: u32, c: RGBColor, h: HPos) -> TextStyle<'static> {
    ("sans-serif", sz, FontStyle::Bold)
        .into_font()
        .color(&c)
        .pos(Pos::new(h, VMid))
}

fn put(a: &Area<'_>, s: &str, p: (i32, i32), sz: u32, c: RGBColor, h: HPos) -> Result<()> {
    a.draw(&Text::new(s, p, tf(sz, c, h)))?;
    Ok(())
}

fn bx(a: &Area<'_>, p: (i32, i32), q: (i32, i32), bg: RGBAColor, bd: ShapeStyle) -> Result<()> {
    a.draw(&Rectangle::new([p, q], bg.filled()))?;
    a.draw(&Rectangle::new([p, q], bd))?;
    Ok(())
}

fn apply_fault(tr: &mut Trace, fault: Fault, dip_t0: f64) {
    let t0 = pick(fault == Fault::Dip, dip_t0, PULL + 4.5);
    for (i, &t) in tr.t_ms.iter().enumerate() {
        if (t0..=t0 + 1.).contains(&t) {
            match fault {
                Fault::Dip => tr.vdd_v[i] = tr.vdd_v[i].min(1.5),
                Fault::Reverse => tr.cell_ma[i] = -2.0,
            }
        }
    }
}

/// Pixel-column min/max reduction so spikes survive downsampling.
fn decimate(t: &[f64], y: &[f64], (t0, t1): (f64, f64), sc: f64, bins: usize) -> Vec<(f64, f64)> {
    let lo = t.partition_point(|&v| v < t0).saturating_sub(1);
    let hi = t.partition_point(|&v| v <= t1).min(t.len());
    if hi.saturating_sub(lo) <= bins * 2 {
        return (lo..hi).map(|i| (t[i] * sc, y[i])).collect();
    }
    let (step, mut out, mut i) = ((t1 - t0).max(1e-9) / bins as f64, Vec::new(), lo);
    for b in 0..bins {
        let end = t0 + (b + 1) as f64 * step;
        let (mut mn, mut mx) = ((0., f64::INFINITY), (0., f64::NEG_INFINITY));
        while i < hi && t[i] <= end {
            let p = (t[i] * sc, y[i]);
            (mn, mx) = (
                if p.1 < mn.1 { p } else { mn },
                if p.1 > mx.1 { p } else { mx },
            );
            i += 1;
        }
        if mn.1.is_finite() {
            out.extend(if mn.0 <= mx.0 { [mn, mx] } else { [mx, mn] });
        }
    }
    out
}

fn sample(t: &[f64], y: &[f64], q: f64) -> f64 {
    let i = t.partition_point(|&v| v < q).clamp(1, t.len() - 1);
    let f = ((q - t[i - 1]) / (t[i] - t[i - 1]).max(1e-12)).clamp(0., 1.);
    y[i - 1] + f * (y[i] - y[i - 1])
}

/// Draw three aligned panels (VDD, cell current, USB).
/// `mode`: 0 = visit, 1 = detail col 0, 2 = detail col 1..3, 3 = video.
fn draw_panels(
    area: &Area<'_>,
    trs: &[Tr<'_>],
    title: &str,
    (t0, t1): (f64, f64),
    cur: Option<f64>,
    mode: usize,
) -> Result<()> {
    let (ph, vid, lg_on) = (mode == 0, mode == 3, mode <= 1);
    let (sc, f, yl) = [(0.001, 20, 95), (1., 18, 88), (1., 18, 54), (1., 36, 155)][mode];
    let (xl, rp) = pick(vid, (88, 52), (62, 16));
    let sw = if ph {
        1
    } else if vid {
        4
    } else {
        2
    };
    let bins = (area.dim_in_pixel().0 as usize)
        .saturating_sub((yl + rp) as usize)
        .max(200);
    let parts = area.split_evenly((3, 1));
    let (x0, x1, te) = (t0 * sc, t1 * sc, cur.unwrap_or(t1));

    let (mut ilo, mut ihi) = (-2.5f64, 4.0f64);
    for &(tr, _, _) in trs {
        let a = tr.t_ms.partition_point(|&v| v < t0);
        let b = tr.t_ms.partition_point(|&v| v <= t1).min(tr.t_ms.len());
        for &v in &tr.cell_ma[a..b] {
            (ilo, ihi) = (ilo.min(v), ihi.max(v));
        }
    }
    let pad = 0.12 * (ihi - ilo);
    let bounds = [0., PAIR, AGAIN, FAST, PLUG, PULL, END];
    let v_yr = pick(t0 < 50., 0., 1.3)..pick(ph, 3.75, 3.55);
    let yr_all = [v_yr, (ilo - pad)..(ihi + pad), -0.3..5.6];
    let ydescs = ["VDD (V)", "Cell (mA)", "USB (V)"];

    for k in 0..3 {
        let (ylo, yhi) = (yr_all[k].start, yr_all[k].end);
        let mut cb = ChartBuilder::on(&parts[k]);
        cb.margin_right(rp).margin_top(if vid { 16 } else { 4 });
        cb.set_label_area_size(LabelAreaPosition::Left, yl);
        let bl = if k == 2 {
            xl
        } else if vid {
            14
        } else {
            6
        };
        cb.set_label_area_size(LabelAreaPosition::Bottom, bl);
        if k == 0 && !title.is_empty() {
            cb.caption(title, tf(f + 3, DARK, Center));
        }
        let mut ch = cb.build_cartesian_2d(x0..x1, yr_all[k].clone())?;
        let mut m = ch.configure_mesh();
        let yn = pick(vid, [4, 4, 3][k], 6);
        let lf = ("sans-serif", f).into_font().color(&DARK);
        m.max_light_lines(0).y_labels(yn).bold_line_style(GRID);
        m.axis_desc_style(tf(f, DARK, Center)).label_style(lf);
        if mode != 2 {
            m.y_desc(ydescs[k]);
        }
        if k == 2 {
            let xd = pick(ph, "Simulated time (s)", "Time (ms)");
            m.x_desc(xd).x_labels(pick(ph, 16, 5));
        } else {
            m.disable_x_axis();
        }
        m.draw()?;

        if ph {
            let ps = MUTED.mix(0.6).stroke_width(2);
            for (i, bw) in bounds.windows(2).enumerate() {
                if i > 0 {
                    let pts = [(bw[0] * sc, ylo), (bw[0] * sc, yhi)];
                    ch.draw_series(DashedLineSeries::new(pts, 6, 6, ps))?;
                }
                if k == 0 {
                    let hp = pick(i == 0, Left, Center);
                    let tx = pick(i == 0, x0 + 0.05, 0.5 * (bw[0] + bw[1]) * sc);
                    ch.draw_series([Text::new(PART[i], (tx, 3.52), tf(f, MUTED, hp))])?;
                }
            }
        }
        if k == 0 {
            let rs = RED.stroke_width(pick(vid, 3, 2));
            let l17 = DashedLineSeries::new([(x0, 1.7), (x1, 1.7)], 10, 6, rs);
            let lg = |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED.stroke_width(3));
            ch.draw_series(l17)?.label("1.7 V stop").legend(lg);
        } else if k == 1 {
            let zs = DARK.mix(0.6).stroke_width(2);
            ch.draw_series(LineSeries::new([(x0, 0.), (x1, 0.)], zs))?;
        }
        for &(tr, lbl, bc) in trs {
            let yv = [&tr.vdd_v, &tr.cell_ma, &tr.vbus_v][k];
            let mut pts = decimate(&tr.t_ms, yv, (t0, te), sc, bins);
            let col = pick(vid, [BLUE, ORANGE, GREEN][k], bc);
            if let Some(tc) = cur {
                let (cx, cy) = (tc * sc, sample(&tr.t_ms, yv, tc));
                pts.push((cx, cy));
                let cs = DARK.mix(0.45).stroke_width(2);
                ch.draw_series(LineSeries::new([(cx, ylo), (cx, yhi)], cs))?;
                ch.draw_series([Circle::new((cx, cy), 7, col.filled())])?;
            }
            let ann = ch.draw_series(LineSeries::new(pts, col.stroke_width(sw)))?;
            if k == 0 && lg_on {
                let lg =
                    move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], col.stroke_width(4));
                ann.label(lbl).legend(lg);
            }
        }
        if k == 0 && (ph || title.starts_with("Deepest")) {
            let (s0, u, pr) = pick(ph, (PHASE_FROM[0], "s", 3), (PAIR, "ms", 2));
            for (i, &(tr, _, col)) in trs.iter().enumerate() {
                let (mt, mv) = min_supply_from(tr, s0);
                if !ph && i == 0 && min_supply_from(trs[1].0, s0).1 < mv {
                    continue;
                }
                let mx = mt * sc;
                let hp = pick(ph, pick(mx > 8., Right, Left), Center);
                let dy = pick(ph, 24 + i as i32 * 24, -42);
                let s = format!("{mv:.3} V @ {mx:.pr$} {u}");
                let dot = Circle::new((0, 0), 6, col.filled());
                let el = EmptyElement::at((mx, mv)) + dot + Text::new(s, (0, dy), tf(f, col, hp));
                ch.draw_series([el])?;
            }
        }
        if k == 0 && lg_on {
            use SeriesLabelPosition::{LowerMiddle, LowerRight};
            let pos = if ph { LowerMiddle } else { LowerRight };
            let lf = ("sans-serif", f).into_font().color(&DARK);
            let mut lg = ch.configure_series_labels();
            lg.position(pos).background_style(WHITE.mix(0.92));
            lg.border_style(GRID).label_font(lf).draw()?;
        }
    }
    Ok(())
}

fn render_details(path: &Path, pair: &[Tr<'_>]) -> Result<()> {
    let root = BitMapBackend::new(path, (2400, 1360)).into_drawing_area();
    root.fill(&WHITE)?;
    let (a, b) = (
        min_supply_from(pair[0].0, PAIR),
        min_supply_from(pair[1].0, PAIR),
    );
    let dt = pick(b.1 < a.1, b.0, a.0);
    let (d0, d1, p0, p1) = (dt - 5., dt + 5., PLUG - 1., PLUG + 8.);
    let (u0, u1) = (PULL - 1., PULL + 9.);
    let t1 = format!("Deepest Dip ({d0:.1} - {d1:.1} ms)");
    let t2 = format!("USB Plugged In ({p0:.0} - {p1:.0} ms)");
    let t3 = format!("USB Pulled Out ({u0:.0} - {u1:.0} ms)");
    let w = [
        ("Boot (0 - 100 ms)", (0., 100.), 1),
        (&t1, (d0, d1), 2),
        (&t2, (p0, p1), 2),
        (&t3, (u0, u1), 2),
    ];
    let cols = root.margin(18, 16, 16, 20).split_evenly((1, 4));
    for (col, (t, r, m)) in cols.iter().zip(&w) {
        draw_panels(col, pair, t, *r, None, *m)?;
    }
    Ok(root.present()?)
}

fn render_cells(path: &Path, grid: &[Option<(f64, &'static str)>]) -> Result<()> {
    let root = BitMapBackend::new(path, (1240, 920)).into_drawing_area();
    root.fill(&WHITE)?;
    let ttl = "Lowest Supply Voltage (P-MOSFET; red border below 1.70 V)";
    put(&root, ttl, (40, 42), 30, DARK, Left)?;
    let (gx0, gy0, cw, ch, nc) = (260, 125, 225, 118, CELLS.len());
    for (ci, &uf) in CAPS.iter().enumerate() {
        let p = (gx0 + ci as i32 * cw + cw / 2, gy0 - 24);
        put(&root, &format!("{uf:.0} uF"), p, 24, DARK, Center)?;
    }
    for (ri, &(v, o)) in CELLS.iter().enumerate() {
        let p = (gx0 - 18, gy0 + ri as i32 * ch + ch / 2);
        put(&root, &format!("{v:.1} V, {o:.0} ohm"), p, 23, DARK, Right)?;
    }
    for (i, cell) in grid.iter().enumerate() {
        let (x0, y0) = (gx0 + (i / nc) as i32 * cw, gy0 + (i % nc) as i32 * ch);
        let (x1, y1, cx, cy) = (x0 + cw, y0 + ch, x0 + cw / 2, y0 + ch / 2);
        if let Some((mv, ph)) = *cell {
            let fr = ((mv - 1.) / 2.15).clamp(0., 1.);
            let l = 0.45 + 0.12 * (1. - (2. * fr - 1.).abs());
            let bg = HSLColor(0.36 * fr, 0.55, l).to_rgba();
            let fg = pick((0.35..=0.85).contains(&fr), DARK, WHITE);
            let bd = pick(mv < 1.7, RED.stroke_width(5), WHITE.stroke_width(3));
            bx(&root, (x0 + 2, y0 + 2), (x1 - 2, y1 - 2), bg, bd)?;
            put(&root, &format!("{mv:.2} V"), (cx, cy - 12), 28, fg, Center)?;
            put(&root, ph, (cx, cy + 20), 19, fg, Center)?;
        } else {
            let (bg, bd) = (PBG.to_rgba(), WHITE.stroke_width(3));
            bx(&root, (x0, y0), (x1, y1), bg, bd)?;
            for pts in [[(x0, y0), (x1, y1)], [(x1, y0), (x0, y1)]] {
                root.draw(&PathElement::new(pts.to_vec(), MUTED.stroke_width(2)))?;
            }
            put(&root, "ERROR", (cx, cy), 24, RED, Center)?;
        }
    }
    let bp = (gx0 + CAPS.len() as i32 * cw / 2, gy0 + nc as i32 * ch + 44);
    put(&root, "Decoupling capacitance", bp, 25, DARK, Center)?;
    Ok(root.present()?)
}

fn frame(buf: &mut [u8], tr: &Trace, title: &str, w: (f64, f64), t_now: f64) -> Result<()> {
    let root = BitMapBackend::with_buffer(buf, (1920, 1080)).into_drawing_area();
    root.fill(&WHITE)?;
    let cz = |v: f64, e: f64| if v.abs() < e { 0. } else { v };
    let vdd = cz(sample(&tr.t_ms, &tr.vdd_v, t_now), 1e-4);
    let ic = cz(sample(&tr.t_ms, &tr.cell_ma, t_now), 0.05);
    let vb = cz(sample(&tr.t_ms, &tr.vbus_v, t_now), 0.005);
    let ir = tr
        .reg_ma
        .as_deref()
        .map_or(0., |r| cz(sample(&tr.t_ms, r, t_now), 0.05));
    let inv = (SEC_PER_MS * 1000.).round() as u32;

    root.draw(&Rectangle::new([(0, 0), (1920, 122)], PBG.filled()))?;
    let h1 = format!("{title}  |  Weak cell (2.9 V, 45 ohm, 110 uF)");
    let h2 = format!("1/{inv}x ({SEC_PER_MS:.2} s/ms)");
    let h3 = format!("t = {t_now:9.3} ms");
    let h4 = format!("VDD {vdd:.3} V   Cell {ic:+.1} mA   USB {vb:.2} V");
    put(&root, &h1, (24, 36), 40, DARK, Left)?;
    put(&root, &h2, (1896, 36), 38, MUTED, Right)?;
    put(&root, &h3, (24, 90), 42, BLUE, Left)?;
    put(&root, &h4, (1896, 90), 38, DARK, Right)?;

    let (left, right) = root.margin(128, 12, 12, 16).split_horizontally(1210);
    draw_panels(&left, &[(tr, "", BLUE)], "", w, Some(t_now), 3)?;

    let (lx, rx, mx) = (170, 495, 332);
    let (c_on, c_rev, u_on) = (ic > 0.15, ic < -0.15, ir > 0.15);
    let c_col = [MUTED, BLUE, RED][if c_rev { 2 } else { usize::from(c_on) }];
    let u_col = pick(u_on, GREEN, MUTED);
    let (cw, uw) = (pick(c_on || c_rev, 9, 4), pick(u_on, 9, 4));

    let (bg, bd) = (PBG.to_rgba(), GRID.stroke_width(3));
    bx(&right, (16, 8), (668, 926), bg, bd)?;
    put(&right, "Current Path", (mx, 44), 40, DARK, Center)?;
    let wires: [Wire<'_>; 4] = [
        (&[(lx, 200), (lx, 315)], c_col, cw),
        (&[(lx, 430), (lx, 600), (mx, 600), (mx, 665)], c_col, cw),
        (&[(rx, 200), (rx, 315)], u_col, uw),
        (&[(rx, 430), (rx, 600), (mx, 600), (mx, 665)], u_col, uw),
    ];
    for (pts, col, sw) in wires {
        right.draw(&PathElement::new(pts.to_vec(), col.stroke_width(sw)))?;
    }
    let gc = pick(vb > 1.5, GREEN, MUTED).stroke_width(3);
    let gw = DashedPathElement::new(vec![(rx, 260), (305, 260), (305, 370)], 10, 8, gc);
    right.draw(&gw)?;
    let arrows = [
        (lx, [300, 478], 1, BLUE, c_on),
        (lx, [215, 446], -1, RED, c_rev),
        (rx, [300, 478], 1, GREEN, u_on),
    ];
    for (x, ys, d, col, on) in arrows {
        for y in ys.into_iter().filter(|_| on) {
            let tri = vec![(x, y), (x - 13, y - d * 20), (x + 13, y - d * 20)];
            right.draw(&Polygon::new(tri, col.filled()))?;
        }
    }

    let fet = ["OFF", "DIODE", "ON"][if vdd - vb > 0.9 { 2 } else { usize::from(c_on) }];
    let (usb_s, vdd_s) = (format!("{vb:.1} V"), format!("{vdd:.2} V"));
    let (ic_s, ir_s) = (format!("{ic:+.1} mA"), format!("{ir:+.1} mA"));
    let reg_s = pick(vb > 1.1, "ON", "BLOCK");
    let ch_c = pick(vdd < 1.7, RED, DARK);
    let boxes = [
        (lx, 90, 250, 110, "Cell", "2.9 V", c_col, c_on || c_rev),
        (lx, 315, 250, 115, "MOSFET", fet, c_col, c_on || c_rev),
        (rx, 90, 250, 110, "USB", &usb_s, u_col, u_on),
        (rx, 315, 250, 115, "3.3V Reg", reg_s, u_col, u_on),
        (mx, 665, 370, 125, "Chip (VDD)", &vdd_s, ch_c, vdd < 1.7),
        (lx, 492, 290, 60, "", &ic_s, c_col, false),
        (rx, 492, 290, 60, "", &ir_s, u_col, false),
    ];
    for (cx, y0, bw, bh, name, sub, col, act) in boxes {
        let (p, q) = ((cx - bw / 2, y0), (cx + bw / 2, y0 + bh));
        let fill = if act { col.mix(0.12) } else { WHITE.to_rgba() };
        bx(&right, p, q, fill, col.stroke_width(pick(act, 5, 2)))?;
        if name.is_empty() {
            put(&right, sub, (cx, y0 + bh / 2), 38, col, Center)?;
        } else {
            put(&right, name, (cx, y0 + bh / 2 - 20), 38, DARK, Center)?;
            put(&right, sub, (cx, y0 + bh / 2 + 24), 36, col, Center)?;
        }
    }
    Ok(root.present()?)
}

fn render_video(dir: &Path, tr: &Trace, file: &str, title: &str, w: (f64, f64)) -> Result<()> {
    let out = dir.join(file);
    let n = ((w.1 - w.0) * SEC_PER_MS * 30.).round().max(1.) as usize;
    let flags = "-f rawvideo -pix_fmt rgb24 -s 1920x1080 -r 30 -i pipe:0 -an -c:v libx264 -pix_fmt yuv420p -preset:v fast -crf:v 20 -movflags +faststart";
    let mut cmd = FfmpegCommand::new_with_path("ffmpeg");
    cmd.hide_banner()
        .overwrite()
        .args(flags.split_whitespace())
        .output(&out);
    let mut child = cmd
        .spawn()
        .with_context(|| format!("ffmpeg failed: {}", out.display()))?;
    let (mut stdin, stderr) = (child.take_stdin().unwrap(), child.take_stderr().unwrap());
    let err_t = std::thread::spawn(move || io::read_to_string(stderr).unwrap_or_default());
    let mut buf = vec![0u8; 1920 * 1080 * 3];
    for f in 0..n {
        let frac = f as f64 / n.saturating_sub(1).max(1) as f64;
        frame(&mut buf, tr, title, w, w.0 + frac * (w.1 - w.0))?;
        stdin.write_all(&buf)?;
    }
    drop(stdin);
    let (log, st) = (err_t.join().unwrap_or_default(), child.wait()?);
    if !st.success() {
        bail!("ffmpeg failed for {} ({st}): {log}", out.display());
    }
    Ok(())
}

pub fn run(fault: Option<Fault>) -> Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../var/view")
        .join(pick(fault.is_some(), "power-fault", "power"));
    std::fs::create_dir_all(&dir)?;
    let (nc, weak_i) = (CELLS.len(), 3 * CELLS.len() + 2);
    let mut solved: Vec<_> = (0..CAPS.len() * nc)
        .into_par_iter()
        .map(|i| {
            let mut c = base();
            (c.volt, c.ohm, c.uf) = (CELLS[i % nc].0, CELLS[i % nc].1, CAPS[i / nc]);
            deck(&c, i == weak_i).and_then(|b| solve(&b))
        })
        .collect();
    let dip = solved[weak_i]
        .as_ref()
        .map_or(PAIR + 300., |t| min_supply_from(t, PAIR).0);
    let mut grid = vec![None; CAPS.len() * nc];
    for (i, res) in solved.iter_mut().enumerate() {
        match res {
            Ok(tr) => {
                if let Some(f) = fault {
                    apply_fault(tr, f, dip - 0.5);
                }
                let r = judge(tr);
                let pi = (0..6)
                    .min_by(|&a, &b| r.min[a].total_cmp(&r.min[b]))
                    .unwrap();
                grid[i] = Some((r.min[pi], PART[pi]));
            }
            Err(e) => eprintln!("view solve failed (#{i}): {e:#}"),
        }
    }
    let get = |i: usize| {
        solved[i]
            .as_ref()
            .ok()
            .context("required view solve failed")
    };
    let (norm, weak, empty) = (get(3 * nc + 1)?, get(weak_i)?, get(3 * nc + 4)?);
    let pair = [
        (norm, "Normal (3.0 V, 20 ohm)", BLUE),
        (empty, "Nearly empty (2.7 V, 80 ohm)", ORANGE),
    ];
    let vp = dir.join("visit.png");
    let root = BitMapBackend::new(&vp, (2000, 1320)).into_drawing_area();
    root.fill(&WHITE)?;
    let vt = "Full Visit Supply (0 to 15.5 s, P-MOSFET, 110 uF; neg cell current = into cell)";
    draw_panels(&root.margin(16, 16, 20, 28), &pair, vt, (0., END), None, 0)?;
    root.present()?;
    render_details(&dir.join("details.png"), &pair)?;
    render_cells(&dir.join("cells.png"), &grid)?;
    let (pt, _) = min_supply_from(weak, PAIR);
    let vids = [
        ("boot.mp4", "Boot (Switch-On)", (9., 19.)),
        ("pairing.mp4", "First Pairing Dip", (pt - 4., pt + 4.)),
        ("usb-in.mp4", "USB Plugged In", (PLUG - 1., PLUG + 8.)),
        ("usb-out.mp4", "USB Pulled Out", (PULL - 1., PULL + 9.)),
    ];
    vids.par_iter()
        .try_for_each(|&(f, t, w)| render_video(&dir, weak, f, t, w))
}
