//! The deck: a plate on the rubber sheet with the guides of all keys, the neck of the case and the blank blocks.
use super::*;
use keyboard::{cyl, fasteners};

/// Relief under the deck at a screw: its depth there, and how far it runs out. Screwed down, the deck bends and
/// presses on the sheet there and in between.
const BEND: P = [0.15, 30.];
/// Air between the foot of a screw boss and the board, so that the screw presses on a thinner sheet too.
const LOOSE: f64 = 0.30;

pub fn deck(site: &Site) -> M {
    let (design, case, w) = (site.design, &site.case, site.case.width);
    let ring = |inset: f64, z: f64, top: f64, r: f64| shell::ring(case, inset, z, top, r);
    let mut deck = prism(
        &rect(w - 2. * INSET, D - 2. * INSET, w / 2., D / 2., 1.),
        SHEET_TOP,
        DECK,
    );
    let (mut cuts, mut tubes) = (vec![], vec![]);
    let guides = [FIT, EDGE_FIT].map(|f| (key::guide(&f), key::sides(&f)));
    for k in site.real() {
        let [x, y] = design.dome(k);
        let (guide, sides) = &guides[usize::from(!k.edges.is_empty())];
        cuts.push(guide.cut.translate(x, y, 0.));
        tubes.push(guide.tube.translate(x, y, 0.));
        if k.span == key::SIDED {
            tubes.push(sides.translate(x, y, 0.));
        }
    }
    for &[x, y] in design.screws {
        let relief = M::cylinder(BEND[0], BEND[1], 0.01, 96, false);
        deck.cut(&relief.translate(x, y, SHEET_TOP));
    }

    // Neck, then the blank blocks, both on the deck.
    let mut neck = &ring(caps::APRON, BAND, caps::NECK_TOP, 1.2) - &ring(3.3, -9., 9., 0.4);
    neck.add(&(&ring(INSET, DECK - 0.1, caps::NECK_TOP, 0.95) - &ring(3.3, -9., 9., 0.4)));
    neck.cut(&(&ring(0., -3., RIM - 0.003, 1.) - &joint(case, 0., BAND - 0.01)));
    neck.cut(&all_swept(site));
    deck.cut(&union(&cuts));
    deck.add(&neck);
    for k in site.keys.iter().filter(|k| k.cover()) {
        // Open from below, for the powder.
        let g = |e: char, a: f64| match k.edges.contains(e) {
            true => a + 1.525 + 1.5,
            false => a + 1.1,
        };
        let (x, x2) = (k.start, k.start + k.span * U);
        let (x, x2) = (x + g('l', 0.525), x2 - g('r', 0.525));
        let (y, y2) = (k.y - 9. + g('f', 0.), k.y + 9. - g('b', 0.));
        deck.cut(&room(x, x2, y, y2, -9., 9.));
        deck.add(&cover(k, &FIT));
    }
    for b in &site.bays {
        deck.add(&b.hood.trim_by_plane([0., 0., 1.], SHEET_TOP));
        deck.add(&b.post);
    }
    // Where the hood stands in a guide's way the guide wins.
    let high = block(-9., w + 9., -9., 99., 9., 30.);
    let ways = site.real().map(|k| &swept(site, k, DECK) - &high);
    deck.cut(&union(&ways.collect::<Vec<_>>()));
    deck.add(&union(&tubes));

    let (mut wires, mut lugs) = (M::empty(), vec![]);
    for k in site.real() {
        lugs.extend(arms::room(&mut deck, &mut wires, &site.cap(k), [k.x, k.y]));
    }
    for x in design.blades {
        let y = 0.5 * U;
        deck.add(&block(
            x - 1.8,
            x + 1.8,
            y - 0.6,
            y + 0.6,
            SHEET_TOP,
            FIT.guide(),
        ));
    }
    let mut lugs = union(&lugs);
    for b in &site.bays {
        deck.cut(&b.room);
        // No film between the holder and the room of a wire over it.
        deck.cut(&(&b.over ^ &(&wires + &wires.translate(0., 0., -0.4))));
        deck.cut(&b.slot);
        deck.cut(&b.opening);
        lugs.cut(&(&b.room + &b.room.translate(0., 0., 0.4)));
        lugs.cut(&b.slot);
    }
    deck.add(&lugs);
    for &x in design.hooks {
        let [toe, _] = fasteners::hook(x);
        deck.add(&toe);
        deck.add(&block(x - 2.5, x + 2.5, 89.05, 90.51, -1.3, DECK));
    }
    for &[x, y] in design.screws {
        deck.add(&cyl(x, y, 2.7, BOARD_TOP + LOOSE, HEAD));
        deck.cut(&cyl(x, y, 1.9, HEAD, 9.));
        deck.cut(&cyl(x, y, 1.0, -9., 9.));
    }
    // Nothing of the deck stands on the lip.
    deck.cut(&(&ring(0., -3., BAND, 1.) - &ring(INSET, -9., 9., 0.9)));
    // Without the crumbs that a cut leaves beside a cell.
    let pieces = deck.simplify(0.001).decompose().into_iter();
    union(&pieces.filter(|q| q.volume() > 5.).collect::<Vec<_>>())
}

/// A blank block in place of a key: skirt and ledge of the keys round it, open from below.
fn cover(k: &Key, f: &Fit) -> M {
    let (x, x2) = (k.start + 0.525, k.start + k.span * U - 0.525);
    let (y, y2) = (k.y - 9., k.y + 9.);
    let (low, high) = (f.skirt(), caps::shoulder(f));
    let body = caps::lipped([x, x2], [y, y2], &k.edges, low, high);
    // The narrowest block is solid.
    let narrow = x2 - x < 5.;
    let t = if narrow { 0.85 } else { 1.0 };
    let roof = if narrow { -8. } else { high - 1. };
    let hollow = room(x + t, x2 - t, y + t, y2 - t, -9., roof);
    // It stands on the neck at the edges of the case and on a wall of its own elsewhere.
    let has = |e: char| k.edges.contains(e);
    let g = |e: char| if has(e) { caps::APRON - 0.525 } else { 0.1 };
    let i = |e: char| if has(e) { 3.025 } else { 1.1 };
    let inner = room(x + i('l'), x2 - i('r'), y + i('f'), y2 - i('b'), -9., 20.);
    let foot = block(
        x + g('l'),
        x2 - g('r'),
        y + g('f'),
        y2 - g('b'),
        SHEET_TOP,
        low + 0.6,
    );
    let wall = &(&foot - &inner) ^ &block(x, x2, y, y2, DECK - 0.2, 20.);
    // Neck and skirt meet over a ledge.
    let ledge = block(x + 0.5, x2 - 0.5, y + 0.5, y2 - 0.5, low + 0.1, low + 1.1);
    &(&(&body - &hollow) + &wall) + &(&ledge - &inner)
}
/// A block, or nothing where a blank block is too narrow for a room.
fn room(x: f64, end: f64, y: f64, rear: f64, z: f64, top: f64) -> M {
    if end - x < 0.8 || rear - y < 0.8 {
        M::empty()
    } else {
        block(x, end, y, rear, z, top)
    }
}
