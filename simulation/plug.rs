//! rustc --edition=2024 -O simulation/plug.rs -o plug && ./plug
//! Millimetres. Positive lip = socket projects past face under grip. Axis +y out.
//! USB-IF Type-C 2.5 figs 3-1/3/12/82, ITU P.381 (2012) figs I.3–4.
//! Geometric estimates for conforming pairs, not measurements of contact resistance.
#[path = "../hardware/keyboard-se/ports.rs"]
mod ports;

const N: usize = 100_000;
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 11) as f64 + 0.5) / 9007199254740992.
    }
    // Independent, centred, truncated at three standard deviations.
    fn err(&mut self, limit: f64) -> f64 {
        loop {
            let v =
                (-2. * self.uniform().ln()).sqrt() * (std::f64::consts::TAU * self.uniform()).cos();
            if v.abs() <= 3. {
                return v * limit / 3.;
            }
        }
    }
}
#[derive(Clone, Copy)]
struct Port {
    name: &'static str,
    jack: bool,
    lip: f64,
    next: f64,
    slope: f64,
    height: f64,
    span: f64, // distance from centre registration in x
    neighbour: f64,
}
type Grip = (f64, f64, f64, f64); // width, height, radius, rigid length
const USB: [Grip; 6] = [
    (12.35, 6.5, 3., 25.),
    (12.85, 7., 3., 35.),
    (13., 7., 2., 30.),
    (13., 7., 0., 30.),
    (13., 7.4, 1., 42.),
    (15., 8., 0., 35.),
];
const AUDIO: [Grip; 6] = [
    (7., 7., 3.5, 20.),
    (8., 8., 4., 28.5),
    (9., 9., 4.5, 22.),
    (10., 10., 5., 25.),
    // Additional flush grip assumptions for the plain Pro wall.
    (8.5, 8.5, 4.25, 25.),
    (11., 11., 5.5, 30.),
];
const INF: f64 = 1000.;
#[rustfmt::skip]
const PORTS: [Port; 29] = [
    port("Solid-Air-SE", false, -0.05, 0.19, 0., 6.37, 107., INF),
    port("Split-Air-SE", false, -0.087, 0.19, 0.01047, 6.37, 50., 25.6375),
    port("Split-Air-shared", false, -0.05, 0.19, 0., 6.37, 50., 25.6375),
    port("Solid-Pro-SE", false, -0.057, 0.19, 0.01047, 6.52, 124., INF),
    port("Split-Pro-SE", false, -0.057, 0.19, 0.01047, 6.52, 50., 25.6375),
    port("Air-L", true, 0.416, 0.65, 0.01047, 6.18, 61., INF),
    port("Air-R", true, 0.416, 0.65, 0.01047, 6.18, 76., 25.6375),
    port("Pro-L", true, -0.055, 0.585, 0.01047, 6.336, 61., INF),
    port("Pro-R", true, -0.055, 0.585, 0.01047, 6.336, 76., 25.6375),
    // Level XIAO modules face a 3 degree wedge with 0.6 degree draft.
    port("Solid-Air", false, 0.062, 0.062, -0.04191, 4.325, 0., INF),
    port("Split-Air-L", false, 0.077, 0.077, -0.04191, 4.825, 58., INF),
    port("Split-Air-R", false, 0.077, 0.077, -0.04191, 4.825, 73., INF),
    port("Solid-Pro", false, 0.090, 0.090, -0.04191, 4.325, 0., INF),
    port("Split-Air-4396", false, 0.077, 0.17, -0.04191, 4.825, 73., 145.),
    port("Split-Pro-outlet", false, 0.100, 0.19, 0.01047, 6.53, 73., 144.),
    port("Split-Pro-L", false, 0.090, 0.090, -0.04191, 4.325, 58., INF),
    port("Split-Pro-R", false, 0.090, 0.090, -0.04191, 4.325, 72., 144.),
    // keyboard_120::desk(frame.level(...)) at y=82.40+12.004 for both XIAOs and 94.55 for the outlet.
    port("Solid-120", false, -0.055, -0.055, 0.01047, 4.3366, 0., INF),
    port("Split-120-L", false, -0.055, -0.055, 0.01047, 4.3366, 56., INF),
    port("Split-120-R", false, -0.055, -0.055, 0.01047, 4.3366, 70., 142.65),
    port("Solid-120-1.60", false, -0.052, -0.052, 0.01047, 4.0372, 0., INF),
    port("Split-120-L-1.60", false, -0.052, -0.052, 0.01047, 4.0372, 56., INF),
    port("Split-120-R-1.60", false, -0.052, -0.052, 0.01047, 4.0372, 70., 142.65),
    port("Split-120-outlet", false, 0.086, 0.19, 0.01047, 5.6183, 73., 142.65),
    // The wired 120: first with the mouth in a plain wall, then as designed. Axis at y=94.40 and 95.09.
    port("Solid-120-SE", false, -0.072, 0.19, 0.01047, 5.607, 124.1875, INF),
    port("Split-120-SE", false, -0.072, 0.19, 0.01047, 6.207, 64.65625, 140.15),
    port("SE-120-L", true, 0.08, 0.62, 0.01047, 6.03, 61.2, INF),
    port("SE-120-R", true, 0.08, 0.62, 0.01047, 6.03, 75.5, 140.15),
    port("Page-Turner-Air", false, -0.50, -0.50, 0., 4.775, 10., INF),
];
const fn port(
    name: &'static str,
    jack: bool,
    lip: f64,
    next: f64,
    slope: f64,
    height: f64,
    span: f64,
    neighbour: f64,
) -> Port {
    Port {
        name,
        jack,
        lip,
        next,
        slope,
        height,
        span,
        neighbour,
    }
}
fn support((w, h, r, _): Grip, yaw: f64, pitch: f64) -> f64 {
    (w / 2. - r) * yaw.abs() + (h / 2. - r) * pitch.abs() + r * yaw.hypot(pitch)
}
fn trial(p: Port, g: Grip, after: bool) {
    let mut rng = Rng(20270102);
    let mut need = Vec::with_capacity(N);
    let mut counts = [0; 8];
    let mut rise = Vec::with_capacity(N);
    let changed = after && p.next != p.lip;
    // The earlier right-hand seats were adjacent. The revised USB-C sits at the outer end.
    let p = if changed
        && matches!(
            p.name,
            "Split-Air-SE" | "Split-Air-shared" | "Split-Pro-SE" | "Air-R" | "Pro-R"
        ) {
        Port {
            span: if p.jack {
                p.span
            } else {
                ports::HOST_X - 166.6875 / 2.
            },
            neighbour: ports::HOST_X - ports::LINK_X,
            ..p
        }
    } else if changed && matches!(p.name, "Solid-Air-SE" | "Solid-Pro-SE") {
        Port {
            span: ports::SOLID_X - 285.75 / 2.,
            ..p
        }
    } else {
        p
    };
    let lip = if changed { p.next } else { p.lip };
    let recessed = changed && !matches!(p.name, "Pro-L" | "Pro-R" | "SE-120-L" | "SE-120-R");
    let slope = if recessed { 0. } else { p.slope };
    let level = p.slope < 0. || p.name == "Page-Turner-Air";
    // Rear depth is under 100 mm. Optional extra warp sensitivity across the full wedge.
    let sls = if std::env::args().any(|s| s == "--warp") && p.name != "Page-Turner-Air" {
        0.38
    } else {
        0.30
    };
    let (w, h, _, long) = g;
    // Cliff FC68122C has 16.8 mm to the grip, including the nominal 14 mm pin.
    let neck = if p.jack && w == 8. { 2.8 } else { 0. };
    // Seeed XIAO nRF52840 v15 STEP: CHAMFER9 to CUT-EXTRUDE5 = 12.004 - 6.704.
    // A short receptacle needs the physical stop here, not the system reference.
    let xiao =
        level && p.name != "Split-Air-4396" || p.name.contains("120") && !p.name.ends_with("outlet") && !p.name.contains("SE");
    let depth = if xiao { 5.30 } else { 6.20 };
    let raised = p.name.contains("120");
    let tilt = if level {
        0.
    } else if raised {
        // The halves on a cable stand 0.6 mm higher at the rear.
        let split = p.jack || p.name == "Split-120-SE";
        3_f64.to_radians() + (if split { 1.6_f64 } else { 1. } / 94.).atan()
    } else {
        0.0524
    };
    // The opening is halfway between the two axes. Desk height already includes the module thickness.
    let offset = if raised && xiao {
        if p.name.ends_with("1.60") {
            0.15
        } else {
            -0.15
        }
    } else {
        0.
    };
    let old = p.name == "Split-Air-SE" && !after;
    let (ow, oh, or) = if old {
        (9.80, 4.10, 1.60)
    } else {
        (10.36, 4.22, 1.72)
    };
    let jack_r = if p.name.starts_with("Air-") {
        2.81
    } else if p.name.starts_with("SE-120-") {
        2.93
    } else {
        2.83
    };
    let shift = if p.jack { 0.20 } else { 0.15 };
    // Screws constrain board travel even when the routed edge is off-centre.
    let sample = |rng: &mut Rng, wall, part| {
        rng.err(wall)
            + (rng.err(0.30) + rng.err(0.20)).clamp(-0.30, 0.30)
            + rng.err(0.10)
            + rng.err(part)
    };
    for _ in 0..N {
        let x = sample(
            &mut rng,
            if p.span > 100. { 0.004 * p.span } else { 0.30 },
            0.10,
        );
        let y = sample(&mut rng, sls, shift);
        let z = rng.err(0.30)
            + rng.err(0.20)
            + rng.err(0.10)
            + rng.err(if p.jack { 0.20 } else { 0.10 })
            + if p.name == "Page-Turner-Air" {
                if rng.uniform() < 0.5 { 0.175 } else { -0.175 }
            } else {
                0.
            };
        let pitch = rng.err(0.6).to_radians();
        let yaw = rng.err(0.6).to_radians();
        let overhang = if p.jack {
            neck
        } else {
            (6.65 + rng.err(0.10) - rng.uniform() * 0.04) - (depth + rng.err(0.20))
        };
        // The grip may reach the bevel before it reaches the seat floor.
        let bevel = if !recessed {
            0.
        } else if p.jack {
            (x.hypot(z) + w / 2. - 5.8).max(0.) * 0.30
        } else {
            let r = g.2;
            let dx = x.abs() + w / 2. - r - 7.4;
            let dz = z.abs() + h / 2. - r - 3.7;
            let corner = dx.max(0.).hypot(dz.max(0.)) + dx.max(dz).min(0.);
            (corner + r - 1.3).max(0.) * 0.23
        };
        let free = lip + overhang - y - support(g, yaw, pitch - slope) - slope * z - bevel;
        let angle = tilt + pitch;
        let desk = p.height - z - h / 2. + angle * overhang + angle.min(0.) * long;
        let near = p.neighbour
            - w / 2.
            - (if p.jack { 7.5 } else { 5. })
            - x.abs()
            - long * yaw.abs()
            - 1.5;
        // At both ends of the lead-in. A convex aperture contains the segment between.
        let (ex, ez) = (rng.err(0.04), rng.err(0.04));
        let (ax, az) = (rng.err(2.).to_radians(), rng.err(2.).to_radians());
        let bore = rng.err(0.30);
        let rad = if p.jack {
            1.75 + rng.err(0.025)
        } else {
            1.20 + rng.err(0.015)
        };
        let half = 4.125 + rng.err(0.015);
        let mut blocked = near < 0.;
        for (i, sign) in [-1., 1.].iter().enumerate() {
            let hit = [0., 1.5].iter().any(|t| {
                let a = (x + sign * ex + t * (ax + yaw)).abs();
                let b = (z + offset + sign * ez + t * (az + pitch)).abs();
                if p.jack {
                    a.hypot(b) + rad > jack_r + bore
                } else {
                    (a + half - rad - ow / 2. + or)
                        .max(0.)
                        .hypot((b - oh / 2. + or).max(0.))
                        + rad
                        > or + bore
                }
            });
            counts[3 + i] += usize::from(hit);
            blocked |= hit;
        }
        rise.push(if blocked || free < 0. {
            INF
        } else {
            (-desk).max(0.)
        });
        blocked |= desk < 0.;
        counts[5] += usize::from(free < 0.);
        counts[6] += usize::from(desk < 0.);
        counts[7] += usize::from(near < 0.);
        // Shortest signal land minus furthest plug spring, retaining >0.127 wipe.
        // Audio: Ring 2 ends at 5.5−0.2 vs spring at 4.35+0.7.
        let reserve = if p.jack { 0.25 } else { 3.35 - 2.74 - 0.127 };
        counts[if blocked || free <= -reserve {
            2
        } else if free < 0. {
            1
        } else {
            0
        }] += 1;
        need.push(if blocked { INF } else { lip - free });
    }
    assert_eq!(counts[..3].iter().sum::<usize>(), N);
    let q = *need
        .select_nth_unstable_by(N * 999 / 1000 - 1, f64::total_cmp)
        .1;
    let worst = lip + (if p.jack { neck } else { 6.51 - depth - 0.20 })
        - sls
        - 0.40
        - shift
        - support(g, 0.010473, 0.010473 + slope.abs())
        - slope.abs();
    print!("{},{w}x{h}r{},{after}", p.name, g.2);
    for n in counts {
        print!(",{:.3}", n as f64 * 100. / N as f64);
    }
    let gap = if q == INF {
        f64::INFINITY
    } else {
        q + if p.jack { neck } else { 6.65 - depth }
    };
    let lift = *rise
        .select_nth_unstable_by(N * 999 / 1000 - 1, f64::total_cmp)
        .1;
    let lift = if lift == INF { f64::INFINITY } else { lift };
    println!(",{gap:.4},{worst:.4},{lift:.4}");
}
fn main() {
    assert!((support(USB[5], 1., 1.) - 11.5).abs() < 1e-9);
    assert!((support(AUDIO[3], 3., 4.) - 25.).abs() < 1e-9);
    println!(
        "port,grip,after,full,partial,fail,rim0,rim180,wall,desk,neighbour,gap999,axial_corner,rise999"
    );
    for p in PORTS {
        let grips = match p.name {
            "Pro-L" | "Pro-R" | "SE-120-L" | "SE-120-R" => &AUDIO[..],
            _ if p.jack => &AUDIO[..4],
            _ => &USB[..],
        };
        for &g in grips {
            trial(p, g, false);
            if p.next != p.lip {
                trial(p, g, true);
            }
        }
    }
}
