//! A typical piece of the contact foil: dots with their printed tracks, before and after these are cut, with the
//! tools for it. The real course of the tracks differs from one K120 to the next.
use super::*;
use cad::{C, M, glb::Mesh, prism, union};

/// Half a step between two dots of a row, and the rows from the long cut between them.
const H: f64 = keyboard::U / 2.;
const TOP: f64 = 0.3;
type P = [f64; 2];
/// Half the foil.
const HALF: [f64; 2] = [47., 19.];
/// The knife on the long cut.
const TIP: f64 = 2.5;

fn strip(a: P, b: P, wide: f64) -> C {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x.hypot(y);
    C::square(long + wide, wide, false)
        .translate(-wide / 2., -wide / 2.)
        .rotate(y.atan2(x).to_degrees())
        .translate(a[0], a[1])
}

fn lines() -> C {
    let (x, y) = (HALF[0], HALF[1]);
    let down = |k: f64| {
        let a = k * 2. * H;
        vec![[a, H], [a, 2.], [a + H, 2. - H], [a + H, -H]]
    };
    let round = |k: f64| {
        let (x0, y0) = (3. * H - 1.5 * k + 1.5, -2.6 - 1.5 * k);
        vec![[x0, y], [x0, y0 + 1.5], [x0 + 1.5, y0], [x, y0]]
    };
    let all = [
        down(-2.),
        down(-1.),
        down(0.),
        vec![[-4. * H, H], [-4. * H, y]],
        vec![[0., H], [2. * H, H]],
        vec![[-H, -H], [-H, -y]],
        vec![[H, -H], [3. * H, -H]],
        vec![[4. * H, H], [4. * H, 3.], [x, 3.]],
        round(0.),
        round(1.),
        round(2.),
    ];
    let all: Vec<_> = all
        .iter()
        .flat_map(|l| l.windows(2).map(|p| strip(p[0], p[1], 0.5)))
        .collect();
    C::batch_union(&all)
}

/// A knife whose tip stands at a place, its blade along the cut that it draws.
fn knife([x, y]: P, turn: f64) -> Vec<(&'static str, M)> {
    let flat = |q: &[P], half: f64| {
        prism(&C::from_simple_polygon(q), -half, half)
            .rotate(90., 0., 0.)
            .rotate(0., -38., 0.)
            .rotate(0., 0., turn)
            .translate(x, y, TOP)
    };
    let blade = flat(&[[0., 0.], [40., 0.], [40., 9.], [5.2, 9.]], 0.25);
    let case = flat(&[[24., -1.5], [130., -4.], [130., 13.], [24., 10.5]], 5.);
    vec![("Blade", blade), ("Case", case)]
}

/// A probe of the meter on a dot.
fn probe([x, y]: P, turn: f64) -> M {
    let tip = M::cylinder(14., 0.4, 1., 24, false);
    let grip = M::cylinder(80., 3.6, 4.6, 32, false).translate(0., 0., 14.);
    (&tip + &grip)
        .rotate(0., 32., 0.)
        .rotate(0., 0., turn)
        .translate(x, y, TOP + 0.2)
}

pub fn write(g: &mut Guide) {
    let mut put = |name: &str, q: &M| g.floor(format!("Track/{name}"), Mesh::from(q));
    let [x, y] = HALF;
    let edge = C::square(2. * x, 2. * y, true);
    put("Foil", &prism(&edge, 0., TOP));
    let rear = (-2..=2).map(|k| [f64::from(k) * 2. * H, H]);
    let front = (-2..=1).map(|k| [f64::from(k) * 2. * H + H, -H]);
    let dots: Vec<_> = rear
        .chain(front)
        .map(|[x, y]| C::circle(1.7, 32).translate(x, y))
        .collect();
    let dots = C::batch_union(&dots);
    let on = |c: &C| prism(&(c ^ &edge), TOP, TOP + 0.1);
    let all = lines();
    let gap = strip([-x, 0.], [x, 0.], 1.6);
    let rows = &all - &gap;
    let beside = [[H, H], [2. * H, -H]].map(|[x, y]| strip([x, y - 1.5], [x, y + 1.5], 1.6));
    let alone = &rows - &C::batch_union(&beside);
    put("Whole", &on(&(&all + &dots)));
    // The knife has come from the left.
    let begun = &all - &strip([-x, 0.], [TIP, 0.], 1.6);
    put("Begun", &on(&(&begun + &dots)));
    put("Rows", &on(&(&rows + &dots)));
    put("Alone", &on(&(&alone + &dots)));
    let marks = (0..11).map(|k| {
        let x = -45. + 9. * f64::from(k);
        cad::block(x - 0.1, x + 0.1, -3.5, -0.3, TOP + 1.1, TOP + 1.15)
    });
    put("Marks", &union(&marks.collect::<Vec<_>>()));
    let ruler = cad::block(-x - 12., x - 2., -14., -0.3, TOP + 0.1, TOP + 1.1);
    put("Ruler", &ruler);
    for (n, at, turn) in [("Long", [TIP, 0.], -12.), ("Short", [H, H - 1.5], 55.)] {
        for (part, q) in knife(at, turn) {
            put(&format!("{n}/{part}"), &q);
        }
    }
    put("Probe/1", &probe([0., H], 150.));
    put("Probe/2", &probe([2. * H, H], 30.));
}
