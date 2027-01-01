//! The sheets of a keyboard in two halves.
use super::*;
use super::{details::details, sections::sections, whole::whole};

pub fn split(m: &Model, product: Words, switch: Switch, state: String) -> Result<Book> {
    let halves = [
        half(m, "L", words("Left half", "왼쪽"))?,
        half(m, "R", words("Right half", "오른쪽"))?,
    ];
    let [l, r] = &halves;
    let slope = slope(l)?;
    let mut figures = [
        whole(m, &halves)?,
        views(l)?,
        views(r)?,
        vec![side(r, slope)?],
        details(l, r)?,
        sections(l, r)?,
    ]
    .concat();
    let domes = switch.mount == Mount::Guide;
    if domes {
        let k = line120::level(m, slope);
        figures.extend([
            line120::rear(l, &k)?,
            line120::rear(r, &k)?,
            line120::tooth_cut(l, &k)?,
            line120::pieces(l, &k)?,
            line120::pieces(r, &k)?,
        ]);
        figures.extend(line120::guide(l, &k)?);
    }
    let keys = crate::keys::book(m, slope, &["L", "R"], switch)?;
    figures.extend(keys.figures);
    let mut book = Book {
        product,
        state,
        size: halves.iter().map(Half::size).collect(),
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
            if l.wired {
                Sheet {
                    title: words("Cable ports", "케이블 단자"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("r-port"), grid("r-port-cut")]),
                        Area::Row(vec![grid("l-jack"), grid("l-jack-cut"), Area::Block]),
                    ]),
                }
            } else {
                Sheet {
                    title: words("Ports and switch", "포트, 전원 스위치"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("l-port"), grid("l-port-cut")]),
                        Area::Row(vec![grid("l-power"), grid("l-power-cut"), Area::Block]),
                    ]),
                }
            },
            if l.wired {
                Sheet {
                    title: words("Case screws and magnet", "케이스 나사, 자석 자리"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("l-screw"), grid("l-screw-cut")]),
                        Area::Row(vec![grid("l-magnet"), Area::Block]),
                    ]),
                }
            } else if l.magnet.is_some() {
                Sheet {
                    title: words("Battery door and magnet", "배터리 문, 자석 자리"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("l-door"), grid("l-door-cut")]),
                        Area::Row(vec![grid("l-magnet"), Area::Block]),
                    ]),
                }
            } else {
                Sheet {
                    title: words("Battery door", "배터리 문"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("l-door"), grid("l-door-cut")]),
                        Area::Block,
                    ]),
                }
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
        notes: if l.wired {
            let (link, wide, high, travel) = (
                mm(LINK_PLUG),
                mm(PLUG_WIDE),
                mm(PLUG_HIGH),
                mm(switch.travel),
            );
            vec![
                words(
                    &format!("Four-pole 3.5 mm plugs, 2×. Housing up to Ø{link}."),
                    &format!("3.5 mm 4극 플러그 2곳. 몸체 지름은 최대 {link}입니다."),
                ),
                words(
                    &format!("USB-C plug. Housing up to {wide} × {high}."),
                    &format!("USB-C 플러그. 몸체는 최대 {wide} × {high}입니다."),
                ),
                words(
                    &format!("Keys. They go down {travel}."),
                    &format!("키. {travel} 내려갑니다."),
                ),
                words(
                    "Magnet place, one under each half. No other metal between it and the stand.",
                    "자석 자리, 양쪽에 하나씩. 거치대와의 사이에 다른 금속이 없어야 합니다.",
                ),
            ]
        } else {
            notes(true, switch, l.magnet.is_some())
        },
        tables: keys.tables,
    };
    if domes {
        book.sheets.splice(7..7, line120::sheets(true));
    }
    Ok(book)
}
