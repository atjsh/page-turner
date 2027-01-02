//! The sheets of a keyboard in one piece.
use super::*;
use super::{details::details, sections::sections, whole::whole};

pub fn solid(m: &Model, product: Words, switch: Switch, state: String) -> Result<Book> {
    let all = [half(m, "S", product.clone())?];
    let h = &all[0];
    let slope = slope(h)?;
    let mut figures = [
        whole(m, &all)?,
        views(h)?,
        vec![side(h, slope)?],
        details(h, h)?,
        sections(h, h)?,
    ]
    .concat();
    let domes = switch.mount == Mount::Guide;
    if domes {
        let k = line120::level(m, slope);
        figures.extend([
            line120::rear(h, &k)?,
            line120::tooth_cut(h, &k)?,
            line120::pieces(h, &k)?,
        ]);
        figures.extend(line120::guide(h, &k)?);
    }
    let keys = crate::keys::book(m, slope, &["S"], switch)?;
    figures.extend(keys.figures);
    let mut book = Book {
        product,
        state,
        size: vec![h.size()],
        figures,
        sheets: vec![
            Sheet {
                title: words("Overview", "전체"),
                area: Area::Row(vec![
                    Area::Column(vec![grid("above"), grid("below")]),
                    Area::Column(vec![
                        grid(if h.wired && !h.screws {
                            "free"
                        } else {
                            "free/free-below"
                        }),
                        Area::Row(vec![Area::Notes(105.)]),
                        Area::Block,
                    ]),
                ]),
            },
            Sheet {
                title: words("Top and front", "윗면, 앞면"),
                area: Area::Column(vec![
                    grid("s-top/s-front"),
                    Area::Row(vec![grid("s-side"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Underside and rear", "밑면, 뒷면"),
                area: Area::Column(vec![grid("s-bottom/s-rear"), Area::Block]),
            },
            if h.wired {
                Sheet {
                    title: words("Cable port", "케이블 단자"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("s-port"), grid("s-port-cut")]),
                        Area::Block,
                    ]),
                }
            } else {
                Sheet {
                    title: words("Port and switch", "포트, 전원 스위치"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("s-port"), grid("s-port-cut")]),
                        Area::Row(vec![grid("s-power"), grid("s-power-cut"), Area::Block]),
                    ]),
                }
            },
            if h.wired {
                Sheet {
                    title: words("Case screw", "케이스 나사"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("s-screw"), grid("s-screw-cut")]),
                        Area::Block,
                    ]),
                }
            } else {
                Sheet {
                    title: words("Battery door", "배터리 문"),
                    area: Area::Column(vec![
                        Area::Row(vec![grid("s-door"), grid("s-door-cut")]),
                        Area::Block,
                    ]),
                }
            },
            Sheet {
                title: words("Sections", "단면"),
                area: Area::Column(vec![
                    grid("s-row"),
                    grid("s-middle"),
                    Area::Row(vec![Area::Block]),
                ]),
            },
            Sheet {
                title: words("Edges", "모서리"),
                area: Area::Row(vec![
                    grid("s-edge"),
                    grid("s-front-edge"),
                    Area::Column(vec![grid("s-corner"), Area::Block]),
                ]),
            },
            Sheet {
                title: words("Keys", "키 배열"),
                area: Area::Column(vec![
                    grid("s-keys"),
                    Area::Row((0..5).map(Area::Table).collect()),
                    Area::Block,
                ]),
            },
            Sheet {
                title: words("Keycap", "키캡"),
                area: keys.area,
            },
        ],
        notes: if h.wired {
            wired_notes(false, switch, false)
        } else {
            notes(false, switch, false)
        },
        tables: keys.tables,
    };
    if h.wired && !h.screws {
        book.sheets.remove(4);
    }
    if domes {
        let keys = book.sheets.len() - 2;
        book.sheets.splice(keys..keys, line120::sheets(false));
    }
    Ok(book)
}
