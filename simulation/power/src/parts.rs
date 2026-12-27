//! The power parts: the Seeed XIAO nRF52840's own and those on our boards.
//! Every value names its datasheet or is marked as an assumption.
use std::fmt::Write;

/// How U6's output discharge behaves while EN is low and only the output is driven.
/// The datasheet gives it only for VIN = 4.3 V, EN = 0 V (SGM2040 p. 5). Everything here is an assumption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Discharge {
    Never,
    /// Its gate hangs on OUT, so it is fully on whenever EN is low.
    FromOut,
    /// Its gate hangs on IN and needs about 0.7 V there.
    FromIn,
    /// A real transistor sized for `dis_ohm` at 4.3 V, its gate on OUT or IN, off below `vth`.
    Gate {
        from_out: bool,
        vth: f64,
    },
}

/// The XIAO's 3.3 V regulator, SGM2040-3.3 (Rev. B). Its EN is tied to its input.
#[derive(Clone, Copy, Debug)]
pub struct U6 {
    pub discharge: Discharge,
    /// 60 ohm typical, no limits given.
    pub dis_ohm: f64,
    /// Drop from OUT back to IN before the comparator trips. Not given.
    pub body_v: f64,
    /// Reverse comparator: 0.8 V typical, no limits given. Its delay is not given.
    pub block_v: f64,
    pub block_us: f64,
    /// EN threshold: sure low at 0.4 V, sure high at 1.4 V.
    pub en_v: f64,
    /// 3.3 V +-2.5 % over temperature.
    pub out_v: f64,
}

impl Default for U6 {
    fn default() -> Self {
        Self {
            discharge: Discharge::FromOut,
            dis_ohm: 60.,
            body_v: 0.6,
            block_v: 0.8,
            block_us: 1.,
            en_v: 0.9,
            out_v: 3.3,
        }
    }
}

/// A soft step: 0 below zero, 1 from `1/k` on.
pub fn step(x: &str, k: f64) -> String {
    format!("min(1,max(0,({x})*{k}))")
}

impl U6 {
    pub fn netlist(&self, en: &str) -> String {
        let dis = match self.discharge {
            Discharge::Never => "0".into(),
            Discharge::FromOut => "1".into(),
            Discharge::FromIn => step("v(vin)-.7", 1.4),
            Discharge::Gate { from_out, vth } => {
                // Square law, written as a share of v(vdd)/dis_ohm.
                let node = if from_out { "v(vdd)" } else { "v(vin)" };
                let over = format!("max(0,{node}-{vth})");
                let u = format!("min(v(vdd),{over})");
                format!("({over}*{u}-{u}*{u}/2)/max(.01,v(vdd))/{}", 4.3 - vth)
            }
        };
        format!(
            "Bens ens 0 V={}
Bblk1 blk1 0 V={}
Rblk blk1 blk 1k
Cblk blk 0 {}n ic=0
Brev vdd vin I=(1-v(blk))*min(1,max(0,v(vdd,vin)-{})/.7)+.4u*{}
Breg vin vdd I=v(ens)*{}*min((v(vdd)<.4?.1:.48),max(0,min(10*({}-v(vdd)),v(vin,vdd)/.7)))
Bdis vdd 0 I=(1-v(ens))*v(vdd)/{}*{dis}
Biq6 vin 0 I=(.75u+.25u*v(ens))*{}
",
            step(&format!("v({en})-{}+.025", self.en_v), 20.),
            step(&format!("v(vdd,vin)-{}", self.block_v), 50.),
            self.block_us,
            self.body_v,
            step("v(vdd,vin)-.05", 10.),
            step("v(vin)-1.2", 5.),
            self.out_v,
            self.dis_ohm,
            step("v(vin)", 2.),
        )
    }
}

/// The XIAO's 2.2 uF 0201 ceramics, `uf` of them in all, which lose capacitance with voltage. Seeed does not name
/// the maker. Curve: Samsung CL03A225MQ3CRN, -19 % at 1 V, -46 % at 2 V, -63 % at 3 V, -67 % at 3.3 V.
/// ngspice ignores the start voltage of a capacitor given by a formula. So a plain capacitor holds the charge, and a
/// source between the pins gives the voltage that belongs to it.
fn ceramic(name: &str, a: &str, b: &str, uf: f64, volt: f64) -> String {
    let (k3, k5) = (0.0752, 0.00939);
    let voltage = |x: f64| x * (1. + k3 * x * x + k5 * x.powi(4));
    let (mut low, mut high) = (0., volt);
    for _ in 0..50 {
        let mid = (low + high) / 2.;
        if voltage(mid) < volt {
            low = mid;
        } else {
            high = mid;
        }
    }
    let q = format!("v(q{name})");
    format!(
        "V{name} {a} s{name} 0
B{name} s{name} {b} V={q}*(1+{k3}*{q}^2+{k5}*{q}^4)
F{name} 0 q{name} V{name} 1
C{name} q{name} 0 {uf}u ic={low:.6}
"
    )
}

