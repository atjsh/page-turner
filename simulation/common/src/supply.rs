//! Cell pack, contacts, USB and radio loads. Run power visit prod2-sm.
use crate::parts::{Board, Charger, U6, xiao_supply};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;

pub const CPU: f64 = 6.3; // mA, processor on its linear regulator

/// The cell, the slider, one of our boards and the XIAO.
pub struct Supply<'a> {
    pub board: &'a Board,
    pub u6: U6,
    pub volt: f64,
    pub ohm: f64,
    /// The slider and the cell's contact in its holder as corners of (ms, 0 open or 1 closed). A cell without
    /// corners is in the holder from the start.
    pub slider: &'a [(f64, f64)],
    pub contact: &'a [(f64, f64)],
    /// Voltage at the USB plug as corners of (ms, V).
    pub usb: &'a [(f64, f64)],
    /// What an earlier visit left on 3V3.
    pub rail_v: f64,
}

impl Supply<'_> {
    pub fn netlist(&self) -> String {
        let s = self;
        let cells = sources(s.volt, s.ohm, s.board.pair, s.contact);
        let mut o = format!(
            "* XIAO supply\n{cells}Vslide sl 0 {}
Bsw batp a I=v(batp,a)/{}*max(1e-10,v(sl))
Vusb host 0 {}
Bcable host vbus I=max(0,v(host,vbus))/.5
",
            pwl(s.slider),
            s.board.slide_ohm,
            pwl(s.usb),
        );
        // A small square wave makes the solver resolve every contact and the 5 ms after it, when the XC8110 opens and
        // 3V3 rises. With longer steps there the solver overshoots, which trips U6's comparator by mistake.
        let mut edges: Vec<f64> = [s.usb, s.slider, s.contact]
            .iter()
            .flat_map(|c| c.iter().map(|c| c.0))
            .filter(|t| *t > 0.)
            .collect();
        edges.sort_by(f64::total_cmp);
        edges.dedup_by(|b, a| *b - *a < 5.001);
        o.push_str("Vstep step 0 pwl(0 0");
        for t in edges {
            let after = (0..400)
                .map(|n| n * 500)
                .chain((200..=5000).step_by(5).map(|us| us * 1000));
            for (n, ns) in after.enumerate() {
                write!(o, " {}n {}", (t * 1e6) as u64 + ns, n % 2).unwrap();
            }
        }
        o + ")\n"
            + &s.board.netlist(
                if s.contact.is_empty() {
                    s.volt - s.board.pair.map_or(0., |p| p.bias(25.))
                } else {
                    0.
                },
                s.rail_v,
            )
            + &xiao_supply(&s.u6, s.rail_v, Charger::IdealSource)
    }
}

pub fn pwl(corners: &[(f64, f64)]) -> String {
    let mut s = "pwl(".to_owned();
    for (t, v) in corners {
        write!(s, " {t}m {v}").unwrap();
    }
    s + ")"
}

/// Open until `ms`, then closed.
pub fn closes(ms: f64) -> [(f64, f64); 3] {
    [(0., 0.), (ms, 0.), (ms + 0.01, 1.)]
}

/// 5 V from `on` to `off`.
pub fn plug(on: f64, off: f64) -> Vec<(f64, f64)> {
    vec![
        (0., 0.),
        (on, 0.),
        (on + 0.001, 5.),
        (off, 5.),
        (off + 0.001, 0.),
    ]
}

/// Matched CR2032s only. Replace both cells of a half together.
/// BAT85S, Vishay 85513, table 2 and forward curves. The 7 nA fit brackets
/// 0.32 V at 1 mA and 0.40 V at 10 mA. Temperature dependence is estimated.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub weak: bool,
    pub loss_ohm: f64,
}
impl Pair {
    fn saturation(self) -> f64 {
        if self.weak { 7e-9 } else { 210e-9 }
    }

    /// Estimate the initial voltage drop for a 12 uA standby load per cell.
    pub fn bias(self, temp: f64) -> f64 {
        let k = temp + 273.15;
        let vt = 8.61733e-5 * k;
        let i = self.saturation()
            * (k / 298.15).powf(2. / 1.02)
            * ((0.69 / 1.02) * (1. / (8.61733e-5 * 298.15) - 1. / vt)).exp();
        0.001 + 1.02 * vt * (1. + 12e-6 / i).ln()
    }
}

