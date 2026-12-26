use crate::protection::Supply;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub volt: f64,
    pub ohm: f64,
    pub uf: f64,
    pub first: String,
    pub again: String,
    pub slider: bool,
    pub usb: Vec<(f64, f64)>,
    pub supply: Supply,
    pub crypto_ms: f64,
}

pub const AIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/air/");
pub const CPU: f64 = 6.3; // mA, processor on its linear regulator
pub const PAIR: f64 = 300.; // ms, advertising starts
pub const AGAIN: f64 = 2300.; // ms, reconnection and key taps, 8 s recorded
pub const FAST: f64 = 10400.; // ms, 7.5 ms interval for 2 s, then 30 ms to the end
pub const PLUG: f64 = 12600.; // ms, USB plugged in
pub const PULL: f64 = 14000.; // ms, USB pulled out
pub const END: f64 = 15500.; // ms, end of visit

impl Case {
    // firmware/coin.h checks recovered VDD and then VDD with the CPU busy.
    // Estimate settled values with the same NID1101 drop and loads as the deck.
    pub fn pairs(&self) -> bool {
        let rail = |cpu_ma: f64| {
            let mut v = self.volt - 0.048;
            for _ in 0..6 {
                let ma = (0.022 + cpu_ma) * (1. + 0.32 * (2.7 - v));
                v = self.volt - 0.048 - (self.ohm + 0.1) * (ma + v / 330. + 0.00115) / 1000.;
            }
            v
        };
        self.slider && self.usb[0].1 == 0. && rail(0.) >= 2.840 && rail(CPU) >= 2.500
    }

    pub fn end(&self) -> f64 {
        if self.supply.idle {
            // A suspended host leaves only the sleep load to discharge VDD.
            PULL + 5000.
        } else {
            END
        }
    }
}

pub const CELLS: [(f64, f64); 6] = [
    (3.2, 15.),
    (3., 20.),
    (2.9, 45.),
    (2.8, 60.),
    (2.7, 80.),
    (2.5, 100.),
];

pub const CAPS: [f64; 4] = [5., 20., 55., 110.];

pub fn base() -> Case {
    Case {
        name: "visit".into(),
        volt: 3.,
        ohm: 20.,
        uf: 110.,
        first: "first_stock-android.1".into(),
        again: "again_stock-android.1".into(),
        slider: true,
        usb: vec![(0., 0.), (PLUG, 5.), (PULL, 0.)],
        supply: Supply::default(),
        crypto_ms: 277.,
    }
}

pub fn pwl(p: &[(f64, f64)], edge: f64) -> String {
    let mut s = format!("pwl(0 {}", p[0].1);
    for w in p.windows(2) {
        write!(s, " {}m {} {}m {}", w[1].0, w[0].1, w[1].0 + edge, w[1].1).unwrap();
    }
    s + ")"
}

fn st(x: &str, k: f64) -> String {
    format!("min(1,max(0,({x})*{k}))")
}

#[derive(Deserialize)]
struct AirEvent {
    ms: f64,
    uc: f64,
}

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
        let t = ev.ms + from;
        if t >= to {
            break;
        }
        events.push((t, ev.uc));
    }
    Ok(events)
}

/// Radio events as (start ms, uC).
pub fn radio(c: &Case) -> Result<Vec<(f64, f64)>> {
    let mut v = if c.pairs() {
        read_air(&c.first, PAIR, AGAIN)?
    } else {
        Vec::new()
    };
    v.extend(read_air(&c.again, AGAIN, FAST - 10.)?);
    v.extend((0..266).map(|k| (FAST + 7.5 * k as f64, 9.7)));
    v.extend(
        (0..)
            .map(|k| (FAST + 2000. + 30. * k as f64, 9.7))
            .take_while(|e| e.0 < END - 5.),
    );
    Ok(v)
}

