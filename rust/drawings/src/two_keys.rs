//! What the drawings of Page Turner Air and Page Turner Pro SE have in common. The port is in the rear wall, the right key at +x.
use crate::bought::*;
use crate::figure::Side::*;
use crate::figure::{Crop, Figure, contour, mm, round, same, words};
use crate::model::{Loop, Model, P2, P3, Span, crossings};
use crate::sheet::letter;
use crate::view::{FRONT, LEFT, REAR, TOP};
use anyhow::{Context, Result};

/// The corner at the front right, seen from above.
pub fn corner(m: &Model, cap: &str, parts: &[&str]) -> Result<Figure> {
    let Span {
        low: [_, y0, under],
        high: [x1, _, top],
    } = m.span(&[cap])?;
    let plan = m.cut(&[cap], 2, under + 1.5)?;
    let crop = Crop::Box(Span::of([[x1 - 10., -y0], [x1, -y0 - 10.]]));
    let title = letter(["Detail", "상세"], 'C');
    let mut f = Figure::detail(m, "corner", title, 8., TOP, parts, crop)?;
    let curve = contour(&plan, (0, 1.), 0.03, 0.8, |p| {
        p[0] > x1 - 9. && p[1] < y0 + 9.
    });
    let curve: Vec<P3> = curve.iter().map(|p| [p[0], p[1], top]).collect();
    f.steps(
        Above,
        [x1, y0, 0.],
        &[&curve[..], &[[x1, y0 + 9., 0.]]].concat(),
    );
    f.steps(
        Right,
        [x1, y0, 0.],
        &[&curve[..], &[[x1 - 9., y0, 0.]]].concat(),
    );
    Ok(f)
}

