//! Page Turner in mm, +y toward USB. Draw the hooks and slider at +x,
//! then mirror each finished part so the slider is on the left.
use crate::cap::cap;
use cad::{bought::holder_plan, *};
use indexmap::IndexMap;
use rayon::prelude::*;
use std::{f64::consts::PI, path::PathBuf, sync::LazyLock};

pub fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("enclosure")
}
pub static BOARDS: LazyLock<IndexMap<String, Board>> = LazyLock::new(|| {
    let mut boards = IndexMap::new();
    for name in ["prod2-sm", "prod2-th"] {
        let path = here()
            .parent()
            .unwrap()
            .join("pcb")
            .join(name)
            .join(format!("{name}.kicad_pcb"));
        let pcb = Board::read(&path, PAGE_ORIGIN).unwrap_or_else(|err| panic!("{name}: {err:#}"));
        assert_eq!(
            pcb.parts["A1"].fab.first(),
            Some(&[-8.89, 8.89, -10.4775, 10.4775]),
            "{name}: expected a centred XIAO"
        );
        boards.insert(name.to_owned(), pcb);
    }
    let (sm, th) = (&boards["prod2-sm"], &boards["prod2-th"]);
    assert_eq!(sm.thickness, th.thickness, "Different board thicknesses");
    for name in ["A1", "BT1", "SW1", "SW2", "SW3"] {
        let key = matches!(name, "SW2" | "SW3");
        let (a, b) = (&sm.parts[name], &th.parts[name]);
        assert!(
            (a.x, a.y, a.turn, &a.side) == (b.x, b.y, b.turn, &b.side)
                && (!key || a.pads == b.pads),
            "{name}: prod2-sm and prod2-th disagree on placement, side or holes"
        );
        assert_eq!(
            a.side,
            if key { "F.Cu" } else { "B.Cu" },
            "{name}: wrong side for case"
        );
    }
    assert!(
        th.parts["A1"].turn == 180. && th.parts["SW1"].turn == 0.,
        "A1 and SW1 must face rear openings"
    );
    boards
});
pub fn a1() -> &'static Part {
    &BOARDS["prod2-th"].parts["A1"]
}
pub fn bt1() -> &'static Part {
    &BOARDS["prod2-th"].parts["BT1"]
}
fn power_x() -> f64 {
    -BOARDS["prod2-th"].parts["SW1"].x
}
/// Where x = 0 of the slider's own frame lies.
fn slider_x() -> f64 {
    power_x() - 11.82
}
// Outside: 44 x 42.5.
pub const HALF: f64 = 21.25; // half the depth
pub const CORNER: f64 = 7.55; // superellipse, see POWER
// Heights. The board lies with its parts toward the floor.
pub const BOARD_TOP: f64 = -2.;
pub fn board() -> f64 {
    BOARD_TOP - BOARDS["prod2-th"].thickness
}
pub const DECK: f64 = 1.95; // plate over the board that carries the keys
pub const FLOOR: f64 = -9.91; // inside of the base, and the seam
/// The caps were drawn for a case 37.5 deep.
pub const CAPS: f64 = HALF - 18.75;
const POWER: f64 = 2.8; // superellipse corners
const WALL: f64 = 1.02; // thinnest wall of the frame; the printer asks for 1.0
const UNDER: f64 = FLOOR - 1.60;
const USB_Z: [f64; 2] = [-8.845, -4.625]; // opening
const KNOB_Z: f64 = -7.04;
// Clearance at the sides and rear, extra room at the front to tip the board in.
const GAP: f64 = 0.50;
const LEAD: f64 = 2.70;
const END_GAP: f64 = 0.492;
// Rear screw in the middle, half way between the USB port and the slider.
const SCREW_X: f64 = 0.;
const SCREW_Z: f64 = -6.92;
pub const NUT_FACE: f64 = HALF - 2.20 - 1.50;
pub const NUT_SLOT: f64 = 3.56;
/// Post for the lanyard: its axis, the round at its inside and the middle of the openings.
pub const POST: [f64; 4] = [20.30, 17.40, 0.80, (USB_Z[0] + USB_Z[1]) / 2.];
pub const OPENING: [f64; 2] = [2.00, 3.20]; // width and height of the tunnel round it
pub const SLIDE: f64 = 1.2; // the base closes with this last movement to the rear
// The notches distinguish three reaches of the battery lock.
pub const TOES: [(&str, f64); 3] = [("slider-1", 2.30), ("slider-2", 1.95), ("slider-3", 1.80)];
// Clearance above the left ledges during the closing slide. Stiffer resin needs more room.
pub const HOOK_GAPS: [(&str, f64); 2] = [("base", 0.20), ("base-resin", 0.25)];
// y, and how much lower to pass the XIAO.
const HOOKS: [(f64, f64); 2] = [(-11.8, 0.), (-0.75, 0.5)];
// Hooks at the slider's side: y, half width, reach. The first stands in the round corner.
pub const LEFT: [(f64, f64, f64); 3] = [(-15.5, 1.1, 19.95), (0.4, 1.7, 20.35), (10., 1.7, 20.35)];

