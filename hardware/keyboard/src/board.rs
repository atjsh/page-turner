//! The shared board with its parts, the power switch and its slider, and what holds the board in a case.
//! `shift` is the place of the board in the floor frame, x and y. Results are in the key frame; the helpers
//! for single parts stay in the frame of the board. `fit` adds the parts for the USB outlet.
use crate::*;
use glam::{DVec3, dvec3};
use std::{path::Path, sync::LazyLock};

pub const BOARD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/pcb/board/board.kicad_pcb");
/// Height of the lower face of the board in the floor frame.
pub const BOTTOM: f64 = 1.60;
/// Rear end of the slider's knob in the frame of the board, 0.80 outside the wall of the Split Keyboard.
const KNOB: f64 = 95.557;

pub static PCB: LazyLock<Board> = LazyLock::new(|| {
    Board::read(Path::new(BOARD), SPLIT_ORIGIN).unwrap_or_else(|err| panic!("{BOARD}: {err:#}"))
});

/// Where the board ends, in its own frame.
pub struct Edges {
    pub front: f64,
    pub rear: f64,
    /// Left and right edge of the arm with the power switch.
    pub arm: [f64; 2],
    /// Rear edge of the arm, behind the lever.
    pub arm_rear: f64,
}

pub static EDGES: LazyLock<Edges> = LazyLock::new(|| {
    let edge = &PCB.edge;
    let max = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::MIN, f64::max);
    let min = |v: &mut dyn Iterator<Item = f64>| v.fold(f64::MAX, f64::min);
    let end = max(&mut edge.iter().map(|p| p[0]));
    let left = min(&mut edge.iter().map(|p| p[0]));
    let arm_rear = max(&mut edge.iter().filter(|p| p[0] == left).map(|p| p[1]));
    let right = max(&mut edge.iter().filter(|p| p[1] == arm_rear).map(|p| p[0]));
    Edges {
        front: min(&mut edge.iter().filter(|p| p[0] == end).map(|p| p[1])),
        rear: max(&mut edge.iter().map(|p| p[1])),
        arm: [left, right],
        arm_rear,
    }
});

/// Height of the upper face of the board in the floor frame.
pub fn top() -> f64 {
    BOTTOM + PCB.thickness
}

/// The stripped 1.5 mm end stays inside the plated hole. Solder goes on the front.
pub fn wire_joint(p: &Pad) -> M {
    M::cylinder(0.30, p.w / 2. - 0.08, 0.45, 32, false).translate(p.x, p.y, top())
}

/// Is this pad of the board soldered?
pub fn used(reference: &str, p: &Pad, fit: bool) -> bool {
    if reference == "J4" {
        return !fit || matches!(p.number.as_str(), "3" | "4");
    }
    reference == "J3" || fit || PCB.parts[reference].props["Fit"] == "Both"
}

/// Q1, C1 or C2 with their bent leads, which go `deep` into the board: body and leads. The body of Q1 lies flat
/// down, C1 reaches over the edge.
pub fn power_part(reference: &str, deep: f64) -> [M; 2] {
    let f = &PCB.parts[reference];
    let [x, end, y, rear] = f.fab[0];
    let middle = (y + rear) / 2.;
    let (body, targets, z) = match reference {
        "Q1" => {
            let z = top() + 1.30;
            let turn = [0., -1., 0., 0., 0., 1., -1., 0., 0., end, middle, z];
            let targets = [1., 0., -1.].map(|i| dvec3(end - 0.1, middle + 1.27 * i, z));
            (leaded::to92().transform(&turn), targets.to_vec(), z)
        }
        "C2" => {
            let z = top() + 1.60;
            let body = leaded::pillow().translate((x + end) / 2., middle, z);
            let targets = f.pads.iter().map(|p| dvec3(x + 0.85, p.v, z));
            (body, targets.collect(), z)
        }
        _ => {
            assert_eq!(reference, "C1");
            let z = 4.08;
            let base = dvec3(x, middle, z - (rear - y) / 2.);
            let body = leaded::can(base, DVec3::X, rear - y, end - x);
            let targets = f.pads.iter().map(|p| dvec3(x + 0.1, p.v, z));
            (body, targets.collect(), z)
        }
    };
    assert_eq!(f.pads.len(), targets.len(), "{reference}");
    let leads: Vec<_> = f
        .pads
        .iter()
        .zip(targets)
        .map(|(p, to)| {
            leaded::wire(
                &[dvec3(p.u, p.v, top() - deep), dvec3(p.u, p.v, z), to],
                0.5,
            )
        })
        .collect();
    [body, union(&leads)].map(|q| f.place(q))
}

