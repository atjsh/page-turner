use crate::parts::{Board, Discharge, SM, U6, step, xiao};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;

pub const AIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/air/");
pub const CPU: f64 = 6.3; // mA, processor on its linear regulator
/// mA at 2.7 V, processor on the DC/DC converter: 3.3 at 3 V, nRF52840 PS v1.1.
const BUSY: f64 = 3.65;
/// The firmware's first battery reading after USB waits 250 ms, then keeps the processor busy for 200 ms.
const READING: f64 = 250.;
pub const PAIR: f64 = 300.; // ms, advertising starts
pub const AGAIN: f64 = 2300.; // ms, reconnection and key taps, 8 s recorded
pub const FAST: f64 = 10400.; // ms, 7.5 ms interval for 2 s, then 30 ms to the end
pub const PLUG: f64 = 12600.; // ms, USB plugged in
pub const PULL: f64 = 14000.; // ms, USB pulled out
pub const END: f64 = 15500.; // ms, end of visit
/// A radio packet starts this long after the pull, ms. At this moment 3V3 falls lowest on both boards.
const PACKET: f64 = 4.5;
/// Rested voltage and resistance under short pulses at room temperature, from fresh to nearly empty. Rounded up from
/// Qoitech's CR2032 discharge measurements and Energizer's application manual.
pub const CELLS: [(f64, f64); 5] = [(3.2, 10.), (3., 15.), (2.9, 21.), (2.8, 27.), (2.7, 36.)];
/// The same with the resistance of a cold or worn cell.
pub const HARD: [(f64, f64); 6] = [
    (3.2, 15.),
    (3., 20.),
    (2.9, 45.),
    (2.8, 60.),
    (2.7, 80.),
    (2.5, 100.),
];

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
        let cell = if s.contact.is_empty() {
            format!("Rcell zc batp {}", s.ohm)
        } else {
            format!(
                "Vct ct 0 {}\nBcell zc batp I=v(zc,batp)/{}*max(1e-9,v(ct))",
                pwl(s.contact),
                s.ohm
            )
        };
        let mut o = format!(
            "* Page Turner
Vbat zc 0 {}
{cell}
Vslide sl 0 {}
Bsw batp a I=v(batp,a)/{}*max(1e-10,v(sl))
Vusb host 0 {}
Bcable host vbus I=max(0,v(host,vbus))/.5
",
            s.volt,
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
            + &s.board
                .netlist(if s.contact.is_empty() { s.volt } else { 0. }, s.rail_v)
            + &xiao(&s.u6, s.rail_v)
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

/// What the chip does.
#[derive(Clone, Debug, PartialEq)]
pub enum Use {
    /// Boot, pairing if the cell allows it, reconnection, 40 key taps, the fastest radio interval and USB.
    /// Radio recordings of the first connection and of the reconnection.
    Visit { first: String, again: String },
    /// Asleep, and 16 mA for exactly as long as USB is there, which leaves the most charge for the cell.
    Asleep,
    /// Asleep, but with a load of (mA, ms) just before USB comes at the given time.
    Burst { at: f64, ma: f64, ms: f64 },
}

#[derive(Clone, Debug)]
pub struct Case {
    pub board: Board,
    pub volt: f64,
    pub ohm: f64,
    pub usb: Vec<(f64, f64)>,
    pub u6: U6,
    pub doing: Use,
    pub end: f64,
}

pub fn visit() -> Case {
    Case {
        board: SM,
        volt: 3.,
        ohm: 15.,
        usb: plug(PLUG, PULL),
        // The discharge that lets go again: `restart` covers the others.
        u6: U6 {
            discharge: Discharge::FromOut,
            ..U6::default()
        },
        doing: Use::Visit {
            first: "first_stock-android.1".into(),
            again: "again_stock-android.1".into(),
        },
        end: END,
    }
}

impl Case {
    /// firmware/coin.h allows pairing at 2.84 V rested and 2.60 V with the processor busy. Settled values.
    pub fn pairs(&self) -> bool {
        let rail = |cpu_ma: f64| {
            let mut v = self.volt - 0.02;
            for _ in 0..6 {
                let ma = (0.030 + cpu_ma) * (1. + 0.32 * (2.7 - v));
                v = self.volt - 0.02 - (self.ohm + 0.1) * ma / 1000.;
            }
            v
        };
        matches!(self.doing, Use::Visit { .. }) && rail(0.) >= 2.84 && rail(CPU) >= 2.6
    }

    pub fn netlist(&self) -> Result<String> {
        let supply = Supply {
            board: &self.board,
            u6: self.u6,
            volt: self.volt,
            ohm: self.ohm,
            slider: &closes(10.),
            contact: &[],
            usb: &self.usb,
            rail_v: 0.,
        };
        // Loads in mA at 2.7 V. A lower supply draws more from the DC/DC converter. Asleep 22 uA with everything on.
        let load = match &self.doing {
            Use::Visit { first, again } => {
                self.visit_loads(first, again)?
                    + "Bload vdd 0 I=(.022+v(c)+v(r)/1.5+v(u)+v(k)*v(vdd)/13)"
            }
            Use::Asleep => format!("Bload vdd 0 I=(.022+16*{})", step("v(vbus)-4", 20.)),
            Use::Burst { at, ma, ms } => format!(
                "Vu u 0 {}\nVm m 0 {}\nBburst vdd 0 I=1m*v(m)*{}\nBload vdd 0 I=(.022+v(u))",
                pwl(&[
                    (0., 0.),
                    (at + 5., 0.),
                    (at + 5.01, 7.73),
                    (at + 120., 7.73),
                    (at + 120.01, 16.)
                ]),
                pwl(&[
                    (0., 0.),
                    (at - ms, 0.),
                    (at - ms + 0.001, *ma),
                    (at + 0.05, *ma),
                    (at + 0.051, 0.)
                ]),
                step("v(vdd)-1.8", 10.)
            ),
        };
        Ok(format!(
            "{}{load}*1m*max(.5,1+.32*(2.7-v(vdd)))*{}\n",
            supply.netlist(),
            step("v(vdd)-1.6", 10.)
        ))
    }

    fn visit_loads(&self, first: &str, again: &str) -> Result<String> {
        let pairs = self.pairs();
        let mut events = if pairs {
            read_air(first, PAIR, AGAIN)?
        } else {
            Vec::new()
        };
        events.extend(read_air(again, AGAIN, FAST - 10.)?);
        events.extend((0..266).map(|k| (FAST + 7.5 * k as f64, 9.7)));
        events.extend(
            (0..)
                .map(|k| (PULL + PACKET - 1590. + 30. * k as f64, 9.7))
                .take_while(|e| e.0 < END - 5.),
        );
        let mut radio = vec![(0., 0.)];
        for (t, uc) in events {
            radio.extend([(t, 0.), (t + 0.003, uc), (t + 1.5, uc), (t + 1.503, 0.)]);
        }
        // The XIAO's bootloader waits 500 ms with the processor busy. Pairing and its cryptography, 277 ms a block, are
        // laid over that wait, which is harder on the cell than the real order.
        let mut cpu = vec![(0., 0.), (80., 0.), (80.01, CPU)];
        let mut block = |on: f64, off: f64| {
            if on > 0. {
                cpu.extend([(on, 0.), (on + 0.01, CPU)]);
            }
            cpu.extend([(off, CPU), (off + 0.01, 0.)]);
        };
        if pairs {
            block(0., PAIR + 240. + 277.);
            block(PAIR + 244. + 2. * 277., PAIR + 244. + 3. * 277.);
        } else {
            block(0., 613.);
        }
        for w in self.usb.windows(2).filter(|w| w[1].1 < w[0].1) {
            let on = w[1].0 + READING;
            cpu.extend([
                (on, 0.),
                (on + 0.01, BUSY),
                (on + 200., BUSY),
                (on + 200.01, 0.),
            ]);
        }
        // On USB 7.73 mA typical for the USB part (nRF52840 PS v1.1), 16 mA in use. After the plug is pulled the
        // firmware needs up to 6 ms to switch the USB part off.
        let mut usb = vec![(0., 0.)];
        for w in self.usb.windows(2) {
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
        Ok(format!(
            "Vr r 0 {}\nVc c 0 {}\nVu u 0 {}\nVk k 0 PULSE(0 1 {}m 1u 1u 100m 200m)\n",
            pwl(&radio),
            pwl(&cpu),
            pwl(&usb),
            AGAIN + 1500.
        ))
    }
}

#[derive(Deserialize)]
struct AirEvent {
    ms: f64,
    uc: f64,
}

/// Radio events as (start ms, uC). `radio air` prints these files.
fn read_air(name: &str, from: f64, to: f64) -> Result<Vec<(f64, f64)>> {
    let path = Path::new(AIR).join(format!("{name}.txt"));
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .delimiter(b' ')
        .from_path(&path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    let mut events = Vec::new();
    for rec in rdr.deserialize::<AirEvent>() {
        let ev = rec.with_context(|| format!("failed to parse {}", path.display()))?;
        if ev.ms + from >= to {
            break;
        }
        events.push((ev.ms + from, ev.uc));
    }
    Ok(events)
}
