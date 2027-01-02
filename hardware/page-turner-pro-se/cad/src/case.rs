//! Page Turner Pro SE in mm: the outside of Page Turner Air, two MX switches inside, +y to the USB port in the middle of the
//! rear wall. All parts stand on the board, between and around the switches. Below are only the two sockets.
//! The base closes the frame from below with two tongues in front and two screws.
use crate::{
    parts,
    se::{P, Part},
};
use cad::*;
use keyboard::fasteners::{ACROSS, HEAD, nut, screw};
use keyboard_pro::{board::foot, caps::SLOTS, mx};
use page_turner_air_cad::{
    cap::outside,
    case::{
        CAPS, CORNER, FLOOR, HALF, OPENING, POST, UNDER, base_skin, corners, frame_skin, lanyard,
        neck, real,
    },
};
use std::path::PathBuf;

pub fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("enclosure")
}
pub const MOUTH: f64 = HALF; // of the port, in the rear wall
/// The rear wall is hollow by this much in the middle, over its whole width. So a plug seats before its grip touches.
pub const SAG: f64 = 0.26;
/// The two switches stand this far beside the middle.
pub const KEY: f64 = 10.3;
// Heights, in the frame of the Pro keyboards: the plate ends at 2.20.
pub const TOP: f64 = mx::BOARD;
pub const LOW: f64 = TOP - mx::THICK; // lower side of the board
/// Middle of the port.
pub const PORT_Z: f64 = TOP + 1.63;
/// Lower side of the base: 0.81 under the sockets, which hang 1.85 below the board and keep 0.14.
pub const BOTTOM: f64 = LOW - 1.85 - 0.95;
/// So much higher than in the frame of Page Turner Air.
pub const LIFT: f64 = BOTTOM - UNDER;
/// Where frame and base meet.
pub const SEAM: f64 = FLOOR + LIFT;
/// The base stands on four runners as high as the feet of Page Turner Air. Behind they pass the screws.
pub const DESK: f64 = BOTTOM - 0.42;
const RUNNERS: [[f64; 3]; 2] = [[16.13, -17.5, 11.4], [12.3, 9.5, 17.6]]; // x, y to y
/// An MX switch goes down 4.0. The neck stops the cap before its skirt reaches the shoulder.
pub const TRAVEL: f64 = 3.50;
/// Ceiling of the cap over the neck, in the frame of Page Turner Air.
const CEILING: f64 = 6.67;
const WALL: f64 = 2.35;
/// Two screws in the rear corners, before the tunnel for a lanyard.
pub const SCREWS: [[f64; 2]; 2] = [[-15.9, 14.1], [15.9, 14.1]];
pub const BEARING: f64 = BOTTOM + 0.10 + HEAD;
const JOINT: f64 = BEARING + 1.0; // base against post
pub const NUT: f64 = JOINT + 0.05 + 1.20;
/// Tongues of the base in the front corners: middle and half the width.
const TONGUES: [f64; 2] = [-14.25, 14.25];
const TONGUE: f64 = 2.1;
/// Posts of the base just below the board: x, y.
pub const POSTS: [[f64; 2]; 8] = [
    [-9.5, 16.],
    [9.5, 16.],
    [-16., 8.7],
    [16., 8.7],
    [-16., -8.],
    [16., -8.],
    [-5., -14.3],
    [5., -14.3],
];
/// Edge of the board: wide under the keys, a tongue under the port, in front free of the tongues of the base.
pub const SIDE: f64 = 18.00;
/// A land of the left socket needs the board wider there: x, y to y.
const TAB: [f64; 3] = [-19.25, 0.95, 4.1];
pub const FRONT: f64 = -18.20;
pub const STEP: [f64; 2] = [11.9, -14.40];
pub const BACK: f64 = 17.60;
pub const EAR: f64 = 5.60;
pub const END: f64 = MOUTH - 1.50;
const SEAT: f64 = mx::PLATE; // upper side of the deck, where the switches stand