/// The board, the bodies of its fitted parts by reference, and their solder and leads. The power switch is
/// `power_switch`.
pub fn carrier(case: &Case, fit: bool, shift: [f64; 2]) -> (M, Parts, M) {
    let top = top();
    let mut bodies = Parts::new();
    let mut tails = vec![];
    for (name, f) in &PCB.parts {
        assert_eq!(f.side, "F.Cu", "{name}");
        if name == "SW1" || !f.pads.iter().any(|p| used(name, p, fit)) {
            continue;
        }
        let wired = name.starts_with('J');
        for p in &f.pads {
            assert!(p.drill.len() == 1 && p.w == p.d, "{name}");
            if !wired {
                let tail = M::cylinder(0.30, p.w / 2., p.w / 2., 12, false);
                tails.push(tail.translate(p.x, p.y, BOTTOM - 0.30));
            } else if used(name, p, fit) {
                tails.push(wire_joint(p));
            }
        }
        if wired {
            continue;
        }
        if matches!(name.as_str(), "Q1" | "C1" | "C2") {
            let [body, legs] = power_part(name, PCB.thickness);
            bodies.insert(name.clone(), body);
            tails.push(legs);
            continue;
        }
        assert_eq!(f.fab.len(), 1, "{name}");
        let [x0, x1, y0, y1] = f.fab[0];
        let height: f64 = f.props["Height"].parse().expect("part height");
        bodies.insert(
            name.clone(),
            f.place(block(x0, x1, y0, y1, top, top + height)),
        );
        if name == "F1" {
            let [a, b] = [&f.pads[0], &f.pads[1]];
            let lead = block(a.u - 0.4, x0, a.v - 0.4, b.v + 0.4, top, top + 2.30);
            tails.push(f.place(lead));
        } else if name.starts_with(['D', 'R']) {
            for p in &f.pads {
                let edge = if (x0 - p.u).abs() <= (x1 - p.u).abs() {
                    x0
                } else {
                    x1
                };
                let z = top + height / 2.;
                let way = [
                    dvec3(p.u, p.v, top),
                    dvec3(p.u, p.v, z),
                    dvec3(edge, p.v, z),
                ];
                tails.push(f.place(leaded::wire(&way, 0.55)));
            }
        }
    }
    assert_eq!(bodies.len(), if fit { 12 } else { 6 });
    let place = |q: &M| case.frame.from_floor(&q.translate(shift[0], shift[1], 0.));
    let bodies = bodies.into_iter().map(|(n, q)| (n, place(&q))).collect();
    (
        place(&PCB.drilled(BOTTOM, 12)),
        bodies,
        place(&union(&tails)),
    )
}

/// The switch in the floor frame.
fn switch_floor([x, y]: [f64; 2]) -> [M; 2] {
    let (top, f) = (top(), &PCB.parts["SW1"]);
    let mut body = &block(-3.35, 3.35, -1.63, 0.97, top, top + 1.40)
        + &block(-3.85, 3.85, -1.63, 0.97, top, top + 0.20);
    let pegs = [-1.5, 1.5]
        .map(|u| M::cylinder(0.50, 0.40, 0.40, 0, false).translate(u, -0.33, top - 0.50));
    body.add(&union(&pegs));
    let lands: Vec<_> = f
        .pads
        .iter()
        .filter(|p| p.drill.is_empty())
        .map(|p| {
            let (w, d) = (p.w / 2., p.d / 2.);
            block(p.u - w, p.u + w, p.v - d, p.v + d, top, top + 0.40)
        })
        .collect();
    body.add(&union(&lands));
    let lever = block(0.10, 1.40, -3.13, -1.63, top + 0.10, top + 1.20);
    [body, lever].map(|q| f.place(q).translate(x, y, 0.))
}

/// Alps SSSS811101 on its lands, lever at ON, with the solder: body and lever. Its pegs stand in the holes of
/// the board.
pub fn power_switch(case: &Case, shift: [f64; 2]) -> [M; 2] {
    switch_floor(shift).map(|q| case.frame.from_floor(&q))
}

/// Middle, front and lower face of the slider at ON, in the frame of the board.
fn slider_at() -> [f64; 3] {
    [PCB.parts["SW1"].x - 0.75, EDGES.arm_rear + 0.35, 1.35]
}

/// The slider slides between the arm and the wall and closes the opening in both positions. Two prongs above
/// the board and its solder receive the lever. Their slopes let the board pass.
pub fn slider(case: &Case, shift: [f64; 2]) -> M {
    let [x, y, z] = slider_at();
    let q = slider_print().translate(x + shift[0], y + shift[1], z);
    case.frame.from_floor(&q)
}

