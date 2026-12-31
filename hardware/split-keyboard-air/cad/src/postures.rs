//! The three postures in the user guide, each from the front and from the side:
//! apps/website/src/manual/split-keyboard-air/posture-*.svg.
//!
//! Millimetres, up from the surface on which the stands are. From the front x runs to the right from the middle of
//! the body, from the side it runs forward from the shoulder. The person is of middle height between a small woman
//! and a tall man. All places come from a calculation of the arms, with the upper arms hanging, the elbows a little
//! over 90 degrees, straight wrists and the fingertips on the home rows.
use crate::case::{RING, case, enclosure};
use anyhow::Result;
use std::fmt::Write;

const BLACK: &str = "#000";
const WHITE: &str = "#fff";
const NONE: &str = "none";
/// The case ends this much inside the pitch of the keys.
const EDGE: f64 = 0.725;
/// Degrees by which the keys rise to the rear.
const WEDGE: f64 = 3.;

/// Angles in degrees: the inner side up, the rear down.
struct Posture {
    name: &'static str,
    tent: f64,
    rear: f64,
    /// Heights of the home rows left and right, and of the arm rests.
    home: [f64; 2],
    rest: [f64; 2],
    /// Places of the right hand from the middle of the body or forward from the shoulder, and up.
    tip: [f64; 2],
    wrist: [f64; 2],
    shoulder: f64,
    elbow: f64,
    /// None for standing.
    seat: Option<f64>,
    floor: f64,
}
const POSTURES: [Posture; 3] = [
    Posture {
        name: "desk",
        tent: 10.,
        rear: 0.,
        home: [41.2, 44.1],
        rest: [47.7, 49.1],
        tip: [157.2, 325.4],
        wrist: [221.4, 65.8],
        shoulder: 384.5,
        elbow: 77.5,
        seat: Some(-208.),
        floor: -630.,
    },
    Posture {
        name: "back",
        tent: 20.,
        rear: 5.,
        home: [65.6, 71.4],
        rest: [77.6, 80.5],
        tip: [150.6, 322.8],
        wrist: [221.6, 100.7],
        shoulder: 412.5,
        elbow: 105.5,
        seat: Some(-159.8),
        floor: -600.,
    },
    Posture {
        name: "standing",
        tent: 30.,
        rear: 6.,
        home: [124.8, 133.2],
        rest: [140.3, 144.6],
        tip: [144.9, 321.5],
        wrist: [221.4, 161.7],
        shoulder: 480.,
        elbow: 172.5,
        seat: None,
        floor: -905.,
    },
];

/// Shapes on top of each other, each white with a black line, or black.
struct Drawing {
    x: f64,
    y: f64,
    scale: f64,
    size: [f64; 2],
    shapes: String,
}

impl Drawing {
    fn new([x, y, end, top]: [f64; 4], width: f64) -> Self {
        let scale = width / (end - x);
        let size = [width, (top - y) * scale];
        Self {
            x,
            y,
            scale,
            size,
            shapes: String::new(),
        }
    }
    fn at(&self, x: f64, y: f64) -> [f64; 2] {
        [
            (x - self.x) * self.scale,
            self.size[1] - (y - self.y) * self.scale,
        ]
    }
    fn points(&self, p: &[f64]) -> String {
        let text = p.chunks(2).map(|p| {
            let [x, y] = self.at(p[0], p[1]);
            format!("{x:.1} {y:.1}")
        });
        text.collect::<Vec<_>>().join(" ")
    }
    fn add(&mut self, d: &str, fill: &str, line: f64) {
        write!(
            self.shapes,
            r#"<path fill="{fill}" stroke-width="{line}" d="{d}"/>"#
        )
        .unwrap();
    }
    /// The start, then a point for a straight line or three for a curve.
    fn curve(&mut self, steps: &[&[f64]], fill: &str, line: f64) {
        let mut d = format!("M{}", self.points(steps[0]));
        for step in &steps[1..] {
            d.push(if step.len() == 6 { 'C' } else { 'L' });
            d += &self.points(step);
        }
        self.add(&d, fill, line);
    }
    fn way(&self, points: &[[f64; 2]]) -> String {
        let text: Vec<_> = points.iter().map(|p| self.points(p)).collect();
        format!("M{}", text.join("L"))
    }
    fn area(&mut self, points: &[[f64; 2]], fill: &str, line: f64) {
        let d = self.way(points) + "Z";
        self.add(&d, fill, line);
    }
    fn line(&mut self, points: &[[f64; 2]], line: f64) {
        self.add(&self.way(points), NONE, line);
    }
    fn bar(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, fill: &str) {
        let r = r.min(w / 2.).min(h / 2.);
        let k = 0.45 * r;
        let (end, top) = (x + w, y + h);
        let steps: [&[f64]; 9] = [
            &[x + r, y],
            &[end - r, y],
            &[end - k, y, end, y + k, end, y + r],
            &[end, top - r],
            &[end, top - k, end - k, top, end - r, top],
            &[x + r, top],
            &[x + k, top, x, top - k, x, top - r],
            &[x, y + r],
            &[x, y + k, x + k, y, x + r, y],
        ];
        self.curve(&steps, fill, 1.);
    }
    fn dot(&mut self, x: f64, y: f64, r: f64, fill: &str) {
        let ([x, y], r) = (self.at(x, y), r * self.scale);
        write!(
            self.shapes,
            r#"<circle fill="{fill}" stroke-width="1" cx="{x:.1}" cy="{y:.1}" r="{r:.1}"/>"#
        )
        .unwrap();
    }
    fn save(self, name: &str) -> Result<()> {
        let [w, h] = self.size.map(f64::round_ties_even);
        let text = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><g stroke="{BLACK}" stroke-linecap="round" stroke-linejoin="round">{}</g></svg>
"#,
            self.shapes
        );
        let folder = enclosure().join("../../../apps/website/src/manual/split-keyboard-air");
        Ok(std::fs::write(
            folder.join(format!("posture-{name}.svg")),
            text,
        )?)
    }
}

