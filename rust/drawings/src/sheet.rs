//! The sheets: a frame with a title block, and in it drawings, notes and tables. Lengths are in mm here.
use crate::draft::{BLACK, Draft, escaped, number, path, width};
use crate::figure::{Crop, Figure, Words, round, same, words};
use crate::model::{P2, P3, Span};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::fmt::Write;

/// Units of the page for each mm.
const UNIT: f64 = 96. / 25.4;
/// Letters on paper, 2 mm high.
const TEXT: f64 = 10.6;
/// A3 across, without the margin and the line at the foot.
pub const FRAME: P2 = [400., 265.];
/// What the width of a drawing on a phone is made for.
const NARROW: f64 = 328.;
const BLOCK: P2 = [132., 40.];
const SMALL: P2 = [132., 15.];
/// Of the printed parts by their length: what JLC3DP gives for white nylon.
const TOLERANCES: [[&str; 2]; 2] = [["≤ 100", "±0.30"], ["> 100", "±0.4 %"]];

/// How the content stands on a sheet.
pub enum Area {
    /// Drawings in rows and columns that are in line with each other. `.` is an empty place.
    Grid(Vec<Vec<&'static str>>),
    Row(Vec<Area>),
    Column(Vec<Area>),
    /// The notes, with lines of this width.
    Notes(f64),
    Table(usize),
    /// Room for the title block, in the corner at the lower right.
    Block,
}
pub fn grid(text: &'static str) -> Area {
    Area::Grid(
        text.split('/')
            .map(|row| row.split_whitespace().collect())
            .collect(),
    )
}

pub struct Sheet {
    pub title: Words,
    pub area: Area,
}
#[derive(Serialize)]
pub struct Table {
    pub title: Words,
    pub head: Vec<Words>,
    pub rows: Vec<Vec<Words>>,
}
pub struct Book {
    pub product: Words,
    /// The date of the last change of the design.
    pub state: String,
    pub size: Vec<P3>,
    pub figures: Vec<Figure>,
    pub sheets: Vec<Sheet>,
    pub notes: Vec<Words>,
    pub tables: Vec<Table>,
}

/// What the page needs besides the files.
#[derive(Serialize)]
struct Plan<'a> {
    /// Width, depth and height of each half or of the whole.
    size: &'a [P3],
    state: &'a str,
    tolerances: [[&'static str; 2]; 2],
    sheets: Vec<Page<'a>>,
    notes: &'a [Words],
    tables: &'a [Table],
    /// Figures in a row and their sum.
    chains: Vec<Vec<String>>,
}
#[derive(Serialize)]
struct Page<'a> {
    title: &'a Words,
    /// Its drawings: name and title. The notes have no name.
    figures: Vec<(&'a str, Words)>,
}

/// Something with a size that is put on the sheet by its middle or by the place in line with others.
struct Item<'a> {
    draft: Option<(&'a Figure, Draft)>,
    /// From the place it is put at, in mm.
    span: Span<2>,
    svg: String,
}

pub fn group(at: P2, svg: &str) -> String {
    format!(
        r#"<g transform="translate({} {})">{svg}</g>"#,
        number(at[0] * UNIT),
        number(at[1] * UNIT)
    )
}
/// Words that start at a place, which is the middle of their height.
fn text(at: P2, words: &str, size: f64, more: &str) -> String {
    format!(
        r#"<text x="{}" y="{}" font-size="{}"{more}>{}</text>"#,
        number(at[0] * UNIT),
        number(at[1] * UNIT + size * 0.355),
        number(size),
        escaped(words)
    )
}
const MIDDLE: &str = r#" text-anchor="middle""#;
fn lines(all: &[&[P2]], wide: f64) -> String {
    let all: Vec<Vec<P2>> = all
        .iter()
        .map(|l| l.iter().map(|p| p.map(|v| v * UNIT)).collect())
        .collect();
    format!(
        r#"<path fill="none" stroke="{BLACK}" stroke-width="{wide}" d="{}"/>"#,
        path(all.iter().map(|l| &l[..]), false)
    )
}
fn scale(v: f64) -> String {
    if v < 1. {
        format!("1:{}", number(1. / v))
    } else {
        format!("{}:1", number(v))
    }
}

/// The title of a drawing with its scale.
fn titled(f: &Figure) -> Words {
    f.title.clone().map(|t| {
        if f.scale == 1. {
            t
        } else {
            format!("{t}, {}", scale(f.scale))
        }
    })
}
/// The drawings of an area in the order they are read.
fn names(area: &Area) -> Vec<&'static str> {
    match area {
        Area::Grid(rows) => rows
            .iter()
            .flatten()
            .copied()
            .filter(|n| *n != ".")
            .collect(),
        Area::Row(list) | Area::Column(list) => list.iter().flat_map(names).collect(),
        Area::Notes(_) => vec![""],
        Area::Table(_) | Area::Block => Vec::new(),
    }
}

/// Breaks words into lines of at most this width.
fn wrapped(words: &str, wide: f64) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    for w in words.split(' ') {
        let line = out.last_mut().unwrap();
        let longer = if line.is_empty() {
            w.to_string()
        } else {
            format!("{line} {w}")
        };
        if !line.is_empty() && width(&longer, TEXT) > wide * UNIT {
            out.push(w.into());
        } else {
            *line = longer;
        }
    }
    out
}

