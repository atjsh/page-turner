//! Run with cargo test -p assembly-guide.
use super::*;
use rstar::AABB;

fn box_corners([x, y, z]: V3, [u, v, w]: V3) -> Vec<V3> {
    (0..8)
        .map(|i| [[x, u][i & 1], [y, v][i >> 1 & 1], [z, w][i >> 2]])
        .collect()
}

fn box_faces() -> Vec<[usize; 3]> {
    [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ]
    .iter()
    .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
    .collect()
}

fn cube(x: f64) -> Part {
    Part {
        name: format!("cube {x}"),
        points: box_corners([x, 0., 0.], [x + 1., 1., 1.]),
        faces: box_faces(),
    }
}

fn render(parts: &[Part], spec: &str) -> String {
    let book: Book = toml::from_str(spec).unwrap();
    figure(
        parts,
        &book.figure[0],
        &book,
        &Words::new(),
        &motion::Tracks::new(),
    )
    .unwrap()
    .0
}

/// What hides behind a cube adds no line, also not where the drawing is cut off.
#[test]
fn hidden_edges_have_no_line() {
    let part = cube(0.);
    let camera = Camera {
        scale: 100.,
        ..Camera::new([30., 30., 0.])
    };
    let points: Vec<_> = part.points.iter().map(|&p| camera.see(p)).collect();
    // Seen from a corner all twelve edges are sharp, and three of them lie behind.
    assert_eq!(edges(&points, &part.faces, 32.).len(), 12);
    let view = "[[figure]]\nname='a'\nview=[30,30,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=9";
    // A cube right behind the first one adds nothing: the viewer stands in the front, 30 degrees to the right.
    let near = camera.axes[2];
    let mut hidden = cube(0.);
    hidden.name = "hidden".into();
    hidden
        .points
        .iter_mut()
        .for_each(|p| *p = add(mul(sub(*p, [0.5; 3]), 0.5), sub([0.5; 3], mul(near, 3.))));
    let alone = render(std::slice::from_ref(&part), view);
    assert_eq!(alone, render(&[part, hidden], view));
    assert!(alone.contains("<path"));
    // Cut through a cube that hides another one: no line along the cut.
    let cut = "[[figure]]\nname='a'\nview=[0,0,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=-0.2";
    let mut behind = cube(0.);
    behind.name = "behind".into();
    (behind.points.iter_mut()).for_each(|p| *p = [p[0] * 0.5 + 0.2, p[1] + 3., p[2] * 0.6 + 0.2]);
    assert!(!render(&[cube(0.), behind], cut).contains("<path"));
}

/// The part in hand darkens the plane straight below, also over a gap, in one shape without holes.
#[test]
fn a_shade_lies_under_the_part() {
    let faces = box_faces();
    let mut camera = Camera::new([0., 45., 0.]);
    (camera.scale, camera.origin) = (5., [-100., -100.]);
    let see = |a: V3, b: V3| {
        box_corners(a, b)
            .into_iter()
            .map(|p| camera.see(p))
            .collect()
    };
    // Two plates with a gap between them, and a box over it.
    let shown = [
        ("left", see([-9., -9., -1.], [-1., 9., 0.])),
        ("right", see([1., -9., -1.], [9., 9., 0.])),
        ("box", see([-3., -3., 12.], [3., 3., 16.])),
    ]
    .map(|(name, points)| Shown {
        name,
        points,
        faces: &faces,
        rounds: vec![],
    });
    let mut front = Buffer::new(200., 200.);
    for (i, s) in shown.iter().enumerate() {
        (s.faces.iter()).for_each(|t| front.triangle(i as u16, t.map(|c| s.points[c])));
    }
    let s: Shade = toml::from_str("parts = ['box']\nat = 0").unwrap();
    let rings = shadow(&s, &shown, &camera, &front);
    assert_eq!(rings.len(), 1);
    let reach = AABB::from_points(&rings[0]);
    let ([x0, y0], [x1, y1]) = (reach.lower(), reach.upper());
    let half = 15. * 0.5f64.sqrt();
    for (a, b) in [(x0, 85.), (x1, 115.), (y0, 100. - half), (y1, 100. + half)] {
        assert!((a - b).abs() < 0.5, "{a} {b}");
    }
}

#[test]
fn contact_volume_and_a_crossing_between_clear_endpoints() {
    let fixed = cube(0.);
    let mut loose = cube(0.75);
    let tree = check::index(&fixed);
    assert!((volume::volume(&loose.points, &loose.faces, &tree) - 0.25).abs() < 1e-9);
    let separated = cube(2.);
    assert!(volume::volume(&separated.points, &separated.faces, &tree) < 1e-9);
    let mut f: Figure =
        toml::from_str("name='test'\nview=[0,0,0]\nsize=[20,20]\nshow=['*']").unwrap();
    loose.name = "slider".into();
    let way = motion::Track {
        pivot: [0.; 3],
        axis: [0., 0., 1.],
        keys: vec![[0., 0., -2., 0.2, 0.2], [1., 0., 1., 0.2, 0.2]],
    };
    let actors = [(&fixed, None), (&loose, Some(&way))];
    assert!(check::validate(&f, &actors).is_err());
    f.contact
        .push((fixed.name.clone(), loose.name.clone(), 0.65));
    check::validate(&f, &actors).unwrap();
}