/// One half on its stand, seen from the front or from the side.
fn keyboard(d: &mut Drawing, p: &Posture, right: bool, front: bool) {
    let (s, r) = (if right { 1. } else { -1. }, usize::from(right));
    let slope = (if front { -s * p.tent } else { -p.rear }).to_radians();
    let own = case(r).width - 2. * EDGE;
    let width = if front { own } else { 93. };
    // The middle of the ring from the outer side and from the front.
    let from_left = RING[r][0] - EDGE;
    let outer = (if right { own - from_left } else { from_left }).round();
    let depth = (RING[r][1] - EDGE).round();
    // Along the face of the stand from its middle to the fingers, and what the keys are above it there.
    let across = match (front, right) {
        (false, _) => 47.6 - depth,
        (_, true) => outer - 79.5,
        _ => 68.5 - outer,
    };
    let wedge = WEDGE.to_radians().sin();
    let rise = if front {
        21.3
    } else {
        21.3 + 47.6 * wedge - 2.5
    };
    let tip = if front { p.tip[0] * s } else { p.tip[1] };
    let (cos, sin) = (slope.cos(), slope.sin());
    let x0 = tip - across * cos + rise * sin;
    let z0 = p.home[r] - across * sin - rise * cos;
    let on = |x: f64, z: f64| [x0 + x * cos - z * sin, z0 + x * sin + z * cos];

    match p.name {
        "desk" => {
            d.bar(x0 - 21., 0., 42., 9., 3., BLACK);
            d.dot(x0, 10., 6., BLACK);
        }
        "back" if front => d.bar(x0 - 9., -33., 18., z0 + 30., 5., BLACK),
        "back" => {
            let arm = [[x0 + 72., -10.], [x0 + 14., -27.], [x0, 11.], on(0., -6.)];
            d.line(&arm, 3.2);
            d.dot(x0 + 14., -27., 10., WHITE);
            d.dot(x0, 11., 10., WHITE);
            d.bar(x0 + 61., -1., 34., 7., 2., BLACK);
            d.line(&[[x0 + 78., -22.], [x0 + 78., -34.]], 2.);
            d.bar(x0 + 64., -38., 28., 6., 3., BLACK);
        }
        _ => {
            let foot = on(0., -52.)[0];
            for way in [-1., 1.] {
                let reach = match front {
                    true if way == s => 120.,
                    true => 60.,
                    false => 105.,
                };
                let far = foot + way * reach;
                let leg = [
                    [foot - 6., 40.],
                    [foot + 6., 40.],
                    [far + 9., 2.],
                    [far - 7., 2.],
                ];
                d.area(&leg, BLACK, 1.);
            }
            d.bar(foot - 18., 26., 36., 39., 5., WHITE);
            d.line(&[[foot, 61.], on(0., -8.)], 3.2);
            d.dot(foot, 61., 12., BLACK);
            d.dot(foot, 61., 4., WHITE);
        }
    }
    let plate = [on(-29., 0.), on(29., 0.), on(29., -8.), on(-29., -8.)];
    d.area(&plate, BLACK, 1.);
    let start = match (front, right) {
        (false, _) => -depth,
        (_, true) => outer - width,
        _ => -outer,
    };
    let lift = |x: f64| if front { 0. } else { x * wedge };
    let side = |x: f64, z: f64| on(start + x, z);
    let body = [
        side(0., 0.),
        side(width, 0.),
        side(width, 12.8 + lift(width)),
        side(0., 12.8),
    ];
    d.area(&body, WHITE, 1.);
    let n = (width / 19.).round();
    for i in 0..n as usize {
        let [a, b] = [i, i + 1].map(|i| width * i as f64 / n);
        let cap = [
            side(a + 1., 12.8 + lift(a)),
            side(b - 1., 12.8 + lift(b)),
            side(b - 2., 20.8 + lift(b)),
            side(a + 2., 20.8 + lift(a)),
        ];
        d.area(&cap, WHITE, 0.6);
    }
}

