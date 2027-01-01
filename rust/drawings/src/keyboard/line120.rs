//! The keyboards of the 120 line: their parts under the names that those of Air have, and what only they have. Rubber domes on a
//! sheet press a contact foil onto the board, and the caps slide on guides of the deck.
use super::*;

/// `table` is the list of keys of the product.
pub fn named(m: Model, table: &str) -> Result<Model> {
    let one = !m.pick(&["S/Base"]).is_empty();
    let keys = pro::keys(table, one)?;
    Ok(m.renamed(|name| {
        let (half, rest) = name.split_once('/')?;
        if !["L", "R", "S"].contains(&half) {
            return None;
        }
        let board = if half == "R" { "Port" } else { "Power" };
        let (kind, id) = rest.split_once('/').unwrap_or((rest, ""));
        let number = || Some(id.split('/').next()?.parse::<u8>().ok()? + 1);
        let tail = || id.split_once('/').map_or("", |(_, tail)| tail);
        Some(match (kind, id) {
            ("Deck" | "Base" | "Knob", "") => name.into(),
            ("Cap", _) => format!("{half}/Cap/{}", keys.get(id)?),
            ("Bar", _) => format!("{half}/Bar/{}", keys.get(id)?),
            ("Door", _) => format!("{half}/Door/{}", number()?),
            ("door screw", _) => format!("{half}/Door screw/{}", number()?),
            ("door nut", _) => format!("{half}/Nut/{}", number()?),
            ("Screw", _) => format!("{half}/Screw/{}", number()?),
            ("Nut", _) => format!("{half}/Case nut/{}", number()?),
            ("Holder", _) if tail() == "Body" => format!("{half}/Holder/{}/Body", number()?),
            ("Cell", _) if ["positive case", "negative cap"].contains(&tail()) => {
                format!("{half}/Cell/{}/{}", number()?, tail())
            }
            ("XIAO", "XIAO board") => format!("{half}/XIAO/Board"),
            ("XIAO", "XIAO shield") => format!("{half}/XIAO/Shield"),
            ("XIAO", "XIAO antenna") => format!("{half}/XIAO/Antenna"),
            ("XIAO", "USB-C") => name.into(),
            ("XIAO", "USB-C tongue") => format!("{half}/XIAO/fine/USB-C tongue"),
            ("PCB", "") => format!("{board}/Board"),
            ("Socket", "") => "Outlet/Shell".into(),
            ("Switch", "Body") => format!("{board}/SW1/Body"),
            ("Switch", "Lever") => format!("{board}/SW1/Lever"),
            ("Sheet" | "Foil" | "Domes", _) => name.into(),
            _ => return None,
        })
    }))
}

/// A model with all parts in the plane of the keys.
pub fn level(m: &Model, slope: f64) -> Model {
    m.turned(&["*"], -slope)
}

fn names(h: &Half, parts: &[&str]) -> Vec<String> {
    h.parts(parts)
}
fn picked(names: &[String]) -> Vec<&str> {
    names.iter().map(|s| &s[..]).collect()
}
/// The places nearest to a middle where a line crosses some outlines, two and two: the inner pair first.
fn pairs(all: &[Loop], axis: usize, at: f64, middle: f64) -> Vec<[f64; 2]> {
    let mut found = crossings(all, axis, at);
    found.sort_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs()));
    let pair = |w: &[f64]| [w[0].min(w[1]), w[0].max(w[1])];
    found.as_chunks::<2>().0.iter().map(|w| pair(w)).collect()
}

