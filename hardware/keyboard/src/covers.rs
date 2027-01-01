//! Slide-on covers in place of keys, and the spring catches of the plate that hold them.
use crate::{keys::Key, *};

/// Travel of a cover.
pub const SLIDE: f64 = 3.10;
/// Beam thickness in mm. The thinner spring offsets the stiffness of PETG, MJF and SLA.
pub const BEAMS: [(&str, f64); 2] = [("deck", 1.15), ("deck-flex", 1.03)];

/// The covers in the two front corners, for every keyboard: name in the column `cap`, case
/// edges and a raised mark that tells one from the other.
pub const SHARED: [(&str, &str, Option<[f64; 2]>); 2] = [
    ("1.5u-left", "fl", None),
    ("1.5u-right", "fr", Some([14.2875, 9.525])),
];
/// Lowest point of a cover in the key frame.
const LOW: f64 = 3.25;

fn shared(name: &str) -> (Key, Option<[f64; 2]>) {
    let found = SHARED.iter().find(|s| s.0 == name);
    let (_, edges, dot) = found.unwrap_or_else(|| panic!("No cover {name}"));
    let key = Key {
        edges: (*edges).into(),
        span: 1.5,
        y: U / 2.,
        ..Key::default()
    };
    (key, *dot)
}
/// A shared cover as it is printed.
pub fn print(name: &str) -> M {
    let (key, dot) = shared(name);
    lid(&key, dot).translate(0., 0., -LOW)
}
/// Where the print of a shared cover lies in the key frame.
pub fn seat(key: &Key) -> [f64; 3] {
    [key.start, key.y - U / 2., LOW]
}
/// The mark in a shared cover.
pub fn dot(key: &Key) -> Option<[f64; 2]> {
    let [x, y, _] = seat(key);
    let (_, dot) = (!key.cap.is_empty()).then(|| shared(&key.cap))?;
    dot.map(|[u, v]| [x + u, y + v])
}

/// Match the skirt and ledge of the surrounding keys at the pitch boundaries.
pub fn shell(span: f64, edge: &str) -> M {
    let w = span * U;
    let (x0, x1) = (0.525, w - 0.525);
    let (y0, y1) = (0.525, U - 0.525);
    let has = |e: char| edge.contains(e);
    let corners = |small: f64, large: f64| {
        ["rb", "lb", "lf", "rf"].map(|c| if c.chars().all(has) { large } else { small })
    };
    let ring = |u: f64, r: f64, large: f64, z: f64| {
        (rr(x0 + u, x1 - u, y0 + u, y1 - u, corners(r, large)), z)
    };
    let rings = [
        ring(0.10, 0.5, 2.2, 4.30),
        ring(0., 0.6, 2.3, 4.42),
        ring(0., 0.6, 2.3, 8.90),
        ring(0.09, 0.6, 2.2, 9.11),
        ring(0.30, 0.6, 2.0, 9.20),
    ];
    let mut q = loft(&rings);
    // Along the exposed edges the lower skirt starts at 4.30. Inner edges at 5.80.
    let under = rr(
        if has('l') { 1.635 } else { 0. },
        if has('r') { w - 1.635 } else { w },
        if has('f') { 1.635 } else { 0. },
        if has('b') { U - 1.635 } else { U },
        corners(0.05, 1.19),
    );
    q.cut(&loft(&[(&under, 2.0), (&under, 5.80)]));
    let hole = rr(
        x0 + 1.11,
        x1 - 1.11,
        y0 + 1.11,
        y1 - 1.11,
        corners(0.25, 1.19),
    );
    &q - &loft(&[(&hole, 1.95), (&hole, 8.0)])
}

/// Where a cover lies. Local u follows the insertion, v points in from the case edge.
pub(crate) struct Axes {
    pub origin: [f64; 2],
    pub u: [f64; 2],
    pub v: [f64; 2],
    pub length: f64,
}

pub(crate) fn axes(key: &Key) -> Axes {
    let e = key.edges.as_str();
    let (a, b) = (key.start, key.y - 0.5 * U);
    let w = U * key.span;
    let made = |origin, u, v, length| Axes {
        origin,
        u,
        v,
        length,
    };
    if e == "fr" {
        return made([a + w, b], [-1., 0.], [0., 1.], w);
    }
    if e.contains('f') {
        return made([a, b], [1., 0.], [0., 1.], w);
    }
    // In the two rear rows a cover at a side slides in from the rear.
    let s: f64 = if e == "br" || e == "bl" || key.y > 3. * U {
        -1.
    } else {
        1.
    };
    let v: f64 = if e.contains('r') { -1. } else { 1. };
    let origin = [
        a + if v < 0. { w } else { 0. },
        b + if s < 0. { U } else { 0. },
    ];
    made(origin, [0., s], [v, 0.], U)
}

/// The way a cover slides in.
pub fn way(key: &Key) -> [f64; 2] {
    axes(key).u
}

pub(crate) fn placed(key: &Key, q: &M) -> M {
    let Axes {
        origin: [x, y],
        u: [a, b],
        v: [c, d],
        ..
    } = axes(key);
    q.transform(&[a, b, 0., c, d, 0., 0., 0., 1., x, y, 0.])
}

