//! Match right-port drills, carrier slots and retaining lands to the enclosure.
//! Run `cargo run -p pcb-check`. All coordinates here are desk mm.
use super::{Copper, Shape, attr, rect};
use anyhow::{Context, Result, bail, ensure};
use geo::{Distance, Euclidean, MultiLineString, Point};
use roxmltree::Document;

const SLOTS: [f64; 5] = [21.75, 40.3625, 59.4125, 78.4625, 97.5125];

// Each expected segment must occur exactly once. Compare the arc midpoint
// too, so the wrong quadrant cannot pass an endpoint-only test.
fn profile(outline: &MultiLineString) -> Result<()> {
    let mut remaining: Vec<_> = outline.iter().collect();
    let mut edge = |a: (f64, f64), b: (f64, f64), mid: Option<(f64, f64)>| -> Result<()> {
        let near = |p: Point, q| Euclidean.distance(p, Point::from(q)) < 1e-5;
        let index = remaining
            .iter()
            .position(|l| {
                let (p, q) = (Point::from(l.0[0]), Point::from(*l.0.last().unwrap()));
                ((near(p, a) && near(q, b)) || (near(p, b) && near(q, a)))
                    && match mid {
                        Some(m) => l.0.len() > 2 && near(l.0[l.0.len() / 2].into(), m),
                        None => l.0.len() == 2,
                    }
            })
            .with_context(|| format!("Expected profile from {a:?} to {b:?}"))?;
        remaining.swap_remove(index);
        Ok(())
    };
    let (y, r) = (80.5755, 0.50);
    let (low, high) = (y - 2.4, y + 2.4);
    let outer = [
        (21., low),
        (21., 73.5),
        (112., 73.5),
        (112., 92.9),
        (21., 92.9),
        (21., high),
    ];
    for p in outer.windows(2) {
        edge(p[0], p[1], None)?;
    }
    let d = r * std::f64::consts::FRAC_1_SQRT_2;
    for (i, x) in SLOTS.into_iter().enumerate() {
        // The first opening is a 3.85 mm notch ending in two fillets.
        for yy in [low, high] {
            edge(
                (if i == 0 { 21. } else { x - 2.6 }, yy),
                (x + 2.6, yy),
                None,
            )?;
        }
        for sign in [-1., 1.] {
            if sign < 0. && i == 0 {
                continue;
            }
            let a = x + sign * 2.6;
            let b = a + sign * r;
            edge((b, low + r), (b, high - r), None)?;
            edge((a, low), (b, low + r), Some((a + sign * d, low + r - d)))?;
            edge((a, high), (b, high - r), Some((a + sign * d, high - r + d)))?;
        }
    }
    ensure!(remaining.is_empty(), "Unexpected extra Edge.Cuts");
    Ok(())
}

pub(super) fn outline_and_stackup(doc: &Document, outline: &MultiLineString) -> Result<()> {
    let stack = doc
        .descendants()
        .find(|n| n.has_tag_name("Stackup"))
        .context("Missing stackup")?;
    ensure!(
        (attr(stack, "overallThickness")? - 0.80).abs() < 1e-6,
        "Carrier thickness changed"
    );
    for part in doc.descendants().filter(|n| n.has_tag_name("Component")) {
        ensure!(
            part.attribute("layerRef") == Some("F.Cu")
                && part.attribute("mountType") == Some("THMT"),
            "All port parts must be through hole on the top"
        );
    }
    profile(outline)
}

// pin 1 is the front lead for each axial, bottom left for each DIP.
pub(super) fn drill(key: &str) -> Result<(Point, f64)> {
    let (part, pin) = key.split_once('.').context("Expected reference.pin")?;
    let i = pin
        .parse::<usize>()?
        .checked_sub(1)
        .context("Invalid pin")?;
    let index = part
        .get(1..)
        .context("Invalid part prefix")?
        .parse::<usize>()?
        .checked_sub(1)
        .context("Invalid part")?;
    let step = i as f64;
    let (x, y, d) = match part {
        "U1" | "U2" | "K1" => {
            let (cx, n) = match part {
                "U1" => (34.70, 4),
                "U2" => (53.75, 4),
                _ => (72.35, 2),
            };
            ensure!(i < 2 * n, "Invalid DIP pin {key}");
            let front = i < n;
            let col = if front { i } else { 2 * n - i - 1 };
            (
                cx + 2.54 * (col as f64 - (n - 1) as f64 / 2.),
                if front { 84.24 } else { 91.86 },
                0.90,
            )
        }
        "Q1" | "Q2" => ([75.85, 93.4][index] + step * 2.25, 84.50, 0.95),
        "F1" => (105. + 5. * step, 77.4, 0.90),
        "J1" => (108.16 + 2.54 * step, 74.95, 1.00),
        "J2" => (22.2 + 2.12 * step, 74.95, 0.90),
        p if p.starts_with('R') => {
            let xs = [
                33., 50.1, 35.9, 44.81, 52.58, 55.06, 63.95, 67.5, 85.6, 70.3, 83.05,
            ];
            (
                *xs.get(index).context("Unexpected resistor")?,
                74.90 + step * 7.62,
                0.85,
            )
        }
        p if p.starts_with('C') => {
            let xs = [28., 47.05, 73.2, 88.65];
            (
                *xs.get(index).context("Unexpected capacitor")?,
                (if index < 2 { 82.85 } else { 74.90 }) + step * 7.62,
                0.85,
            )
        }
        _ => bail!("Unexpected pad {key}"),
    };
    Ok((Point::new(x, y), d))
}

pub(super) fn check(c: &Copper, via_gap: f64, edge_gap: f64) -> Result<()> {
    ensure!(c.holes.len() == 64, "Expected 64 plated lead holes");
    ensure!(
        c.vias.len() == 17 && c.vias.iter().all(|v| (v.1 - 0.15).abs() < 1e-6),
        "Expected 17 vias drilled at 0.30 mm"
    );
    let mut land_gap = f64::INFINITY;
    for (x, y) in [(29.8, 73.5), (24.8, 91.6), (90.5, 73.5), (90.5, 91.6)] {
        let land = Shape(rect(x, y, x + 2., y + 1.3).into(), 0.);
        for pad in c.pads.iter().chain(&c.vias) {
            land_gap = land_gap.min(pad.gap(&land));
        }
    }
    ensure!(
        land_gap >= 0.30,
        "Pad or via too close to carrier seat ({land_gap:.3} mm)"
    );
    println!(
        "  91 x 19.4 x 0.8 mm, 5 openings, {} holes, {} vias",
        c.holes.len(),
        c.vias.len()
    );
    println!(
        "  Minimum gaps (mm): seat {land_gap:.3}, edge {edge_gap:.3}, via drill to pad {via_gap:.3}"
    );
    Ok(())
}