/// The edge at the right in a cut across the keys. `solid` is the frame, the base, the right keycap and what stands on the desk
/// at the place `foot`.
pub fn edge(
    m: &Model,
    solid: &[&str],
    parts: &[&str],
    printed: &[&'static str],
    foot: f64,
) -> Result<Figure> {
    let body = m.span(solid)?;
    let ([_, _, desk], [x1, _, top]) = (body.low, body.high);
    let (under, base) = (m.span(&solid[2..3])?.low[2], m.span(&solid[1..2])?.low[2]);
    let across = m.cut(solid, 1, 0.)?;
    let crop = Crop::Box(Span::of([[x1 - 8., -desk], [x1 + 0.4, -top - 0.3]]));
    let title = letter(["Detail", "상세"], 'D');
    let mut f = Figure::section(m, "edge", title, 5., FRONT, parts, [0.; 3], Some(crop))?;
    f.hatched = printed.to_vec();
    f.frame.low[1] = -top;
    let edge = contour(&across, (0, 1.), 0.05, 0.35, |p| {
        p[0] > x1 - 2.4 && (p[1] < under - 0.3 || p[1] > under - 0.04)
    });
    let edge: Vec<P3> = edge.iter().map(|p| [p[0], 0., p[1]]).collect();
    f.steps(
        Right,
        [0., 0., desk],
        &[&edge[..], &[[foot, 0., desk]]].concat(),
    );
    let (low, high): (Vec<P3>, Vec<P3>) = edge.iter().partition(|p| p[2] < base + 4.);
    f.steps(Below, [x1, 0., 0.], &low);
    f.steps(Above, [x1, 0., 0.], &high);
    Ok(f)
}

/// The port from behind with the largest housing of a plug. `bend` is a place on a round corner, and its radius.
pub fn mouth(
    m: &Model,
    parts: &[&str],
    usb: Span<2>,
    bend: (P2, f64),
    y1: f64,
    flag: usize,
) -> Result<Figure> {
    let u = usb.middle();
    let rear = |q: P2| [q[0], y1, q[1]];
    let crop = Crop::Circle([-u[0], -u[1]], 8.5);
    let title = letter(["Detail", "상세"], 'E');
    let mut f = Figure::detail(m, "port", title, 5., REAR, parts, crop)?;
    f.dim(Below, rear([usb.low[0], u[1]]), rear([usb.high[0], u[1]]));
    f.dim(
        Right,
        rear([usb.low[0] + 2., usb.low[1]]),
        rear([usb.low[0] + 2., usb.high[1]]),
    );
    let half = [PLUG_WIDE / 2., PLUG_HIGH / 2.];
    let whole = Span {
        low: [u[0] - half[0], u[1] - half[1]],
        high: [u[0] + half[0], u[1] + half[1]],
    };
    let housing: Vec<P3> = round(whole, 1.5).iter().map(|&p| rear(p)).collect();
    f.ghost(&[&housing[..], &housing[..1]].concat());
    f.dim(
        Above,
        rear([whole.low[0], u[1]]),
        rear([whole.high[0], u[1]]),
    );
    f.dim(
        Left,
        rear([u[0], whole.low[1]]),
        rear([u[0], whole.high[1]]),
    );
    let (at, radius) = bend;
    f.note(rear(at), same(format!("4× R{}", mm(radius))), [1., 1.]);
    let edge = rear([u[0] + 3., whole.high[1]]);
    f.flag(edge, flag, words("plug", "플러그"), [-0.6, -1.]);
    Ok(f)
}

/// A plug in the port, in a section from front to rear. `face` is the wall at the port.
pub fn plug(f: &mut Figure, face: f64, z: f64) {
    let (low, high) = (z - PLUG_HIGH / 2., z + PLUG_HIGH / 2.);
    let end = face + 16.;
    f.ghost(&[
        [0., end, low],
        [0., face, low],
        [0., face, high],
        [0., end, high],
    ]);
    let (tip, a, b) = (face - SHELL_LONG, z - SHELL_HIGH / 2., z + SHELL_HIGH / 2.);
    f.ghost(&[[0., face, a], [0., tip, a], [0., tip, b], [0., face, b]]);
}

/// The top of a key in a section across both: its ends, its lowest point, and the same pressed.
pub fn press(
    f: &mut Figure,
    m: &Model,
    [left, right]: [&str; 2],
    frame: &str,
    travel: f64,
) -> Result<()> {
    let (left, whole) = (m.span(&[left])?, m.span(&[right])?);
    let ([_, _, under], [x1, _, top]) = (whole.low, whole.high);
    let cap = m.cut(&[right], 1, 0.)?;
    let mut surface = contour(&cap, (1, 1.), 0.01, 0.05, |p| p[1] > under + 4.);
    surface.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let face: Vec<P2> = surface
        .iter()
        .filter(|p| p[1] > top - 0.6)
        .copied()
        .collect();
    let low = face
        .iter()
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .context("no key top")?;
    f.dim(Right, [low[0], 0., low[1]], [x1, 0., top]);
    let (from, to) = (face[0][0], face[face.len() - 1][0]);
    f.dim(Above, [from, 0., top - 0.5], [to, 0., top - 0.5]);
    let pressed: Vec<P3> = surface.iter().map(|q| [q[0], 0., q[1] - travel]).collect();
    f.ghost(&pressed);
    f.dim(
        Left,
        [left.low[0], 0., top],
        [left.low[0], 0., top - travel],
    );
    let neck = m.cut(&[frame], 1, 0.)?;
    let ledge = contour(&neck, (0, 1.), 0.05, 0.3, |p| {
        p[1] > -4. && p[1] < under - 0.3
    });
    let ledge = ledge.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
    f.dim(Right, [x1, 0., ledge], [x1, 0., under]);
    Ok(())
}

/// The hole for the lanyard from the side, and its way through the corner in a section at the height `level`.
pub fn ways(
    m: &Model,
    cord: &Cord,
    outside: &[&str],
    all: &[&str],
    printed: &[&'static str],
    level: f64,
    [x0, y1]: P2,
) -> Result<[Figure; 2]> {
    let side = [0., cord.side[0], cord.side[1]];
    let crop = Crop::Circle(LEFT.flat(side), 3.4);
    let mut f = Figure::detail(
        m,
        "lanyard",
        letter(["Detail", "상세"], 'J'),
        8.,
        LEFT,
        outside,
        crop,
    )?;
    f.dim(
        Below,
        [x0, cord.channel[1][0], side[2]],
        [x0, cord.channel[1][1], side[2]],
    );
    f.dim(
        Right,
        [x0, side[1], cord.height[0]],
        [x0, side[1], cord.height[1]],
    );
    let side_view = f;

    let crop = Crop::Box(Span::of([[x0 - 0.1, -y1 - 0.1], [x0 + 9., -y1 + 11.]]));
    let mut f = Figure::section(
        m,
        "way",
        letter(["Detail", "상세"], 'K'),
        8.,
        TOP,
        all,
        [0., 0., level],
        Some(crop),
    )?;
    f.hatched = printed.to_vec();
    f.frame = Span::of([f.at([x0, y1 - 11., 0.]), f.at([x0 + 9., y1, 0.])]);
    f.dim(
        Above,
        [cord.channel[0][0], y1 - 1.9, 0.],
        [cord.channel[0][1], y1 - 1.9, 0.],
    );
    f.dim(
        Left,
        [x0 + 1.2, cord.channel[1][0], 0.],
        [x0 + 1.2, cord.channel[1][1], 0.],
    );
    Ok([side_view, f])
}

pub struct Cord {
    /// The middle of the opening in the rear wall, x and z, and in the side, y and z.
    pub rear: P2,
    pub side: P2,
    /// From where to where it is open in the rear wall and in the side.
    pub channel: [P2; 2],
    /// From where to where it is open upwards.
    pub height: P2,
}

/// Where the hole through the corner opens: the gaps in the walls, a little inside of their faces.
pub fn lanyard(m: &Model, frame: &str, [x0, y1]: P2) -> Result<Cord> {
    let z = m.span(&["Lanyard in"])?.middle()[2].clamp(-9., -5.);
    let level = m.cut(&[frame], 2, z)?;
    // Free pieces of a line through the frame.
    let free = |loops: &[Loop], axis: usize, at: f64, low: f64, high: f64| -> Result<P2> {
        let all = crossings(loops, axis, at);
        let gap = all
            .as_chunks::<2>()
            .0
            .iter()
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| [w[0][1], w[1][0]])
            .find(|g| g[0] > low && g[1] < high);
        gap.context("no hole for the lanyard")
    };
    let rear = free(&level, 0, y1 - 1.9, x0, x0 + 8.)?;
    let side = free(&level, 1, x0 + 1.2, y1 - 8.5, y1)?;
    let height = |axis: usize, at: f64, place: f64| -> Result<P2> {
        let cut = m.cut(&[frame], axis, at)?;
        free(&cut, 1, place, -11., -3.)
    };
    let up = height(1, y1 - 1.9, (rear[0] + rear[1]) / 2.)?;
    let other = height(0, x0 + 1.2, (side[0] + side[1]) / 2.)?;
    let half = |g: P2| (g[0] + g[1]) / 2.;
    Ok(Cord {
        rear: [half(rear), half(up)],
        side: [half(side), half(other)],
        channel: [rear, side],
        height: other,
    })
}
