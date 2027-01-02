use crate::net::Board;
use anyhow::{Result, bail};
use sim_core::{parts::step, supply::pwl};
use std::fmt::Write;

#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub usb: f64,
    pub r: f64,
    pub uh: f64,
    pub cap: f64,
    pub temp: f64,
    pub len: f64,
    pub wire: f64,
    pub contact: f64,
    pub pf: f64,
    pub tx: f64,
    pub load: f64,
    pub spread: f64,
    pub slew: f64,
    pub seed: u64,
}
impl Corner {
    pub const NOM: Self = Self {
        usb: 5.,
        r: 0.25,
        uh: 1.,
        cap: 0.7,
        temp: 25.,
        len: 1.,
        wire: 0.15,
        contact: 0.045,
        pf: 110.,
        tx: 3.3,
        load: 0.035,
        spread: 0.,
        slew: 1.,
        seed: 0,
    };
    pub const LOW: Self = Self {
        usb: 4.4,
        r: 0.55,
        uh: 2.,
        cap: 1.1,
        temp: 0.,
        len: 2.,
        wire: 0.35,
        contact: 0.1,
        pf: 200.,
        tx: 3.2,
        load: 0.060,
        spread: 1.,
        slew: 0.7,
        seed: 0,
    };
    pub const HIGH: Self = Self {
        usb: 5.5,
        r: 0.08,
        uh: 2.,
        cap: 0.35,
        temp: 30.,
        len: 0.3,
        wire: 0.08,
        contact: 0.02,
        pf: 60.,
        tx: 3.4,
        load: 0.025,
        spread: -1.,
        slew: 1.5,
        seed: 0,
    };
    pub fn random(mut seed: u64) -> Self {
        let mut u = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as f64 / u32::MAX as f64
        };
        Self {
            usb: 4.4 + 1.1 * u(),
            r: 0.08 + 0.47 * u(),
            uh: 0.2 + 1.8 * u(),
            cap: 0.35 + 0.75 * u(),
            temp: 30. * u(),
            len: 0.3 + 1.7 * u(),
            wire: 0.08 + 0.27 * u(),
            contact: 0.02 + 0.08 * u(),
            pf: 60. + 140. * u(),
            tx: 3.2 + 0.2 * u(),
            load: 0.025 + 0.035 * u(),
            spread: 2. * u() - 1.,
            slew: 0.7 + 0.8 * u(),
            seed,
        }
    }
}
pub fn limits(b: &Board) -> Result<(f64, f64)> {
    let k = b["R19"].si()? / 1000.;
    Ok((
        25.23 / (k * 1.01).powf(1.016),
        22.98 / (k * 0.99).powf(0.94),
    ))
}
impl Corner {
    pub fn header(self) -> String {
        let t = self.temp;
        format!(
            "Air SE, {self:?}
.temp {t}
.options method=gear reltol=.0005 abstol=1n vntol=1u gmin=1e-12 rshunt=1e10 itl4=150
.model bat D(is=100n n=1.08 rs=6 cjo=10p eg=.69)
.model sch D(is=1u n=1.1 rs=.5 cjo=70p eg=.69)
.model body D(is=1n rs=.1)
.model steer D(is=1p n=1.1 rs=1 cjo=1.5p)
.model tvs D(bv=6 ibv=1m rs=1)
.model plug sw(ron={} roff=1e10 vt=.5 vh=.01)
Vground rgnd 0 0
Ccase lgnd 0 100p
Rcase lgnd 0 10meg
",
            self.contact
        )
    }
}

#[derive(Default)]
pub struct Stim {
    pub usb: Option<f64>,
    pub hot: bool,
    pub on: bool,
    pub probe: bool,
    pub uart: bool,
    pub typing: bool,
    pub start: bool,
    pub off: Option<f64>,
    pub short: bool,
}