/// A square leaves a rim round what matters, and room for the names and settings of wires.
#[test]
fn a_square_holds_what_matters() {
    for [w, h] in [[300., 100.], [100., 300.], [200., 200.]] {
        for wires in [false, true] {
            let page = diagram::square(AABB::from_corners([10., 20.], [10. + w, 20. + h]), wires);
            let ([x0, y0], [x1, y1]) = (page.lower(), page.upper());
            let side = x1 - x0;
            assert!((side - (y1 - y0)).abs() < 1e-9);
            let [above, below] = if wires { [0.085, 0.135] } else { [RIM; 2] };
            let free = [10. - x0, x1 - 10. - w, 20. - y0, y1 - 20. - h];
            for (free, share) in free.into_iter().zip([RIM, RIM, above, below]) {
                assert!(free > share * side - 1e-6, "{w} {h} {wires}: {free}");
            }
        }
    }
}

/// The frame of a step holds all of a movement, not only its beginning.
#[test]
fn a_movement_stays_in_the_frame() {
    let spec = "[[figure]]\nname='a'\nview=[0,0,0]\nsize=[100,100]\nshow=['*']\nhand=['cube 0']\nmove=[{parts=['cube 0'],by=[0,0,0],play=['far',0,1]}]";
    let book: Book = toml::from_str(spec).unwrap();
    let mut tracks = motion::Tracks::new();
    let draw = |tracks: &motion::Tracks| {
        let (_, [w, h, scale, ..]) =
            figure(&[cube(0.)], &book.figure[0], &book, &Words::new(), tracks).unwrap();
        assert_eq!(w, h);
        w / scale
    };
    let track = |z: f64| motion::Track {
        pivot: [0.; 3],
        axis: [0., 0., 1.],
        keys: vec![[0., 0., 0., 0., 0.], [1., 0., 0., 0., z]],
    };
    tracks.insert("far".into(), track(0.));
    assert!(draw(&tracks) < 1.2);
    tracks.insert("far".into(), track(9.));
    assert!(draw(&tracks) > 10.);
}

/// A wire may go from piece to piece, but both ends have to be at a part.
#[test]
fn a_wire_ends_at_parts() {
    let leg = |a: V3, b: V3| serde_json::json!({"points": [a, b], "diameter": 0.9});
    let parts = [cube(0.), cube(20.)];
    let parts: Vec<&Part> = parts.iter().collect();
    let first = leg([1., 0.5, 0.5], [10., 5., 5.]);
    let (tight, short) = (
        leg([10., 5., 5.], [20., 0.5, 0.5]),
        leg([10., 5., 5.], [17., 0.5, 0.5]),
    );
    assert_eq!(steps::loose(&[&first, &tight], &parts).unwrap(), None);
    let end = steps::loose(&[&first, &short], &parts).unwrap();
    assert_eq!(end, Some([17., 0.5, 0.5]));
}

/// The player gets its limit between the bends with and without a line, as packing turns small faces.
#[test]
fn the_limit_lies_between_the_bends() {
    // A cube has bends of 0 and 90 degrees only.
    let part = cube(0.);
    assert_eq!(limit(&part.points, &part.faces), 45.);
}

#[test]
fn solder_at_the_end_of_a_wire_is_found() {
    let leg = serde_json::json!({"points": [[0.5, 0.5, 0.5], [5., 0.5, 3.], [9., 0.5, 0.5]]});
    let (near, next, under) = (cube(8.8), cube(2.), cube(4.5));
    // The wire only passes over the others.
    assert_eq!(steps::soldered(&[&leg], [&next, &under]).unwrap(), None);
    assert_eq!(
        steps::soldered(&[&leg], [&next, &near]).unwrap(),
        Some("cube 8.8")
    );
}

/// Between keys only close neighbours are smaller, on a board with lettering all have one size.
#[test]
fn marks_leave_the_next_place_and_lettering_free() {
    let places = [[0., 0.5, 0.], [4., 0.5, 0.], [24., 0.5, 0.]];
    assert_eq!(
        steps::room(&places, &[]),
        [[2., 99.], [2., 99.], [10., 99.]]
    );
    let letters = cube(25.);
    assert_eq!(steps::room(&places, &[&letters]), [[2., 1.]; 3]);
}
