//! The key board of a half as far as the case needs it: outline, openings and the room of the parts underneath.
//! Rectangles are x from, x to, y from, y to.
use crate::{board::electronics, case::along, places::*};
use cad::{C, M, block, prism, rr, stabiliser::BEHIND, union};
use keyboard::{keys::Key, rot, seats};

pub type Rect = [f64; 4];

/// Hole of the peg and of the pins of a switch.
pub const PEG: f64 = 5.10;
pub const PIN: f64 = 3.00;
pub const PINS: [P; 2] = [[-3.75, 5.0], [-5.95, 0.0]];
/// Lower side of the board.
pub const LOW: f64 = -THICK;
/// Height of a socket with its tabs and of a diode.
pub const SOCKET: f64 = 1.85;
pub const DIODE: f64 = 1.35;
/// A part under the board and its height.
pub struct Body {
    pub at: Rect,
    pub high: f64,
}

/// Body of a socket in two halves and its two pads, as the maker draws them.
pub fn socket(key: &Key) -> [Rect; 4] {
    let [x, y] = key.stem;
    let mut rects = seats::rects(key.turn);
    // KH-PS-1702-35: centres are 2.20 apart, the switch blades 2.10.
    for (i, [a, b, c, d]) in rects.iter_mut().enumerate() {
        let [u, v] = rot([if i % 2 == 0 { -0.05 } else { 0.05 }, 0.], key.turn);
        *a += x + u;
        *b += x + u;
        *c += y + v;
        *d += y + v;
    }
    rects
}
/// Openings under the two ends of a stabiliser: for the slider, and for the bearing of the wire. What is left of
/// the board carries the flange of the housing.
pub fn stand(key: &Key) -> Vec<Rect> {
    let Some(at) = key.stabiliser else {
        return vec![];
    };
    let (y, c) = (key.stem[1], BEHIND + 0.45);
    let flip = |a: f64, b: f64| {
        if key.wire_rear() {
            [y + a, y + b]
        } else {
            [y - b, y - a]
        }
    };
    let ([a, b], [d, e]) = (flip(c - 2.70, c + 3.60), flip(c + 2.70, c + 9.35));
    at.into_iter()
        .flat_map(|x| [[x - 2.60, x + 2.60, a, b], [x - 1.95, x + 1.95, d, e]])
        .collect()
}

/// Outlines of these openings, larger by `grow` on all sides.
pub fn cuts(r: usize, grow: f64) -> Vec<Vec<P>> {
    let all: Vec<Rect> = real(r).flat_map(stand).collect();
    let one = |&[a, b, c, d]: &Rect| {
        C::from_simple_polygon(&rr(a - grow, b + grow, c - grow, d + grow, [0.5; 4]))
    };
    all.chunks(2)
        .flat_map(|two| (&one(&two[0]) + &one(&two[1])).to_polygons())
        .collect()
}

/// Outline, anticlockwise from the right rear corner.
pub fn edge(r: usize) -> Vec<P> {
    let w = case(r).width;
    let (l, e) = (SIDE, w - SIDE);
    let mut p = vec![];
    // Along the rear from the right to the left: notches and ears.
    let mut rear: Vec<[f64; 3]> = vec![[USB[r], EAR_HALF, EAR[r]]];
    rear.extend(HOOKS[r].iter().map(|&x| [x, NOTCH, NOTCH_Y]));
    // The nose of the round jack and the lip behind its shoulder rise into the board.
    if r != SOLID {
        rear.push([LINK[r], 2.30, RIM - 2.80 - 0.25]);
    }
    rear.sort_by(|a, b| b[0].total_cmp(&a[0]));
    p.push([e - 0.75, REAR]);
    for [x, h, y] in rear {
        if x + h >= e - 1.0 {
            // The notch takes the corner.
            p = vec![[e, y], [x - h, y], [x - h, REAR]];
            continue;
        }
        p.extend([[x + h, REAR], [x + h, y], [x - h, y], [x - h, REAR]]);
    }
    p.extend([[l + 0.75, REAR], [l, REAR - 0.75]]);
    p.extend([[l, FRONT + 1.0], [l + 1.0, FRONT]]);
    p.extend([[e - 1.0, FRONT], [e, FRONT + 1.0]]);
    if p[0][0] < e {
        p.push([e, REAR - 0.75]);
    }
    p
}

