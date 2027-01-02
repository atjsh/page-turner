//! The drawings below the layers: where the parts go, and the measures of the outline and the holes.
use crate::{
    board::{Hole, Kind, Label},
    ink::{Ink, Pen, Point, View, hundredths},
};

fn write(text: &str, [x, y]: [i64; 2], size: f64, more: &str) -> String {
    let size = hundredths(size);
    format!(r#"<text x="{x}" y="{y}" font-size="{size}"{more}>{text}</text>"#)
}
/// From the middle of a capital to its foot.
const MIDDLE: f64 = 0.36;

pub fn circles<'a>(view: &View, holes: impl IntoIterator<Item = &'a Hole>) -> String {
    let mut pen = Pen::default();
    for hole in holes {
        pen.slot(
            view.at(hole.ends[0]),
            view.at(hole.ends[1]),
            hundredths(hole.wide / 2.),
        );
    }
    pen.text
}

/// One side with its pads in grey, its lettering, its parts and their designators.
pub fn parts(
    view: &View,
    [copper, mask, silk, fab, edge]: [&[Ink]; 5],
    holes: &[Hole],
    labels: &[Label],
) -> String {
    let names: String = labels
        .iter()
        .map(|label| {
            let [x, y] = view.at(label.at);
            write(
                &label.name,
                [x, y + hundredths(MIDDLE * label.size)],
                label.size,
                "",
            )
        })
        .collect();
    format!(
        r##"<clipPath id="pads">{}</clipPath><g clip-path="url(#pads)">{}</g>{}<path fill="#fff" stroke="#000" stroke-width="8" d="{}"/>{}{}<g text-anchor="middle" stroke="#fff" stroke-width="35" stroke-linejoin="round" paint-order="stroke">{names}</g>"##,
        view.opening(mask),
        view.draw(copper, "#c9c9c9"),
        view.draw(edge, "#000"),
        // The solder mask covers the vias.
        circles(view, holes.iter().filter(|hole| hole.kind != Kind::Via)),
        view.draw(fab, "#000"),
        view.draw(silk, "#000"),
    )
}

/// A letter for each size of hole that is not only a via, in the order of the table.
pub fn mark(n: usize) -> char {
    (b'A' + n as u8) as char
}

/// Places along one edge, how far from each other their figures must be to stand side by side, and the first and the last place
/// for one.
fn spread(mut places: Vec<(f64, f64)>, gap: f64, [first, last]: Point) -> Vec<(f64, f64, f64)> {
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    places.dedup_by(|b, a| {
        let same = (a.0 - b.0).abs() < 0.015;
        // Nearer to the edge is the shorter line.
        if same {
            a.1 = a.1.max(b.1)
        }
        same
    });
    // Closer together if there are too many.
    let gap = gap.min((last - first) / (places.len() as f64 - 1.).max(1.));
    // Groups of figures that would touch stay together round the middle of their places.
    let mut groups: Vec<(f64, usize)> = Vec::new();
    for (place, _) in &places {
        groups.push((*place, 1));
        while let [.., (a, n), (b, m)] = groups[..] {
            if b - a >= gap * (n + m) as f64 / 2. {
                break;
            }
            groups.truncate(groups.len() - 2);
            groups.push(((a * n as f64 + b * m as f64) / (n + m) as f64, n + m));
        }
    }
    let stands = groups.iter().flat_map(|(middle, n)| {
        (0..*n).map(move |i| middle + gap * (i as f64 - (*n as f64 - 1.) / 2.))
    });
    let last = last - gap * (places.len() as f64 - 1.);
    places
        .iter()
        .zip(stands)
        .enumerate()
        .map(|(i, ((place, from), stand))| {
            let before = gap * i as f64;
            (
                *place,
                *from,
                (stand - before).min(last).max(first) + before,
            )
        })
        .collect()
}

