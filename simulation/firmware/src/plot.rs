//! Pictures of the decisive moments, in Korean and readable on a phone.
use crate::{MS, judge::Verdict, scenarios::Changes};
use anyhow::Result;
use plotters::{
    coord::Shift,
    prelude::*,
    style::text_anchor::{HPos, Pos, VPos},
};
use std::path::Path;

type Area<'a> = DrawingArea<BitMapBackend<'a>, Shift>;
const SIZE: (u32, u32) = (1080, 1080);
const BLUE: RGBColor = RGBColor(30, 99, 200);
const ORANGE: RGBColor = RGBColor(214, 96, 20);
const GREY: RGBColor = RGBColor(95, 100, 110);
const GREEN: RGBColor = RGBColor(24, 128, 78);
const INK: RGBColor = RGBColor(28, 30, 36);

fn font(size: u32, color: RGBColor, h: HPos) -> TextStyle<'static> {
    let font = FontDesc::new(
        FontFamily::Name("Apple SD Gothic Neo"),
        f64::from(size),
        FontStyle::Normal,
    );
    TextStyle {
        font,
        color: color.to_backend_color(),
        pos: Pos::new(h, VPos::Center),
    }
}

fn text(area: &Area, s: &str, at: (i32, i32), size: u32, color: RGBColor, h: HPos) -> Result<()> {
    area.draw(&Text::new(s, at, font(size, color, h)))?;
    Ok(())
}