/// Round holes without copper: x, y, diameter.
pub fn holes(r: usize) -> Vec<[f64; 3]> {
    let mut out = vec![];
    for k in real(r) {
        let [x, y] = k.stem;
        out.push([x, y, PEG]);
        for pin in PINS {
            let [a, b] = rot(pin, k.turn);
            out.push([x + a, y + b, PIN]);
        }
    }
    out.extend(SCREWS[r].iter().map(|&[x, y, _]| [x, y, SCREW_HOLE]));
    out.extend(TOOLING[r].iter().map(|&[x, y]| [x, y, TOOL_HOLE]));
    out
}

/// Middle and turn of the diode of a key. The ring points to the row.
pub fn diode(r: usize, key: &Key) -> [f64; 3] {
    let ([x, y], t) = (key.stem, key.turn);
    let place = |p: P, turn: f64| {
        let [a, b] = rot(p, t);
        [x + a, y + b, turn]
    };
    if r == SOLID && key.id == "R01" {
        return [149., 85.3, 90.];
    }
    if r == 0 && key.id == "L06" {
        // Beside the round jack.
        let [a, b, turn] = place([4.3, 0.], 0.);
        return [a - 1.2, b, turn];
    }
    // Beside the free side of the peg.
    place([4.3, 0.], if t % 180 == 0 { 90. } else { 0. })
}

/// Bodies under the board, the places kept for electronics among them.
pub fn bodies(r: usize) -> Vec<Body> {
    let mut out = vec![];
    let mut add = |at, high| out.push(Body { at, high });
    for k in real(r) {
        for (i, at) in socket(k).into_iter().enumerate() {
            add(at, if i < 2 { 1.80 } else { SOCKET });
        }
        let [x, y, turn] = diode(r, k);
        let (a, b) = if turn == 0. { (2.1, 0.9) } else { (0.9, 2.1) };
        add([x - a, x + a, y - b, y + b], DIODE);
    }
    for p in electronics(r).iter().filter(|p| !p.id.starts_with('J')) {
        let ([x, y], [w, d, high]) = (p.at, p.body);
        // Body and pads.
        let pads = p
            .pads
            .iter()
            .map(|q| [0, 1].map(|i| q.at[i].abs() + q.size[i] / 2.));
        let [a, b] = pads.fold([w / 2., d / 2.], |m, q| [m[0].max(q[0]), m[1].max(q[1])]);
        add([x - a, x + a, y - b, y + b], high + 0.10);
    }
    let x = USB[r];
    add(
        [
            x - 5.35,
            x + 5.35,
            MOUTH[r] - if r == SOLID { 8.5 } else { 9.0 },
            EAR[r] - 0.3,
        ],
        1.0,
    );
    // Pads and solder of the round jack. Its body is added with its true shape.
    if r == SOLID {
        return out;
    }
    let x = LINK[r];
    for [a, b] in [[13.85, 12.35], [8.25, 3.25]] {
        add([x - 4.65, x + 4.65, RIM - a, RIM - b], 0.9);
    }
    out
}