/// Everything on the XIAO between 5V, BAT and 3V3, the same in Seeed's board files v1.1, v1.2 and v1.3.
/// Q1: LP0404N3T5G Rev. G p. 2, threshold 0.92 V typical. Gate leakage only given as 10 uA at most: see `--leak`.
/// D1: SDM20U40, DS30393 Rev. 12 p. 2 and fig. 2. Backwards 0.08 uA typical at 3 V.
/// Charger BQ25101, SLUSBV8C p. 5: 75 nA at most into BAT without USB, 1 mA at most from USB.
/// Capacitors: C4 on VIN, C30 on BAT, C9 and C25 on 5V, five on 3V3. `rail_v` is what is left on 3V3.
pub fn xiao(u6: &U6, rail_v: f64) -> String {
    // U6's input is never lower than this, and Q1 keeps BAT at the same voltage.
    let in_v = f64::max(0., rail_v - u6.body_v);
    format!(
        "{}{}{}{}{}{}Rown own 0 .02\n",
        u6.netlist("vin"),
        power_tree(),
        ceramic("4", "vin", "0", 2.2, in_v),
        ceramic("30", "vbat", "0", 2.2, in_v),
        ceramic("9", "vbus", "0", 4.4, 0.),
        ceramic("3", "vdd", "own", 11., rail_v),
    )
}

/// The 20 pF of the two diodes are assumed. They matter only to the solver.
pub fn power_tree() -> String {
    format!(
        "Bq1 vin vbat I=v(vin,vbat)*{}/.8
Dq1 vbat vin body
.model body D(is=1e-12 n=1.05 rs=.3 cjo=20p)
R9 vbus 0 100k
D1 vbus vin sch
.model sch D(is=50n n=1.05 rs=.7 cjo=20p)
Rd1 vin vbus 100meg
Bchg 0 vbat I={usb}*min(50m,max(0,10*(4.2-v(vbat))))
Bchl vbat 0 I=75n*{}
Bstby vbus 0 I=1m*{usb}
",
        step("max(v(vin),v(vbat))-v(vbus)-.8", 2.),
        step("v(vbat)", 2.),
        usb = step("v(vbus)-3.4", 5.),
    )
}

/// What stands between the slider (node `a`) and 3V3 (node `vdd`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blocker {
    /// XC8110AA01. `slow` multiplies its gate delays, `drop_v` is the forward drop it holds, 0 to 35 mV.
    Xc8110 {
        slow: f64,
        drop_v: f64,
    },
    /// LP0701N3-G, P-channel: drain on the slider, source on 3V3, gate on the XIAO's 5V pad.
    Lp0701 {
        vth: f64,
        k: f64,
        r0: f64,
        body_rs: f64,
        leak_ua: f64,
    },
    /// 1N5819, for the published readings: 0.18 V at 1.5 mA, 0.19 V at 0.44 mA.
    Schottky,
    Wire,
}

impl Blocker {
    pub fn netlist(&self) -> String {
        match *self {
            // XC8110 p. 5, 6, 11: 1.5 V floor, 150 mA for the first 0.5 ms, 30 mA minimum into a short, 0.2 ohm typical
            // and 0.32 ohm at most, off once VOUT is within the drop of VIN, 0.1 uA at most backwards.
            Blocker::Xc8110 { slow, drop_v } => format!(
                "Bup1 up1 0 V={}*{}
Rup up1 up 1k
Cup up 0 {}n ic=0
Btg tg 0 V={}*{}
Bg tg g I=v(tg,g)*(v(tg)>v(g)?{}:{})
Cg g 0 1n ic=0
Rg g 0 1e12
Bpass a vdd I=min((v(vdd)<1.1?.03:.15),v(a,vdd)*max(0,v(g))/.32)
Bback vdd a I=.1u*{}
Bidq a 0 I=3u*{}
",
                step("v(a)-1.5+.025", 20.),
                step("v(a)-1.2+.025", 20.),
                20. / 2.3,
                step("v(up)-.9", 20.),
                step(&format!("v(a,vdd)-{drop_v}"), 100.),
                1e-3 / (5. * slow),
                1e-3 / (8. * slow),
                step("v(vdd,a)", 40.),
                step("v(a)", 1.),
            ),
            Blocker::Lp0701 {
                vth,
                k,
                r0,
                body_rs,
                leak_ua,
            } => {
                // Square law as the difference of two smooth terms, one per end, so either end can be the source.
                let over =
                    |n: &str| format!(".045*ln(1+exp(min(200,(v({n})-v(vbus)-{vth})/.045)))");
                format!(
                    "Bpass a fet I={}*(({})^2-({})^2)
Rfet fet vdd {}
Dfet a vdd fetd
.model fetd D(is=1e-12 n=1.05 rs={body_rs})
Bback vdd a I={leak_ua}u*{}
",
                    k / 2.,
                    over("a"),
                    over("fet"),
                    r0.max(0.01),
                    step("v(vdd,a)", 20.),
                )
            }
            Blocker::Schottky => {
                "Ds a k sk\n.model sk D(is=1.3u n=1.05 rs=.1)\nBpass k vdd I=v(k,vdd)/.001\n".into()
            }
            Blocker::Wire => "Bpass a vdd I=v(a,vdd)/.01\n".into(),
        }
    }
}

