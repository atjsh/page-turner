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
    let keys = crate::keys::book(m, slope, &["L", "R"], switch)?;
    figures.extend(keys.figures);
    Ok(Book {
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
        notes: notes(true, switch),
        tables: keys.tables,
    })
}