pub fn deck(c: &Case, extra_view_saves: bool) -> Result<String> {
    let mut o = String::from("* power\n");
    macro_rules! a { ($($t:tt)*) => { writeln!(o, $($t)*).unwrap() } }

    a!(
        "Vbat zc 0 {}\nRcell zc batp {}\nVslide sl 0 {}\nBsw batp a I=v(batp,a)/.1*max(1e-10,v(sl))",
        c.volt,
        c.ohm,
        pwl(&[(0., 0.), (10., c.slider as u8 as f64)], 0.01)
    );
    // Resolve the switch and RC charge locally. Coarse steps otherwise
    // produce nonphysical overshoot before the ideal diode even enables.
    if c.slider {
        o.push_str("Vcontactstep step 0 pwl(0 0");
        for n in 0..=1600 {
            write!(o, " {}n {}", 10_000_000 + n * 500, n % 2).unwrap();
        }
        o.push_str(")\n");
    }
    a!("Ca a 0 100n ic=0\nRa a 0 1e9");
    // NID1101UP, IN = EN, bypass 0.1 + 1 uF. Sec. 9.4: the
    // amplifier pinches off at zero differential. The 31 mV
    // comparator flips the body diode, it does not set channel cutoff.
    // Fit the 50/52 mV forward bounds at 50/100 mA. Model finite
    // bidirectional conductance during turn-off, including 10x stress.
    let off_us = c.supply.turn_off_us.unwrap_or(20.);
    a!("Cinid a 0 1u ic=0\nVstart start 0 pwl(0 0 10.66m 0 10.76m 1)");
    a!("Bt t 0 V={}*v(start)", st("v(a,vdd)-.048", 250.));
    a!(
        "Bg t g I=v(t,g)*(v(t)>v(g)?22u:{})\nCg g 0 1n ic=0\nRg g 0 1e12",
        1e-3 * 100f64.ln() / off_us
    );
    // Approximate loss of drive at the 1.5 V input floor during
    // inrush. Use 615 nA (larger magnitude IN leakage spec) into cell.
    a!(
        "Bud a vdd I=v(a,vdd)*max(0,v(g))/.52*{}",
        st("v(a)-1.5", 20.)
    );
    a!(
        "Bul vdd a I=.615u*{0}\nBuq vdd 0 I=.585u*{0}\nBiqid a 0 I=1.15u*{1}",
        st("v(vdd,a)", 40.),
        st("v(a,vdd)", 40.)
    );
    a!(
        "Cvdd vdd cx {}u ic=0\nRcx cx 0 .02\nCv2 vdd 0 1u ic=0",
        c.uf
    );
    a!("{}", c.supply.netlist(&c.usb));
    a!("{}\nRusb reg vdd .01", c.supply.regulator());
    // Load: 1.5 ms radio pulses, 208 uC boot, crypto bursts, key pull-up, and wired USB load
    let events = radio(c)?;
    let radio_pwl: String = events
        .iter()
        .filter(|(t, _)| !c.supply.idle || *t < PLUG)
        .map(|(t, q)| {
            format!(
                " {t}m 0 {}m {q} {}m {q} {}m 0",
                t + 0.003,
                t + 1.5,
                t + 1.503
            )
        })
        .collect();
    a!("Vr r 0 pwl(0 0{radio_pwl})");
    let mut cpu = vec![(0., 0.), (80., 1.), (113., 0.)];
    if c.pairs() {
        let k = c.crypto_ms;
        cpu.extend([
            (PAIR + 236., 1.),
            (PAIR + 236. + k, 0.),
            (PAIR + 240. + 2. * k, 1.),
            (PAIR + 240. + 3. * k, 0.),
        ]);
    }
    a!("Vc c 0 {}", pwl(&cpu, 0.01));
    if c.supply.idle {
        a!("Vk k 0 0");
    } else {
        a!("Vk k 0 PULSE(0 1 {}m 1u 1u 100m 200m)", AGAIN + 1500.);
    }
    a!(
        "Vu u 0 {}",
        pwl(
            &[(0., 0.), (PLUG + 23., 7.73), (PULL, 16.), (PULL + 6., 0.)],
            0.01
        )
    );
    a!(
        "Bload vdd 0 I=(22u+{CPU}m*v(c)+1m*v(r)/1.5+1m*v(u)*{}+v(k)*v(vdd)/13k)*max(.5,1+.32*(2.7-v(vdd)))*{}",
        if !c.supply.idle && c.usb.iter().any(|u| u.1 > 0. && u.1 <= 5.5) {
            1
        } else {
            0
        },
        st("v(vdd)-.5", 1.)
    );
    let mut saves = String::from("i(vbat) v(vdd) v(vbus)");
    if extra_view_saves {
        saves.push_str(" @breg[i]");
    }
    if c.supply.inspect {
        saves.push_str(" v(conn) v(vin) v(trip) v(ready) v(a)");
    }
    let end = c.end();
    a!(
        ".save {saves}\n.options method=gear reltol=.001 abstol=1n vntol=10u itl4=200 gmin=1e-13\n.tran .1m {end}m 0 .1m uic\n.end"
    );
    Ok(o)
}