/// The outline with all holes, and how far its corners and the holes for screws are from the left and the lower edge.
pub fn measures(
    [a, b]: [Point; 2],
    edge: &[Ink],
    holes: &[Hole],
    sizes: &[(Kind, i64, i64)],
    points: &[Point],
) -> (String, View) {
    let w = b[0] - a[0];
    // Letters grow with the board, so that they are as large as one another on the page.
    let size = (w / 62.).clamp(1., 3.2);
    let [near, far] = [size * 1.5, size * 3.];
    let edge_of = far + size * 4.5;
    let view = View {
        frame: [
            [a[0] - edge_of, a[1] - 4. * size],
            [b[0] + 2. * size, b[1] + edge_of],
        ],
        below: false,
    };
    let mut lines = Pen::default();
    let mut text = String::new();
    let middle = MIDDLE * size;
    let along = |i: usize, sign: f64| {
        points
            .iter()
            .map(|p| (p[i], sign * p[1 - i]))
            .collect::<Vec<_>>()
    };
    // The figures stay in the picture, and those below to the right of those on the left.
    let across = [a[0] - far + 0.6 * size, b[0] + 1.4 * size];
    let down = [a[1] - 3.4 * size, b[1] + near];
    for (x, from, stand) in spread(along(0, 1.), size * 1.15, across) {
        for (i, p) in [[x, from], [x, b[1] + near], [stand, b[1] + far]]
            .into_iter()
            .enumerate()
        {
            if i == 0 {
                lines.start(view.at(p))
            } else {
                lines.line(view.at(p))
            }
        }
        let [x0, y0] = view.at([stand + middle, b[1] + far + 0.4 * size]);
        text += &write(
            &figure(x - a[0]),
            [x0, y0],
            size,
            &format!(r#" text-anchor="end" transform="rotate(-90 {x0} {y0})""#),
        );
    }
    for (y, from, stand) in spread(along(1, -1.), size * 1.15, down) {
        for (i, p) in [[-from, y], [a[0] - near, y], [a[0] - far, stand]]
            .into_iter()
            .enumerate()
        {
            if i == 0 {
                lines.start(view.at(p))
            } else {
                lines.line(view.at(p))
            }
        }
        text += &write(
            &figure(b[1] - y),
            view.at([a[0] - far - 0.4 * size, stand + middle]),
            size,
            r#" text-anchor="end""#,
        );
    }
    // The whole width above, and the whole height is the last figure on the left.
    let y = a[1] - 1.5 * size;
    let tip = 0.9 * size;
    for (p, q) in [
        ([a[0], a[1] - 0.4 * size], [a[0], y - size]),
        ([b[0], a[1] - 0.4 * size], [b[0], y - size]),
        ([a[0], y], [b[0], y]),
    ] {
        lines.start(view.at(p));
        lines.line(view.at(q));
    }
    let mut tips = Pen::default();
    for (x, s) in [(a[0], 1.), (b[0], -1.)] {
        tips.start(view.at([x, y]));
        tips.line(view.at([x + s * tip, y - tip / 5.]));
        tips.line(view.at([x + s * tip, y + tip / 5.]));
    }
    text += &write(
        &figure(w),
        view.at([a[0] + w / 2., y - 0.5 * size]),
        size * 1.2,
        r#" text-anchor="middle""#,
    );
    let marked: Vec<_> = sizes
        .iter()
        .filter(|(kind, ..)| *kind != Kind::Via)
        .collect();
    for hole in holes.iter().filter(|hole| hole.kind != Kind::Via) {
        let n = marked
            .iter()
            .position(|size| **size == hole.size())
            .unwrap_or(0);
        let [[x, y], [u, v]] = hole.ends;
        let [x, y] = [(x + u) / 2., (y + v) / 2.];
        // In the hole, or beside a small one.
        let inside = hole.wide >= 1.1;
        let size = if inside {
            (0.62 * hole.wide).min(1.6)
        } else {
            0.8
        };
        let x = if inside { x } else { x + hole.wide / 2. + 0.35 };
        text += &write(
            &mark(n).to_string(),
            view.at([x, y + MIDDLE * size]),
            size,
            r#" text-anchor="middle""#,
        );
    }
    let file = view.file(&format!(
        r##"<path fill="none" stroke="#888" stroke-width="{0}" d="{1}"/><path d="{2}"/>{3}<path fill="#fff" stroke="#000" stroke-width="{0}" d="{4}"/>{text}"##,
        hundredths(size / 25.), lines.text, tips.text, view.draw(edge, "#000"), circles(&view, holes),
    ));
    (file, view)
}

fn figure(mm: f64) -> String {
    format!("{}", hundredths(mm) as f64 / 100.)
}