impl Book {
    fn figure<'a>(&'a self, name: &str, language: usize) -> Result<Item<'a>> {
        let f = self
            .figures
            .iter()
            .find(|f| f.name == name)
            .with_context(|| format!("no drawing {name}"))?;
        let d = Draft::new(f, f.scale * UNIT, TEXT, language)?;
        let b = d.bounds();
        let mut span = Span {
            low: b.low.map(|v| v / UNIT),
            high: b.high.map(|v| v / UNIT),
        };
        // The title stands below.
        let title = &titled(f)[language];
        let y = span.high[1] + 5.;
        let half = width(title, TEXT * 1.15) / UNIT / 2.;
        let svg = d.svg(0.8) + &text([0., y], title, TEXT * 1.15, MIDDLE);
        span = span.with(&Span {
            low: [-half, y - 2.],
            high: [half, y + 2.5],
        });
        Ok(Item {
            draft: Some((f, d)),
            span,
            svg,
        })
    }

    fn notes(&self, across: f64, language: usize) -> Item<'_> {
        let (mut svg, mut y) = (String::new(), 2.2);
        let mut wide = 0_f64;
        for (i, n) in self.notes.iter().enumerate() {
            let r = 1.9;
            let b = Span {
                low: [0., y - r],
                high: [2. * r, y + r],
            };
            svg += &lines(
                &[&[
                    b.low,
                    [b.high[0], b.low[1]],
                    b.high,
                    [b.low[0], b.high[1]],
                    b.low,
                ]],
                0.5,
            );
            svg += &text([r, y], &(i + 1).to_string(), TEXT, MIDDLE);
            for row in wrapped(&n[language], across) {
                svg += &text([6., y], &row, TEXT, "");
                wide = wide.max(6. + width(&row, TEXT) / UNIT);
                y += 3.9;
            }
            y += 1.8;
        }
        Item {
            draft: None,
            span: Span {
                low: [0., 0.],
                high: [wide, y - 3.5],
            },
            svg,
        }
    }

    fn table(&self, n: usize, language: usize) -> Item<'_> {
        let t = &self.tables[n];
        let columns = t.head.len();
        let cell = |row: &Vec<Words>, c: usize| row[c][language].clone();
        let wide: Vec<f64> = (0..columns)
            .map(|c| {
                std::iter::once(&t.head)
                    .chain(&t.rows)
                    .map(|r| width(&cell(r, c), TEXT))
                    .fold(0., f64::max)
                    / UNIT
                    + 4.
            })
            .collect();
        let (tall, mut svg) = (4.6, String::new());
        let all: f64 = wide.iter().sum();
        svg += &text([all / 2., 2.], &t.title[language], TEXT * 1.15, MIDDLE);
        for (i, row) in std::iter::once(&t.head).chain(&t.rows).enumerate() {
            let (y, mut x) = (6. + tall * (i as f64 + 0.5), 0.);
            for (c, w) in wide.iter().enumerate() {
                // Names to the left, figures to the right.
                let name = c == 0 || t.rows.iter().any(|r| r[c][0].parse::<f64>().is_err());
                let (at, end) = if name {
                    (x + 2., "")
                } else {
                    (x + w - 2., r#" text-anchor="end""#)
                };
                svg += &text([at, y], &cell(row, c), TEXT, end);
                x += w;
            }
        }
        let bottom = 6. + tall * (t.rows.len() + 1) as f64;
        let level: Vec<[P2; 2]> = (0..=t.rows.len() + 1)
            .map(|i| 6. + tall * i as f64)
            .map(|y| [[0., y], [all, y]])
            .collect();
        svg += &lines(&level.iter().map(|l| &l[..]).collect::<Vec<_>>(), 0.35);
        Item {
            draft: None,
            span: Span {
                low: [0., 0.],
                high: [all, bottom],
            },
            svg,
        }
    }

    /// Puts an area into a box and gives its drawings with their places.
    fn lay<'a>(
        &'a self,
        area: &Area,
        room: P2,
        language: usize,
        first: bool,
    ) -> Result<(P2, Vec<(P2, Item<'a>)>)> {
        let single = |i: Item<'a>| (i.span.size(), vec![(i.span.low.map(|v| -v), i)]);
        Ok(match area {
            Area::Notes(wide) => single(self.notes(*wide, language)),
            Area::Table(n) => single(self.table(*n, language)),
            Area::Block => {
                let b = if first { BLOCK } else { SMALL };
                ([b[0] - 2., b[1] - 2.], Vec::new())
            }
            Area::Grid(rows) => {
                let mut cells = Vec::new();
                for (r, row) in rows.iter().enumerate() {
                    for (c, name) in row.iter().enumerate().filter(|(_, n)| **n != ".") {
                        cells.push((r, c, self.figure(name, language)?));
                    }
                }
                let (high, wide) = (rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0));
                // What each column and row needs before and behind the line through all places.
                let needs = |n: usize, k: usize| -> Vec<P2> {
                    let of = |i: usize| {
                        cells
                            .iter()
                            .filter(move |(r, c, _)| [*c, *r][k] == i)
                            .map(|(.., f)| [-f.span.low[k], f.span.high[k]])
                    };
                    (0..n)
                        .map(|i| of(i).fold([0_f64; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]))
                        .collect()
                };
                let (columns, lines) = (needs(wide, 0), needs(high, 1));
                let places = |needs: &[P2], room: f64| {
                    let sum: f64 = needs.iter().map(|n| n[0] + n[1]).sum();
                    let gap = if needs.len() > 1 {
                        ((room - sum) / (needs.len() - 1) as f64).clamp(5., 24.)
                    } else {
                        0.
                    };
                    let mut at = 0.;
                    let all: Vec<f64> = needs
                        .iter()
                        .map(|n| (at + n[0], at += n[0] + n[1] + gap).0)
                        .collect();
                    (all, at - gap)
                };
                let ((x, w), (y, h)) = (places(&columns, room[0]), places(&lines, room[1]));
                (
                    [w, h],
                    cells
                        .into_iter()
                        .map(|(r, c, f)| ([x[c], y[r]], f))
                        .collect(),
                )
            }
            Area::Row(list) | Area::Column(list) => {
                let k = usize::from(matches!(area, Area::Column(_)));
                let each = list
                    .iter()
                    .map(|a| {
                        self.lay(
                            a,
                            if k == 0 { [0., room[1]] } else { [room[0], 0.] },
                            language,
                            first,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?;
                let sum: f64 = each.iter().map(|e| e.0[k]).sum();
                let across = each.iter().map(|e| e.0[1 - k]).fold(0., f64::max);
                let gap = ((room[k] - sum) / (each.len() as f64 - 1.).max(1.)).clamp(5., 30.);
                let (mut at, mut out) = (0., Vec::new());
                let long = sum + gap * (each.len() as f64 - 1.);
                for (size, items) in each {
                    let mut d = [0.; 2];
                    d[k] = at;
                    // Tables side by side begin at the same height.
                    let tables = list.iter().all(|a| matches!(a, Area::Table(_)));
                    d[1 - k] = if tables {
                        0.
                    } else {
                        (across - size[1 - k]) / 2.
                    };
                    at += size[k] + gap;
                    out.extend(
                        items
                            .into_iter()
                            .map(|(p, i)| ([p[0] + d[0], p[1] + d[1]], i)),
                    );
                }
                (
                    if k == 0 {
                        [long, across]
                    } else {
                        [across, long]
                    },
                    out,
                )
            }
        })
    }

    fn block(&self, n: usize, language: usize) -> String {
        let first = n == 0;
        let [w, h] = if first { BLOCK } else { SMALL };
        let [x, y] = [FRAME[0] - w, FRAME[1] - h];
        let say = |w: Words| w[language].clone();
        let sheet = &self.sheets[n];
        let mut svg = lines(
            &[
                &[[x, FRAME[1]], [x, y], [FRAME[0], y]],
                &[[x + 54., y], [x + 54., FRAME[1]]],
                &[[x + 54., FRAME[1] - 7.], [FRAME[0], FRAME[1] - 7.]],
            ],
            0.8,
        );
        let (size, big) = (TEXT, TEXT * 1.5);
        let low = FRAME[1] - 3.5;
        let mut scales: Vec<f64> = names(&sheet.area)
            .iter()
            .filter_map(|n| self.figures.iter().find(|f| f.name == *n))
            .map(|f| f.scale)
            .collect();
        scales.sort_by(f64::total_cmp);
        scales.dedup();
        let shown = match scales[..] {
            [one] => [
                format!("Scale {}", scale(one)),
                format!("척도 {}", scale(one)),
            ],
            _ => words("Scale as shown", "척도 별도 표기"),
        };
        svg += &text([x + 57., low], &say(shown), size, "");
        svg += &text([x + 84., low], &self.state, size, "");
        svg += &lines(
            &[
                &[[x + 81., FRAME[1] - 7.], [x + 81., FRAME[1]]],
                &[[x + 108., FRAME[1] - 7.], [x + 108., FRAME[1]]],
            ],
            0.8,
        );
        svg += &text(
            [x + 120., low],
            &format!("{} / {}", n + 1, self.sheets.len()),
            size,
            MIDDLE,
        );
        let product = [x + 57., if first { y + 11. } else { y + 4. }];
        if first {
            svg += &text(
                product,
                &say(self.product.clone()),
                big,
                r#" font-weight="600""#,
            );
            svg += &text(
                [x + 57., y + 20.],
                &say(sheet.title.clone()),
                TEXT * 1.15,
                "",
            );
            svg += &text(
                [x + 3., y + 5.],
                &say(words("Unit: mm", "단위: mm")),
                size,
                "",
            );
            svg += &text(
                [x + 3., y + 12.5],
                &say(words("Tolerances, SLS PA12", "허용 오차, SLS PA12")),
                size,
                "",
            );
            for (i, [long, by]) in TOLERANCES.into_iter().enumerate() {
                let y = y + 17.5 + 4.6 * i as f64;
                svg += &text([x + 6., y], long, size, "");
                svg += &text([x + 26., y], by, size, "");
            }
        } else {
            svg += &text(
                product,
                &format!(
                    "{}, {}",
                    say(self.product.clone()),
                    say(sheet.title.clone())
                ),
                size,
                "",
            );
            svg += &text(
                [x + 3., y + 4.],
                &say(words("Unit: mm", "단위: mm")),
                size,
                "",
            );
        }
        // The symbol of the third angle: a cone from the front and from the side, each on the side it is seen from.
        let (cx, cy) = (
            x + if first { 9. } else { 34. },
            if first { FRAME[1] - 7. } else { y + 7.5 },
        );
        let ring = |r: f64| {
            round(
                Span {
                    low: [cx - r, cy - r],
                    high: [cx + r, cy + r],
                },
                r,
            )
        };
        let (a, b) = (ring(3.2), ring(1.6));
        let (a, b) = ([&a[..], &a[..1]].concat(), [&b[..], &b[..1]].concat());
        let cone = [
            [cx + 7., cy - 1.6],
            [cx + 14., cy - 3.2],
            [cx + 14., cy + 3.2],
            [cx + 7., cy + 1.6],
            [cx + 7., cy - 1.6],
        ];
        svg += &lines(&[&a, &b, &cone], 0.7);
        svg += &lines(
            &[
                &[[cx - 4.5, cy], [cx + 4.5, cy]],
                &[[cx, cy - 4.5], [cx, cy + 4.5]],
                &[[cx + 5.5, cy], [cx + 15.5, cy]],
            ],
            0.35,
        );
        svg
    }

    fn sheet(&self, n: usize, language: usize) -> Result<String> {
        let (edge, first) = (7., n == 0);
        let sheet = &self.sheets[n];
        let room = [FRAME[0] - 2. * edge, FRAME[1] - 2. * edge];
        let (size, items) = self.lay(&sheet.area, room, language, first)?;
        ensure!(
            size[0] <= room[0] + 0.1 && size[1] <= room[1] + 0.1,
            "sheet {}: {size:.0?} is more than {room:.0?} mm",
            n + 1
        );
        let from = [0, 1].map(|i| edge + (room[i] - size[i]) / 2.);
        let b = if first { BLOCK } else { SMALL };
        let corner = Span {
            low: [FRAME[0] - b[0], FRAME[1] - b[1]],
            high: FRAME,
        };
        let mut svg = String::new();
        let mut boxes: Vec<(Span<2>, &str)> = vec![(corner, "the title block")];
        for (p, i) in &items {
            let at = [from[0] + p[0], from[1] + p[1]];
            let own = Span {
                low: [at[0] + i.span.low[0], at[1] + i.span.low[1]],
                high: [at[0] + i.span.high[0], at[1] + i.span.high[1]],
            };
            let name = i.draft.as_ref().map_or("words", |(f, _)| &f.name);
            if let Some((_, other)) = boxes.iter().find(|(b, _)| b.meets(&own)) {
                anyhow::bail!("sheet {}: {name} is over {other}", n + 1);
            }
            boxes.push((own, name));
            svg += &group(at, &i.svg);
        }
        let frame = round(
            Span {
                low: [0.; 2],
                high: FRAME,
            },
            4.,
        );
        let frame = lines(&[&[&frame[..], &frame[..1]].concat()], 1.);
        let margin = 0.5;
        Ok(page(
            Span {
                low: [-margin; 2],
                high: FRAME.map(|v| v + margin),
            },
            &(frame + &self.block(n, language) + &svg),
            true,
        ))
    }

    /// All drawings as files, by name.
    pub fn files(&self) -> Result<Vec<(String, String)>> {
        let text = |kind: &str, i: usize, l: usize| {
            if kind == "sheet" {
                self.sheet(i, l)
            } else {
                phone(&self.figures[i], l)
            }
        };
        let all: Vec<(String, &str, usize, usize)> = (["en", "ko"].iter().enumerate())
            .flat_map(|(l, language)| {
                let sheets = (0..self.sheets.len())
                    .map(move |i| (format!("sheet-{}.{language}.svg", i + 1), "sheet", i, l));
                sheets.chain(
                    self.figures
                        .iter()
                        .enumerate()
                        .map(move |(i, f)| (format!("{}.{language}.svg", f.name), "phone", i, l)),
                )
            })
            .collect();
        together(all, |(name, kind, i, l)| Ok((name, text(kind, i, l)?)))
    }

    /// The plan as a file, if all figures are right.
    pub fn plan(&self) -> Result<String> {
        let of = |name: &'static str| {
            Ok((
                name,
                self.figures
                    .iter()
                    .find(|f| f.name == name)
                    .map_or_else(|| same(""), |f| f.title.clone()),
            ))
        };
        let page = |s: &'_ Sheet| -> Result<Vec<(&str, Words)>> {
            names(&s.area).into_iter().map(of).collect()
        };
        let plan = Plan {
            size: &self.size,
            state: &self.state,
            tolerances: TOLERANCES,
            sheets: self
                .sheets
                .iter()
                .map(|s| {
                    Ok(Page {
                        title: &s.title,
                        figures: page(s)?,
                    })
                })
                .collect::<Result<_>>()?,
            notes: &self.notes,
            tables: &self.tables,
            chains: crate::check::all(&self.figures)?,
        };
        Ok(serde_json::to_string(&plan)? + "\n")
    }
}