/// The plan of the frame, smaller by so much.
pub fn plan(inset: f64) -> C {
    let p: Vec<_> = corners(25)
        .map(|[(sx, a), (sy, b)]| {
            let r = CORNER;
            [sx * (22. - r + r * a), sy * (HALF - r + r * b)]
        })
        .collect();
    offset(&C::from_simple_polygon(&p), -inset, 96)
}
/// Every part with a body on the board, wider and higher by so much.
pub fn bodies(more: f64) -> Vec<(Part, M)> {
    let all = parts::all().into_iter().filter(|p| p.id != "J1");
    all.map(|p| {
        let [w, d, h] = p.body;
        // With its pads and their solder.
        let reach = |k: usize| {
            p.pads
                .iter()
                .map(|q| q.at[k].abs() + q.size[k] / 2.)
                .fold([w, d][k] / 2., f64::max)
                + more
        };
        let ([x, y], [a, b]) = (p.at, [reach(0), reach(1)]);
        let q = block(x - a, x + a, y - b, y + b, TOP, TOP + h + more);
        (p, q)
    })
    .collect()
}
/// The jack TYPE-C-31-M-12, its legs in the board.
pub fn jack() -> M {
    let shell = port(0., PORT_Z, 8.94, 3.26, MOUTH - 7.35, MOUTH, 1.25);
    let hollow = port(0., PORT_Z, 8.34, 2.66, MOUTH - 6.9, MOUTH + 1., 1.0);
    let tongue = block(
        -3.35,
        3.35,
        MOUTH - 7.,
        MOUTH - 0.9,
        PORT_Z - 0.35,
        PORT_Z + 0.35,
    );
    let mut q = &(&shell - &hollow) + &tongue;
    let end = LOW + 0.1;
    for p in parts::all().iter().filter(|p| p.id == "J1") {
        for a in p.pads.iter().filter(|a| a.n == "SH") {
            let (x, y) = (p.at[0] + a.at[0], p.at[1] + a.at[1]);
            q.add(&block(
                x - 0.15,
                x + 0.15,
                y - a.size[1] / 2. + 0.35,
                y + a.size[1] / 2. - 0.35,
                end,
                PORT_Z,
            ));
        }
    }
    q
}
pub fn board_edge() -> Vec<P> {
    let [step, y] = STEP;
    let right = [
        [step, FRONT],
        [step, y],
        [SIDE - 1.5, y],
        [SIDE, y + 1.5],
        [SIDE, BACK],
        [EAR, BACK],
        [EAR, END],
    ];
    let all: Vec<_> = right
        .into_iter()
        .chain(right.into_iter().rev().map(|[x, y]| [-x, y]))
        .collect();
    let [x, y, y2] = TAB;
    let tab = C::square(-x - 10., y2 - y, false).translate(x, y);
    let mut plan = &C::from_simple_polygon(&all) + &tab;
    // Free of the posts, also on its way forward and out.
    for [x, y] in SCREWS {
        plan = &plan - &rect(30., 30., x + x.signum() * 11.45, y + 11.4, 0.);
    }
    plan.to_polygons().remove(0)
}
pub fn board() -> M {
    let mut plan = C::from_simple_polygon(&board_edge());
    let pads = ["SW2", "SW3"].map(parts::switch).concat();
    let all = parts::all();
    let jack = all.iter().filter(|p| p.id == "J1").flat_map(|j| {
        j.pads
            .iter()
            .map(|q| ([j.at[0] + q.at[0], j.at[1] + q.at[1]], q.drill))
    });
    for (at, drill) in pads.iter().map(|q| (q.at, q.drill)).chain(jack) {
        let Some([w, h]) = drill else { continue };
        plan = &plan - &rect(w, h, at[0], at[1], w.min(h) / 2. - 1e-4);
    }
    prism(&plan, LOW, TOP)
}
fn hex(from: f64, to: f64, [x, y]: [f64; 2]) -> M {
    nut(ACROSS, to - from).hull().translate(x, y, from)
}

