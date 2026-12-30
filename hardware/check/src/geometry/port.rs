//! Match the right-port outline, drills and retaining lands to the enclosure.
//! Run `cargo run -p pcb-check`. All coordinates here are desk mm.
use super::{Copper, Shape, attr, min_gap, rect};
use anyhow::{Context, Result, bail, ensure};
use geo::{BoundingRect, Euclidean, Length, MultiLineString, Point, Rect};
use roxmltree::Document;

const THICKNESS: f64 = 1.60;
pub(crate) const WIRE_END: f64 = 1.60 + THICKNESS + 0.40; // Seat, board and wire centre above the pad.

pub(super) fn outline_and_stackup(doc: &Document, outline: &MultiLineString) -> Result<()> {
    let stack = doc
        .descendants()
        .find(|n| n.has_tag_name("Stackup"))
        .context("Missing stackup")?;
    ensure!(
        (attr(stack, "overallThickness")? - THICKNESS).abs() < 1e-6,
        "Carrier thickness changed"
    );
    for part in doc.descendants().filter(|n| n.has_tag_name("Component")) {
        ensure!(
            part.attribute("layerRef") == Some("F.Cu")
                && part.attribute("mountType") == Some("THMT"),
            "All port parts must be through hole on the top"
        );
    }
    // Four edges that fill the box and are as long as its sides leave no room for an opening.
    let want = Rect::new((21., 83.), (116., 92.9));
    let got = outline.bounding_rect().context("No board edges")?;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
    ensure!(
        near(got.min().x, want.min().x)
            && near(got.min().y, want.min().y)
            && near(got.max().x, want.max().x)
            && near(got.max().y, want.max().y)
            && outline.0.len() == 4
            && near(
                Euclidean.length(outline),
                2. * (want.width() + want.height())
            ),
        "The board must be a plain 95 x 9.9 mm rectangle"
    );
    Ok(())
}

/// Axial pin 1 is the left lead, on D21 and D22 the cathode. K1 pin 1 is its front right pin.
pub(crate) fn drill(key: &str) -> Result<(Point, f64)> {
    let (part, pin) = key.split_once('.').context("Expected reference.pin")?;
    let i = pin
        .parse::<usize>()?
        .checked_sub(1)
        .context("Invalid pin")?;
    let step = i as f64;
    let (x, y, d) = match (part, i) {
        ("J2", 0..4) => (22.2 + 2.12 * step, 84.2, 0.90),
        ("D21", 0..2) => (31.5 + 7.62 * step, 89.6, 0.85),
        ("D22", 0..2) => (31.5 + 7.62 * step, 86.4, 0.85),
        ("R2", 0..2) => (41. + 7.62 * step, 90.7, 0.85),
        ("K1", 0..4) => (
            if i < 2 { 58.22 } else { 50.6 },
            if i == 0 || i == 3 { 86.6 } else { 89.14 },
            0.90,
        ),
        ("F1", 0..2) => (100.5, 86.2 + 5. * step, 0.90),
        ("R1", 0..2) => (66. + 7.62 * step, 87.6, 0.85),
        ("J1", 0..5) => (84. + 3.3 * step, 85.85, 1.00),
        _ => bail!("Unexpected pad {key}"),
    };
    Ok((Point::new(x, y), d))
}

pub(super) fn check(c: &Copper, via_gap: f64, edge_gap: f64) -> Result<()> {
    ensure!(c.holes.len() == 23, "Expected 23 plated lead holes");
    ensure!(
        c.vias.len() == 10 && c.vias.iter().all(|v| (v.1 - 0.15).abs() < 1e-6),
        "Expected 10 vias drilled at 0.30 mm"
    );
    let mut land_gap = f64::INFINITY;
    for (x, y) in [(29.8, 83.0), (24.8, 91.6), (105.0, 83.0), (78.0, 91.6)] {
        let land = Shape(rect(x, y, x + 2., y + 1.3).into(), 0.);
        land_gap = land_gap.min(min_gap(c.pads.iter().chain(&c.vias), &land));
    }
    ensure!(
        land_gap >= 0.30,
        "Pad or via too close to carrier seat ({land_gap:.3} mm)"
    );
    println!(
        "  95 x 9.9 x {THICKNESS} mm, no openings, {} holes, {} vias",
        c.holes.len(),
        c.vias.len()
    );
    println!(
        "  Minimum gaps (mm): seat {land_gap:.3}, edge {edge_gap:.3}, via drill to pad {via_gap:.3}"
    );
    Ok(())
}