pub fn delays(path: &Path, verdict: &Verdict) -> Result<()> {
    let area = BitMapBackend::new(path, SIZE).into_drawing_area();
    area.fill(&WHITE)?;
    text(
        &area,
        "키를 눌러 컴퓨터에 닿기까지",
        (40, 50),
        46,
        INK,
        HPos::Left,
    )?;
    text(
        &area,
        "초당 10타, 접점 튐 없음, 누름과 뗌 모두",
        (40, 105),
        30,
        GREY,
        HPos::Left,
    )?;
    for (i, (left, name, color)) in [(true, "왼쪽 반", BLUE), (false, "오른쪽 반", ORANGE)]
        .into_iter()
        .enumerate()
    {
        let values: Vec<f64> = verdict
            .delays
            .iter()
            .filter(|d| d.0 == left)
            .map(|d| d.2 as f64 / MS as f64)
            .collect();
        let mut bins = [0u32; 48];
        values
            .iter()
            .for_each(|v| bins[((v * 4.) as usize).min(47)] += 1);
        let top = f64::from(*bins.iter().max().unwrap_or(&1)) * 100. / values.len() as f64 * 1.15;
        let part = area.clone().shrink((20, 140 + 460 * i as i32), (1040, 460));
        let mut chart = ChartBuilder::on(&part)
            .margin(10)
            .x_label_area_size(70)
            .y_label_area_size(90)
            .build_cartesian_2d(0.0..12.0, 0.0..top)?;
        chart
            .configure_mesh()
            .disable_x_mesh()
            .light_line_style(WHITE)
            .x_desc(if i == 1 { "지연 (ms)" } else { "" })
            .y_desc("비율 (%)")
            .x_labels(13)
            .y_labels(5)
            .x_label_formatter(&|v| format!("{v:.0}"))
            .y_label_formatter(&|v| format!("{v:.0}"))
            .label_style(font(28, INK, HPos::Center))
            .draw()?;
        chart.draw_series(bins.iter().enumerate().map(|(b, n)| {
            let x = b as f64 / 4.;
            Rectangle::new(
                [
                    (x + 0.02, 0.),
                    (x + 0.23, f64::from(*n) * 100. / values.len() as f64),
                ],
                color.filled(),
            )
        }))?;
        let most = values.iter().copied().fold(0., f64::max);
        let middle = {
            let mut v = values.clone();
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        text(
            &area,
            &format!("{name}: 보통 {middle:.1} ms, 최대 {most:.1} ms"),
            (1030, 175 + 460 * i as i32),
            34,
            color,
            HPos::Right,
        )?;
    }
    area.present()?;
    Ok(())
}

/// Counts at both converters for which the right half switched link power on.
pub fn devices(
    path: &Path,
    map: &[([f64; 2], bool)],
    genuine: &[[f64; 2]],
    wrong: &[(&str, [f64; 2])],
) -> Result<()> {
    let area = BitMapBackend::new(path, SIZE).into_drawing_area();
    area.fill(&WHITE)?;
    text(
        &area,
        "어떤 플러그에 왼쪽 전원을 켜는가",
        (40, 50),
        46,
        INK,
        HPos::Left,
    )?;
    text(
        &area,
        "실제 펌웨어가 켠 영역이 초록. 점은 회로 계산의 끝값",
        (40, 105),
        30,
        GREY,
        HPos::Left,
    )?;
    let part = area.clone().shrink((20, 140), (1040, 830));
    let mut chart = ChartBuilder::on(&part)
        .margin(10)
        .x_label_area_size(75)
        .y_label_area_size(110)
        .build_cartesian_2d(0.0..1100.0, 0.0..2400.0)?;
    chart
        .configure_mesh()
        .disable_mesh()
        .x_desc("TIP 측정값")
        .y_desc("RING1 측정값")
        .x_labels(6)
        .y_labels(7)
        .x_label_formatter(&|v| format!("{v:.0}"))
        .y_label_formatter(&|v| format!("{v:.0}"))
        .label_style(font(28, INK, HPos::Center))
        .draw()?;
    chart.draw_series(map.iter().map(|([x, y], on)| {
        let color = if *on {
            RGBColor(176, 222, 196)
        } else {
            RGBColor(240, 241, 243)
        };
        Rectangle::new([(x - 24., y - 36.), (x + 24., y + 36.)], color.filled())
    }))?;
    chart.draw_series(
        genuine
            .iter()
            .map(|p| Circle::new((p[0], p[1]), 11, GREEN.filled())),
    )?;
    chart.draw_series(
        wrong
            .iter()
            .filter(|w| w.1[0] < 1100.)
            .map(|w| Cross::new((w.1[0], w.1[1]), 11, ORANGE.stroke_width(5))),
    )?;
    area.draw(&Circle::new((60, 1010), 11, GREEN.filled()))?;
    text(&area, "진짜 왼쪽 반", (85, 1010), 32, INK, HPos::Left)?;
    area.draw(&Cross::new((360, 1010), 11, ORANGE.stroke_width(5)))?;
    text(
        &area,
        "이어폰, 헤드셋, 라인 출력",
        (385, 1010),
        32,
        INK,
        HPos::Left,
    )?;
    text(
        &area,
        "오른쪽 반 두 개와 빈 케이블은 그림 오른쪽 바깥 (TIP 1244 이상)",
        (40, 1055),
        26,
        GREY,
        HPos::Left,
    )?;
    area.present()?;
    Ok(())
}

pub fn story(path: &Path, new: &(Changes, Changes), old: &(Changes, Changes)) -> Result<()> {
    let area = BitMapBackend::new(path, SIZE).into_drawing_area();
    area.fill(&WHITE)?;
    text(
        &area,
        "누른 채로 케이블을 뽑으면",
        (40, 50),
        46,
        INK,
        HPos::Left,
    )?;
    text(
        &area,
        "왼쪽 E 키, 실제 펌웨어 두 가지",
        (40, 105),
        30,
        GREY,
        HPos::Left,
    )?;
    let x = |t: f64| 40 + (t.clamp(0., 1300.) / 1300. * 1000.) as i32;
    let finger: Changes = vec![(100., true), (420., false), (1000., true), (1100., false)];
    let lead: Changes = vec![(0., true), (250., false), (600., true)];
    let late = new.0.iter().find(|c| !c.1).map_or(0., |c| c.0 - 250.);
    let stuck = old.0.iter().find(|c| !c.1).map_or(1300., |c| c.0) - 420.;
    let lanes = [
        ("손가락", String::new(), &finger, GREY),
        ("케이블", "250 ms에 뽑고 600 ms에 꽂음".into(), &lead, GREY),
        (
            "컴퓨터가 본 키: 이 펌웨어",
            format!("뽑은 뒤 {late:.0} ms에 떼어짐"),
            &new.0,
            GREEN,
        ),
        ("왼쪽 전원: 이 펌웨어", String::new(), &new.1, BLUE),
        (
            "컴퓨터가 본 키: 원래 ZMK",
            format!("뗀 뒤에도 다시 누를 때까지 {stuck:.0} ms 눌림"),
            &old.0,
            ORANGE,
        ),
    ];
    for (i, (name, note, changes, color)) in lanes.into_iter().enumerate() {
        let y = 190 + 165 * i as i32;
        text(&area, name, (40, y), 32, INK, HPos::Left)?;
        text(&area, &note, (1040, y), 30, color, HPos::Right)?;
        area.draw(&Rectangle::new(
            [(x(0.), y + 30), (x(1300.), y + 95)],
            RGBColor(240, 241, 243).filled(),
        ))?;
        for (n, (t, on)) in changes.iter().enumerate() {
            let end = changes.get(n + 1).map_or(1300., |c| c.0);
            if *on {
                area.draw(&Rectangle::new(
                    [(x(*t), y + 30), (x(end), y + 95)],
                    color.filled(),
                ))?;
            }
        }
        for t in [250., 600.] {
            area.draw(&PathElement::new(
                [(x(t), y + 24), (x(t), y + 101)],
                INK.stroke_width(3),
            ))?;
        }
    }
    for t in (0..=1200).step_by(200) {
        text(
            &area,
            &t.to_string(),
            (x(f64::from(t)), 1000),
            28,
            GREY,
            if t == 0 { HPos::Left } else { HPos::Center },
        )?;
    }
    text(&area, "시간 (ms)", (1040, 1045), 28, GREY, HPos::Right)?;
    area.present()?;
    Ok(())
}