/// Hollow rear wall, from the desk to the shoulder.
fn hollow() -> M {
    let (half, deep) = (22. - CORNER, SAG);
    let r = (half * half + deep * deep) / (2. * deep);
    M::cylinder(40., r, r, 4096, false).translate(0., HALF - deep + r, -20.)
}
/// A prism along x over points of y and z.
fn along_x(p: &[P], x: f64, end: f64) -> M {
    prism(&C::from_simple_polygon(p), x, end).rotate(90., 0., 90.)
}
/// The tunnel of Page Turner Air for a lanyard, and the walls that close it toward the inside.
pub fn tunnel() -> [M; 2] {
    let skin = frame_skin();
    let [_, cut] = lanyard(&skin);
    let [x, y, r, _] = POST;
    let more = r + OPENING[0] + 1.05;
    let room = &(&rect(10., 10., x - more + 5., y + 5., 0.)
        + &rect(10., 10., x + 5., y - more + 5., 0.))
        + &C::circle(more, 96).translate(x, y);
    let walls = &skin ^ &prism(&room, FLOOR, TOP - LIFT + 0.1);
    [walls, cut].map(|q| real(q).translate(0., 0., LIFT))
}
pub fn frame() -> M {
    let mut q = real(frame_skin()).translate(0., 0., LIFT);
    q.cut(&prism(&plan(WALL), SEAM - 1., TOP));
    let [walls, tunnel] = tunnel();
    q.add(&walls);

    // Neck and deck. The deck lies deeper than the shoulder, so that the switches stand low.
    let outside = neck(40.10, 34.26 + 2. * CAPS, CORNER - 1.95);
    q.add(&prism(&outside, TOP, LIFT - 0.05));
    let hole = neck(36.90, 31.06 + 2. * CAPS, CORNER - 3.55);
    q.cut(&prism(&hole, SEAT, LIFT + 1.));
    q.add(&prism(&(&outside - &hole), SEAT, CEILING + LIFT - TRAVEL));
    for x in [-KEY, KEY] {
        q.cut(&prism(&rect(14.1, 14.1, x, 0., 0.3), TOP - 0.1, SEAT + 1.));
        q.cut(&block(x - 2.7, x + 2.7, -7.9, 7.9, TOP - 0.1, SEAT - 1.5));
    }
    // Rooms for the parts: the processor in front, the supply, the port with its protection, the button.
    for [x, x2, y, y2, h] in ROOMS {
        q.cut(&block(x, x2, y, y2, TOP - 0.1, TOP + h));
    }
    let [x, y] = parts::boot();
    q.cut(&rod(x, y, 2.2, TOP, SEAT + 1.));

    // The port: its opening and the room behind it. The jack comes up in front of the wall, then goes into it.
    q.cut(&port(0., PORT_Z, 10.36, 4.22, HALF - 3.2, HALF + 1., 1.72));
    q.cut(&block(
        -5.25,
        5.25,
        11.2,
        HALF - 1.75,
        TOP - 0.1,
        PORT_Z + 1.63 + 0.30,
    ));
    q.cut(&block(-5.25, 5.25, 10., HALF - 1.75, SEAM - 1., TOP));
    q.cut(&block(-5.25, 5.25, 12.4, END + 0.25, TOP - 0.1, PORT_Z));
    // The rear end of the board lies inside the wall.
    q.cut(&block(
        -EAR - 0.35,
        EAR + 0.35,
        10.,
        END + 0.25,
        LOW - 0.35,
        TOP,
    ));
    q.cut(&hollow());

    for s in [-1., 1.] {
        let x = |a: f64, b: f64| if s > 0. { (a, b) } else { (-b, -a) };
        // Stops for the board: in front for a push on the plug, behind for a pull.
        let (a, b) = x(6., 11.);
        q.add(&block(
            a,
            b,
            -HALF + WALL - 0.5,
            FRONT - 0.25,
            LOW + 0.3,
            TOP,
        ));
        let (a, b) = x(9.6, 12.);
        q.add(&block(a, b, BACK + 0.25, HALF - WALL + 0.5, LOW + 0.3, TOP));
    }
    for x in TONGUES {
        let w = TONGUE + 0.3;
        q.cut(&block(
            x - w,
            x + w,
            -HALF + 1.05,
            -17.,
            SEAM + 1.15,
            SEAM + 2.70,
        ));
        // Bevelled inside, for the base comes in tilted.
        let (y, z) = (-HALF + WALL, SEAM + 1.15);
        let edge = [
            [y - 0.9, z + 0.01],
            [y + 0.01, z - 0.34],
            [y + 2., z - 0.34],
            [y + 2., z + 0.01],
        ];
        q.cut(&along_x(&edge, x - w, x + w));
    }
    for at @ [x, y] in SCREWS {
        // Room for the boss of the base, then the post it is drawn against.
        q.cut(&(&rod(x, y, 7.2, SEAM - 0.1, JOINT + 0.05) ^ &prism(&plan(1.60), -20., 9.)));
        q.add(&prism(&rect(6.4, 6.4, x, y, 0.5), JOINT + 0.05, TOP));
        q.cut(&rod(x, y, 2.0, -20., BEARING + 5.05));
        q.cut(&hex(NUT, NUT + 1.65, at));
        // The nut comes up from below beside the post and slides over it.
        let s = -x.signum();
        for (from, z) in [(0., NUT), (2.70, SEAM - 0.1)] {
            let (a, b) = (x + s * from, x + s * 7.2);
            let y2 = y + ACROSS / 2.;
            q.cut(&block(
                a.min(b),
                a.max(b),
                y - ACROSS / 2.,
                y2,
                z,
                NUT + 1.65,
            ));
        }
    }
    q.cut(&tunnel);
    q
}
/// Rooms over the parts on the board: x to x, y to y, height.
const ROOMS: [[f64; 5]; 4] = [
    [-11.9, 11.9, -18.55, -6.60, 1.20],
    [5.1, 12.95, 6.6, 14.75, 1.75],
    [-5.25, 5.25, 6.6, 12.5, 1.75],
    [-12.4, -4.7, 6.6, 13.5, 1.75],
];

