//! Vias with their hole in a solder pad or at its edge: an open hole draws the solder away from the joint.
use anyhow::{Context, Result};
use lexpr::Value;
use pcb_check::{Board, Pad, Part, all, at, field};
use std::{collections::BTreeSet, fs, path::Path};

/// Rounding of the places in a board file.
const PLAY: f64 = 0.005;

/// From the middle of a via to the edge of a pad, zero inside it.
fn distance(pad: &Pad, [x, y]: [f64; 2]) -> f64 {
    let (s, c) = pad.turn.to_radians().sin_cos();
    let (dx, dy) = (x - pad.x, y - pad.y);
    let along = (dx * c + dy * s).abs() - pad.w / 2.;
    let across = (dy * c - dx * s).abs() - pad.d / 2.;
    along.max(0.).hypot(across.max(0.))
}

/// The pad under a processor has its vias on purpose, they carry its heat and its ground.
fn cools(part: &Part, pad: &Pad) -> bool {
    part.kind.contains("QFN") && pad.number == "57"
}

/// Every paste or hand-soldered socket pad that has such a via, as `part.pad`.
pub fn in_pads(pcb: &Path, thermal: bool) -> Result<BTreeSet<String>> {
    let doc = lexpr::from_str(&fs::read_to_string(pcb)?)?;
    let mut vias = vec![];
    for via in all(&doc, "via") {
        let drill = field(via, "drill")?.get(1).and_then(Value::as_f64);
        let [x, y, _] = at(via)?;
        // Files count y downwards, boards upwards.
        vias.push(([x, -y], drill.context("Via without a drill")? / 2.));
    }
    let mut found = BTreeSet::new();
    for (name, part) in &Board::read(pcb, [0., 0.])?.parts {
        for pad in part.pads.iter().filter(|p| {
            let hand = ["Choc_socket", "MX_hand"];
            (p.paste || (p.kind == "smd" && hand.iter().any(|k| part.kind.contains(k))))
                && !(thermal && cools(part, p))
        }) {
            if vias.iter().any(|(v, r)| distance(pad, *v) < r + PLAY) {
                found.insert(format!("{name}.{}", pad.number));
            }
        }
    }
    Ok(found)
}

#[test]
fn socket_land_without_paste() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../split-keyboard-air-se/pcb/left/left.kicad_pcb");
    let board = Board::read(&path, [0., 0.])?;
    let pad = board.parts["SW101"]
        .pads
        .iter()
        .find(|p| p.number == "1")
        .unwrap();
    assert!(!pad.paste);
    let mut text = fs::read_to_string(path)?;
    let end = text.rfind(')').unwrap();
    text.insert_str(end, &format!("(via (at {} {}) (drill 0.2))", pad.x, -pad.y));
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("bad.kicad_pcb");
    fs::write(&file, text)?;
    assert!(in_pads(&file, true)?.contains("SW101.1"));
    Ok(())
}