/// The wall at the rear of the base from above, with the teeth that hold the deck. `k` is the model in the plane of the keys.
pub fn rear(h: &Half, k: &Model) -> Result<Figure> {
    let base = names(h, &["@/Base"]);
    let span = k.span(&picked(&base))?;
    let ([x0, ..], [x1, y1, top]) = (span.low, span.high);
    // Through the teeth, below their upper face.
    let all = k.cut(&picked(&base), 2, top - 0.6)?;
    let strip = all
        .iter()
        .flat_map(|l| &l.points)
        .filter(|p| p[1] > y1 - 6.);
    let front = strip.map(|p| p[1]).fold(f64::MAX, f64::min);
    let ends = crossings(&all, 0, front + 0.25);
    ensure!(
        ends.len() > 3 && ends.len() % 2 == 0,
        "{} ends of teeth",
        ends.len()
    );
    let crop = Crop::Box(Span::of([[x0 - 0.4, -y1 - 0.4], [x1 + 0.4, -y1 + 8.]]));
    let scale = if x1 - x0 > 190. { 1. } else { 2. };
    let [en, ko] = of_half(
        h,
        ["base", "바닥"],
        ["left base", "왼쪽 바닥"],
        ["right base", "오른쪽 바닥"],
    );
    let mut f = Figure::detail(
        k,
        &h.named("rear-wall"),
        words(
            &format!("Rear wall of the {en} with its teeth, from above"),
            &format!("{ko}의 뒷벽과 걸림턱, 위에서 본 모습"),
        ),
        scale,
        TOP,
        &picked(&base),
        crop,
    )?;
    f.near = FAR;
    let at: Vec<P3> = ends.iter().map(|&x| [x, front, 0.]).collect();
    // The two side walls; the left one is the zero of the row.
    let walls = [[x0, y1 - 3., 0.], [x1, y1 - 3., 0.]];
    f.steps(Above, [x0, 0., 0.], &[&at[..], &walls].concat());
    f.dim(Right, [x1, front, 0.], [x1, y1, 0.]);
    // The section goes through the tooth nearest to the middle.
    let [a, b] = tooth(&ends, (x0 + x1) / 2.);
    f.plane(
        [[(a + b) / 2., y1 - 7., 0.], [(a + b) / 2., y1 + 0.4, 0.]],
        'T',
        [-1., 0.],
    );
    Ok(f)
}
/// The words for the one part of a keyboard in one piece, or for that of one half.
fn of_half(
    h: &Half,
    one: [&'static str; 2],
    left: [&'static str; 2],
    right: [&'static str; 2],
) -> [&'static str; 2] {
    match h.mark {
        "L" => left,
        "R" => right,
        _ => one,
    }
}
fn tooth(ends: &[f64], middle: f64) -> [f64; 2] {
    let all = ends.as_chunks::<2>().0.iter().copied();
    all.min_by(|a, b| {
        ((a[0] + a[1]) / 2. - middle)
            .abs()
            .total_cmp(&((b[0] + b[1]) / 2. - middle).abs())
    })
    .unwrap_or([middle; 2])
}

/// One tooth cut open: how far it reaches over the deck, and the air between deck and wall.
pub fn tooth_cut(h: &Half, k: &Model) -> Result<Figure> {
    let (base, deck) = (names(h, &["@/Base"]), names(h, &["@/Deck"]));
    let span = k.span(&picked(&base))?;
    let ([x0, ..], [x1, y1, top]) = (span.low, span.high);
    let all = k.cut(&picked(&base), 2, top - 0.6)?;
    let strip = all
        .iter()
        .flat_map(|l| &l.points)
        .filter(|p| p[1] > y1 - 6.);
    let front = strip.map(|p| p[1]).fold(f64::MAX, f64::min);
    let [a, b] = tooth(&crossings(&all, 0, front + 0.25), (x0 + x1) / 2.);
    let x = (a + b) / 2.;
    let shown = names(h, &[&OUTSIDE[..], &INSIDE].concat());
    let crop = Crop::Box(Span::of([[y1 - 8., 6. - top], [y1 + 0.7, -top - 3.6]]));
    let mut f = Figure::section(
        k,
        &h.named("tooth"),
        letter(["Section", "단면"], 'T'),
        10.,
        RIGHT,
        &picked(&shown),
        [x, 0., 0.],
        Some(crop),
    )?;
    f.hatched = PRINTED.to_vec();
    f.faint = names(h, &INSIDE);
    let wall = k.cut(&picked(&base), 0, x)?;
    let plate = k.cut(&picked(&deck), 0, x)?;
    // The face of the tooth, and the rear edge of the deck under it.
    let face: Vec<&P2> = (wall.iter().flat_map(|l| &l.points))
        .filter(|p| (p[0] - front).abs() < 0.01)
        .collect();
    let height =
        |pick: fn(f64, f64) -> f64, start: f64| face.iter().fold(start, |v, p| pick(v, p[1]));
    let (low, high) = (height(f64::min, f64::MAX), height(f64::max, f64::MIN));
    let near = |p: &&P2| p[0] > y1 - 6. && p[1] < low + 0.2 && p[1] > low - 2.5;
    let edge = (plate.iter().flat_map(|l| &l.points).filter(near))
        .max_by(|a, b| (a[0] + 0.01 * a[1]).total_cmp(&(b[0] + 0.01 * b[1])))
        .context("no edge of the deck")?;
    f.dim(Above, [x, front, high], [x, edge[0], high]);
    f.dim(Left, [x, front, low], [x, front, high]);
    // The wall behind the deck, below the tooth.
    let z = edge[1] - 0.3;
    let faces = crossings(&wall, 0, z);
    let inner = faces
        .iter()
        .find(|&&y| y > edge[0] - 0.01)
        .context("no wall")?;
    let outer = faces.last().context("no wall")?;
    f.dim(Below, [x, edge[0], z], [x, *inner, z]);
    f.dim(Below, [x, *inner, z], [x, *outer, z]);
    Ok(f)
}

/// The sheet of domes as it is cut, on the board. The contact foil with its spacer lies under it and has the same outline.
pub fn pieces(h: &Half, k: &Model) -> Result<Figure> {
    let main = names(h, &["@/Sheet/Main"]);
    let board = names(h, &["@Board/Board"]);
    let shown = names(h, &["@/Sheet/*", "@/Domes/*", "@Board/Board"]);
    let (sheet, under) = (k.span(&picked(&main))?, k.span(&picked(&board))?);
    let [en, ko] = of_half(
        h,
        ["Dome sheet", "러버돔 시트"],
        ["Left dome sheet", "왼쪽 러버돔 시트"],
        ["Right dome sheet", "오른쪽 러버돔 시트"],
    );
    // The feet of the domes lie in the face of the sheet, where lines would show only in places.
    let clear = k.raised(&picked(&names(h, &["@/Domes/*"])), 0.02);
    let mut f = Figure::view(
        &clear,
        &h.named("pieces"),
        words(
            &format!("{en} as cut, on the board. The contact foil under it has the same outline"),
            &format!("재단한 {ko}, 기판 위. 아래의 접점 필름도 같은 윤곽입니다"),
        ),
        1.,
        TOP,
        &picked(&shown),
    )?;
    f.near = FAR;
    f.short = 4.;
    f.frame = Span::of([f.at(under.low), f.at(under.high)]);
    let level = sheet.middle()[2];
    let outline = k.cut(&picked(&main), 2, level)?;
    let largest = outline
        .iter()
        .max_by(|a, b| a.span().size()[0].total_cmp(&b.span().size()[0]))
        .context("no sheet")?;
    // Where its straight edges meet. The round notch has its radius instead.
    let bends = crate::draft::simple(&largest.points, 0.05);
    let far = |a: &P2, b: &P2| (a[0] - b[0]).hypot(a[1] - b[1]) > 1.2;
    let n = bends.len();
    let corners = (0..n).filter(|&i| {
        far(&bends[(i + n - 1) % n], &bends[i]) && far(&bends[i], &bends[(i + 1) % n])
    });
    let corners: Vec<P3> = corners.map(|i| [bends[i][0], bends[i][1], 0.]).collect();
    let ([x0, y0, _], _) = (sheet.low, sheet.high);
    f.steps(Below, [x0, 0., 0.], &corners);
    f.steps(Left, [0., y0, 0.], &corners);
    for arc in largest.arcs().iter().filter(|a| a.radius < 20.) {
        let way = [
            (sheet.middle()[0] - arc.on[0]).signum(),
            (arc.on[1] - sheet.middle()[1]).signum(),
        ];
        f.note(
            [arc.on[0], arc.on[1], 0.],
            same(format!("R{}", mm(arc.radius))),
            way,
        );
    }
    Ok(f)
}

/// The guide of one key cut open from front to rear, with the dome and the layers under the deck.
pub fn guide(h: &Half, k: &Model) -> Result<Vec<Figure>> {
    let deck = names(h, &["@/Deck"]);
    let under = names(h, &["@/Domes/*", "@/Sheet/*", "@/Foil/*", "@Board/Board"]);
    let shown = [&deck[..], &under].concat();
    let key = k.span(&picked(&names(h, &["@/Cap/D"])))?.middle();
    let span = |part: &str| k.span(&picked(&names(h, &[part])));
    let (board, foil, sheet, dome) = (
        span("@Board/Board")?,
        span("@/Foil/Main")?,
        span("@/Sheet/Main")?,
        span("@/Domes/Main")?,
    );
    let (x, y) = (key[0], key[1]);
    let cut = k.cut(&picked(&deck), 0, x)?;
    let tube = cut.iter().flat_map(|l| &l.points);
    let top = (tube.filter(|p| (p[0] - y).abs() < 6.).map(|p| p[1])).fold(f64::MIN, f64::max);
    let crop = Crop::Box(Span::of([
        [y - 10.4, 0.5 - board.low[2]],
        [y + 10.4, -top - 0.8],
    ]));
    let mut f = Figure::section(
        k,
        &h.named("guide"),
        letter(["Section", "단면"], 'K'),
        8.,
        RIGHT,
        &picked(&shown),
        [x, 0., 0.],
        Some(crop),
    )?;
    f.hatched = vec!["?/Deck"];
    f.faint = under.clone();
    f.frame = Span::of([f.at([x, y - 10.4, board.low[2]]), f.at([x, y + 10.4, top])]);
    // The layers, on the side where the board reaches the edge of the drawing.
    let side = y - 10.4;
    let layers = [board.low[2], board.high[2], foil.high[2], sheet.high[2]];
    for w in layers.windows(2) {
        f.dim(Left, [x, side, w[0]], [x, side, w[1]]);
    }
    // The upper face of the deck between two guides.
    let between = crossings(&cut, 1, y + 9.5);
    let face = (between.iter().rev())
        .find(|&&z| z < sheet.high[2] + 2.)
        .context("no deck")?;
    f.dim(Left, [x, y + 9.5, sheet.high[2]], [x, y + 9.5, *face]);
    f.dim(Right, [x, y + 9.5, *face], [x, y + 9.5, top]);
    f.dim(Right, [x, y, sheet.high[2]], [x, y, dome.high[2]]);
    // Across the tube: its foot, its upper end, and the hole of the collar.
    let (foot, end) = (pairs(&cut, 0, face + 1.5, y), pairs(&cut, 0, top - 0.1, y));
    let collar = pairs(&cut, 0, top - 0.9, y);
    ensure!(
        foot.len() > 1 && end.len() > 1 && !collar.is_empty(),
        "no guide"
    );
    f.dim(
        Below,
        [x, foot[0][0], face + 1.5],
        [x, foot[0][1], face + 1.5],
    );
    f.dim(
        Below,
        [x, foot[1][0], face + 1.5],
        [x, foot[1][1], face + 1.5],
    );
    f.dim(
        Above,
        [x, collar[0][0], top - 0.9],
        [x, collar[0][1], top - 0.9],
    );
    f.dim(Above, [x, end[1][0], top - 0.1], [x, end[1][1], top - 0.1]);

    let crop = Crop::Circle(TOP.flat(key), 9.6);
    let mut g = Figure::detail(
        k,
        &h.named("guide-top"),
        words("Guide of a key, from above", "키 가이드, 위에서 본 모습"),
        5.,
        TOP,
        &picked(&deck),
        crop,
    )?;
    g.dim(Right, [x, foot[1][0], 0.], [x, foot[1][1], 0.]);
    let r = (collar[0][1] - collar[0][0]) / 2.;
    let at = r * 0.5_f64.sqrt();
    g.note(
        [x - at, y + at, 0.],
        same(format!("Ø{}", mm(2. * r))),
        [-1., 1.],
    );
    g.plane([[x, y - 9., 0.], [x, y + 9., 0.]], 'K', [-1., 0.]);
    Ok(vec![g, f])
}

/// The sheets that only these keyboards have, for the drawings of one half or of both.
pub fn sheets(halves: bool) -> Vec<Sheet> {
    let (walls, pieces, guide) = if halves {
        (
            Area::Column(vec![
                grid("l-rear-wall"),
                grid("r-rear-wall"),
                Area::Row(vec![grid("l-tooth"), Area::Block]),
            ]),
            Area::Column(vec![
                Area::Row(vec![grid("l-pieces"), grid("r-pieces")]),
                Area::Block,
            ]),
            grid("l-guide-top l-guide"),
        )
    } else {
        (
            Area::Column(vec![
                grid("s-rear-wall"),
                Area::Row(vec![grid("s-tooth"), Area::Block]),
            ]),
            Area::Column(vec![grid("s-pieces"), Area::Block]),
            grid("s-guide-top s-guide"),
        )
    };
    vec![
        Sheet {
            title: words("Rear wall", "뒷벽"),
            area: walls,
        },
        Sheet {
            title: words("Dome sheet and contact foil", "러버돔 시트, 접점 필름"),
            area: pieces,
        },
        Sheet {
            title: words("Key guide", "키 가이드"),
            area: Area::Column(vec![guide, Area::Block]),
        },
    ]
}