/// The fingers of one hand on the keys, from the front.
fn hand(d: &mut Drawing, p: &Posture, right: bool) {
    let s = if right { 1. } else { -1. };
    let (sin, cos) = (-s * p.tent).to_radians().sin_cos();
    let (x0, z0) = (p.tip[0] * s, p.home[usize::from(right)]);
    let on = |v: &[f64]| -> Vec<f64> {
        let turned = v.chunks(2).flat_map(|p| {
            let [x, z] = [p[0], p[1]];
            [x0 + x * cos - z * sin, z0 + x * sin + z * cos]
        });
        turned.collect()
    };
    let mut draw = |steps: &[&[f64]], line| {
        let steps: Vec<_> = steps.iter().map(|v| on(v)).collect();
        let steps: Vec<_> = steps.iter().map(Vec::as_slice).collect();
        d.curve(&steps, WHITE, line);
    };
    draw(
        &[
            &[-39., 19.],
            &[-37., 52., -23., 69., 0., 66.],
            &[34., 67., 38., 45., 39., 19.],
            &[31., 10.],
            &[-32., 9.],
            &[-39., 19.],
        ],
        1.,
    );
    for i in 0..4 {
        let u = (i as f64 - 1.5) * 19.;
        draw(
            &[
                &[u - 8., 27.],
                &[u - 9., 15., u - 8., 7., u - 5., 4.],
                &[u - 2., 0.4, u + 5., 0.8, u + 7., 5.],
                &[u + 9., 12., u + 8., 20., u + 8., 26.],
            ],
            0.8,
        );
    }
}

fn front(p: &Posture) -> Result<()> {
    let (top, e) = (p.shoulder, p.elbow);
    let mut d = Drawing::new([-320., -45., 320., top + 40.], 330.);
    // Without a line across the neck.
    for s in [-1., 1.] {
        d.curve(
            &[
                &[0., -9.],
                &[s * 151., -9.],
                &[s * 139., top - 89.],
                &[s * 180., top - 24., s * 180., top - 14., s * 140., top - 2.],
                &[s * 65., top + 12., s * 53., top + 18., s * 48., top + 36.],
            ],
            NONE,
            1.,
        );
    }
    d.curve(
        &[
            &[-85., top + 9.],
            &[-40., top - 48., 40., top - 48., 85., top + 9.],
        ],
        NONE,
        0.8,
    );
    for (s, rest) in [-1., 1.].into_iter().zip(p.rest) {
        let x = s * 189.5;
        d.curve(
            &[
                &[s * 140., top - 2.],
                &[
                    s * 194.,
                    top - 12.,
                    s * 223.,
                    top - 13.,
                    s * 228.,
                    top - 67.,
                ],
                &[s * 237., top - 149.],
                &[s * 151., top - 158.],
                &[s * 143., top - 71.],
            ],
            WHITE,
            1.,
        );
        d.curve(
            &[
                &[s * 155., top - 157.],
                &[s * 155., e + 80., s * 155., e + 46., s * 149., e + 14.],
                &[s * 139., e - 42., s * 221., e - 58., s * 226., e - 6.],
                &[s * 233., e + 60., s * 225., e + 122., s * 224., top - 150.],
            ],
            WHITE,
            1.,
        );
        let low = if p.name == "back" { -11. } else { 0. };
        d.bar(x - 40., low, 80., rest - low, 6., WHITE);
        d.bar(x - 46., rest - 14., 92., 13., 6., BLACK);
    }
    d.bar(-304., -19., 608., 19., 2., WHITE);
    for right in [false, true] {
        keyboard(&mut d, p, right, true);
        hand(&mut d, p, right);
    }
    d.save(&format!("{}-front", p.name))
}

