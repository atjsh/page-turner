use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Write;
use std::path::Path;

/// What stands between the cell and the chip.
/// `Fet` is a P-MOSFET whose gate connects to USB VBUS so the cell disconnects when USB is present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ideal,
    Schottky,
    Fet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbDiode {
    None,
    Low,
    Bat54,
}

impl UsbDiode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Bat54 => "bat54",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Case {
    pub name: String,
    pub volt: f64,
    pub ohm: f64,
    pub uf: f64,
    pub part: Part,
    pub first: String,
    pub again: String,
    pub slider: bool,
    pub usb: Vec<(f64, f64)>,
    pub crypto_ms: f64,
    pub usb_diode: UsbDiode,
    pub warm: bool,
}

pub const AIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/air/");
pub const CPU: f64 = 6.3; // mA, processor on its linear regulator
pub const PAIR: f64 = 300.; // ms, advertising starts
pub const AGAIN: f64 = 2300.; // ms, reconnection and key taps, 8 s recorded
pub const FAST: f64 = 10400.; // ms, 7.5 ms interval for 2 s, then 30 ms to the end
pub const PLUG: f64 = 12600.; // ms, USB plugged in
pub const PULL: f64 = 14000.; // ms, USB pulled out
pub const END: f64 = 15500.; // ms, end of visit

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
        part: Part::Fet,
        first: "first_stock-android.1".into(),
        again: "again_stock-android.1".into(),
        slider: true,
        usb: vec![(0., 0.), (PLUG, 5.), (PULL, 0.)],
        crypto_ms: 277.,
        usb_diode: UsbDiode::None,
        warm: false,
    }
}

fn pwl(p: &[(f64, f64)], edge: f64) -> String {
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
    let mut v = read_air(&c.first, PAIR, AGAIN)?;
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
    // mud: ~0.7 V at 1 A when cool, about 50 C when warm
    a!(
        "Ca a 0 100n ic=0\nRa a 0 1e9\n.model mud D(Is={} N=1 Rs=.5)\n.model msch D(Is=.11u N=1.05 Rs=3)\n.model mdu D(Is=8.8n N=1.18 Rs=1)",
        if c.warm { "5e-11" } else { "1.7e-12" }
    );
    match c.part {
        Part::Schottky => a!("Dud a vdd msch"),
        // DMP2035U class: 0.1 ohm, needs 0.9 V of drive; body diode starts the chip before the channel opens
        Part::Fet => a!(
            "Rgate vbus gate 1k\nCgate gate 0 1n ic=0\nBch a vdd I=v(a,vdd)/.1*{}\nDbody a vdd mud",
            st("v(vdd,gate)-.9", 3.)
        ),
        Part::Ideal => {
            // MAX40203 at its slow, high-drop corner
            a!(
                "Bt t 0 V={}*{}",
                st("v(a,vdd)-.034", 200.),
                st("max(v(a),v(vdd))-1.1", 10.)
            );
            a!(
                "Bg t g I=v(t,g)*(v(t)>v(g)?{}:{})\nCg g 0 1n ic=0\nRg g 0 1e12",
                1e-6 / 0.15,
                1e-6 / 0.08
            );
            a!(
                "Bud a vdd I=v(a,vdd)*max(0,v(g))/.3\nDud a vdd mud\nBul vdd a I=.15u*{}\nBuq vdd 0 I=1.4u*{}",
                st("v(vdd,a)", 5.),
                st("v(vdd)", 1.)
            );
        }
    }
    a!(
        "Cvdd vdd cx {}u ic=0\nRcx cx 0 .02\nCv2 vdd 0 1u ic=0",
        c.uf
    );
    a!(
        "Vusb vh 0 {}\nRcab vh vbus .35\nCbus vbus 0 1u ic=0\nRbus vbus 0 8.2k",
        pwl(&c.usb, 0.05)
    );
    // UsbDiode::None: the regulator itself blocks reverse current (TPS709)
    a!(
        "Breg vbus reg I=min(.15,max(0,min(3.234-v(reg),v(vbus,reg)/1.55)))*{}\nCreg reg 0 2.2u ic=0\nRreg reg 0 1meg\n{}",
        st("v(vbus)-1.1", 20.),
        match c.usb_diode {
            UsbDiode::None => "Rusb reg vdd .01",
            UsbDiode::Low => "Dusb reg vdd msch",
            UsbDiode::Bat54 => "Dusb reg vdd mdu",
        }
    );
    // Load: 1.5 ms radio pulses, 208 uC boot, crypto bursts, key pull-up, and wired USB load
    let events = radio(c)?;
    let radio_pwl: String = events
        .iter()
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
    let k = c.crypto_ms;
    a!(
        "Vc c 0 {}",
        pwl(
            &[
                (0., 0.),
                (80., 1.),
                (113., 0.),
                (PAIR + 236., 1.),
                (PAIR + 236. + k, 0.),
                (PAIR + 240. + 2. * k, 1.),
                (PAIR + 240. + 3. * k, 0.),
            ],
            0.01
        )
    );
    a!("Vk k 0 PULSE(0 1 {}m 1u 1u 100m 200m)", AGAIN + 1500.);
    a!(
        "Vu u 0 {}",
        pwl(
            &[(0., 0.), (PLUG + 5., 7.73), (PULL, 16.), (PULL + 6., 0.)],
            0.01
        )
    );
    a!(
        "Bload vdd 0 I=(22u+{CPU}m*v(c)+1m*v(r)/1.5+1m*v(u)*{}+v(k)*v(vdd)/13k)*max(.5,1+.32*(2.7-v(vdd)))*{}",
        if c.usb.iter().any(|u| u.1 > 0.) { 1 } else { 0 },
        st("v(vdd)-.5", 1.)
    );
    let saves = if extra_view_saves {
        "i(vbat) v(vdd) v(vbus) v(reg)"
    } else {
        "i(vbat) v(vdd) v(vbus)"
    };
    a!(
        ".save {saves}\n.options method=gear reltol=.001 abstol=1n vntol=10u itl4=200 gmin=1e-13\n.tran .1m {END}m 0 .1m uic\n.end"
    );
    Ok(o)
}