/// Does some work in four threads and gives the results in order.
pub fn together<T: Send + Clone + Sync, R: Send>(
    all: Vec<T>,
    work: impl Fn(T) -> Result<R> + Sync,
) -> Result<Vec<R>> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = all.get(i) else { break };
                    let result = work(item.clone());
                    done.lock().unwrap().push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// A drawing at the largest scale that fits across a phone. One with many figures may be wider.
fn phone(f: &Figure, language: usize) -> Result<String> {
    let mut rows = if f.rows.is_empty() {
        vec![f.clone()]
    } else {
        f.rows.clone()
    };
    for r in &mut rows {
        if let Some(b) = r.narrow {
            (r.crop, r.frame) = (Some(Crop::Box(b)), b);
        }
    }
    let size = |i: usize| rows.iter().map(|r| r.frame.size()[i]).fold(0., f64::max);
    let mut last = None;
    for across in [NARROW, 480., 640., 800.] {
        let mut scale = (across / size(0)).min(260. / size(1)).min(18.);
        for _ in 0..14 {
            let drafts = rows.iter().map(|r| Draft::new(r, scale, 12., language));
            match drafts.collect::<Result<Vec<_>>>() {
                Ok(all) => {
                    let wide = all.iter().map(|d| d.bounds().size()[0]).fold(0., f64::max);
                    if wide <= across {
                        return Ok(stacked(&all));
                    }
                    scale *= (across / wide).clamp(0.6, 0.99);
                }
                Err(e) => {
                    last = Some(e);
                    break;
                }
            }
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("{}: no scale for a phone", f.name)))
}

