//! The case of the Solid Keyboard Air on the parts it shares with the Split Keyboard Air. Key frame, see the crate
//! keyboard. The keys lie in ../enclosure/keys.csv.
use crate::enclosure;
pub use crate::places::*;
use anyhow::Result;
use cad::{M, Parts, Shape as _, block, stabiliser::BEHIND, union};
use keyboard::bay::{Bay, Place, Post, bay};
use keyboard::keys::{Key, keys};
use keyboard::seats::{self, LID};
use keyboard::{Case, D, Frame, U, board, covers, cyl, fasteners, shell, xiao};

const W: f64 = WIDTH * U;
/// Middle of the USB port.
pub const PORT: f64 = W / 2.;
/// Middle of both cell holders and the side of their positive tab.
pub const CELLS: [(f64, f64); 2] = [(17.61, -1.), (268.14, 1.)];

/// Room in x between plate and base for the length errors of prints this long: at both ends,
const END: f64 = 0.85;
/// to both sides of the nut posts of the doors
const BAY: f64 = 0.38;
/// and of each case screw. x, y, turn of the nut slot, room.
pub const SCREWS: [[f64; 4]; 6] = [
    [24., 58., 0., 0.35],
    [124., 59., 90., 0.],
    [181., 59., 90., 0.],
    [259.5, 66., 45., 0.35],
    [92., 8., 0., 0.30],
    [194., 8., 180., 0.30],
];
pub const HOOKS: [f64; 7] = [38.1, 76.2, 114.30, 171.45, 209.55, 247.65, 274.];
/// Posts under the plate in and behind the row of the Space bar.
pub const POSTS: [[f64; 2]; 9] = [
    [156., 20.],
    [212., 20.],
    [50.2, 12.],
    [72., 20.],
    [252.8, 12.5],
    [120., 20.],
    [128., 14.5],
    [228., 24.5],
    [32.9, 12.5],
];

pub struct Solid {
    pub base: M,
    /// The plate with its walls and covers' catches.
    pub deck: M,
    /// The deck before it gets the catches.
    pub bare: M,
    /// Left and right cell with the battery doors.
    pub bays: [Bay; 2],
    /// Everything that is bought or printed for all keyboards, by name.
    pub others: Parts,
    pub keys: Vec<Key>,
}

pub fn case() -> Case {
    let frame = Frame {
        depth: DEPTH,
        pocket: 0.,
    };
    Case { frame, width: W }
}

/// The same shape at both cell holders, mirrored at the right one. `f` gets the middle of the holder in x and
/// the direction to the middle of the case, 1 or -1.
fn beside(f: impl Fn(f64, f64) -> M) -> M {
    union(&CELLS.map(|(x, s)| f(x, -s)))
}
/// A box from `a` to `b` mm beside x, in direction s.
fn toward(x: f64, s: f64, [a, b]: [f64; 2], y: [f64; 2], z: [f64; 2]) -> M {
    let (a, b) = (x + s * a, x + s * b);
    block(a.min(b), a.max(b), y[0], y[1], z[0], z[1])
}
/// The same box at both ends of the case, x from the left end.
fn ends(x: [f64; 2], y: [f64; 2], z: [f64; 2]) -> M {
    &block(x[0], x[1], y[0], y[1], z[0], z[1]) + &block(W - x[1], W - x[0], y[0], y[1], z[0], z[1])
}