/// Whether the underside is bare on this disc, with the board over all of it.
fn bare(edge: &[P], keep: &[Rect], holes: &[[f64; 3]], [x, y]: P) -> bool {
    let radius = POST;
    let far = |[a, b, c, d]: Rect| {
        let (u, v) = ((a - x).max(x - b).max(0.), (c - y).max(y - d).max(0.));
        u.hypot(v)
    };
    let clear = |q: Rect| far(q) > radius + 0.45;
    let round = |&[a, b, d]: &[f64; 3]| (a - x).hypot(b - y) > radius + d / 2. + 0.45;
    let inside = (0..16).all(|i| {
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 16.).sin_cos();
        within(edge, [x + (radius + 0.5) * c, y + (radius + 0.5) * s])
    });
    inside && keep.iter().copied().all(clear) && holes.iter().all(round)
}
fn within(edge: &[P], [x, y]: P) -> bool {
    let sides = (0..edge.len()).map(|i| (edge[i], edge[(i + 1) % edge.len()]));
    let crossed = sides.filter(|(a, b)| {
        (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    });
    crossed.count() % 2 == 1
}

/// Places of the posts that carry the board: again and again the bare spot farthest from all supports, until none is
/// farther than `SPAN`.
pub fn posts(r: usize) -> Vec<P> {
    const SPAN: f64 = 11.5;
    let edge = edge(r);
    // No post where the tail of the round jack comes down.
    let way = (r != SOLID).then(|| [LINK[r] - 3.6, LINK[r] + 3.2, TAIL - 4.3, RIM]);
    let stands = real(r).flat_map(stand).chain(way);
    let parts = bodies(r).into_iter().map(|b| b.at);
    let mut keep: Vec<_> = stands.chain(parts).collect();
    if r == SOLID {
        for k in real(r) {
            if let Some(ends) = k.stabiliser {
                for x in ends {
                    let y = k.stem[1];
                    keep.push([x - 2.05, x + 2.05, y - 3.2, y + 3.2]);
                }
            }
        }
    }
    let holes = holes(r);
    let mut spots = vec![];
    let n =
        |from: f64, to: f64| (0..=((to - from) / 0.5) as usize).map(move |i| from + 0.5 * i as f64);
    for x in n(4., case(r).width - 4.) {
        for y in n(4., 91.5) {
            if r == SOLID
                && y > 84.
                && ((x - USB[r]).abs() < 7. || HOOKS[r].iter().any(|t| (x - t).abs() < 4.))
            {
                continue;
            }
            if bare(&edge, &keep, &holes, [x, y]) {
                spots.push([x, y]);
            }
        }
    }
    let far = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    let mut near: Vec<f64> = spots
        .iter()
        .map(|&s| {
            let all = SCREWS[r].iter().map(|&[x, y, _]| far(s, [x, y]));
            all.fold(99., f64::min)
        })
        .collect();
    let mut out = vec![];
    while let Some(i) = (0..spots.len()).max_by(|&a, &b| near[a].total_cmp(&near[b])) {
        if near[i] < SPAN {
            break;
        }
        let s = spots[i];
        out.push(s);
        for (d, &q) in near.iter_mut().zip(&spots) {
            *d = d.min(far(s, q));
        }
    }
    out
}
/// Radius of a post.
pub const POST: f64 = 1.25;

/// The board.
pub fn board(r: usize) -> M {
    let mut plan = C::from_simple_polygon(&edge(r));
    for [x, y, d] in holes(r) {
        plan = &plan - &C::circle(d / 2., 48).translate(x, y);
    }
    for cut in cuts(r, 0.) {
        plan = &plan - &C::from_simple_polygon(&cut);
    }
    prism(&plan, LOW, 0.)
}
/// Shell of a port.
pub fn shell(r: usize) -> M {
    cad::port(USB[r], PORT_Z, 8.94, 3.26, MOUTH[r] - 7.35, MOUTH[r], 1.30)
}
/// Round jack: its body and its nose.
pub fn link(r: usize) -> M {
    let (x, [a, b]) = (LINK[r], LINK_SIDES);
    let body = block(x + a, x + b, TAIL, SHOULDER, LOW - LINK_HIGH, LOW);
    &(&body + &along(x, LINK_Z, [2.5; 2], SHOULDER - 0.90, RIM))
        - &along(x, LINK_Z, [1.8; 2], TAIL + 1., RIM + 1.)
}
/// Everything that stands under it, as boxes.
pub fn parts(r: usize) -> M {
    let solid = |b: &Body| block(b.at[0], b.at[1], b.at[2], b.at[3], LOW - b.high, LOW);
    let mut all: Vec<M> = bodies(r).iter().map(solid).collect();
    all.push(shell(r));
    if r != SOLID {
        all.push(link(r));
    }
    union(&all)
}
