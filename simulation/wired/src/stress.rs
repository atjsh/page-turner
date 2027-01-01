//! Pool separate branch maxima over runs. Energy integrates absolute port power,
//! so a capacitor's figure includes charging AND discharging, not ESR heating.
use super::*;
use std::{cell::RefCell, collections::BTreeMap};

#[derive(Default)]
struct Peak {
    v: f64,
    i: f64,
    w: f64,
    j: f64,
}
thread_local! {
    static PARTS:RefCell<BTreeMap<String,Peak>>=RefCell::default();
    static PINS:RefCell<BTreeMap<String,(f64,f64,f64)>>=RefCell::default();
}
pub fn collect(deck: &str, p: &RawPlot) -> Result<()> {
    let t = p.values("time")?;
    let zero = vec![0.; t.len()];
    let node = |n: &str| {
        if n == "0" {
            Ok(&zero[..])
        } else {
            p.values(&n.to_lowercase())
        }
    };
    PARTS.with_borrow_mut(|all| -> Result<()> {
        for line in deck.lines().skip(1) {
            let mut words = line.split_whitespace();
            let Some(id) = words.next() else { continue };
            if !matches!(id.as_bytes()[0], b'B' | b'D' | b'R' | b'C' | b'L' | b'V')
                || line.contains(" V=")
            {
                continue;
            }
            let a = node(words.next().unwrap())?;
            let b = node(words.next().unwrap())?;
            let name = id.to_lowercase();
            let i = if id.starts_with(['L', 'V']) {
                p.values(&name)?
            } else if id.starts_with('D') {
                p.values(&format!("@{name}[id]"))?
            } else {
                p.values(&format!("@{name}"))?
            };
            let m = all.entry(id.to_owned()).or_default();
            let (mut last, mut e) = (0., 0.);
            for k in 0..i.len() {
                let v = (a[k] - b[k]).abs();
                let w = v * i[k].abs();
                m.v = m.v.max(v);
                m.i = m.i.max(i[k].abs());
                m.w = m.w.max(w);
                if k > 0 {
                    e += (last + w) * 0.5 * (t[k] - t[k - 1]);
                }
                last = w;
            }
            m.j = m.j.max(e);
        }
        Ok(())
    })
}
pub fn pins(p: &RawPlot, b: &Board, s: &str) -> Result<()> {
    let g = p.values(&format!("{s}gnd"))?;
    let rail = p.values(&format!("{s}3v3"))?;
    let input = p.values(&format!("{s}5v"))?;
    PINS.with_borrow_mut(|all| -> Result<()> {
        for (id, part) in b {
            for (pin, n) in &part.pins {
                if n.starts_with("nc") {
                    continue;
                }
                let y = p.values(&format!("{s}{n}"))?;
                let lim = match (id.as_str(), n.as_str()) {
                    ("U1", "1v1") => 1.16,
                    ("U1", "3v3") => 3.63,
                    ("U2", "3v3") => 3.6,
                    ("U1" | "U2", _) => 0.,
                    ("U3" | "U4" | "U8", _) => 6.5,
                    ("U9", _) => 7.,
                    _ => f64::INFINITY,
                };
                let v = all
                    .entry(format!("{s}{id}.{pin},{n}"))
                    .or_insert((0., f64::INFINITY, 0.));
                for i in 0..y.len() {
                    v.0 = v.0.max(y[i] - g[i]);
                    v.1 = v.1.min(if lim == 0. {
                        rail[i] + if id == "U2" { 0.4 } else { 0.5 } - y[i]
                    } else if id == "U3" && pin == "5" {
                        input[i] + 0.3 - y[i]
                    } else {
                        lim - y[i] + g[i]
                    });
                    v.2 = v.2.min(y[i] - g[i]);
                }
            }
        }
        Ok(())
    })
}
pub fn report(path: &Path) -> Result<()> {
    let mut parts = String::from("element,V,A,W,J\n");
    PARTS.with_borrow(|all| {
        for (id, p) in all {
            writeln!(
                parts,
                "{id},{:.6e},{:.6e},{:.6e},{:.6e}",
                p.v, p.i, p.w, p.j
            )
            .unwrap();
        }
    });
    fs::write(path.join("stress.csv"), parts)?;
    let mut pins = String::from("pin,net,max_V,upper_margin_V,min_V\n");
    PINS.with_borrow(|all| {
        for (id, (v, m, lo)) in all {
            writeln!(pins, "{id},{v:.6},{m:.6},{lo:.6}").unwrap();
        }
    });
    fs::write(path.join("pins.csv"), pins)?;
    PINS.with_borrow(|all| {
        for (pin, &(_, margin, min)) in all {
            let floor = if pin[1..].starts_with("U9.") {
                -0.3
            } else {
                -0.5
            };
            if margin.is_finite() {
                ensure!(
                    margin >= 0. && min >= floor,
                    "{pin} upper margin {margin:.3} V, minimum {min:.3} V (see pins.csv)"
                );
            }
        }
        Ok(())
    })
}