/// Room for a holder in the plate and, `wall` larger, the hump that covers it.
fn recess(case: &Case, x: f64, s: f64, wall: f64) -> M {
    let room = |a: f64, b: f64, y: f64, rear: f64, top: f64| {
        let y = [y - wall, rear + wall];
        toward(x, s, [a, b], y, [-2., top + wall])
    };
    // The positive tab points away from the middle.
    let mut q = if wall > 0. {
        room(10.94, -13.30 - wall, 5.10, 21.50, 7.17)
    } else {
        // Follows the round side of the holder.
        &room(0., -13.30, 5.10, 21.50, 7.17)
            + &(&cyl(x, 13.3, 11.52, -2., 7.17) ^ &room(12., -0.1, 5.10, 21.50, 7.17))
    };
    q.add(&room(10.30, -15.20 - wall, 11.55, 15.05, 8.05));
    if wall == 0. {
        q.add(&room(5., -5., 2.50, 6., 6.06));
        q.add(&cyl(x, 13.30, 10.35, -2., 6.06));
        q.add(&room(12.36, 9., 11.55, 14.7, 7.17));
        // Over the negative tab, below the edge of Option
        q.add(&room(12.36, 9.8, 11.55, 14.7, 20.));
        // and no thin web in front of the switch behind.
        q.add(&block(x - 9., x + 9., 21.4, 22.2, -2., 6.9));
    }
    case.frame.low(&q)
}

/// Esc sits higher.
pub fn lift(key: &Key) -> f64 {
    if key.id == "L00" { 0.12 } else { 0. }
}

/// From the middle of a socket to its foot, clear of the shared board and the module.
fn foot(key: &Key) -> [f64; 2] {
    match key.id.as_str() {
        "L00" => [-2.4, 0.6],
        "L01" => [1.2, 0.],
        "L02" => [0.6, 0.],
        "L10" | "L30" | "R37" => [-0.9, -1.8],
        "L20" | "R27" | "R40" => [0.9, 1.8],
        "L35" | "R36" | "R43" => [0.9, 1.5],
        id if id.starts_with("L1") || (id.starts_with("R1") && id != "R18") => [0.6, -0.6],
        _ => [-0.6, 0.6],
    }
}

/// Supports of a stabiliser in front of its slider and behind it, 0.15 below the flanges.
fn supports(case: &Case, key: &Key, at: [f64; 2]) -> M {
    let y = key.stem[1];
    let c = BEHIND + 0.45;
    let (z, top) = (case.frame.floor(y) + 0.4, LID - 1.15);
    let bars = at.map(|x| {
        let bar = |a: f64| block(x - 2.95, x + 2.95, c + a, c + a + 1.05, z, top);
        &bar(-3.55) + &bar(2.50)
    });
    let q = union(&bars);
    let q = if key.wire_rear() {
        q
    } else {
        q.mirror([0., 1., 0.])
    };
    // Leave the way of the hook of the left battery door.
    &q.translate(0., y, 0.) - &block(8.3, 13., 25., 28., -9., LID)
}

struct Plate {
    plate: M,
    /// Feet of the sockets and stabilisers, for the base.
    feet: M,
    sockets: M,
    pegs: M,
    stabilisers: M,
}

