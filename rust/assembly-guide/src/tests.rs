//! Run with cargo test -p assembly-guide.
use super::*;
use crate::diagram::Bounds;

/// What hides behind a cube adds no line, also not where the drawing is cut off.
#[test]
fn hidden_edges_have_no_line() {
    let faces = &cube(0.).faces;
    let camera = Camera {
        scale: 100.,
        ..Camera::new([30., 30., 0.])
    };
    let points: Vec<_> = cube(0.).points.iter().map(|&p| camera.see(p)).collect();
    // Seen from a corner all twelve edges are sharp, and three of them lie behind.
    assert_eq!(edges(&points, faces, 32.).len(), 12);
    let draw = |parts: &[Part]| {
        let book: Book = toml::from_str(
                "[[figure]]\nname='a'\nview=[30,30,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=9",
            )
            .unwrap();
        figure(parts, &book.figure[0], &book, &Words::new())
            .unwrap()
            .0
    };
    // A cube right behind the first one adds nothing: the viewer stands in the front, 30 degrees to the right.
    let near = camera.axes[2];
    let mut hidden = cube(0.);
    hidden.name = "hidden".into();
    hidden
        .points
        .iter_mut()
        .for_each(|p| *p = add(mul(sub(*p, [0.5; 3]), 0.5), sub([0.5; 3], mul(near, 3.))));
    let alone = draw(&[cube(0.)]);
    assert_eq!(alone, draw(&[cube(0.), hidden]));
    assert!(alone.contains("<path"));
    // Cut through a cube that hides another one: no line along the cut.
    let cut = |parts: &[Part]| {
        let book: Book = toml::from_str(
                "[[figure]]\nname='a'\nview=[0,0,0]\nsize=[100,100]\nshow=['*']\nframe=['cube 0']\ncrop=-0.2",
            )
            .unwrap();
        figure(parts, &book.figure[0], &book, &Words::new())
            .unwrap()
            .0
    };
    let mut behind = cube(0.);
    behind.name = "behind".into();
    (behind.points.iter_mut()).for_each(|p| *p = [p[0] * 0.5 + 0.2, p[1] + 3., p[2] * 0.6 + 0.2]);
    assert!(!cut(&[cube(0.), behind]).contains("<path"));
}

/// The part in hand darkens the plane straight below, also over a gap, in one shape without holes.
#[test]
fn a_shade_lies_under_the_part() {
    let block = |[x, y, z]: V3, [u, v, w]: V3| -> Vec<V3> {
        (0..8)
            .map(|i| [[x, u][i & 1], [y, v][i >> 1 & 1], [z, w][i >> 2]])
            .collect()
    };
    let faces: Vec<[usize; 3]> = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3]]
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect();
    let mut camera = Camera::new([0., 45., 0.]);
    (camera.scale, camera.origin) = (5., [-100., -100.]);
    let see = |points: Vec<V3>| points.into_iter().map(|p| camera.see(p)).collect();
    // Two plates with a gap between them, and a box over it.
    let shown: Vec<Shown> = vec![
        ("left", see(block([-9., -9., -1.], [-1., 9., 0.])), &faces),
        ("right", see(block([1., -9., -1.], [9., 9., 0.])), &faces),
        ("box", see(block([-3., -3., 12.], [3., 3., 16.])), &faces),
    ];
    let mut front = Buffer::new(200., 200.);
    for (i, (_, points, faces)) in shown.iter().enumerate() {
        (faces.iter()).for_each(|t| front.triangle(i as u16, t.map(|c| points[c])));
    }
    let s: Shade = toml::from_str("parts = ['box']\nat = 0").unwrap();
    let rings = shadow(&s, &shown, &camera, &front);
    assert_eq!(rings.len(), 1);
    let mut reach = Bounds::default();
    rings[0].iter().for_each(|&p| reach.add(p));
    let [x0, y0, x1, y1] = reach.0.unwrap();
    let half = 15. * 0.5f64.sqrt();
    for (a, b) in [(x0, 85.), (x1, 115.), (y0, 100. - half), (y1, 100. + half)] {
        assert!((a - b).abs() < 0.5, "{a} {b}");
    }
}

fn cube(x: f64) -> Part {
    Part {
        name: format!("cube {x}"),
        points: (0..8)
            .map(|i| [x + (i & 1) as f64, (i >> 1 & 1) as f64, (i >> 2) as f64])
            .collect(),
        faces: [
            [0, 2, 3, 1],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 4, 6, 2],
            [1, 3, 7, 5],
        ]
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect(),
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
