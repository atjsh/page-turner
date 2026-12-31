//! Match the shared board outline, drills and retaining lands to the enclosure.
//! Run `cargo run -p pcb-check`. All coordinates here are mm in the floor frame of the case (hardware/keyboard).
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
                && (part.attribute("mountType") == Some("THMT")
                    || part.attribute("refDes") == Some("SW1")),
            "All port parts except the switch must be through hole on the top"
        );
    }
    let want = Rect::new((26., 68.7), (107.5, 92.9));
    let got = outline.bounding_rect().context("No board edges")?;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
    ensure!(
        near(got.min().x, want.min().x)
            && near(got.min().y, want.min().y)
            && near(got.max().x, want.max().x)
            && near(got.max().y, want.max().y)
            && outline.0.len() == 14
            && near(Euclidean.length(outline), 313.),
        "Shared board outline changed"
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
        ("J2", 0..4) => (35.34 - 2.12 * step, 78.63, 1.0),
        ("J3", 0..3) => {
            let (x, y) = [(34.2, 71.1), (34.2, 73.7), (52.7, 71.1)][i];
            (x, y, 1.)
        }
        ("J4", 0..4) => {
            let (x, y) = [(55.45, 71.1), (37.4, 71.1), (59.2, 75.7), (62.2, 75.7)][i];
            (x, y, 1.)
        }
        ("D1", 0..2) => (41.29 + 7.62 * step, 70.55, 0.85),
        ("D2", 0..2) => (59.09 + 7.62 * step, 72.35, 0.85),
        ("C1", 0..2) => (87.75, 72.38 + 2. * step, 0.9),
        ("C2", 0..2) => (79.41, 69.94 + 5. * step, 0.9),
        ("Q1", 0..3) => (75.25, 75.4 - 2.2 * step, 0.9),
        ("R1", 0..2) => (40.02 + 10.16 * step, 73.15, 0.9),
        ("D21", 0..2) => (68.8 + 7.62 * step, 89.7, 0.85),
        ("D22", 0..2) => (63.9 + 7.62 * step, 86.05, 0.85),
        ("R2", 0..2) => (41.7 + 7.62 * step, 91.5, 0.85),
        ("K1", 0..4) => (
            if i < 2 { 58.22 } else { 50.6 },
            if i == 0 || i == 3 { 86.6 } else { 89.14 },
            0.90,
        ),
        ("F1", 0..2) => (100.5, 86.2 + 5. * step, 0.90),
        ("R3", 0..2) => (73.70 + 7.62 * step, 86.78, 0.85),
        ("J1", 0..5) => (84. + 3.3 * step, 85.85, 1.00),
        _ => bail!("Unexpected pad {key}"),
    };
    Ok((Point::new(x, y), d))
}

/// Lands of the power switch on the front.
pub(super) fn land(pin: &str) -> Result<Point> {
    let x = match pin {
        "1" => 34.35,
        "2" => 31.35,
        "3" => 29.85,
        _ => bail!("Unexpected pad SW1.{pin}"),
    };
    Ok(Point::new(x, 87.02))
}

pub(super) fn check(c: &Copper, via_gap: f64, edge_gap: f64) -> Result<()> {
    ensure!(c.holes.len() == 43, "Expected 43 plated lead holes");
    ensure!(
        c.vias.iter().all(|v| (v.1 - 0.15).abs() < 1e-6),
        "Expected vias drilled at 0.30 mm"
    );
    let mut land_gap = f64::INFINITY;
    for (x, y, w, h) in [
        (105., 83., 2., 1.3),
        (78., 91.6, 2., 1.3),
        (52., 85., 3., 5.),
        (102., 85., 3., 5.),
        (43.75, 69.3, 2.7, 7.7),
        (68.45, 69.3, 2.7, 7.7),
        (82.05, 69.3, 2.7, 7.7),
        (26., 82.4, 1.5, 3.4),
        (35.05, 82.4, 1.5, 3.4),
    ] {
        let land = Shape(rect(x, y, x + w, y + h).into(), 0.);
        land_gap = land_gap.min(min_gap(c.pads.iter().chain(&c.vias), &land));
    }
    ensure!(
        land_gap >= 0.30,
        "Pad or via too close to carrier seat ({land_gap:.3} mm)"
    );
    println!(
        "  81.5 x 24.2 x {THICKNESS} mm, one web, {} holes, {} vias",
        c.holes.len(),
        c.vias.len()
    );
    println!(
        "  Minimum gaps (mm): seat {land_gap:.3}, edge {edge_gap:.3}, via drill to pad {via_gap:.3}"
    );
    Ok(())
}
