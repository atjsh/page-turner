//! The sheets of Split Keyboard Air.
use super::*;
use super::{details::details, sections::sections, whole::whole};

pub fn split_air(m: &Model, state: String) -> Result<Book> {
    let halves = [
        half(m, "L", words("Left half", "왼쪽"))?,
        half(m, "R", words("Right half", "오른쪽"))?,
    ];
    let [l, r] = &halves;
    // Two keys of the same shape in two rows.
    let (a, b) = (l.span(&["@/Cap/Q"])?, l.span(&["@/Cap/A"])?);
    let slope = (a.high[2] - b.high[2])
        .atan2(a.high[1] - b.high[1])
        .to_degrees();
    let mut figures = [
        whole(m, &halves)?,
        views(l)?,
        views(r)?,
        vec![side(r, slope)?],
        details(l, r)?,
        sections(l, r)?,
    ]
    .concat();
    let keys = crate::keys::book(m, slope, &["L", "R"])?;
    figures.extend(keys.figures);
    let size = |h: &Half| {
        [h.body.size()[0], h.end - h.body.low[1], h.body.size()[2]]
            .map(|v| (v * 100.).round() / 100.)
    };
    let note = words;
    Ok(Book {
        product: words("Split Keyboard Air", "스플릿 키보드 에어"),
        state,
        size: halves.iter().map(size).collect(),
        figures,
        sheets: vec![
            Sheet {
                title: words("Both halves", "전체"),
                area: Area::Row(vec![
                    Area::Column(vec![grid("above"), grid("below")]),
                    Area::Column(vec![
                        grid("free/free-below"),
                        Area::Row(vec![Area::Notes(105.)]),
                        Area::Block,
                    ]),
                ]),
            },
            Sheet {
                title: l.title.clone(),
                area: Area::Column(vec![grid("l-top l-bottom/l-front l-rear"), Area::Block]),
            },
            Sheet {
                title: r.title.clone(),
                area: Area::Column(vec![
                    grid("r-top r-bottom/r-front r-rear"),
                    Area::Row(vec![grid("r-side"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Ports and switch", "포트, 전원 스위치"),
                area: Area::Column(vec![
                    Area::Row(vec![grid("l-port"), grid("l-port-cut")]),
                    Area::Row(vec![grid("l-power"), grid("l-power-cut"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Battery door and magnet", "배터리 문, 자석 자리"),
                area: Area::Column(vec![
                    Area::Row(vec![grid("l-door"), grid("l-door-cut")]),
                    Area::Row(vec![grid("l-magnet"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Sections", "단면"),
                area: Area::Column(vec![
                    grid("l-row"),
                    grid("l-middle"),
                    Area::Row(vec![Area::Block]),
                ]),
            },
            Sheet {
                title: words("Edges", "모서리"),
                area: Area::Row(vec![
                    grid("r-edge"),
                    grid("l-front-edge"),
                    Area::Column(vec![grid("r-corner"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Keys, left half", "왼쪽 키 배열"),
                area: Area::Row(vec![
                    grid("l-keys"),
                    Area::Column(vec![Area::Table(0), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Keys, right half", "오른쪽 키 배열"),
                area: Area::Row(vec![
                    grid("r-keys"),
                    Area::Column(vec![Area::Table(1), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Keycap", "키캡"),
                area: keys.area,
            },
        ],
        notes: vec![
            note(
                "Antenna, one in each half. Keep metal away from here, above and below too.",
                "안테나, 양쪽에 하나씩. 위와 아래를 포함해 금속을 가까이 두지 마십시오.",
            ),
            note(
                &format!(
                    "USB-C plug, 3×. Its housing may be up to {} × {}.",
                    mm(PLUG_WIDE),
                    mm(PLUG_HIGH)
                ),
                &format!(
                    "USB-C 플러그, 3곳. 플러그 몸체는 최대 {} × {}입니다.",
                    mm(PLUG_WIDE),
                    mm(PLUG_HIGH)
                ),
            ),
            note(
                &format!("Power switch, 2×. It moves {}.", mm(SWITCH)),
                &format!("전원 스위치, 2곳. {} 움직입니다.", mm(SWITCH)),
            ),
            note(
                &format!("Keys. They go down {}.", mm(ISLET)),
                &format!("키. {} 내려갑니다.", mm(ISLET)),
            ),
            note(
                "Battery doors, 4×. They come off downwards.",
                "배터리 문, 4개. 아래로 빠집니다.",
            ),
            note(
                "Magnet place, one under each half. No other metal between it and the stand.",
                "자석 자리, 양쪽에 하나씩. 거치대와의 사이에 다른 금속이 없어야 합니다.",
            ),
        ],
        tables: keys.tables,
    })
}