/// One circuit from the cell to 3V3. Working capacitances at 3 V.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    pub name: &'static str,
    pub blocker: Blocker,
    /// Across the cell, before the slider.
    pub cell_uf: f64,
    pub cell_esr: f64,
    /// At the blocker's input.
    pub in_uf: f64,
    /// On 3V3, besides the XIAO's own.
    pub rail_uf: f64,
    pub rail_esr: f64,
    /// From the 5V pad to ground, 0 for none.
    pub pull_ohm: f64,
    /// Slider contact and copper.
    pub slide_ohm: f64,
    /// Accepted charge into the cell per USB event, uC.
    pub accepted_uc: f64,
}

/// Prod2-SM: 2 x 47 uF 1210 across the cell, XC8110, 1 uF at its input and output.
pub const SM: Board = Board {
    name: "prod2-sm",
    blocker: Blocker::Xc8110 {
        slow: 1.,
        drop_v: 0.02,
    },
    cell_uf: 72.,
    cell_esr: 0.02,
    in_uf: 1.,
    rail_uf: 1.,
    rail_esr: 0.01,
    pull_ohm: 0.,
    slide_ohm: 0.1,
    accepted_uc: 10.9,
};

/// Prod2-TH: 100 uF across the cell, LP0701, 4.7 uF on 3V3 and 270 ohm that empty the 5V pad, the MOSFET's gate, when
/// USB is pulled. This is the high end of the MOSFET's threshold, with the other parts at the end that is worse there.
/// LP0701N3-G, DS20005447A p. 2: 2, 1.7 and 1.3 ohm typical at 2, 3 and 5 V, 4 and 2 ohm at most at 2 and 3 V,
/// threshold 0.5 to 1 V, 0.1 uA at most when off at 25 C.
/// FG24X7R1E475KRT06, TDK's data sheet: +-10 %, -6 % at 3.3 V. The resistor is taken at +-5 %.
pub const TH_HIGH: Board = Board {
    name: "prod2-th, high threshold",
    blocker: Blocker::Lp0701 {
        vth: 1.,
        k: 0.25,
        r0: 0.,
        body_rs: 1.4,
        leak_ua: 0.1,
    },
    cell_uf: 80.,
    cell_esr: 2.9,
    in_uf: 0.01,
    rail_uf: 3.8,
    rail_esr: 0.02,
    pull_ohm: 284.,
    slide_ohm: 0.21,
    accepted_uc: 22.,
};

pub const TH_TYPICAL: Board = Board {
    name: "prod2-th, typical",
    blocker: Blocker::Lp0701 {
        vth: 0.7,
        k: 1.11,
        r0: 1.3,
        body_rs: 0.9,
        leak_ua: 0.1,
    },
    cell_uf: 100.,
    cell_esr: 1.5,
    rail_uf: 4.4,
    pull_ohm: 270.,
    ..TH_HIGH
};

pub const TH_LOW: Board = Board {
    name: "prod2-th, low threshold",
    blocker: low(0.1),
    cell_uf: 120.,
    cell_esr: 0.8,
    rail_uf: 4.9,
    rail_esr: 0.01,
    pull_ohm: 257.,
    ..TH_HIGH
};

/// At 60 C. The leakage is our estimate between the limits at 25 C (0.1 uA) and 125 C (1 mA).
pub const TH_HOT: Board = Board {
    name: "prod2-th, low threshold, 60 C",
    blocker: low(2.5),
    accepted_uc: 25.,
    ..TH_LOW
};

const fn low(leak_ua: f64) -> Blocker {
    Blocker::Lp0701 {
        vth: 0.5,
        k: 1.11,
        r0: 1.1,
        body_rs: 0.9,
        leak_ua,
    }
}

impl Board {
    /// From the slider's far side to 3V3. `batp` is the holder.
    pub fn netlist(&self, volt: f64, rail_v: f64) -> String {
        let mut o = String::new();
        if self.cell_uf > 0. {
            writeln!(
                o,
                "Cf batp cf {}u ic={volt}\nRcf cf 0 {}",
                self.cell_uf, self.cell_esr
            )
            .unwrap();
        }
        // With the slider open the MOSFET stays on, so its input follows 3V3.
        let in_v = match self.blocker {
            Blocker::Lp0701 { .. } => rail_v,
            _ => 0.,
        };
        writeln!(o, "Ca a ca {}u ic={in_v}\nRca ca 0 .01", self.in_uf).unwrap();
        if self.rail_uf > 0. {
            writeln!(
                o,
                "Co vdd co {}u ic={rail_v}\nRco co 0 {}",
                self.rail_uf, self.rail_esr
            )
            .unwrap();
        }
        if self.pull_ohm > 0. {
            writeln!(o, "Rpull vbus 0 {}", self.pull_ohm).unwrap();
        }
        o + &self.blocker.netlist()
    }
}