/// The slider as it is printed for every case.
pub fn slider_print() -> M {
    let (top, arm_rear) = (top(), EDGES.arm_rear);
    let [u, front, bottom] = slider_at();
    let [_, lever] = switch_floor([0.; 2]);
    let tip = lever.bounding_box().expect("lever").max()[1];
    let mut q = block(u - 5.20, u + 5.20, front, tip + 1.42, bottom, top + 3.75);
    // Room for the socket of the key above when a deck comes out short.
    q.cut(&block(
        u - 6.,
        u - 4.60,
        front - 1.,
        tip + 2.,
        top + 2.80,
        top + 4.,
    ));
    let slope = [[0., 0.40], [0.42, 0.85], [0.42, 1.30], [0., 1.75]];
    let prongs: Vec<_> = [u - 2.10, u + 2.10]
        .iter()
        .flat_map(|&x| slope.map(|[y, z]| [x, front - y, top + z]))
        .collect();
    q.add(&M::hull_pts(&prongs));
    q.cut(&block(
        u - 0.98,
        u + 0.98,
        arm_rear - 1.,
        tip + 0.42,
        top - 0.25,
        top + 4.,
    ));
    q.add(&block(u - 2.90, u + 2.90, tip + 0.42, KNOB, 3.37, 5.23));
    q.translate(-u, -front, -bottom)
}

/// The opening for the knob in the rear wall, to cut, and the guards above and below it, which take knocks in
/// a bag, to add.
pub fn knob_opening(case: &Case, shift: [f64; 2]) -> [M; 2] {
    let (x, f) = (PCB.parts["SW1"].x + shift[0], case.frame.rear());
    let cut = case.frame.axis(x, 8.90, 3.20, -3.0, 2., 0.60);
    let guards = [1.62, 5.93].map(|h| block(x - 5.50, x + 5.50, f - 0.70, f + 1.15, h, h + 1.1));
    [cut, case.frame.from_floor(&union(&guards))]
}

/// Cheeks on the floor beside the arm of the board, `length` in y. The arm bears against them before the board
/// hits its end stops.
pub fn cheeks(case: &Case, shift: [f64; 2], length: f64) -> M {
    let [left, right] = EDGES.arm;
    let rear = EDGES.arm_rear + shift[1];
    let (y, end) = (rear - 8.1, rear - (8.1 - length));
    let mut parts = vec![];
    for (s, edge) in [(-1., left + shift[0]), (1., right + shift[0])] {
        let span = |a: f64, b: f64| (a.min(b), a.max(b));
        let (a, b) = span(edge + 0.35 * s, edge + 1.50 * s);
        parts.push(block(a, b, y, end, 0.5, top() + 0.35));
        let (a, b) = span(edge - 1.50 * s, edge + 1.50 * s);
        parts.push(block(a, b, y, end, 0.5, BOTTOM));
    }
    case.frame.from_floor(&union(&parts))
}

/// Lands below the board and edge stops on all four sides. The back goes in first.
pub fn seat(case: &Case, fit: bool, shift: [f64; 2]) -> M {
    let mut lands: Vec<_> = [45.1, 69.8, 83.4]
        .map(|x| block(x - 1.35, x + 1.35, 69.3, 77., 0.8, BOTTOM))
        .into();
    lands.push(block(52., 55., 85., 90., 0.8, BOTTOM));
    if !fit {
        lands.push(block(102., 105., 85., 90., 0.8, BOTTOM));
    }
    lands.extend([38.75, 107.95].map(|x| block(x, x + 1.30, 86., 89., 0.50, 2.85)));
    lands.extend([60., 81.].map(|x| block(x, x + 3., 67.05, 68.35, 0.50, 2.50)));
    let rear = EDGES.rear + 0.35;
    lands.extend([51., 103.].map(|x| block(x, x + 3., rear, 94.28, 0.50, 2.85)));
    case.frame
        .from_floor(&union(&lands).translate(shift[0], shift[1], 0.))
}

/// Posts in the plate that stop 0.35 above the board and reach its bare laminate between the parts.
pub fn stops(case: &Case, fit: bool, shift: [f64; 2]) -> M {
    let mut tips = vec![[79.59, 72.45, 1.84, 1.50]];
    if fit {
        tips.extend([[37., 70.72, 2., 1.40], [59.80, 88., 2., 1.40]]);
    } else {
        tips.extend([
            [54.70, 73.25, 1.26, 1.54],
            [50.20, 83.70, 2., 1.40],
            [106.20, 86.50, 2., 1.40],
        ]);
    }
    let posts: Vec<_> = tips
        .iter()
        .map(|&[x, y, w, h]| {
            let (x, y) = (x + shift[0], y + shift[1]);
            let (w, h) = (w / 2., h / 2.);
            block(x - w, x + w, y - h, y + h, top() + 0.35, 10.70)
        })
        .collect();
    let posts = case.frame.from_floor(&union(&posts));
    posts.trim_by_plane([0., 0., -1.], 0.42)
}
