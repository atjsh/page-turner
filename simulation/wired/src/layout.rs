use super::*;
use lexpr::Value;
use net::label;
use pcb_check::{all, at, field, text};

fn xy(v: &Value, key: &'static str) -> Result<[f64; 2]> {
    let pt = field(v, key)?;
    let num = |i: usize| pt.get(i).and_then(Value::as_f64).context("coordinate");
    Ok([num(1)?, num(2)?])
}
fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

// TI SLLA311 eqs 4,6. Unmasked microstrip, JLC04161H-3313.
fn differential(w: f64, gap: f64, h: f64) -> f64 {
    let z = 88.75 / 5.57f64.sqrt() * (5.97 * h / (0.8 * w + 0.035)).ln();
    2. * z * (1. - 0.48 * (-0.96 * gap / h).exp())
}
pub fn check(path: &Path, b: &Board) -> Result<[f64; 2]> {
    let doc = lexpr::from_str(&fs::read_to_string(path)?)?;
    let pcb = pcb_check::Board::read(path, [0., 0.])?;
    ensure!((pcb.thickness - 1.6).abs() < 1e-6);
    for (layer, n) in [("In2.Cu", "/GND"), ("In1.Cu", "/3V3")] {
        ensure!(
            all(&doc, "zone")
                .any(|z| label(z, "net").ok() == Some(n) && label(z, "layer").ok() == Some(layer))
        );
    }
    ensure!(
        pcb.parts
            .values()
            .filter(|p| p.pads.iter().any(|q| !q.number.is_empty()))
            .count()
            == b.len(),
        "board/netlist part count mismatch"
    );
    for f in all(&doc, "footprint") {
        let id = text(field(f, "property")?, 2)?;
        if all(f, "pad").all(|q| text(q, 1).ok() == Some("")) {
            continue;
        }
        let part = b.get(id).context("unknown footprint")?;
        ensure!(part.value == pcb.parts[id].props["Value"], "stale {id}");
        for pad in all(f, "pad") {
            let i = text(pad, 1)?;
            if i.is_empty() {
                continue;
            }
            let n = &part.pins[i];
            if !n.starts_with("nc") {
                ensure!(
                    label(pad, "net")?
                        .trim_start_matches('/')
                        .eq_ignore_ascii_case(n),
                    "stale {id}.{i}"
                );
            }
        }
    }
    let pad = |id: &str, n: &str| -> Result<[f64; 2]> {
        let p = pcb.parts[id]
            .pads
            .iter()
            .find(|p| p.number == n)
            .context("pad")?;
        Ok([p.x, -p.y])
    };
    println!(
        "{} parts {} Y1 {} R1 {} CL {:.2}p",
        path.display(),
        pcb.parts.len(),
        b["Y1"].value,
        b["R1"].si()?,
        1e12 / (1. / b["C1"].si()? + 1. / b["C2"].si()?) + 3.
    );
    for (i, n) in [("44", "C13"), ("45", "C14"), ("23", "C9"), ("50", "C10")] {
        let pin = if b[n].pins["1"] == "gnd" { "2" } else { "1" };
        println!("U1.{i} to {n} {:.3} mm", dist(pad("U1", i)?, pad(n, pin)?));
    }
    let mut rails = Vec::new();
    for name in [
        "USB_M", "USB_P", "DM", "DP", "IN1", "IN2", "TIP", "RING1", "DRIVE", "SENSE", "XIN",
        "XTAL", "XOUT", "1V1",
    ] {
        let mut length = 0.;
        let mut front = 0.;
        let mut vias = 0;
        for seg in all(&doc, "segment") {
            if label(seg, "net")?.trim_start_matches('/') != name {
                continue;
            }
            let a = xy(seg, "start")?;
            let z = xy(seg, "end")?;
            let layer = label(seg, "layer")?;
            let len = dist(a, z);
            length += len;
            if layer == "F.Cu" {
                front += len;
            }
            if name.starts_with("USB_") {
                let w = field(seg, "width")?
                    .get(1)
                    .and_then(Value::as_f64)
                    .context("width")?;
                rails.push((name, layer, a, z, len, w));
            }
        }
        for v in all(&doc, "via") {
            if label(v, "net")?.trim_start_matches('/') == name {
                vias += 1;
            }
        }
        println!("{name} {length:.2}mm front {front:.2} via {vias}");
    }
    // Measure the dominant straight pair, including any separation in the actual route.
    let mut longest = 0.;
    for &(n, l, a, z, len, w) in &rails {
        if n != "USB_M" {
            continue;
        }
        for &(m, k, c, d, _, w2) in &rails {
            if m != "USB_P" || k != l {
                continue;
            }
            for i in 0..2 {
                if a[i] != z[i] || c[i] != d[i] {
                    continue;
                }
                let j = 1 - i;
                let overlap =
                    a[j].max(z[j]).min(c[j].max(d[j])) - a[j].min(z[j]).max(c[j].min(d[j]));
                if overlap <= longest || len < 1. {
                    continue;
                }
                let gap = (a[i] - c[i]).abs() - (w + w2) / 2.;
                if gap > 1. {
                    continue;
                }
                longest = overlap;
                println!(
                    "lane {k} {overlap:.3}mm w{w:.3} gap{gap:.4} Zdiff {:.2} (h=0.0889 {:.2})",
                    differential(w, gap, 0.0994),
                    differential(w, gap, 0.0889)
                );
            }
        }
    }
    for n in ["USB_M", "USB_P"] {
        let &(_, layer, _, _, len, w) = rails
            .iter()
            .filter(|p| p.0 == n)
            .max_by(|a, b| a.4.total_cmp(&b.4))
            .context("missing USB trace")?;
        if longest < len / 2. {
            println!(
                "Review {n} on {layer} over {len:.2}mm: uncoupled 2Z0 {:.2} (h=0.0889 {:.2})",
                differential(w, f64::INFINITY, 0.0994),
                differential(w, f64::INFINITY, 0.0889)
            );
        }
    }
    for id in ["U5", "U6", "U7"] {
        if b.contains_key(id) {
            let p = pad(id, "2")?;
            let mut near = f64::INFINITY;
            for v in all(&doc, "via") {
                if label(v, "net")? == "/GND" {
                    let [x, y, _] = at(v)?;
                    near = near.min(dist(p, [x, y]));
                }
            }
            println!("{id} nearest GND via {near:.3}mm");
        }
    }
    // Lump all branches of the longest row and column, including the longest closed switch stub.
    let mut lengths = std::collections::BTreeMap::<&str, f64>::new();
    for seg in all(&doc, "segment").chain(all(&doc, "via")) {
        let net = label(seg, "net")?.trim_start_matches('/');
        let length = if seg.get(0).and_then(Value::as_symbol) == Some("via") {
            pcb.thickness
        } else {
            dist(xy(seg, "start")?, xy(seg, "end")?)
        };
        *lengths.entry(net).or_default() += length;
    }
    let longest = |prefix: &str| {
        lengths
            .iter()
            .filter(|(n, _)| n.starts_with(prefix) && (prefix == "K_" || n.len() == 2))
            .map(|(_, v)| *v)
            .reduce(f64::max)
            .context("missing matrix trace")
    };
    let pair = [longest("S")?, longest("C")? + longest("K_")?];
    println!(
        "Matrix row {:.1} mm, column with key {:.1} mm",
        pair[0], pair[1]
    );
    Ok(pair)
}

#[test]
fn impedance() {
    let z = differential(0.15, 0.17, 0.0994);
    assert!((z - 91.0).abs() < 1.);
    assert!(differential(0.15, 0.3, 0.0994) > z);
}
