// Korean voltage timelines. Run power view split-pair --out <folder> or select split-left / split-right.
use crate::{
    link::{COLD, FRESH, PC, Wave},
    split,
};
use anyhow::Result;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use sim_core::{
    cli::Product,
    draw::{Area, decimate, sample, video},
};
use std::path::Path;

const SIZE: (u32, u32) = (1440, 810);
const INK: RGBColor = RGBColor(16, 37, 55);
const SUB: RGBColor = RGBColor(76, 96, 113);
const BLUE: RGBColor = RGBColor(16, 97, 191);
const ORANGE: RGBColor = RGBColor(198, 72, 16);
const GRID: RGBColor = RGBColor(205, 217, 224);
const PAPER: RGBColor = RGBColor(247, 250, 251);
const X: i32 = 116;
const END: i32 = 1060;
const HEIGHT: i32 = 166;

fn text(a: &Area, s: &str, x: i32, y: i32, n: u32, c: RGBColor) -> Result<()> {
    let family = if cfg!(target_os = "macos") {
        "Apple SD Gothic Neo"
    } else {
        "Noto Sans CJK KR"
    };
    let font = (family, n, FontStyle::Bold)
        .into_font()
        .color(&c)
        .pos(Pos::new(HPos::Left, VPos::Center));
    a.draw(&Text::new(s, (x, y), font))?;
    Ok(())
}
fn rule(a: &Area, p: (i32, i32), q: (i32, i32), color: RGBColor, w: u32) -> Result<()> {
    a.draw(&PathElement::new(vec![p, q], color.stroke_width(w)))?;
    Ok(())
}
struct Axis<'a> {
    ms: &'a [f64],
    start: f64,
    span: f64,
    cursor: Option<f64>,
}
impl Axis<'_> {
    fn plot(
        &self,
        area: &Area,
        top: i32,
        title: &str,
        scale: (f64, f64),
        lines: &[(&[f64], RGBColor)],
    ) -> Result<()> {
        let (low, high) = scale;
        let x = |t: f64| {
            X + (((t - self.start) / self.span).clamp(0., 1.) * (END - X) as f64).round() as i32
        };
        let y = |v: f64| {
            top + (((high - v) / (high - low)).clamp(0., 1.) * HEIGHT as f64).round() as i32
        };
        text(area, title, X, top - 32, 26, INK)?;
        area.draw(&Rectangle::new(
            [(X, top), (END, top + HEIGHT)],
            WHITE.filled(),
        ))?;
        for i in 0..=4 {
            let u = i as f64 / 4.;
            let v = low + u * (high - low);
            rule(area, (X, y(v)), (END, y(v)), GRID, 1)?;
            if i % 2 == 0 {
                text(area, &format!("{v:.2}"), 42, y(v), 21, SUB)?;
            }
            let t = self.start + u * self.span;
            rule(area, (x(t), top), (x(t), top + HEIGHT), GRID, 1)?;
            if top > 400 {
                text(
                    area,
                    &format!("{:.1}", t - self.start),
                    x(t) - 12,
                    top + HEIGHT + 26,
                    20,
                    SUB,
                )?;
            }
        }
        for &(values, color) in lines {
            let reduced = decimate(
                self.ms,
                values,
                (self.start, self.start + self.span),
                1.,
                (END - X) as usize,
            );
            let pts = reduced
                .iter()
                .map(|&(t, v)| (x(t), y(v)))
                .collect::<Vec<_>>();
            // A single mitered path overshoots at narrow current peaks.
            for segment in pts.windows(2) {
                rule(area, segment[0], segment[1], color, 3)?;
            }
        }
        if let Some(t) = self.cursor {
            rule(area, (x(t), top), (x(t), top + HEIGHT), INK, 2)?;
            for &(values, color) in lines {
                let point = (x(t), y(sample(self.ms, values, t)));
                area.draw(&Circle::new(point, 9, WHITE.filled()))?;
                area.draw(&Circle::new(point, 6, color.filled()))?;
            }
        }
        Ok(())
    }
}

fn header(a: &Area, title: &str, detail: &str, stage: &str) -> Result<()> {
    a.fill(&PAPER)?;
    text(
        a,
        "Split Keyboard    /    전원 시뮬레이션",
        52,
        42,
        24,
        BLUE,
    )?;
    text(a, stage, 1130, 42, 24, SUB)?;
    text(a, title, 50, 99, 46, INK)?;
    text(a, detail, 52, 148, 24, SUB)?;
    rule(a, (1100, 204), (1100, 687), GRID, 2)?;
    rule(a, (52, 723), (1388, 723), GRID, 2)?;
    text(a, "경과 시간 (ms)", 452, 695, 21, SUB)?;
    Ok(())
}
fn value(a: &Area, y: i32, label: &str, v: f64, c: RGBColor) -> Result<()> {
    text(a, label, 1135, y, 23, c)?;
    text(a, &format!("{v:.3} V"), 1133, y + 40, 38, INK)
}