fn plate(case: &Case, keys: &[Key]) -> Plate {
    let (mut cuts, mut fills, mut feet) = (vec![], vec![], vec![]);
    let (mut sockets, mut pegs, mut stabilisers) = (vec![], vec![], vec![]);
    for key in keys {
        fills.extend(seats::under_cover(case, key));
        if key.cover() {
            continue;
        }
        let [x, y] = key.stem;
        let lift = lift(key);
        let seat = seats::seat(case, key, lift);
        cuts.extend(seat.cuts);
        sockets.push(seat.socket);
        pegs.push(seat.peg);
        if let Some(s) = seats::stabiliser(case, key, 12.) {
            cuts.extend(s.cuts);
            stabilisers.push(s.part);
            let at = key.stabiliser.unwrap_or_default();
            feet.push(supports(case, key, at));
            if key.id == "R27" {
                cuts.extend(
                    at.map(|u| block(u - 1.8, u + 1.8, y - 11.15, y - 10., -9., LID + 0.15)),
                );
            }
        }
        // The key over the USB port has no foot.
        if !((x - PORT).abs() < 10. && y > 75.) {
            let ([a, b], [u, v]) = (seats::spot(key), foot(key));
            feet.push(seats::foot(case, [a + u, b + v], lift));
        }
    }
    // Channels for wires. They reach the pin holes, so no skin is left between them.
    for [x, end, y, rear, z] in [
        [4.6, 74., 17.65, 19.10, 0.],
        [4.6, 74., 19.10, 20.10, -0.4],
        [212., 235., 17.65, 19.10, 0.],
        [235., W - 4.6, 18., 19.10, 0.],
        [212., W - 4.6, 19.10, 20.10, -0.4],
        [227., 255., 56.10, 57.20, 0.],
        [227., 255., 57.20, 58.20, -0.7],
        [4.6, W - 4.6, 75.15, 77.5, 0.],
    ] {
        cuts.push(block(x, end, y, rear, -2., z));
    }

    let rooms = beside(|x, s| recess(case, x, s, 0.));
    cuts.push(rooms.clone());
    // No thin skins: the cell under the switch behind it, the webs beside the switch of Option.
    for ((x, pos), id) in CELLS.into_iter().zip(["L30", "R37"]) {
        let Some(key) = keys.iter().find(|k| k.id == id) else {
            continue;
        };
        let ([u, v], s) = (key.stem, -pos);
        let outer = if pos > 0. { W - 3. } else { u + 7.125 };
        cuts.extend([
            block(u - 3.5, u + 3.5, v - 7.5, v - 7.125, -0.25, 0.5),
            &case.frame.low(&cyl(x, 13.3, 10.40, -3., 7.8))
                ^ &block(u - 7.125, u + 7.125, v - 7.3, 30., -3., 1.),
            block(u - 7.125, outer, 21., v - 7., 0., 1.2),
            toward(x, s, [10.9, 13.5], [7., 15.5], [0., 1.15]),
            toward(x, s, [12.4, 13.5], [3.5, 8.], [0., 1.2]),
        ]);
    }
    cuts.push(ends([1., 3.8], [D - 3.8, D - 1.], [0., 0.42]));

    let humps = beside(|x, s| recess(case, x, s, 1.));
    let away = union(&[
        block(28.55, W - 28.55, -9., 99., 2.2, 9.),
        block(0., W, -9., 99., -9., -1.6),
        block(0., W, 19.2, 30., 2.25, 9.),
        block(0., W, 21.3, 30., 2.2, 9.),
        block(24., W - 24., 0., 5.5, 2.2, 9.),
    ]);
    // Over the inner tab of each holder. Both end in front of the lip of the tilted Option cap.
    let roof = beside(|x, s| toward(x, s, [9.2, 10.9], [11.6, 15.1], [2.45, 3.45]));
    let pad = beside(|x, s| toward(x, s, [9.3, 10.9], [3.7, 19.], [2.1, 2.65]));
    let tabs = beside(|x, s| toward(x, s, [11., 14.], [11.95, 15.05], [2.2, 3.]));
    let mut q = &shell::slab(case) + &(&humps - &away);
    q.cut(&union(&cuts));
    q.add(&union(&fills));
    q.add(&pad);
    q.cut(&(&rooms + &tabs));
    q.add(&roof);
    Plate {
        plate: shell::rebate(case, &q),
        feet: union(&feet),
        sockets: union(&sockets),
        pegs: union(&pegs),
        stabilisers: union(&stabilisers),
    }
}