/// One drawing, or several one below the other with their left sides in line.
fn stacked(all: &[Draft]) -> String {
    let mm = |p: P2| p.map(|v| v / UNIT);
    if let [d] = all {
        let b = d.bounds();
        let b = Span {
            low: mm(b.low),
            high: mm(b.high),
        };
        return page(b, &d.svg(0.7), false);
    }
    let (mut size, mut svg) = ([0_f64; 2], String::new());
    for d in all {
        let b = d.bounds();
        svg += &group(mm([-b.low[0], size[1] - b.low[1]]), &d.svg(0.7));
        size = [size[0].max(b.size()[0]), size[1] + b.size()[1] + 12.];
    }
    let b = Span {
        low: [0., 0.],
        high: mm([size[0], size[1] - 12.]),
    };
    page(b, &svg, false)
}

/// The element round a drawing. Sheets have their size in mm.
fn page(b: Span<2>, inside: &str, paper: bool) -> String {
    let [w, h] = b.size();
    let [x, y, u, v] = [b.low[0], b.low[1], w, h].map(|v| number(v * UNIT));
    let sizes = if paper {
        format!(r#"width="{w}mm" height="{h}mm""#)
    } else {
        format!(r#"width="{u}" height="{v}""#)
    };
    let mut out = String::new();
    write!(
        out,
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" {} viewBox="{} {} {} {}" "#,
            r#"font-family="-apple-system,BlinkMacSystemFont,'Apple SD Gothic Neo','Noto Sans KR','Malgun Gothic',sans-serif">{}</svg>"#,
            "\n"
        ),
        sizes, x, y, u, v, inside
    )
    .unwrap();
    out
}

pub fn letter(kind: [&str; 2], letter: char) -> Words {
    let [en, ko] = kind;
    let end = if en.starts_with("Section") {
        format!("{letter}–{letter}")
    } else {
        letter.to_string()
    };
    [format!("{en} {end}"), format!("{ko} {end}")]
}