/// A socket CPG151101S11-16 with its tabs as in the data sheet, hanging from z 0 and wider by so much.
pub fn socket(more: f64) -> M {
    let body = |&[x, x2, y, y2, h]: &[f64; 5]| {
        block(x - more, x2 + more, y - more, y2 + more, -h - more, 0.)
    };
    let all: Vec<_> = foot::mx(foot::Socket::Usual)
        .under
        .iter()
        .map(body)
        .collect();
    union(&all)
}

pub fn base() -> M {
    let mut q = real(base_skin()).translate(0., 0., LIFT);
    q.cut(&hollow());
    for [x, y, y2] in RUNNERS {
        for x in [-x, x] {
            q.add(&prism(
                &rect(1.90, y2 - y, x, (y + y2) / 2., 0.6),
                DESK,
                BOTTOM + 0.1,
            ));
        }
    }
    for x in TONGUES {
        // Up inside the front wall, then forward over its lower edge.
        let (a, b) = (x - TONGUE, x + TONGUE);
        q.add(&block(
            a,
            b,
            -HALF + WALL + 0.45,
            -16.10,
            SEAM - 0.1,
            SEAM + 2.40,
        ));
        q.add(&block(a, b, -HALF + 1.30, -16.10, SEAM + 1.30, SEAM + 2.40));
    }
    // Room for the sockets, their pins and the pegs.
    for x in [-KEY, KEY] {
        let room = (&socket(0.60) + &mx::pegs(0.60))
            .hull()
            .translate(x, 0., LOW - 0.15);
        q.cut(&room.trim_by_plane([0., 0., 1.], BOTTOM + 0.81));
    }
    for [x, y] in POSTS {
        q.add(&block(
            x - 1.2,
            x + 1.2,
            y - 1.2,
            y + 1.2,
            BOTTOM + 0.1,
            LOW - 0.15,
        ));
    }
    // Beside the walls of the frame: in a fall on a side they meet before the tongues do.
    for (a, b) in [(18.35, 19.40), (-19.40, -18.35)] {
        q.add(&block(a, b, -12., -3., BOTTOM + 0.1, LOW - 0.15));
    }
    for [x, y] in SCREWS {
        q.add(&rod(x, y, 6.4, BOTTOM + 0.5, JOINT));
        q.cut(&rod(x, y, 3.9, -20., BEARING));
        q.cut(&rod(x, y, 2.1, -20., 0.));
    }
    q
}