/// The floor is 1.5 thick but for the places of the board, the module and the doors.
fn floor(case: &Case) -> M {
    let mut q = block(1.5, W - 1.5, 1.5, D - 1.5, 0.5, 1.5);
    let c = PORT;
    for [x, end, y, rear] in [
        [11.5, 97., 65.5, 99.],
        [c - 10.4, c + 10.4, 68.5, 99.],
        [-1., 33., -1., 27.6],
        [W - 33., W + 1., -1., 27.6],
    ] {
        // A ramp of 1.5, since a sharp step breaks first.
        let points: Vec<_> = [(0., 0.9), (0., 1.0), (1.5, 1.5), (1.5, 3.)]
            .iter()
            .flat_map(|&(g, z)| {
                [x - g, end + g]
                    .into_iter()
                    .flat_map(move |a| [y - g, rear + g].map(|b| [a, b, z]))
            })
            .collect();
        q.cut(&M::hull_pts(&points));
    }
    let posts = POSTS.map(|[x, y]| seats::post(case, x, y, -1.97));
    &case.frame.from_floor(&q) + &union(&posts)
}

/// Board, module, power switch and slider: what they get in the base and in the plate.
fn rear(case: &Case, base: &mut M, plate: &mut M) {
    let side = xiao::Side {
        full: true,
        outer: true,
        rear: None,
    };
    let [feet, stops] = xiao::seat(case, PORT, [side; 2]);
    base.add(&feet);
    plate.add(&stops);
    // The outer feet of the module widen at the floor, where the bending is highest.
    let f = case.frame.rear();
    let roots = [-1., 1.].map(|s| {
        let points: Vec<_> = [(0.4, 0.9), (0.4, 1.0), (0., 1.4)]
            .into_iter()
            .flat_map(|(g, z)| {
                [9.24, 10.36 + g]
                    .into_iter()
                    .flat_map(move |a| [f - 17. - g, f - 7. + g].map(|y| [PORT + a * s, y, z]))
            })
            .collect();
        M::hull_pts(&points)
    });
    base.add(&case.frame.from_floor(&union(&roots)));
    base.cut(&board::knob_opening(case, BOARD));
    base.add(&board::cheeks(case, BOARD, 4.50));
    base.add(&board::seat(case, false, BOARD));
    plate.add(&board::stops(case, false, BOARD));
}

/// Lip, lands, screws and hooks. Returns the screws and their nuts.
fn join(case: &Case, keys: &[Key], base: &mut M, plate: &mut M, bays: &[Bay]) -> [M; 2] {
    let mut relief = shell::relief(case, END);
    for bay in bays {
        relief.cut(&bay.post);
    }
    // Beside the holders the ledge of the base is wider and hides them when the plate is short.
    relief.add(&ends([1., 4.45], [1., 24.], [-5., 0.42]));
    plate.cut(&relief);
    let mut lip = &shell::lip(case) + &ends([1.5, 2.95], [2., 23.1], [-0.66, 0.42]);
    // Socket of Esc
    lip.cut(&block(7.8, 14.20, 92.73, 93.02, -1.0, 0.44));
    base.add(&lip);
    let front = [52., 90., PORT, 196., 233.7];
    for land in shell::lands(case, &front, &[52., 105., 180., 217.]) {
        base.add(&land);
    }
    for (bay, (_, pos)) in bays.iter().zip(CELLS) {
        base.cut(&bay.notch);
        // Thin steps beside the nut, next to the opening of Option
        let (x, s) = (bay.xy[0], -pos);
        plate.cut(
            &(&toward(x, s, [1.40, 3.], [1.9, 3.05], [-2., 0.42])
                + &toward(x, s, [1.35, 3.], [1.9, 4.6], [0., 0.55])),
        );
    }
    let (mut screws, mut nuts) = (vec![], vec![]);
    for [x, y, turn, play] in SCREWS {
        let [post, nut] = fasteners::saddle(case, x, y, turn);
        base.add(&post);
        // Room for the end of the longest screw, over 1.2 of floor.
        let z = fasteners::head(y);
        base.cut(&cyl(x, y, 1., z - 5.60, z - 4.));
        // A guard only round heads that stand high, open toward the caps.
        let guard = (fasteners::head(y) + 1.3 > 1.0).then(|| {
            let near: Vec<_> = keys
                .iter()
                .filter(|k| !k.cover())
                .map(|k| [k.stem[0] - x, k.stem[1] - y])
                .filter(|[u, v]| u.abs() < 12. && v.abs() < 12.)
                .map(|[u, v]| block(u - 7.7, u + 7.7, v - 7.7, v + 7.7, 2.2, 9.))
                .collect();
            &fasteners::guard(2.60, play) - &union(&near)
        });
        fasteners::boss(plate, x, y, guard, play);
        screws.push(fasteners::bolt(x, y));
        nuts.push(nut);
    }
    for x in HOOKS {
        let [toe, ledge] = fasteners::hook(x);
        base.add(&ledge);
        plate.add(&toe);
    }
    [union(&screws), union(&nuts)]
}

