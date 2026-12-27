mod encode;
mod frame;
use encode::render_video;

use crate::circuit::{AGAIN, CELLS, Case, END, FAST, PAIR, PLUG, PULL, visit};
use crate::judge::{PART, PHASE_FROM, POF, min_supply, phases};
use crate::parts::{Blocker, Board, PROD2, TH_HIGH, TH_LOW, TH_TYPICAL};
use crate::scenes::{Scene, all, settle};
use crate::solve::{Trace, solve};
use anyhow::{Context, Result};
use clap::ValueEnum;
use plotters::coord::Shift;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, HPos::*, Pos, VPos::Center as VMid};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Fault {
    Reverse,
    Dip,
}

const BOARDS: [Board; 4] = [PROD2, TH_HIGH, TH_TYPICAL, TH_LOW];
const ORANGE: RGBColor = RGBColor(217, 79, 26);
const DARK: RGBColor = RGBColor(28, 34, 42);
const MUTED: RGBColor = RGBColor(108, 118, 132);
const GRID: RGBColor = RGBColor(226, 232, 240);
const PBG: RGBColor = RGBColor(248, 250, 252);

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
    input: bool,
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

    let (mut ilo, mut ihi) = pick(vid, (-0.1f64, 0.4f64), (-2.5, 4.));
    let mut vlo = f64::INFINITY;
    for &(tr, _, _) in trs {
        let a = tr.t_ms.partition_point(|&v| v < t0);
        let b = tr.t_ms.partition_point(|&v| v <= t1).min(tr.t_ms.len());
        for &v in &tr.cell_ma[a..b] {
            (ilo, ihi) = (ilo.min(v), ihi.max(v));
        }
        vlo = tr.vdd_v[a..b].iter().fold(vlo, |m, &v| m.min(v));
    }
    let pad = 0.12 * (ihi - ilo);
    let bounds = [0., PAIR, AGAIN, FAST, PLUG, PULL, END];
    let v_yr = pick(vlo < 1.4, 0., 1.3)..pick(ph, 3.75, 3.55);
    let yr_all = [v_yr, (ilo - pad)..(ihi + pad), -0.3..pick(input, 3.7, 5.6)];
    let ydescs = [
        "3V3 (V)",
        "Cell (mA)",
        pick(input, "Reg. input (V)", "5V pad (V)"),
    ];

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
            let pof = DashedLineSeries::new([(x0, POF), (x1, POF)], 10, 6, rs);
            let lg = |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED.stroke_width(3));
            ch.draw_series(pof)?.label("1.9 V POF").legend(lg);
        } else if k == 1 {
            let zs = DARK.mix(0.6).stroke_width(2);
            ch.draw_series(LineSeries::new([(x0, 0.), (x1, 0.)], zs))?;
        }
        for &(tr, lbl, bc) in trs {
            let yv = [&tr.vdd_v, &tr.cell_ma, pick(input, &tr.vin_v, &tr.vbus_v)][k];
            let mut pts = decimate(&tr.t_ms, yv, (t0, te), sc, bins);
            let col = pick(vid, [BLUE, ORANGE, GREEN][k], bc);
            if let Some(tc) = cur {
                let (cx, cy) = (tc * sc, sample(&tr.t_ms, yv, tc));
                pts.push((cx, cy));
                let cs = DARK.mix(0.45).stroke_width(2);
                ch.draw_series(LineSeries::new([(cx, ylo), (cx, yhi)], cs))?;
                ch.draw_series([Circle::new((cx, cy), 7, col.filled())])?;
            }
            // One piece per step: thick lines overshoot at sharp corners otherwise.
            let style = col.stroke_width(sw);
            let ann =
                ch.draw_series(pts.windows(2).map(|p| PathElement::new(p.to_vec(), style)))?;
            if k == 0 && lg_on {
                let lg =
                    move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], col.stroke_width(4));
                ann.label(lbl).legend(lg);
            }
        }
        if k == 0 && (ph || title.starts_with("Deepest")) {
            let (s0, u, pr) = pick(ph, (PHASE_FROM[0], "s", 3), (PAIR, "ms", 2));
            for (i, &(tr, _, col)) in trs.iter().enumerate() {
                let (mt, mv) = min_supply(tr, s0, END);
                if !ph && i == 0 && min_supply(trs[1].0, s0, END).1 < mv {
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

fn render_details(path: &Path, pair: &[Tr<'_>], board: &Board) -> Result<()> {
    let root = BitMapBackend::new(path, (2400, 1360)).into_drawing_area();
    root.fill(&WHITE)?;
    let (a, b) = (
        min_supply(pair[0].0, PAIR, END),
        min_supply(pair[1].0, PAIR, END),
    );
    let dt = pick(b.1 < a.1, b.0, a.0);
    let (d0, d1, p0, p1) = (dt - 5., dt + 5., PLUG - 2., PLUG + 8.);
    let (u0, u1) = (PULL - 1., PULL + settle(board));
    let t1 = format!("Deepest After Boot ({d0:.1} - {d1:.1} ms)");
    let t2 = format!("USB Plugged In ({p0:.0} - {p1:.0} ms)");
    let t3 = format!("USB Pulled Out ({u0:.0} - {u1:.0} ms)");
    let w = [
        ("Boot (0 - 125 ms)", (0., 125.), 1),
        (&t1, (d0, d1), 2),
        (&t2, (p0, p1), 2),
        (&t3, (u0, u1), 2),
    ];
    let cols = root.margin(18, 16, 16, 20).split_evenly((1, 4));
    for (col, (t, r, m)) in cols.iter().zip(&w) {
        draw_panels(col, pair, t, *r, None, *m, false)?;
    }
    Ok(root.present()?)
}

fn render_cells(path: &Path, grid: &[Option<(f64, &'static str)>]) -> Result<()> {
    let root = BitMapBackend::new(path, (1240, 760)).into_drawing_area();
    root.fill(&WHITE)?;
    let ttl = "Lowest 3V3 of a visit (red border below 1.90 V)";
    put(&root, ttl, (40, 42), 30, DARK, Left)?;
    let (gx0, gy0, cw, ch, nc) = (260, 125, 225, 118, CELLS.len());
    for (ci, board) in BOARDS.iter().enumerate() {
        let p = (gx0 + ci as i32 * cw + cw / 2, gy0 - 24);
        let name = board.name.trim_end_matches(" threshold");
        put(&root, name, p, 22, DARK, Center)?;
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
            let bd = pick(mv < POF, RED.stroke_width(5), WHITE.stroke_width(3));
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
    Ok(root.present()?)
}

pub fn run(board: Board, fault: Option<Fault>) -> Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../var/view")
        .join(pick(fault.is_some(), "power-fault", "power"))
        .join(pick(board.name == PROD2.name, "prod2", "prod2-th"));
    std::fs::create_dir_all(&dir)?;
    let nc = CELLS.len();
    let cases: Vec<Case> = BOARDS
        .iter()
        .flat_map(|&board| {
            CELLS.map(|(volt, ohm)| Case {
                board,
                volt,
                ohm,
                ..visit()
            })
        })
        .collect();
    let first = BOARDS
        .iter()
        .position(|b| b.name == board.name)
        .context("board")?
        * nc;
    let (normal_i, weak_i, empty_i) = (first + 1, first + 2, first + 4);
    let mut solved: Vec<_> = cases
        .par_iter()
        .map(|c| c.netlist().and_then(|n| solve(&n, c.end, 0.1)))
        .collect();
    let dip = solved[weak_i]
        .as_ref()
        .map_or(PAIR + 300., |t| min_supply(t, PAIR, AGAIN).0);
    let mut grid = vec![None; cases.len()];
    for (i, res) in solved.iter_mut().enumerate() {
        match res {
            Ok(tr) => {
                if let Some(f) = fault {
                    apply_fault(tr, f, dip - 0.5);
                }
                let low = phases(tr);
                let pi = (0..6).min_by(|&a, &b| low[a].total_cmp(&low[b])).unwrap();
                grid[i] = Some((low[pi], PART[pi]));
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
    let (normal, empty) = (get(normal_i)?, get(empty_i)?);
    let label = |i: usize| {
        let c = &cases[i];
        let note = pick(c.pairs(), "", " (pairing skipped)");
        format!("{:.1} V, {} ohm{note}", c.volt, c.ohm)
    };
    let labels = [label(normal_i), label(empty_i)];
    let pair = [
        (normal, labels[0].as_str(), BLUE),
        (empty, labels[1].as_str(), ORANGE),
    ];
    let vp = dir.join("visit.png");
    let root = BitMapBackend::new(&vp, (2000, 1320)).into_drawing_area();
    root.fill(&WHITE)?;
    let vt = format!(
        "Full visit, 0 to 15.5 s, {} (negative current enters the cell)",
        board.name
    );
    draw_panels(
        &root.margin(16, 16, 20, 28),
        &pair,
        &vt,
        (0., END),
        None,
        0,
        false,
    )?;
    root.present()?;
    render_details(&dir.join("details.png"), &pair, &board)?;
    render_cells(&dir.join("cells.png"), &grid)?;
    let mut scenes = all(board)?;
    if let Some(f) = fault {
        for s in &mut scenes {
            apply_fault(&mut s.trace, f, dip - 0.5);
        }
    }
    scenes
        .par_iter()
        .try_for_each(|s| render_video(&dir.join(s.file), s))
}