/// u of the nose, of the separate rigid toe and of the anti-roll guide, all along the same edge.
pub(crate) fn offsets(key: &Key) -> (f64, Option<f64>, Option<f64>) {
    if axes(key).length < 20. {
        (3.50, None, None)
    } else {
        (13.0, Some(3.90), Some(26.2))
    }
}

/// The spring catch of the plate under a cover. `lift` raises the tip as in the assembled view, `beam` is
/// its thickness.
pub fn hook(key: &Key, lift: f64, beam: f64) -> M {
    let (x, j, _) = offsets(key);
    let length = 8.9;
    let p = |u: f64, z: f64| {
        let t = (1. - u / length).clamp(0., 1.);
        [x + u, z + lift * t * t * (3. - t) / 2.]
    };
    // Taper the relief to zero at the nose. Both beams bear on the same shoe.
    let relief = BEAMS[0].1 - beam;
    let mut outline: Vec<_> = [length, 8., 7., 6., 5., 4., 3., 2., 1., 0., -0.85]
        .map(|u| p(u, 6.80 - relief * (u / 2.).clamp(0., 1.)))
        .into();
    outline.extend([p(-0.85, 5.71), p(0., 5.20), p(0.85, 5.71)]);
    outline.extend([1.2, 2., 3., 4., 5., 6., 7., 8., 8.45].map(|u| p(u, 5.65)));
    outline.extend([
        p(length, 5.20),
        p(length, 4.10),
        p(10.20, 4.10),
        p(10.20, 6.80 - relief),
    ]);
    let mut q = along_y(&outline, 2.25, 3.35);
    if let Some(j) = j {
        q.add(
            &(&block(j - 0.85, j + 3.90, 2.25, 3.35, 6.05, 7.25)
                + &block(j + 2.50, j + 3.90, 2.25, 3.35, 4.10, 7.25)),
        );
    }
    placed(key, &q.translate(0., 0., 0.25))
}

/// A raised mark inside a cover, 1.10 exposed and 0.15 embedded in the roof.
pub fn mark([x, y]: [f64; 2]) -> M {
    M::cylinder(1.25, 1.10, 1.10, 64, false).translate(x, y, 6.90)
}

/// The cover of a row without a key. `dot` is the place of a raised mark inside, to tell it from the others.
/// A shared cover has its own.
pub fn lid(key: &Key, dot: Option<[f64; 2]>) -> M {
    if !key.cap.is_empty() {
        let [x, y, z] = seat(key);
        return print(&key.cap).translate(x, y, z);
    }
    let (e, w) = (key.edges.as_str(), key.span);
    let (x, j, g) = offsets(key);
    let mut q = shell(w, e).translate(key.start, key.y - U / 2., 0.);
    // Keep the visible profile. The .25u slot is open on the hidden, key-facing side.
    if w == 0.25 {
        // Follow the rounded outside corner so the slot does not thin the skirt.
        let radius = if e == "br" { 1.19 } else { 0.05 };
        let slot = rr(1.635, 17.415, 1.635, 4.5, [0.05, 0.05, radius, 0.05]);
        q.cut(&placed(key, &loft(&[(&slot, 4.20), (&slot, 8.0)])));
    }
    // Foot sits directly on the neck. V centres and preloads the spring.
    let mut shoe = along_y(
        &[
            [x - 1.45, 4.30],
            [x + 1.45, 4.30],
            [x + 1.45, 5.32],
            [x + 0.94, 5.65],
            [x, 5.40],
            [x - 0.94, 5.65],
            [x - 1.45, 5.32],
        ],
        1.25,
        3.33,
    );
    // Run the heel and bearing into the skirt to avoid blind powder slots.
    shoe.add(&block(x - 1.45, x + 1.45, 1.58, 3.33, 4.25, 4.50));
    if let Some(j) = j {
        shoe.add(
            &(&block(j - 1.45, j + 1.45, 1.25, 3.33, 4.30, 5.40)
                + &block(j - 1.45, j + 1.45, 1.58, 3.33, 4.25, 4.50)),
        );
    }
    if let Some(g) = g {
        // Finger inside the neck, spaced from the spring root in the closed position.
        shoe.add(
            &(&block(g - 0.8, g + 0.8, 4.00, 5.15, 3.0, 8.15)
                + &block(g - 0.8, g + 0.8, 3.68, 5.15, 3.0, 4.30)),
        );
    } else {
        // Hidden bearing beyond the spring and along its far side.
        shoe.add(&block(17.49, 18.50, 1.58, 3.33, 4.25, 6.10));
        if w > 0.25 {
            shoe.add(
                &(&block(7.95, 11.0, 3.99, 5.10, 3.00, 8.15)
                    + &block(7.95, 11.0, 3.68, 5.10, 3.0, 4.30)),
            );
        } else {
            shoe.add(&block(17.49, 18.50, 3.20, 4.22, 3.0, 5.65));
        }
    }
    // Rear of the left corner accommodates the ceramic. Top of C1 bears on z8.20.
    if e == "fl" {
        q.cut(&placed(key, &block(13.85, 26.92, 16.75, 19.0, 5.55, 8.0)));
        q.cut(&placed(key, &block(3.35, 23.75, 3.35, 10.65, 7.8, 8.20)));
    }
    q.add(&placed(key, &shoe.translate(0., 0., 0.25)));
    match dot {
        Some(at) => &q + &mark(at),
        None => q,
    }
}