pub fn bar(d: f64, y: f64, end: f64) -> M {
    taper(d, y, end, d)
}
pub fn taper(d: f64, y: f64, end: f64, d2: f64) -> M {
    M::cylinder(end - y, d / 2., d2 / 2., 72, false)
        .rotate(-90., 0., 0.)
        .translate(SCREW_X, y, SCREW_Z)
}
pub fn nut(y: f64, end: f64, across: f64) -> M {
    let r = across / 3f64.sqrt();
    let corners = std::array::from_fn::<_, 6, _>(|i| {
        let a = i as f64 * PI / 3.;
        [r * a.sin(), -r * a.cos()]
    });
    along_y(&corners, y, end).translate(SCREW_X, 0., SCREW_Z)
}
fn along_x(p: &[[f64; 2]], x: f64, end: f64) -> M {
    prism(&C::from_simple_polygon(p), x, end).rotate(90., 0., 90.)
}
pub fn real(q: M) -> M {
    q.mirror([1., 0., 0.])
}
/// A quarter of a superellipse, t from 0 to 1.
pub fn corner(t: f64) -> [f64; 2] {
    let (b, a) = (t * PI / 2.).sin_cos();
    let f = (a.powf(POWER) + b.powf(POWER)).powf(-1. / POWER);
    [a * f, b * f]
}
/// Four such corners of n points as (sign, corner) of x and y.
fn corners(n: usize) -> impl Iterator<Item = [(f64, f64); 2]> {
    [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
        .into_iter()
        .flat_map(move |(sx, sy)| {
            linspace(0., 1., n).map(move |t| {
                let [a, b] = corner(t);
                let [a, b] = if sx == sy { [a, b] } else { [b, a] };
                [(sx, a), (sy, b)]
            })
        })
}
fn neck(w: f64, d: f64, r: f64) -> C {
    let v: Vec<_> = corners(24)
        .map(|[(sx, a), (sy, b)]| [sx * (w / 2. - r + r * a), sy * (d / 2. - r + r * b)])
        .collect();
    C::from_simple_polygon(&v)
}

/// Outer skin through rings of [z, inset in x, inset in y].
///
/// The walls stay flat behind the USB port and the hooks. The base bulges to meet them.
fn skin(rings: &[[f64; 3]], wall: bool) -> M {
    let mut points = vec![];
    for &[z, dx, dy] in rings {
        let (w, d, r) = (22. - dx, HALF - dy, CORNER - dx.max(dy));
        for [(sx, a), (sy, b)] in corners(19) {
            let (mut x, mut y) = (sx * (w - r + r * a), sy * (d - r + r * b));
            if !wall {
                y += sy * 0.49 * (1. - (0.52 - dy).powi(2) / 18.).max(0.);
            } else if z < -4.15 {
                y += sy * (HALF - d - 0.02).max(0.);
                if sx < 0. {
                    let lean = 0.57 * ((-z - 7.36) / (9.91 - 7.36)).max(0.).powi(2);
                    x -= (22. - w).max(0.) - lean;
                }
            }
            points.push([x, y, z]);
        }
    }
    loft(&points, rings.len())
}
/// A solid through closed rings of points, the first and the last one flat.
fn loft(points: &[[f64; 3]], rings: usize) -> M {
    let n = points.len() / rings;
    let top = (points.len() - n) as u32;
    let ends = (1..n as u32 - 1).flat_map(|i| [[0, i + 1, i], [top, top + i, top + i + 1]]);
    let faces: Vec<_> = ends.chain(sides(n, rings)).collect();
    solid(points, &faces)
}

/// Half the width and the rear end of the room for a board, and its tabs as [side, front, rear, reach].
fn recesses(board: &Board) -> (f64, f64, [[f64; 4]; 2]) {
    let lines = || board.edge.windows(2).map(|p| (p[0], p[1]));
    let upright = lines().filter(|(a, b)| a[0] == b[0]);
    let width = upright.map(|(a, _)| a[0].abs()).fold(f64::MAX, f64::min);
    // Each tab has two straight shoulders beyond the main vertical edges.
    let tab = |side: f64| {
        let shoulders = lines().filter(|(a, b)| a[1] == b[1] && -side * a[0] > width);
        let y: Vec<_> = shoulders.map(|(a, _)| a[1]).collect();
        let &[a, b] = &y[..] else {
            panic!("{}: expected one tab at each side", board.name)
        };
        let (mut a, mut b) = (a.min(b), a.max(b));
        let mut reach = board.edge.iter().map(|p| -side * p[0]).fold(0., f64::max);
        // Far below what a printer does. They keep the published prints the same byte for byte.
        if side == 1. {
            (a, b, reach) = (a - 0.000150, b + 0.000003, reach + 0.000086)
        }
        [side, a - LEAD, b + GAP, reach + GAP]
    };
    // This order too keeps the files the same.
    let sides = if board.name == "prod2-sm" {
        [-1., 1.]
    } else {
        [1., -1.]
    };
    let end = board.edge.iter().map(|p| p[1]).fold(f64::MIN, f64::max) + END_GAP;
    (width + GAP, end, sides.map(tab))
}

/// The bend of the tunnel for a lanyard, wider by `more`, as a whole ring round the post.
fn bend(more: f64) -> M {
    let ([x, y, r, z], [w, h]) = (POST, OPENING.map(|v| v + 2. * more));
    let section = rect(w, h, r + OPENING[0] / 2., z, w / 2. - 1e-4);
    M::revolve(&section, 96, 360.).translate(x, y, 0.)
}
/// Changes x for y.
fn turned(q: &M) -> M {
    q.mirror([1., -1., 0.])
}

/// Tunnel for a lanyard round the rear corner beside the slider: what the frame gains and loses.
///
/// The post, floor and roof of the tunnel belong to the frame, which alone carries the lanyard.
/// They end 0.5 before the cut corner of the board, which comes in from below.
fn lanyard(outer: &M) -> [M; 2] {
    let ([x, y, r, z], [w, h]) = (POST, OPENING);
    let mid = r + w / 2.;
    // A straight end to the rear. Its edge outside is round and follows the skin.
    let end = |skin: &M, at: f64, from: f64| {
        let mut plan = rect(w, h, at, z, w / 2. - 1e-4).to_polygons().remove(0);
        plan.reverse();
        let wider = |more: f64| {
            plan.iter().map(move |&[u, v]| {
                let middle = [at, v.clamp(z - (h - w) / 2., z + (h - w) / 2.)];
                let k = 1. + more / (u - middle[0]).hypot(v - middle[1]);
                [0, 1].map(|i| middle[i] + k * ([u, v][i] - middle[i]))
            })
        };
        let flat = |more, y| wider(more).map(move |[u, v]| [u, y, v]);
        let (r, last) = (0.7, 50f64.to_radians());
        let mut points: Vec<_> = flat(0., from).collect();
        for t in linspace(0., last, 9) {
            points.extend(wider(r * (1. - t.cos())).map(|[u, v]| {
                let y = skin.ray_cast([u, 25., v], [u, 0., v])[0].position[1];
                [u, y - r * (last.sin() - t.sin()), v]
            }));
        }
        points.extend(flat(r * (1. - last.cos()), 25.));
        loft(&points, points.len() / plan.len())
    };
    let side = turned(&end(&turned(outer), y - mid, x));
    let round = &bend(0.) ^ &block(0., x, 0., y, -20., 0.);
    let corner = &rect(10., 10., 20., 18.2, 0.) - &beside_board(0.);
    let grow = outer ^ &prism(&corner, FLOOR, BOARD_TOP);
    [grow, union(&[end(outer, x - mid, y), side, round])]
}
/// The plan up to the slanting inner edge of the tunnel, or `gap` before it.
fn beside_board(gap: f64) -> C {
    let e = 36. - gap;
    C::from_simple_polygon(&[[0., 0.], [e, 0.], [0., e]])
}
/// Wall on the base that closes the tunnel toward the slider and the electronics.
fn shield() -> M {
    let ([x, y, r, z], more) = (POST, 0.15);
    let mid = r + OPENING[0] / 2.;
    let round = C::circle(r + OPENING[0] + 1.15, 144).translate(x, y);
    let plan = &(&round ^ &beside_board(0.42)) ^ &rect(18.95, 19.70, 18.95 / 2., 19.70 / 2., 0.);
    let [w, h] = OPENING.map(|v| v + 2. * more);
    let end = |at, from| port(at, z, w, h, from, 25., w / 2. - 1e-4);
    let room = union(&[bend(more), end(x - mid, y), turned(&end(y - mid, x))]);
    // While the base slides open, the front tip passes under the solder of C1.
    let tip = block(0., 25., 0., 14.4, -5., 0.);
    &(&prism(&plan, FLOOR - 0.1, board() - 0.60) - &room) - &tip
}

fn frame(pcb: &Board) -> M {
    let mut rings = vec![
        [FLOOR, 0.40, 0.50],
        [-9.68, 0.205, 0.42],
        [-9.38, 0.065, 0.34],
        [-9.06, 0., 0.265],
        [-8.26, 0., 0.155],
        [-7.35, 0., 0.078],
        [-6.25, 0., 0.025],
        [-5.0, 0., 0.],
        [-1.41, 0., 0.],
    ];
    rings.extend(linspace(0., 1., 19).skip(1).map(|t| {
        let [a, b] = corner(t);
        [-1.41 + 0.86 * b, 0.86 * (1. - a), 0.35 * (1. - a)]
    }));
    let outer = skin(&rings, true);
    let mut body = outer.clone();

    let slot = |[side, y, end, reach]: [f64; 4]| {
        rect(
            reach - 10.,
            end - y,
            side * (reach + 10.) / 2.,
            (y + end) / 2.,
            0.,
        )
    };
    let inside = |z| offset(&outer.slice_to_cross_section(z), -WALL, 0);
    let (width, end, tabs) = recesses(pcb);
    let plain = rect(2. * width, 2. * end, 0., 0., 4.10);
    // A1 faces rearwards. Its largest Fab rectangle is the module board.
    let [a, _, _, rear] = pcb.parts["A1"].fab[0];
    let (y, reach) = (a1().y - rear - LEAD, a1().x - a + GAP);
    let mut bore = plain.clone();
    // Beside the XIAO the lower part is 0.3 narrower, which leaves the hooks more hold.
    let xiao = [[-1., y, end, reach - 0.30], [-1., 1.68, end, reach]];
    for r in tabs.into_iter().chain(xiao) {
        bore = &bore + &slot(r);
    }
    let limit = [-9.0, -8.0, -6.5, -5.0, -3.0, -2.05]
        .into_iter()
        .fold(inside(-9.905), |limit, z| &limit ^ &inside(z));
    body.cut(&prism(&(&bore ^ &(&limit + &plain)), FLOOR - 1., BOARD_TOP));
    for r in tabs {
        for z in [-8.85, -7.80] {
            body.cut(&prism(&(&slot(r) ^ &inside(z)), z, BOARD_TOP));
        }
    }
    body.cut(&prism(
        &(&slot([-1., y, end, reach]) ^ &limit),
        -6.0,
        BOARD_TOP,
    ));

    let outside = neck(40.10, 34.26 + 2. * CAPS, CORNER - 1.95);
    body.add(&prism(&outside, BOARD_TOP, BOARD_TOP + DECK));
    let hole = neck(36.90, 31.06 + 2. * CAPS, CORNER - 3.55);
    body.add(&prism(&(&outside - &hole), -0.10, 3.03));

    // Rear wall, sill below the connector and its opening.
    let within = prism(
        &rect(43., 2. * HALF - 1., 0., 0., 0.),
        FLOOR - 1.,
        BOARD_TOP,
    );
    let (usb_x, [low, high]) = (-a1().x, USB_Z);
    let usb = block(
        usb_x - 5.6,
        usb_x + 5.6,
        HALF - 3.,
        end,
        FLOOR - 1.,
        BOARD_TOP,
    );
    body.add(&(&block(-15., 16.40, HALF - 1.23, HALF - 0.95, FLOOR, BOARD_TOP) - &usb));
    let sill = block(
        usb_x - 7.2,
        usb_x + 7.2,
        HALF - 2.05,
        HALF - 1.0,
        FLOOR,
        low - 0.02,
    );
    body.add(&(&sill ^ &within));
    body.cut(&port(
        usb_x,
        (low + high) / 2.,
        10.36,
        high - low,
        HALF - 4.1,
        HALF + 1.5,
        1.72,
    ));
    // The USB port comes in tilted, past bevels on the inner edges of sill and wall.
    let bevel = |y: f64, z: f64, deep: f64, high: f64| {
        [
            [y - 1., z],
            [y - 1., z - high],
            [y, z - high],
            [y + deep, z],
        ]
    };
    body.cut(&along_x(
        &bevel(HALF - 2.05, low, 0.97, 0.66),
        usb_x - 5.18,
        usb_x + 5.18,
    ));
    let (y, z) = (HALF - 1.23, high);
    let upper = [[y - 1., z], [y + 0.4, z], [y, z + 0.4], [y - 1., z + 0.4]];
    body.cut(&along_x(&upper, usb_x - 5.18, usb_x + 5.18));
    // More room behind the rear edge of the board.
    let y = HALF - 1.24;
    let groove = [
        [y, -4.15],
        [y + 0.16, -3.99],
        [y + 0.16, BOARD_TOP],
        [y, BOARD_TOP],
    ];
    body.cut(&along_x(&groove, -14.9, 16.3));

    // Power slider.
    body.cut(&knob::opening(
        power_x() + 0.46,
        KNOB_Z,
        HALF - 3.5,
        HALF + 3.5,
    ));
    for (y, d) in HOOKS {
        let pocket = [
            [-20.95, -7.23 - d],
            [-20.63, -7.23 - d],
            [-19., -8.76 - d],
            [-19., -4.42],
            [-20.95, -4.42],
        ];
        body.cut(&along_y(&pocket, y - 2.43 - SLIDE, y + 2.43));
    }
    // Up through the channel, then to the rear over the ledge.
    for (y, w, tip) in LEFT {
        let (front, tip) = (y - w - 0.35 - SLIDE, tip + 0.4);
        body.cut(&block(
            18.0,
            tip,
            front,
            y + w + 0.35 - SLIDE,
            FLOOR - 1.,
            -4.95,
        ));
        body.cut(&block(18.0, tip, front, y + w + 0.45, -7.23, -4.95));
    }

    let boss = block(
        SCREW_X - 2.3,
        SCREW_X + 2.3,
        HALF - 2.2,
        HALF - 1.0,
        FLOOR,
        -4.25,
    );
    // Room for the round corner of the XIAO.
    let r = 1.905;
    let corner = rod(-a1().x - a - r, a1().y + rear - r, 2. * r + 0.8, FLOOR, 0.);
    body.add(&(&(&boss ^ &within) - &corner));
    body.cut(&bar(2.28, HALF - 3., HALF + 1.));
    body.cut(&taper(2.28, HALF - 0.72, HALF - 0.36, 3.00));
    body.cut(&bar(3.44, HALF - 0.36, HALF + 1.));
    for key in ["SW2", "SW3"] {
        let mut holes: Vec<_> = pcb.parts[key]
            .pads
            .iter()
            .map(|p| (p.drill.iter().copied().fold(0., f64::max), p))
            .collect();
        let order = |&(d, p): &(f64, &Pad)| (-d, -p.d, p.number.clone(), -p.x, p.y);
        holes.sort_by(|a, b| order(a).partial_cmp(&order(b)).unwrap());
        for (d, p) in holes {
            let extra = match (p.u == 0. && p.v == 0., p.number.is_empty(), p.drill.len()) {
                (true, ..) => 0.70,    // centre
                (_, false, _) => 0.80, // pin
                (_, true, 2) => 0.60,  // oval
                _ => 0.50,             // peg
            };
            body.cut(&rod(-p.x, p.y, d + extra, BOARD_TOP - 0.1, 1.));
        }
    }
    body.add(&shelves());
    let [grow, cut] = lanyard(&outer);
    body.add(&grow);
    body.cut(&cut);
    body
}

/// Inside round where a hook or a foot rib meets the floor.
fn root(x: f64, end: f64, y: f64, side: f64, radius: f64) -> M {
    let mut arc = vec![[y, FLOOR]];
    arc.extend(linspace(0., PI / 2., 13).map(|t| {
        [
            y + side * radius * (1. - t.sin()),
            FLOOR + radius * (1. - t.cos()),
        ]
    }));
    if side < 0. {
        arc.reverse()
    }
    along_x(&arc, x, end)
}

fn base(hook_gap: f64) -> M {
    // Rounded lower edge, a full wall up to the seam.
    let mut rings: Vec<_> = linspace(0., 1., 24)
        .map(|f| {
            let (s, c) = ((1. - f) * PI / 2.).sin_cos();
            let inset = 2.4 * (1. - c.powf(2. / 2.2));
            [
                FLOOR - 0.09 - 1.51 * s.powf(2. / 2.2),
                0.56 + inset,
                0.53 + inset,
            ]
        })
        .collect();
    rings.extend([[FLOOR - 0.03, 0.56, 0.53], [FLOOR, 0.60, 0.58]]);
    let mut s = skin(&rings, false);

    for (y, d) in HOOKS {
        let (y, end) = (y - 1.9, y + 1.9);
        let (top, tip, root) = if d > 0. {
            (-6.20, -20.45, -18.50)
        } else {
            (-5.30, -20.50, -15.3)
        };
        let hook = &block(-17.0, -15.30, y, end, FLOOR - 0.1, top)
            + &block(tip, -15.30, y, end, -6.95 - d, top);
        s.add(&(&hook + &block(tip, root, y, end, -6.95 - d, -5.30 - d)));
    }
    // Cut back at the rear end to find the ledge.
    for (y, w, tip) in LEFT {
        let end = (tip - 1.35).min(19.0);
        s.add(&block(17.10, end, y - w, y + w, FLOOR - 0.1, -5.30));
        // Leave the rounded front corner clear throughout the closing slide.
        let (reach, r) = if y == LEFT[0].0 {
            (18.10, 0.60)
        } else {
            (end, 0.75)
        };
        s.add(&root(17.10, reach, y - w, -1., r));
        s.add(&root(17.10, end, y + w, 1., 0.75));
        let lip = -7.23 + hook_gap;
        let side = [
            [y - w, lip],
            [y + w - 0.84, lip],
            [y + w, lip + 0.40],
            [y + w, -5.30],
            [y - w, -5.30],
        ];
        s.add(&along_x(&side, 17.10, tip));
    }

    // Post between slider and XIAO. The nut drops in from above, the screw pulls the
    // post against the boss in the rear wall. Its higher part also holds up the board.
    let y = HALF - 2.2;
    // Leave 1.04 mm cheeks and step down below the XIAO board.
    let (half, a) = (NUT_SLOT / 2., SCREW_X - 2.82);
    // The far wall catches a loose nut. The board closes the top on assembly.
    let end = NUT_FACE - 1.90;
    let rest = board() - 0.50;
    let mut post = block(a, SCREW_X + 2.82, end - 1.10, NUT_FACE, FLOOR - 0.1, -5.72);
    post.add(&block(a, SCREW_X + 2.54, NUT_FACE, y, FLOOR - 0.1, -5.72));
    post.add(&block(
        SCREW_X + 0.35,
        SCREW_X + 2.54,
        NUT_FACE,
        y,
        -5.82,
        rest,
    ));
    post.cut(&block(
        SCREW_X - half,
        SCREW_X + half,
        end,
        NUT_FACE,
        SCREW_Z,
        -5.,
    ));
    post.cut(&bar(2.12, 14., HALF));
    // Both walls are open above the screw, where they would be thin.
    for (x, from, to) in [(1.06, 14., end), (0.35, NUT_FACE, y)] {
        post.cut(&block(SCREW_X - 1.06, SCREW_X + x, from, to, SCREW_Z, -5.));
    }
    post.cut(&nut(end, NUT_FACE, NUT_SLOT));
    s.add(&post);

    // Grooves for the feet.
    for x in [-16.13, 16.13] {
        s.add(&prism(&rect(3.20, 27.40, x, 0., 0.6), FLOOR - 0.16, -8.87));
        for side in [-1., 1.] {
            s.add(&root(x - 1.0, x + 1.0, side * 13.70, side, 0.95));
        }
        s.cut(&prism(
            &rect(1.90, 25.40, x, 0., 0.35),
            UNDER - 0.2,
            UNDER + 1.08,
        ));
    }

    // Battery lock: this hook stands over the slider's toe until the power is off.
    let (y, end, tip, low, high) = (HALF - 6.35, HALF - 3.80, 8.82, -6.9, -5.40);
    let mut lock =
        &block(2.92, 5.42, y, end, FLOOR - 0.1, high) + &block(2.92, tip, y, end, low, high);
    // Both corners of its tip are cut back 0.5.
    let (a, b) = (high + 1e-3, low - 1e-3);
    let upper = [
        [tip, a - 0.5],
        [tip + 0.2, a - 0.7],
        [tip + 0.2, a],
        [tip - 0.5, a],
    ];
    let lower = [
        [tip - 0.5, b],
        [tip + 0.2, b],
        [tip + 0.2, b + 0.7],
        [tip, b + 0.5],
    ];
    lock.cut(&union(
        &[upper, lower].map(|c| along_y(&c, y - 1., HALF - 3.)),
    ));
    let (low, high) = (FLOOR - 0.02, FLOOR + 0.6);
    let feet = &along_y(&[[5.40, low], [6.02, low], [5.40, high]], y, end)
        + &along_y(&[[2.32, low], [2.94, low], [2.94, high]], y, end);
    s.add(&(&lock + &feet).translate(slider_x() + 5.8, 0., 0.));

    let holder = real(bt1().place(prism(&offset(&holder_plan(), 0.4, 0), -9.23, 0.)));
    for y in [0., SLIDE] {
        s.cut(&holder.translate(0., y, 0.));
    }
    // The third board support passes between the two SW2 joints during the slide.
    for (x, y) in [
        (0., 1.0),
        (-6., -16.75),
        (13.9, 2.8),
        (-16., -4.25),
        (16., 15.75),
    ] {
        s.add(&block(
            x - 0.8,
            x + 0.8,
            y - 0.8,
            y + 0.8,
            FLOOR - 0.1,
            rest,
        ));
    }
    s.add(&shield());
    s
}

/// The slider in its own frame: middle of its two prongs, half the room between them for the lever of the
/// switch, and half their width over both.
const PRONGS: [f64; 3] = [11.07, 0.85, 2.25];
/// Two brackets that carry the slider while the frame is upside down: their face and their tip. The slider is
/// drawn as it lies there, its knob so much lower than the middle of the opening.
const SHELF: f64 = -5.50;
const SHELF_TIP: f64 = 18.70;
const LIES: f64 = 0.11;

/// Two brackets at the rear wall carry the slider until the board holds it. The one at the prongs also stops it
/// near ON, where the lever finds its way between them. 45 degrees on the side of the board need no support.
fn shelves() -> M {
    let (wall, tip) = (HALF - 1., SHELF + 0.48);
    let rise = wall - SHELF_TIP;
    let side = [
        [SHELF_TIP, SHELF],
        [wall, SHELF],
        [wall, tip + rise],
        [SHELF_TIP, tip],
    ];
    let prong = slider_x() + PRONGS[0] - PRONGS[2];
    &along_x(&side, prong - 2.4, prong - 0.3) + &along_x(&side, 13.6, 15.4)
}

/// Shutter, knob, prongs for the switch lever, and the toe of the battery lock.
fn slider(toe: f64, n: usize) -> M {
    let h = HALF;
    let y = h - 1.56;
    let cut = 1.40 / 1.49;
    let profile = [
        [6.60, h - 3.36],
        [9.25, h - 3.36],
        [10.28, h - 2.96],
        [14.30, h - 2.96],
        [16.30 - 0.70 * cut, h - 2.96 - cut],
        [16.30, h - 2.96],
        [14.30, y],
        [9.17, y],
        [9.17, h - 2.30],
        [6.60, h - 2.30],
    ];
    let mut q = prism(&C::from_simple_polygon(&profile), -9.38, SHELF + 0.10);
    let bevel = |y: f64, z: f64, [deep, high]: [f64; 2]| {
        [
            [y - 1., z - high],
            [y, z - high],
            [y + deep, z],
            [y + deep, z + 2.],
            [y - 1., z + 2.],
        ]
    };
    q.cut(&along_x(
        &bevel(h - 3.36, SHELF + 0.10, [0.5, 0.45]),
        6.,
        17.,
    ));
    // The board comes in under the prongs, and their funnel takes the lever from 0.6 beside its place.
    let ([mid, room, wide], front) = (PRONGS, h - 3.42);
    let prongs = [
        [front, -6.62],
        [y, -6.62],
        [y, -4.],
        [front + 0.87, -4.],
        [front, -4.4],
    ];
    q.add(&along_x(&prongs, mid - wide, mid + wide));
    let roof = SHELF + 0.10;
    q.cut(&along_x(
        &bevel(front, roof, [0.9, 0.5]),
        mid - room,
        mid + room,
    ));
    q.cut(&block(mid - room, mid + room, front - 1., h, roof, -3.));
    let funnel = [
        [mid - room - 0.45, front - 0.01],
        [mid + room + 0.45, front - 0.01],
        [mid + room, front + 0.35],
        [mid - room, front + 0.35],
    ];
    q.cut(&prism(&C::from_simple_polygon(&funnel), roof - 0.5, -3.));
    q = &q + &block(8.82 - toe, 8.97, h - 5.95, h - 2.30, -9.30, -7.40).translate(5.8, 0., 0.);
    for x in &[8.0, 9.8, 11.6][..n] {
        let notch = [
            [x - 0.4, -9.39],
            [x + 0.4, -9.39],
            [x + 0.2, -8.88],
            [x - 0.2, -8.88],
        ];
        q = &q - &along_y(&notch, h - 4., h);
    }
    let q = &q.translate(slider_x(), 0., 0.) + &knob::knob(power_x() - 0.25, KNOB_Z, y, h + 1.22);
    q.translate(0., 0., -LIES)
}
/// Every printed part by its STL name, as on the finished keyboard.
pub fn parts() -> Parts {
    let mut jobs: Vec<(String, Box<dyn Fn() -> M + Send + Sync>)> = vec![];
    for (name, pcb) in BOARDS.iter() {
        jobs.push((format!("{name}-frame"), Box::new(|| frame(pcb))));
    }
    for (name, gap) in HOOK_GAPS {
        jobs.push((name.into(), Box::new(move || base(gap))));
    }
    for (i, (name, toe)) in TOES.into_iter().enumerate() {
        jobs.push((name.into(), Box::new(move || slider(toe, i + 1))));
    }
    for (kind, slot) in [("", 1.22), ("-tight", 1.12), ("-wide", 1.32)] {
        for (side, key, turn) in [("left", "SW2", 0.), ("right", "SW3", 180.)] {
            let key = &BOARDS["prod2-th"].parts[key];
            let draw = move || cap(key, slot).rotate(0., 0., turn);
            jobs.push((format!("cap-{side}{kind}"), Box::new(draw)));
        }
    }
    let draw = |(name, draw): (String, Box<dyn Fn() -> M + Send + Sync>)| (name, real(draw()));
    let drawn: Vec<_> = jobs.into_par_iter().map(draw).collect();
    drawn.into_iter().collect()
}
