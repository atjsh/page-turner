//! Pro enclosure with a closed floor and the SE ports. Same switch, plate and cap frame.
#[path = "../../../keyboard-se/grip.rs"]
#[allow(dead_code)]
mod grip;
use crate::{
    Job,
    board::{self, Board},
    button,
    places::*,
    plan,
    se::BUTTON,
    support,
};
use anyhow::{Result, ensure};
use cad::{C, M, Shape as _, block, port, prism, sweep, union, write};
use keyboard::{cyl, moves};
use keyboard_pro::{
    case::{self, Unit},
    check,
    mx::{BOARD, THICK},
    prints,
};
/// Lower side of the board, and the axes of the ports.
pub const LOW: f64 = BOARD - THICK;
pub const USB_Z: f64 = LOW - 1.63;
pub const JACK_Z: f64 = LOW - 1.85;
/// Radius of the head of a case screw. The guide asks for a driver of 3 mm, which is thinner.
const SCREW_HEAD: f64 = 1.6;

fn board(b: &Board) -> M {
    let mut outline = C::from_simple_polygon(&b.edge);
    for p in &b.parts {
        for q in &p.pads {
            if let Some([w, h]) = q.drill {
                let (x, y) = (p.at[0] + q.at[0], p.at[1] + q.at[1]);
                let disc = C::circle(w / 2., 48);
                let slot = if w == h {
                    disc
                } else {
                    let d = (h - w) / 2.;
                    (&disc.translate(0., d) + &disc.translate(0., -d)).hull()
                };
                outline = &outline - &slot.translate(x, y);
            }
        }
    }
    prism(&outline, LOW, BOARD)
}
/// A round solid in line with the jack.
pub fn along(x: f64, r: f64, y: f64, end: f64) -> M {
    M::cylinder(end - y, r, r, 96, false)
        .rotate(-90., 0., 0.)
        .translate(x, y, JACK_Z)
}
fn electronics(b: &Board) -> M {
    let r = b.r;
    let mut parts = vec![];
    for p in &b.parts {
        let ([x, y], [w, d, h]) = (p.at, p.body);
        if w > 0. && !p.id.starts_with('J') {
            parts.push(block(
                x - w / 2.,
                x + w / 2.,
                y - d / 2.,
                y + d / 2.,
                LOW - h,
                LOW,
            ));
        }
    }
    let shell = port(0., USB_Z, 8.94, 3.26, -7.35, 0., 1.3);
    parts.push(
        shell
            .rotate(0., 0., if r == 0 { -90. } else { 0. })
            .translate(USB[r], MOUTH[r], 0.),
    );
    if r != SOLID {
        let x = LINK[r];
        let jack = block(x - 3.35, x + 2.95, RIM - 14., RIM - 1.9, LOW - 3.7, LOW);
        parts.push(&(&jack + &along(x, 2.5, RIM - 2.8, RIM)) - &along(x, 1.8, RIM - 13., RIM + 1.));
    }
    union(&parts)
}
pub fn build(b: &Board) -> Result<(Unit<'static>, Vec<P>)> {
    let r = b.r;
    let mut u = case::assemble(design(r), Some((board(b), keys(r))))?;
    let mut keep: Vec<_> = board::rooms(b).into_iter().map(|p| p.1).collect();
    keep.extend(real(r).flat_map(plan::stand));
    for &[x, y] in SCREWS[r] {
        keep.push([x - 3.5, x + 5., y - 3.5, y + 3.5]);
    }
    if r != SOLID {
        let x = LINK[r];
        keep.push([x - 4., x + 4., RIM - 17., RIM]);
    }
    let posts = support::supports(r, design(r).width(), &b.edge, &keep, &[]);
    let roots: Vec<_> = posts
        .iter()
        .map(|&[x, y]| {
            cyl(
                x,
                y,
                support::POST,
                u.site.case.frame.floor(y) + 0.6,
                LOW - 0.1,
            )
        })
        .collect();
    u.base.add(&union(&roots));
    if r != 0 {
        let x = USB[r];
        u.base
            .cut(&block(x - 6., x + 6., 91., 93.34, LOW - 0.35, BOARD + 0.35));
        u.base.cut(&grip::usb(x, USB_Z, grip::USB_FACE));
        u.base.cut(&port(x, USB_Z, 10.36, 4.22, 90., 98., 1.72));
    }
    if r != SOLID {
        let x = LINK[r];
        // Pocket for the shoulder, entirely behind the plain rear wall.
        u.base.cut(&block(
            x - 3.7,
            x + 3.3,
            90.,
            RIM - 1.6,
            LOW - 4.,
            LOW + 0.3,
        ));
        u.base.cut(&along(x, 2.83, 90., 98.));
    }
    u.bought.insert("electronics".into(), electronics(b));
    Ok((u, posts))
}
fn pieces(u: &Unit) -> cad::Parts {
    let mut parts = u.bought.clone();
    for (name, q) in [("base", &u.base), ("deck", &u.deck), ("board", &u.board)] {
        parts.insert(name.into(), q.clone());
    }
    parts
}
fn close(u: &Unit, r: usize) -> sweep::Report {
    let moving = sweep::except(&pieces(u), &["base", "nuts", "screws"]);
    let q = sweep::joined(&moving).trim_by_plane([0., 0., -1.], -1.6);
    // Rotate about the rear wall. First the toes clear their ledges, then the ports enter.
    let approach = if r == SOLID { -2.65 } else { -3.35 };
    let way = [
        [-10., 0., approach, 14.],
        [-10., 0., approach, 0.25],
        [-10., 0., -0.95, 0.19],
        [-8., 0., -0.65, 0.15],
        [-4., 0., -0.32, 0.08],
        [0., 0., 0., 0.],
    ];
    moves::path(
        "Closing",
        &q,
        [0., 93.4, USB_Z],
        &sweep::steps(&way, 40),
        [("base".into(), u.base.clone())].into(),
    )
}
pub fn run(r: usize, job: &Job) -> Result<()> {
    let b = Board::new(r)?;
    let (u, posts) = build(&b)?;
    let f = u.site.case.frame;
    let dir = root(r).join("enclosure/stl");
    let name = side(r);
    let stls: Vec<_> = [("base", &u.base), ("deck", &u.deck)]
        .map(|(kind, q)| {
            (
                dir.join(format!("{}{kind}.stl", prefix(r))),
                prints::rest(&f.world(q)),
            )
        })
        .into();
    match job {
        Job::Prints => {
            std::fs::create_dir_all(&dir)?;
            prints::write(&stls)?
        }
        Job::Caps => {
            let faults = check::keys(&u)?;
            ensure!(faults.is_empty(), "{faults:?}");
        }
        Job::Check => {
            let mut faults = check::clearances(pieces(&u));
            let button = b.parts.iter().find(|p| p.id == BUTTON).expect("a button");
            let gap = button::solids(button, LOW)[1].min_gap(&u.base, 5.);
            println!("BOOT button {gap:.2} mm over the base");
            if gap < button::AIR {
                faults.push("The base comes close to the BOOT button".into());
            }

            // The Pro nut slot roofs and radiused toe edges cross the 0.79 mm grid.
            let thin = [
                [[0, 0, 7390], [21, 96, 0]],
                [[0, 0, 8552], [18, 72, 0]],
                [[0, 0, 12422], [34, 169, 0]],
            ][r];
            for ((file, q), spare) in stls.into_iter().zip(thin) {
                let grid = cad::walls::Grid {
                    tilt: 3.,
                    least: 0.79,
                    spare,
                    ..keyboard::prints::WALLS
                };
                let rep = keyboard::prints::check(&file, &q, &grid)?.0;
                rep.print();
                faults.extend(rep.faults);
            }
            // Require an unbroken 0.8 mm rim at the floor of each seat.
            let rim = |hole: M, wall: M| {
                (&(&wall - &hole) - &u.base).volume() < cad::TOUCH
                    && cad::overlap(&hole, &u.base) < cad::TOUCH
            };
            if r != 0 {
                let (x, y) = (USB[r], MOUTH[r]);
                ensure!(
                    rim(
                        port(x, USB_Z, 10.36, 4.22, y - 1.0, y + 1., 1.72),
                        port(
                            x,
                            USB_Z,
                            11.96,
                            5.82,
                            grip::USB_FACE - 0.80,
                            grip::USB_FACE,
                            2.52
                        ),
                    ),
                    "USB opening or surrounding wall interrupted"
                );
                let grip = block(
                    x - 7.5,
                    x + 7.5,
                    y + 0.11,
                    y + 35.11,
                    USB_Z - 4.,
                    USB_Z + 4.,
                );
                let gap = grip.min_gap(&(&u.base + &u.deck), 1.);
                println!(
                    "USB grip gap {gap:.3}, desk {:.3}",
                    sweep::low(&f.world(&grip))?[2]
                );
                ensure!(
                    gap > 0.25 && sweep::low(&f.world(&grip))?[2] > 0.,
                    "USB grip does not seat"
                );
            }
            if r != SOLID {
                ensure!(
                    rim(
                        along(LINK[r], 2.83, WALL - 0.9, RIM + 1.),
                        along(LINK[r], 3.63, WALL - 0.80, WALL),
                    ),
                    "3.5 mm opening or surrounding wall interrupted"
                );
                let grip = along(LINK[r], 5.5, RIM, RIM + 30.);
                ensure!(
                    grip.min_gap(&(&u.base + &u.deck), 1.) > 0.50
                        && sweep::low(&f.world(&grip))?[2] > 0.,
                    "3.5 mm plug does not seat"
                );
            }
            for &p in SCREWS[r] {
                let nut = case::fittings::screw(&u.site, p).nut;
                let slide = (&nut + &nut.translate(5.2, 0., 0.)).hull();
                let down = (&nut + &nut.translate(0., 0., 12.))
                    .hull()
                    .translate(5.2, 0., 0.);
                if cad::overlap(&(&slide + &down), &u.base) > cad::TOUCH {
                    faults.push(format!("Nut at {p:?} cannot slide in"));
                }
            }
            let fitted =
                ["switches", "stabilisers", "wire arms"].map(|name| u.bought[name].clone());
            let fitted = &union(&fitted) + &union(&u.stems);
            for &[x, y] in SCREWS[r] {
                let way = |radius| cyl(x, y, radius, case::fittings::HEAD, 20.);
                let gap = way(SCREW_HEAD).min_gap(&fitted, 5.);
                println!(
                    "Screw at [{x}, {y}]: head {gap:.2} mm beside the fitted parts, shaft up to {:.1} mm",
                    2. * (SCREW_HEAD + gap)
                );
                if gap < 0.10 {
                    faults.push(format!(
                        "Screw at [{x}, {y}] cannot go in past the switches"
                    ));
                }
            }
            for fault in &faults {
                println!("{fault}");
            }
            let report = close(&u, r);
            report.print();
            faults.extend(report.faults);
            ensure!(faults.is_empty(), "{} faults", faults.len());
        }
        Job::Models { folder, cut } => {
            let mut parts = pieces(&u);
            let caps: Vec<_> = u.caps.iter().map(|p| p.1.clone()).collect();
            parts.insert("caps".into(), union(&caps));
            parts.insert("stems".into(), union(&u.stems));
            let (x, y) = (USB[r], MOUTH[r]);
            let opening = port(x, USB_Z, 8.45, 2.63, y - 6., y + 1., 1.25);
            let tongue = port(x, USB_Z, 6.7, 0.62, y - 6.2, y - 1.2, 0.3);
            if r != 0 {
                parts.insert(
                    "electronics".into(),
                    &(&parts["electronics"] - &opening) + &tongue,
                );
            }
            std::fs::create_dir_all(folder)?;
            for (kind, q) in parts {
                let q = if let Some(x) = cut {
                    q.trim_by_plane([1., 0., 0.], *x)
                } else {
                    q
                };
                if q.volume() > 0. {
                    write(folder.join(format!("{name}-{kind}.stl")), &f.world(&q))?;
                }
            }
        }
        _ => unreachable!(),
    }
    println!("{name}: {} posts", posts.len());
    Ok(())
}
