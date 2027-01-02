//! Continuous insertion against exported solids. Each line on stdin carries a label,
//! an STL path, mouth x/y/z, frame elevation and pitch, and True for a round jack, XIAO for Seeed USB, False for standard USB.
use cad::{M, TOUCH, block, overlap, port, read};
fn main() -> anyhow::Result<()> {
    println!("port,nominal_rim,nominal_grip,axial_grip,rim0_corners,rim180_corners,grip_corners");
    for line in std::io::stdin().lines() {
        let line = line?;
        let fields: Vec<_> = line.split_whitespace().collect();
        let [name, path, x, y, z, h, tilt, kind] = fields[..] else {
            anyhow::bail!("expected name path x y z height tilt jack")
        };
        let jack = kind == "True";
        let xiao = kind == "XIAO";
        anyhow::ensure!(jack || xiao || kind == "False", "unknown connector {kind}");
        let depth = if xiao { 5.30 } else { 6.20 };
        let x: f64 = x.parse()?;
        let base = read(path)?
            .translate(0., 0., -h.parse::<f64>()?)
            .rotate(-tilt.parse::<f64>()?, 0., 0.)
            .translate(-x, -y.parse::<f64>()?, -z.parse::<f64>()?);
        let wall = &base ^ &block(-11., 11., -2., 2., -7., 7.);
        anyhow::ensure!(wall.volume() > 10., "no rim at {name}");
        // A convex shaft or handle swept outward along its axis extends to the start plane.
        let round = |r, from| {
            M::cylinder(45. - from, r, r, 96, false)
                .rotate(-90., 0., 0.)
                .translate(0., from, 0.)
        };
        let grip = |adverse| {
            if jack {
                round(5., if adverse { -0.90 } else { 0. })
            } else {
                block(
                    -7.5,
                    7.5,
                    if adverse {
                        6.51 - depth - 0.20 - 0.85
                    } else {
                        6.65 - depth
                    },
                    45.,
                    -4.,
                    4.,
                )
            }
        };
        let tip = |adverse| {
            if jack {
                round(if adverse { 2.075 } else { 1.75 }, -15.5)
            } else if adverse {
                // Grow by the maximum bore error, equivalent to shrinking the opening.
                port(0., 0., 8.88, 3.03, -depth - 1.1, 45., 1.5149)
            } else {
                port(0., 0., 8.25, 2.40, -depth, 45., 1.1999)
            }
        };
        let hits = |m: &M| usize::from(overlap(m, &wall) > TOUCH);
        let mut rims = [0; 2];
        let mut grips = 0;
        let dx = if name.starts_with("Solid-Pro-SE") {
            0.996
        } else if name.starts_with("Solid-Air-SE") {
            0.928
        } else {
            0.8
        };
        let dz = if jack {
            0.80
        } else if name == "Page-Turner-Air" {
            0.875
        } else {
            0.70
        };
        let (shaft, body) = (tip(true), grip(true));
        anyhow::ensure!(
            shaft.volume() > 400. && tip(false).volume() > 400.,
            "empty sweep"
        );
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                grips += hits(
                    &body
                        .rotate(0.6 * b, 0., -0.6 * a)
                        .translate(a * dx, 0., b * dz),
                );
                for (i, flip) in [-0.04, 0.04].into_iter().enumerate() {
                    rims[i] += hits(&shaft.rotate(-2.6 * b, 0., 2.6 * a).translate(
                        a * dx + flip,
                        0.,
                        b * dz + flip,
                    ));
                }
            }
        }
        println!(
            "{name},{},{},{},{},{},{grips}",
            hits(&tip(false)),
            hits(&grip(false)),
            hits(&body),
            rims[0],
            rims[1]
        );
    }
    Ok(())
}