pub fn half(d: &mut String, b: &Board, s: &str, c: Corner, x: Stim) -> Result<()> {
    let g = format!("{s}gnd");
    let mut tol = c.seed;
    let delay = if x.start { 0.05 } else { 0. };
    let off = x.off.unwrap_or(1e4);
    if let Some(v) = x.usb {
        for line in ["usb_m", "usb_p"] {
            writeln!(
                d,
                "R{s}{line} {s}{line} {g} 15k\nC{s}{line} {s}{line} {g} 50p"
            )?;
        }
        let source = if x.hot {
            pwl(&[
                (0., 0.),
                (if x.on { 0.501 } else { 0.001 }, 0.),
                (if x.on { 0.5011 } else { 0.0011 }, v),
            ])
        } else {
            v.to_string()
        };
        writeln!(
            d,
            "V{s}usb {s}port {g} {source}
R{s}usb {s}port {s}cord {}
L{s}usb {s}cord {s}vbus1 {}u",
            c.r, c.uh
        )?;
    }
    for (id, p) in b {
        let n = format!("{s}{id}");
        let pin = |i: &str| format!("{s}{}", p.pins[i]);
        let (a, z) = if p.pins.contains_key("2") {
            (pin("1"), pin("2"))
        } else {
            (String::new(), String::new())
        };
        let v = p.value.as_str();
        match v {
            "TS-1187A-B-A-B" => (),                           // open in use
            "Probe" | "PJ-3585-SMT" | "TYPE-C-31-M-12" => (), // ports terminated by fixture
            "X322512MSB4SI" | "ABM8-272-T3" => writeln!(d, "C{n} {a} {} 3p", pin("3"))?,
            "BAT54W" => writeln!(d, "D{n} {z} {a} bat")?,
            "1N5819WS" => writeln!(
                d,
                "D{n} {z} {a} sch temp={}",
                c.temp + if x.hot { 0. } else { 200. * 0.35 * c.load }
            )?,
            "USBLC6-2SC6" => {
                let rail = pin("5");
                for i in ["1", "3"] {
                    let io = pin(i);
                    writeln!(d, "D{n}lo{i} {z} {io} steer\nD{n}hi{i} {io} {rail} steer")?;
                }
                writeln!(d, "D{n}z {z} {rail} tvs")?;
            }
            "SN74LVC1G125DCKR" => {
                let out = pin("4");
                let en = step(&format!("v({s}3v3,{a})-1"), 4.);
                writeln!(
                    d,
                    "B{n} {out} {g} I=({en})*(v({out},{z}))/30\nC{n} {out} {g} 5p"
                )?;
            }
            "SN74LVC1G17DCKR" => writeln!(
                d,
                "C{n} {z} {g} 5p\nB{n} {s}rx {g} V=v({s}3v3,{g})*{}",
                step(&format!("v({z},{g})-1.4"), 5.)
            )?,
            "SI2301CDS-T1-GE3" => {
                let drain = pin("3");
                writeln!(
                    d,
                    "B{n} {z} {drain} I=v({z},{drain})*({})/.085\nD{n} {drain} {z} body\nC{n} {z} {a} 500p",
                    step(&format!("v({z},{a})-.7"), 1.)
                )?;
            }
            "TPS2553DBVR-1" => {
                let (lo, hi) = limits(b)?;
                let lim = (lo + hi - (hi - lo) * c.spread) / 2.;
                // TI specifies 2 us typical response to a live short. Bound by the on channel until then.
                let threshold = 7. + 4. * (-c.spread);
                let lim = if x.short {
                    format!(
                        "{lim}+3*({})*({})",
                        step("time-.5m", 1e9),
                        step(".502m-time", 1e9)
                    )
                } else {
                    lim.to_string()
                };
                let ramp = if x.start {
                    format!("min(1,max(0,(time-{delay}m)/{}m))", c.slew)
                } else {
                    "1".into()
                };
                let gate = if x.start {
                    pwl(&[
                        (0., 0.),
                        (delay, 0.),
                        (delay + 0.0001, 3.3),
                        (off, 3.3),
                        (off + 0.0001, 0.),
                    ])
                } else {
                    pwl(&[(0., 3.3), (off, 3.3), (off + 0.0001, 0.)])
                };
                let gate = if x.on { gate } else { "0".into() };
                writeln!(
                    d,
                    "V{s}en {s}en 0 {gate}
B{s}en {s}enable {g} V=v({s}en)*v({s}3v3,{g})/3.3
B{s}request {s}req 0 V=max(0,min(v({a},{s}out),6.5*({ramp})-v({s}out,{g}))/.135)*({})
C{s}timer {s}timer 0 1u
R{s}timer {s}timer 0 1g
B{s}timer 0 {s}timer I=.001*min(1,max(0,(v({s}req)-({lim}))*10000))
B{n} {a} {s}out I=min({lim},v({s}req))*min(1,max(0,({threshold}-v({s}timer))*100))
V{s}ilim {s}limit {g} 1",
                    step(&format!("v({s}enable,{g})-.66"), 2.3)
                )?;
            }
            "ME6211C33M5G-N" => {
                let out = pin("5");
                writeln!(
                    d,
                    "B{n} {a} {out} I=min(.3,max(0,min(v({a},{out})/{},({}-v({out},{g}))/.12)))\nR{n} {a} {g} 100k",
                    1.1 + 0.6 * c.spread,
                    c.tx
                )?;
            }
            "RP2040" => {
                for (i, n) in &p.pins {
                    if n != "gnd" && !n.starts_with("nc") {
                        // Keep high-impedance pads referenced to the moving half, not SPICE ground.
                        writeln!(d, "C{s}pad{i} {s}{n} {g} 3p\nR{s}pad{i} {s}{n} {g} 10meg")?;
                    }
                }
                let tx = if x.typing {
                    // A 0x55 frame overlaps loss of contact at 500 us.
                    let mut bits = vec![(0., 1.)];
                    for i in 0..10 {
                        let t = if s == "r" { 0.496 } else { 0.48732 } + i as f64 / 115.2;
                        bits.extend([(t, 1. - (i % 2) as f64), (t + 0.00001, (i % 2) as f64)]);
                    }
                    pwl(&bits)
                } else if x.uart {
                    format!(
                        "pulse(0 1 {}u 10n 10n 8.67u 17.3611u)",
                        if s == "r" { 501. } else { 509.68 }
                    )
                } else {
                    "1".into()
                };
                let active = x.uart || (x.on && !x.start);
                let enable = if active {
                    format!("pwl(0 0 {off}m 0 {}m 1)", off + 0.0001)
                } else {
                    "1".into()
                };
                let load = if x.start || x.hot {
                    let t = if x.hot && x.on {
                        0.9
                    } else if x.hot {
                        0.4
                    } else {
                        delay + c.slew
                    };
                    pwl(&[
                        (0., 0.002),
                        (t, 0.002),
                        (t + 0.002, c.load),
                        (t + 0.2, c.load),
                        (t + 0.21, 0.025),
                    ])
                } else {
                    c.load.to_string()
                };
                writeln!(
                    d,
                    "V{s}load {s}load 0 {load}
V{s}bit {s}bit 0 {tx}
V{s}oe {s}oe 0 {enable}
B{s}tx {s}tx {g} V=v({s}bit)*v({s}3v3,{g})
B{s}oe {s}tx_off {g} V=v({s}oe)*v({s}3v3,{g})
B{n} {s}3v3 {s}1v1 I=min(.15,max(0,min(v({s}3v3,{s}1v1),1.1-v({s}1v1,{g}))/.15))
B{n}cpu {s}1v1 {g} I=.65*v({s}load)*min(1,max(0,v({s}1v1,{g})))
B{n}io {s}3v3 {g} I=.12*v({s}load)*min(1,max(0,v({s}3v3,{g})))"
                )?;
                if b.contains_key("D90") {
                    let probe = if x.probe {
                        "pulse(0 1 40m 1u 1u 120m 300m)"
                    } else {
                        "0"
                    };
                    writeln!(
                        d,
                        "V{s}pin {s}pin 0 {probe}\nB{s}probe {s}probe {g} V=v({s}pin)*v({s}3v3,{g})"
                    )?;
                    for i in 0..2 {
                        writeln!(d, "D{s}adc{i} {s}adc{i} {s}3v3 steer")?;
                    }
                }
            }
            "W25Q16JVUXIQ" => writeln!(
                d,
                "B{n} {} {g} I=.23*v({s}load)*min(1,max(0,v({s}3v3,{g})-1))",
                pin("8")
            )?,
            // The BOOT button is open.
            "TS-1187A-B-A-B" => {}
            _ if id.starts_with('R') => {
                tol = tol.wrapping_mul(6364136223846793005).wrapping_add(1);
                let sign = if c.seed == 0 {
                    c.spread
                } else {
                    2. * (tol >> 32) as f64 / u32::MAX as f64 - 1.
                };
                writeln!(d, "R{n} {a} {z} {}", p.si()? * (1. + 0.01 * sign))?;
            }
            _ if id.starts_with('C') => writeln!(
                d,
                "C{n} {a} {z} {}",
                p.si()? * if v.ends_with('p') { 1. } else { c.cap }
            )?,
            _ => bail!("no model for {id} {v}"),
        }
    }
    Ok(())
}