fn side(p: &Posture) -> Result<()> {
    let (z, e, floor) = (p.shoulder, p.elbow, p.floor);
    let lean = p.name == "back";
    let (tip, home, rest) = (p.tip[1], p.home[1], p.rest[1]);
    // Of the desk.
    let end = if lean { 735. } else { 635. };
    let mut d = Drawing::new(
        [-250., floor - 25., end + 15., z + 325.],
        (end + 265.) / 3.6,
    );
    // The back leans by 15 degrees.
    let hip = if lean { 123. } else { 0. };
    let belt = p.seat.map_or(z - 438., |seat| seat + 151.);
    d.line(&[[-240., floor], [end + 5., floor]], 0.8);
    if let Some(seat) = p.seat {
        let foot = floor + if lean { 19. } else { 0. };
        d.line(&[[hip - 70., seat - 16.], [hip - 82., seat + 60.]], 4.);
        d.curve(
            &[
                &[hip - 104., seat + 50.],
                &[-116., z - 102., -155., z - 23., -124., z - 20.],
                &[-100., z - 20.],
                &[hip - 66., seat + 167., hip - 70., seat + 46.],
                &[hip - 104., seat + 50.],
            ],
            WHITE,
            1.,
        );
        d.bar(hip - 101., seat - 32., 395., 32., 12., WHITE);
        d.bar(hip + 32., seat - 75., 78., 43., 9., BLACK);
        d.bar(hip + 51., floor + 38., 39., seat - floor - 99., 4., WHITE);
        d.line(
            &[
                [hip - 99., floor + 39.],
                [hip + 70., floor + 60.],
                [hip + 218., floor + 39.],
            ],
            3.,
        );
        for x in [hip - 98., hip + 218.] {
            d.dot(x, floor + 19., 17., BLACK);
        }
        if lean {
            d.bar(hip + 330., floor, 215., 19., 6., BLACK);
        }
        d.curve(
            &[
                &[hip - 78., belt + 11.],
                &[
                    hip - 89.,
                    seat + 37.,
                    hip - 70.,
                    seat + 3.,
                    hip + 1.,
                    seat + 3.,
                ],
                &[
                    hip + 266.,
                    seat + 4.,
                    hip + 320.,
                    seat + 26.,
                    hip + 340.,
                    seat + 51.,
                ],
                &[
                    hip + 359.,
                    seat - 48.,
                    hip + 348.,
                    foot + 168.,
                    hip + 376.,
                    foot + 57.,
                ],
                &[hip + 431., foot + 57.],
                &[
                    hip + 444.,
                    seat - 20.,
                    hip + 452.,
                    seat + 71.,
                    hip + 416.,
                    seat + 96.,
                ],
                &[
                    hip + 406.,
                    seat + 106.,
                    hip + 265.,
                    seat + 101.,
                    hip + 83.,
                    belt - 18.,
                ],
                &[hip - 78., belt + 11.],
            ],
            WHITE,
            1.,
        );
        d.curve(
            &[
                &[hip + 375., foot + 61.],
                &[hip + 430., foot + 61.],
                &[
                    hip + 467.,
                    foot + 41.,
                    hip + 531.,
                    foot + 39.,
                    hip + 531.,
                    foot + 7.,
                ],
                &[hip + 366., foot + 6.],
                &[hip + 366., foot + 34., hip + 375., foot + 61.],
            ],
            WHITE,
            1.,
        );
    } else {
        for a in [56., -13.] {
            d.curve(
                &[
                    &[a - 82., belt + 40.],
                    &[
                        a - 96.,
                        belt - 182.,
                        a - 45.,
                        floor + 589.,
                        a - 42.,
                        floor + 447.,
                    ],
                    &[
                        a - 65.,
                        floor + 360.,
                        a - 44.,
                        floor + 215.,
                        a - 37.,
                        floor + 62.,
                    ],
                    &[a + 28., floor + 62.],
                    &[
                        a + 65.,
                        floor + 372.,
                        a + 96.,
                        belt - 229.,
                        a + 71.,
                        belt + 30.,
                    ],
                    &[a - 82., belt + 40.],
                ],
                WHITE,
                1.,
            );
            d.curve(
                &[
                    &[a - 38., floor + 66.],
                    &[a + 28., floor + 66.],
                    &[
                        a + 70.,
                        floor + 30.,
                        a + 149.,
                        floor + 44.,
                        a + 149.,
                        floor + 5.,
                    ],
                    &[a - 45., floor + 5.],
                    &[a - 45., floor + 45., a - 38., floor + 66.],
                ],
                WHITE,
                1.,
            );
        }
    }
    let neck = if lean { -21. } else { 5. };
    d.curve(
        &[
            &[-70., z - 4.],
            &[neck - 40., z + 60.],
            &[neck - 38., z + 123.],
            &[neck + 52., z + 106.],
            &[neck + 39., z + 41.],
            &[78., z - 23.],
        ],
        WHITE,
        1.,
    );
    let h = neck + 8.;
    d.curve(
        &[
            &[h - 70., z + 119.],
            &[h - 145., z + 292., h + 52., z + 320., h + 82., z + 209.],
            &[h + 87., z + 181., h + 93., z + 104., h + 59., z + 76.],
            &[h + 30., z + 63., h - 41., z + 90., h - 70., z + 119.],
        ],
        WHITE,
        1.,
    );
    d.curve(
        &[
            &[-66., z + 12.],
            &[-137., z - 15., -115., z - 154., -90. + hip * 0.3, z - 259.],
            &[
                hip - 84.,
                belt + 151.,
                hip - 126.,
                belt + 60.,
                hip - 100.,
                belt - 20.,
            ],
            &[hip + 82., belt - 27.],
            &[
                hip + 89.,
                belt + 73.,
                hip * 0.47 + 106.,
                z - 224.,
                hip * 0.23 + 102.,
                z - 142.,
            ],
            &[107., z - 24., 81., z - 13., 49., z + 10.],
            &[-11., z - 21., -46., z + 8., -66., z + 12.],
        ],
        WHITE,
        1.,
    );
    // The clamp of the desk holds the stand in front of it.
    let edge = tip + if lean { 79. } else { -205. };
    d.bar(edge, -19., end - edge, 19., 2., WHITE);
    let shoe = if p.seat.is_none() { 16. } else { 0. };
    d.bar(end - 65., floor + shoe, 39., -19. - floor - shoe, 2., WHITE);
    match p.seat {
        None => {
            d.bar(end - 155., floor, 165., 16., 5., BLACK);
            d.bar(edge + 12., 0., 27., rest - 11., 3., WHITE);
            d.bar(edge - 27., rest - 15., 103., 15., 7., BLACK);
        }
        Some(seat) if lean => {
            d.bar(70., seat - 18., 22., rest - seat, 4., WHITE);
            d.bar(-21., rest - 21., 194., 21., 9., BLACK);
        }
        _ => d.bar(edge + 3., 0., 72., rest - 3., 6., BLACK),
    }
    keyboard(&mut d, p, true, false);
    let [xw, zw] = p.wrist;
    d.curve(
        &[
            &[-33., z - 125.],
            &[-44., z - 196., -35., e + 75., -35., e + 25.],
            &[-37., e - 27., -19., e - 30., 18., e - 29.],
            &[103., e - 27., 142., zw - 17., xw, zw - 15.],
            &[
                xw + 36.,
                zw - 13.,
                xw + 57.,
                home + 27.,
                tip - 23.,
                home + 21.,
            ],
            &[tip - 14., home + 18., tip - 12., home + 2., tip, home + 2.],
            &[
                tip + 13.,
                home + 5.,
                tip + 8.,
                home + 30.,
                tip - 9.,
                home + 41.,
            ],
            &[tip - 43., home + 56., xw + 24., zw + 21., xw, zw + 14.],
            &[141., zw + 17., 112., e + 41., 35., e + 34.],
            &[45., z - 125.],
            &[-33., z - 125.],
        ],
        WHITE,
        1.,
    );
    d.curve(
        &[
            &[-68., z - 24.],
            &[-22., z + 25., 34., z + 2., 46., z - 60.],
            &[49., z - 162.],
            &[-50., z - 162.],
            &[-55., z - 85.],
        ],
        WHITE,
        1.,
    );
    d.curve(
        &[
            &[tip - 44., home + 22.],
            &[
                tip - 27.,
                home + 25.,
                tip - 25.,
                home + 12.,
                tip - 18.,
                home + 8.,
            ],
        ],
        NONE,
        0.8,
    );
    d.save(&format!("{}-side", p.name))
}

pub fn write() -> Result<()> {
    for p in &POSTURES {
        front(p)?;
        side(p)?;
    }
    Ok(())
}