/// `lift` raises the catches under the covers as in the assembled keyboard, 0 for the print. `beam` is their
/// thickness.
pub fn build(lift: f64, beam: f64) -> Result<Solid> {
    let case = &case();
    let keys = keys(enclosure().join("keys.csv"))?;
    let bays = CELLS.map(|(x, side)| {
        let post = Post {
            cheek: 7.15,
            cut: [-3.3, 4.60],
            pocket: 8.30,
            open: false,
        };
        let place = Place {
            x,
            back: 0.,
            side,
            screw: if side < 0. { 29. } else { W - 29. },
            end: true,
            play: BAY,
            post,
        };
        bay(case, &place)
    });
    let Plate {
        plate: mut deck,
        feet,
        sockets,
        pegs,
        stabilisers,
    } = plate(case, &keys);
    let mut base = &shell::pan(case, &[PORT]) + &floor(case);
    for bay in &bays {
        base.cut(&bay.opening);
        base.add(&bay.stand);
        deck.cut(&bay.socket_cut);
        deck.add(&bay.post);
        deck.cut(&bay.nut_pocket);
    }
    base.add(&feet);
    rear(case, &mut base, &mut deck);
    let [screws, nuts] = join(case, &keys, &mut base, &mut deck, &bays);

    // A thin strip beside the skirt of Shift, and the long skirt of B, whose switch pulls it in when it tilts.
    let strips = [[31.5, 35.3, 37.9, 38.4]];
    let air = |key: &Key, _| {
        if key.id == "L34" { 0.305 } else { shell::AIR }
    };
    deck.cut(&shell::grooves(&keys, &strips, air));
    deck.add(&shell::wall(case));
    deck.cut(&block(135.90, 138.60, 19., 38.6, 0.90, 5.));
    let covers: Vec<_> = keys.iter().filter(|k| k.cover()).collect();
    let bare = deck.clone();
    for key in &covers {
        deck.add(&covers::hook(key, lift, beam));
    }

    let (pcb, packages, tails) = board::carrier(case, false, BOARD);
    let packages: Vec<_> = packages.into_values().chain([tails]).collect();
    let [switch, lever] = board::power_switch(case, BOARD);
    let of = |part: fn(&Bay) -> &M| union(&bays.each_ref().map(|b| part(b).clone()));
    let mut others: Parts = xiao::xiao(case, PORT);
    others.extend(
        [
            ("screws", screws),
            ("nuts", nuts),
            ("sockets", sockets),
            ("pegs", pegs),
            ("stabilisers", stabilisers),
            ("board", pcb),
            ("packages", union(&packages)),
            ("switch", switch),
            ("lever", lever),
            ("slider", board::slider(case, BOARD)),
            ("holders", of(|b| &b.holder)),
            ("cells", of(|b| &b.coin)),
            ("holder wires", of(|b| &b.wire)),
            ("door screws", of(|b| &b.screw)),
            ("door nuts", of(|b| &b.nut)),
        ]
        .map(|(name, q)| (name.to_owned(), q)),
    );
    for key in covers {
        others.insert(format!("cover {}", key.id), covers::lid(key, None));
    }
    Ok(Solid {
        base,
        deck,
        bare,
        bays,
        others,
        keys,
    })
}