fn frame(a: &Area, w: &Wave, i: usize, fraction: f64) -> Result<()> {
    let (title, desc, start, span, note) = match i {
        0 => (
            "왼쪽 전원 연결",
            "오른쪽은 USB 전원 사용 중  ·  양쪽에 새 전지 2개씩 장착",
            45.,
            8.,
            format!(
                "접점이 닫히기 시작한 뒤 오른쪽 VBUS 최저 전압   {:.3} V",
                w.min(&w.right, w.start - 0.02, w.start + 3.)
            ),
        ),
        1 => (
            "왼쪽 전원 케이블 분리",
            "오른쪽은 USB 전원 유지  ·  왼쪽만 전지로 전환",
            87.5,
            10.,
            format!(
                "분리 후 3V3 최저 전압    오른쪽 {:.3} V     왼쪽 {:.3} V",
                w.min(&w.qr, 88., 108.),
                w.min(&w.ql, 88., 108.)
            ),
        ),
        _ => (
            "전지 없이 함께 켜기",
            "두 키보드를 먼저 연결한 뒤 오른쪽에 USB 전원 공급",
            45.,
            10.,
            format!(
                "전원 공급 후 왼쪽 접점이 닫히기 시작하는 시간   {:.2} ms",
                w.start - 45.
            ),
        ),
    };
    let t = start + span * fraction;
    header(a, title, desc, &format!("0{}   /   03", i + 1))?;
    let axis = Axis {
        ms: &w.ms,
        start,
        span,
        cursor: Some(t),
    };
    axis.plot(
        a,
        230,
        "USB 전압   VBUS (V)",
        (0., 5.2),
        &[(&w.right, BLUE), (&w.left, ORANGE)],
    )?;
    axis.plot(
        a,
        475,
        "칩 공급 전압   3V3 (V)",
        if i == 2 { (0., 3.6) } else { (2.8, 3.4) },
        &[(&w.qr, BLUE), (&w.ql, ORANGE)],
    )?;
    for (y, label, values, col) in [
        (235, "오른쪽 VBUS", &w.right, BLUE),
        (330, "왼쪽 VBUS", &w.left, ORANGE),
        (485, "오른쪽 3V3", &w.qr, BLUE),
        (580, "왼쪽 3V3", &w.ql, ORANGE),
    ] {
        value(a, y, label, sample(&w.ms, values, t), col)?;
    }
    text(a, &format!("{:.2} ms", t - start), 1130, 108, 40, INK)?;
    text(a, &note, 52, 762, 25, INK)?;
    text(a, "계산값  ·  실측 전", 1170, 762, 23, SUB)?;
    rule(
        a,
        (0, 806),
        (((i as f64 + fraction) * 480.) as i32, 806),
        BLUE,
        7,
    )
}

fn picture(path: &Path, right: bool) -> Result<()> {
    let w = split::trace(right, FRESH, false, false, None)?;
    let root = BitMapBackend::new(path, SIZE).into_drawing_area();
    let (side, color, detail) = if right {
        (
            "오른쪽",
            BLUE,
            "컴퓨터와 왼쪽 키보드에 각각 15 ms 주기로 통신",
        )
    } else {
        ("왼쪽", ORANGE, "오른쪽 키보드와 15 ms 주기로 통신")
    };
    header(
        &root,
        &format!("{side} 키보드의 전지 전원"),
        &format!("{detail}  ·  입력 시작 후 100~300 ms 구간"),
        "CR2032   ×   2",
    )?;
    let axis = Axis {
        ms: &w.t_ms,
        start: 400.,
        span: 200.,
        cursor: None,
    };
    axis.plot(
        &root,
        230,
        "칩 공급 전압   3V3 (V)",
        (2.88, 3.08),
        &[(&w.vdd_v, color)],
    )?;
    let hi = w.cell_ma[w.at(400.)..w.at(600.)]
        .iter()
        .copied()
        .fold(0., f64::max);
    axis.plot(
        &root,
        475,
        "전지 한 개당 전류   (mA)",
        (0., 4.),
        &[(&w.cell_ma, color)],
    )?;
    let low = |a, b| {
        w.vdd_v[w.at(a)..w.at(b)]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
    };
    value(&root, 239, "시작 중 최저 전압", low(90., 250.), color)?;
    value(&root, 342, "입력 중 최저 전압", low(400., 600.), color)?;
    text(&root, "입력 중 최대 전류", 1135, 484, 23, color)?;
    text(&root, &format!("{hi:.2} mA"), 1133, 526, 38, INK)?;
    text(&root, "새 전지 한 쌍", 1135, 599, 23, SUB)?;
    text(&root, "각 3.20 V  /  15 Ω", 1135, 635, 24, INK)?;
    text(
        &root,
        "각 키보드의 두 전지는 항상 함께 교체합니다.",
        52,
        762,
        26,
        INK,
    )?;
    text(&root, "계산값  ·  실측 전", 1170, 762, 23, SUB)?;
    root.present()?;
    Ok(())
}

pub fn render(dir: &Path, product: Product) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    if product != Product::SplitPair {
        let right = product == Product::SplitRight;
        return picture(
            &dir.join(if right { "right.png" } else { "left.png" }),
            right,
        );
    }
    let pair = PC.solve()?;
    let cold = COLD.solve()?;
    const N: usize = 100;
    video(&dir.join("pair.mp4"), SIZE, 20, N * 3, |buf, f| {
        let i = f / N;
        let t = ((f % N) as f64 / 88.).min(1.);
        let area = BitMapBackend::with_buffer(buf, SIZE).into_drawing_area();
        frame(&area, if i == 2 { &cold } else { &pair }, i, t)?;
        area.present()?;
        Ok(())
    })
}