/// Qoitech CR2032 discharge tests and Energizer Lithium Coin Handbook.
/// CR2032 open circuit voltage and series resistance include the holder.
/// Use the individual source currents to measure charge at each positive terminal.
pub fn sources(volt: f64, ohm: f64, pair: Option<Pair>, contact: &[(f64, f64)]) -> String {
    let mut s = String::new();
    if !contact.is_empty() {
        writeln!(s, "Vct ct 0 {}", pwl(contact)).unwrap();
    }
    let ids: &[&str] = if pair.is_some() { &["", "2"] } else { &[""] };
    for id in ids {
        let out = if pair.is_some() {
            format!("anode{id}")
        } else {
            "batp".into()
        };
        writeln!(s, "Vbat{id} zc{id} 0 {volt}").unwrap();
        if contact.is_empty() {
            writeln!(s, "Rcell{id} zc{id} {out} {ohm}").unwrap();
        } else {
            writeln!(
                s,
                "Bcell{id} zc{id} {out} I=v(zc{id},{out})/{ohm}*max(1e-9,v(ct))"
            )
            .unwrap();
        }
        if pair.is_some() {
            writeln!(s, "Dcell{id} {out} batp dbat").unwrap();
        }
    }
    if let Some(p) = pair {
        writeln!(
            s,
            ".model dbat D(is={:e} n=1.02 rs=2.4 cjo=10p eg=.69 xti=2)\nRloss batp 0 {}",
            p.saturation(),
            p.loss_ohm
        )
        .unwrap();
    }
    s
}

/// nRF52840 and application draw at 2.7 V. Model the increasing current of
/// the DC/DC converter at low voltage and the CPU stopping below 1.6 V.
pub fn load(draw: &str, enable: &str) -> String {
    format!("Bload vdd 0 I=(22u+{draw})*{enable}*max(.50,1+.32*(2.7-v(vdd)))\n")
}

#[derive(Deserialize)]
struct AirEvent {
    ms: f64,
    uc: f64,
}

/// Radio events as (start ms, uC). `radio air` prints these files.
pub fn air(path: &Path, from: f64, to: f64) -> Result<Vec<(f64, f64)>> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(b' ')
        .from_path(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let mut events = Vec::new();
    for rec in rdr.deserialize::<AirEvent>() {
        let ev = rec.with_context(|| format!("failed to parse {}", path.display()))?;
        anyhow::ensure!(
            ev.ms.is_finite() && ev.ms >= 0. && ev.uc.is_finite() && ev.uc >= 0.,
            "invalid radio event"
        );
        if ev.ms + from >= to {
            break;
        }
        events.push((ev.ms + from, ev.uc));
    }
    Ok(events)
}

/// Pulse height in uC. Divide by 1.5 ms to get mA.
pub fn event(t: f64, uc: f64) -> [(f64, f64); 4] {
    [(t, 0.), (t + 0.003, uc), (t + 1.5, uc), (t + 1.503, 0.)]
}

/// Separate simultaneous events onto different sources so PWL times always increase.
pub fn replay(deck: &mut String, events: &[(f64, f64)]) -> Result<String> {
    anyhow::ensure!(!events.is_empty(), "no events in replay window");
    let mut sources: Vec<Vec<(f64, f64)>> = Vec::new();
    for &(at, q) in events {
        if let Some(s) = sources.iter_mut().find(|s| s.last().unwrap().0 < at) {
            s.extend(event(at, q));
        } else {
            let mut s = Vec::new();
            if at > 0. {
                s.push((0., 0.));
            }
            s.extend(event(at, q));
            sources.push(s);
        }
    }
    let mut terms = Vec::new();
    for (i, points) in sources.iter().enumerate() {
        writeln!(deck, "Vrf{i} rf{i} 0 {}", pwl(points))?;
        terms.push(format!("v(rf{i})"));
    }
    Ok(format!("1m*({})/1.5", terms.join("+")))
}

pub fn usb_load(corners: &[(f64, f64)]) -> Vec<(f64, f64)> {
    // On USB 7.73 mA typical for the USB part (nRF52840 PS v1.1), 16 mA in use. After the plug is pulled the
    // firmware needs up to 6 ms to switch the USB part off.
    let mut usb = vec![(0., 0.)];
    for w in corners.windows(2) {
        if w[1].1 > w[0].1 {
            let t = w[1].0;
            usb.extend([
                (t + 5., 0.),
                (t + 5.01, 7.73),
                (t + 120., 7.73),
                (t + 120.01, 16.),
            ]);
        } else if w[1].1 < w[0].1 {
            let t = w[0].0;
            usb.extend([(t, 16.), (t + 0.01, 7.73), (t + 6., 7.73), (t + 6.01, 0.)]);
        }
    }
    usb
}