/// The printed parts by the names of their files. The keycaps come with a narrower and a wider slot too.
pub fn prints() -> Parts {
    let mut all = Parts::from([("frame".into(), frame()), ("base".into(), base())]);
    for (kind, slot) in SLOTS {
        let q = cap(slot);
        all.insert(format!("cap-left{kind}"), q.mirror([1., 0., 0.]));
        all.insert(format!("cap-right{kind}"), q);
    }
    all
}
/// The hollow of a crown.
pub fn crown_room() -> M {
    let (low, ceiling) = (CEILING + LIFT, 9.20 + LIFT);
    let room = |[x, end]: P, d: f64, z: f64, top: f64| {
        prism(&rect(end - x, d, (end + x) / 2., 0., 1.2), z, top)
    };
    (&room([2.45, 18.6], 20., low - 0.1, low + 0.3)
        + &room([3.5, 18.1], 18.6, ceiling - 0.01, ceiling))
        .hull()
}
/// The outside of a keycap of Page Turner Air, without any hollow.
pub fn cap_outside() -> (M, Vec<P>) {
    outside(|z| z + LIFT)
}
/// Keycap at +x: Page Turner Air's, with the post of the Pro keyboards for the cross of an MX stem.
pub fn cap(slot: f64) -> M {
    let (mut q, foot) = cap_outside();
    let low = CEILING + LIFT;
    let inside = offset(&C::from_simple_polygon(&foot).hull(), -1.25, 36);
    let inside = &inside + &rect(13.7, 32.8 + 2. * CAPS, 8.68, 0., 0.48);
    q.cut(&prism(&inside, 1., low));
    // In the middle the two caps go down beside the switches and over the neck.
    for (y, end) in [(-17.60 - CAPS, -14.12 - CAPS), (14.12 + CAPS, 17.60 + CAPS)] {
        q.cut(&block(-1., 4.30, y, end, 1., low));
    }
    q.cut(&block(
        0.,
        2.34,
        -14.15 - CAPS,
        14.15 + CAPS,
        1.,
        3.72 + LIFT,
    ));
    q.cut(&crown_room());
    let a = slot / 2.;
    let top = mx::STEM + 0.05;
    // Near the root a wall of 0.60 closes the slots and ties the four quarters. Arms of stems are 4.0 to 4.1 long.
    let slots = |half: f64, to: f64| {
        &block(-half, half, -a, a, 0., to) + &block(-a, a, -half, half, 0., to)
    };
    let cross = &slots(3., top - 1.55) + &slots(2.15, top);
    let from = mx::HOUSING + 0.15;
    // Round 5.5, and nearly square for a stiff root. It goes into the opening of a housing and into the square collar of some stems.
    let high = 9.5 + LIFT;
    let post = M::cylinder(high - from, 2.75, 2.75, 64, false).translate(0., 0., from);
    let post = &post + &prism(&rect(5.6, 5.2, 0., 0., 0.8), from, high);
    q.add(&(&post - &cross).translate(KEY, 0., 0.));
    // A wide root over the housing, for a pull at one end of the cap.
    let root = M::cylinder(9.5 + LIFT - top, 4.5, 4.5, 64, false);
    q.add(&root.translate(KEY, 0., top));
    q
}
/// Everything in the closed case by name.
pub fn assembly() -> anyhow::Result<Parts> {
    let mut all = prints();
    all.retain(|name, _| !name.ends_with("-tight") && !name.ends_with("-wide"));
    for (from, to) in [("cap-left", "Left keycap"), ("cap-right", "Right keycap")] {
        let q = all.swap_remove(from).unwrap();
        all.insert(to.into(), q);
    }
    all.insert("Board".into(), board());
    all.insert("Jack".into(), jack());
    let small: Vec<_> = bodies(0.).into_iter().map(|b| b.1).collect();
    all.insert("Parts".into(), union(&small));
    for (x, name) in [(-KEY, "Left"), (KEY, "Right")] {
        let low = &mx::pegs(0.) + &socket(0.);
        for (q, k) in [
            (mx::housing(), "Housing"),
            (mx::stem(), "Stem"),
            (low.translate(0., 0., LOW), "Socket"),
        ] {
            all.insert(format!("{name} switch {k}"), q.translate(x, 0., 0.));
        }
        all.insert(
            format!("{name} switch Pins"),
            mx::pins().translate(x, 0., 0.),
        );
    }
    for (i, [x, y]) in SCREWS.into_iter().enumerate() {
        all.insert(format!("Screw {i}"), screw(x, y, BEARING));
        all.insert(format!("Nut {i}"), nut(3.2, 1.30).translate(x, y, NUT));
    }
    Ok(all)
}
