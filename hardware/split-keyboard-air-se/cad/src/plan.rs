//! The small board of a half as far as the case needs it, in the floor frame: outline, slot, ports and the room of
//! the parts on it. Rectangles are x from, x to, y from, y to.
use crate::{places::*, room};
use cad::{C, M, block, offset, port, prism, union};
use keyboard::{keys::Key, seats};

pub type Rect = [f64; 4];

/// Highest small part on the board. The jack and the USB port have their own shapes.
pub const PARTS: f64 = 1.50;

/// Where the foot of a key stands, in the key frame. Under the rear row of the right half as in the Air.
pub fn foot(key: &Key) -> P {
    match key.id.as_str() {
        "R01" => [22.50, 78.975],
        "R02" => [40.3625, 80.325],
        "R03" => [59.4125, 80.325],
        "R04" => [78.4625, 80.325],
        "R05" => [97.5125, 80.325],
        _ => seats::spot(key),
    }
}

/// The key frame's point on the floor under x, y as a point of the floor frame.
pub fn level([x, y]: P) -> P {
    let p = FRAME.level(glam::dvec3(x, y, FRAME.floor(y)));
    [p.x, p.y]
}

/// The slot that lets the foot of one key through.
pub fn slot(r: usize) -> Rect {
    let key = real(r).find(|k| k.id == THROUGH[r]).expect("a key");
    let [x, y] = level(foot(key));
    let [half, before, behind] = SLOT;
    [x - half, x + half, y - before, y + behind]
}

/// The two rectangles of the board and what stands out of them at the USB port.
pub fn fields(r: usize) -> Vec<Rect> {
    let mut out = vec![
        rect(r, [INNER, INNER + FIELD[r]], [FRONT, EDGE]),
        rect(r, [INNER, INNER + BAND[r]], [FRONT, BEHIND]),
    ];
    if r == 1 {
        out.push([
            PORT - EAR_HALF,
            PORT + EAR_HALF,
            mouth() - EDGE - 0.1,
            mouth() - EAR,
        ]);
    } else {
        out.push(rect(
            r,
            [INNER, SERVICE + EAR_HALF],
            [FRONT + TONGUE, FRONT - 0.1],
        ));
    }
    out
}

/// Outline of the board with its slot.
pub fn outline(r: usize) -> C {
    let one = |[a, b, c, d]: Rect| C::square(b - a, d - c, false).translate(a, c);
    let mut plan = fields(r)
        .into_iter()
        .map(one)
        .reduce(|a, b| &a + &b)
        .expect("fields");
    plan = &plan - &one(slot(r));
    // A cutter of 2 mm leaves its inner corners round.
    offset(&offset(&plan, 1., 64), -1., 64)
}

/// The board.
pub fn board(r: usize) -> M {
    prism(&outline(r), LOW, TOP)
}

/// Round jack: its body and its nose.
pub fn link(r: usize) -> M {
    let (x, m, [a, b]) = (LINK[r], mouth(), LINK_SIDES);
    let body = block(x + a, x + b, m - TAIL, m - SHOULDER, TOP, TOP + LINK_HIGH);
    let along = |radius: f64, from: f64, to: f64| {
        M::cylinder(to - from, radius, radius, 96, false)
            .rotate(-90., 0., 0.)
            .translate(x, from, LINK_Z)
    };
    &(&body + &along(2.5, m - SHOULDER - 0.90, m)) - &along(1.8, m - TAIL + 1., m + 1.)
}
/// Pads and solder of the round jack.
pub fn link_pads(r: usize) -> M {
    let (x, m) = (LINK[r], mouth());
    let pads = [[13.85, 12.35], [8.25, 3.25]]
        .map(|[a, b]| block(x - 4.65, x + 4.65, m - a, m - b, TOP, TOP + 0.9));
    union(&pads)
}

/// Shell of the USB port: in the rear wall on the right, inside under the blank block on the left.
pub fn shell(r: usize) -> M {
    if r == 0 {
        let m = mouth() - FRONT - TONGUE - PROUD;
        return port(inward(0, SERVICE), PORT_HIGH, 8.94, 3.26, m, m + 7.35, 1.30);
    }
    let m = mouth() - SET_BACK;
    port(PORT, PORT_HIGH, 8.94, 3.26, m - 7.35, m, 1.30)
}

/// The same as it looks.
pub fn look(r: usize) -> M {
    let mut all = room::bodies(r);
    all.extend([link(r), shell(r)]);
    union(&all)
}

/// Distance of the two columns of holes from the outer end of the board. Their names stand between them.
pub const COLUMNS: [f64; 2] = [1.60, 7.20];
/// Places for the wires from the keys: x, y in the floor frame, from the rear wall to the front, 2.54 apart.
pub fn holes(r: usize) -> Vec<P> {
    let (end, m) = (INNER + FIELD[r], mouth());
    let column =
        |x: f64| (0..6).map(move |j| [inward(r, end - x), m - EDGE - 2.2 - 2.54 * f64::from(j)]);
    COLUMNS.into_iter().flat_map(column).collect()
}

/// Everything that stands on the board, the small parts as blocks.
pub fn parts(r: usize) -> M {
    let mut all = room::blocks(r);
    all.extend([link(r), link_pads(r), shell(r)]);
    union(&all)
}
