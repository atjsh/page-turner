// Split Keyboard USB-C outlet and two independently powered XIAOs. Run power plug split-pair.
use crate::parts::{Charger, U6, half, xiao_supply};
use crate::port::Rule;
use anyhow::{Context, Result, ensure};
use sim_core::{
    draw::sample,
    solve::raw,
    supply::{load, pwl, sources},
};
use std::ops::Range;

pub const OUTLET: &str = include_str!("outlet.cir");

/// The cable that is pulled first, the one that is pulled last, and the end of a run in ms.
pub const FIRST: f64 = 188.;
pub const LAST: f64 = 234.;
pub const END: f64 = 254.;
/// From the loss of USB to the firmware's event, an estimate.
const EVENT: f64 = 1.;

/// Outlet present, no attached sink. J1 is connected even when both halves use cells.
pub fn idle_outlet() -> String {
    format!(
        ".param fuse=3.5 copper=.317 ga=0 gb=0 ca=0 cb=0\nVpad vbus right 0\nVccplug conn 0 0\nVctl ctl 0 0\nVdrive drive 0 0\nVlogic logic vdd 0\nRempty left 0 1e12\n{OUTLET}"
    )
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pulse {
    None,
    Late,
    Cold,
}

#[derive(Clone, Copy)]
pub struct Link {
    pub name: &'static str,
    pub cells: (f64, f64),
    pub left: Option<(f64, f64)>,
    pub pulse: Pulse,
    pub live: bool,
    pub flip: bool,
    /// A marked cable, with a chip of 1 kohm on the other CC contact.
    pub chip: bool,
    /// The C-to-C lead goes in first.
    pub cold: bool,
    pub host_out: bool,
    pub settled: bool,
    pub loss: f64,
    pub temp: f64,
    pub leak: f64,
    pub input: f64,
    pub source: f64,
    pub esr: f64,
    pub cable: f64,
    pub inductance: f64,
    pub fast: bool,
}

pub const FRESH: (f64, f64) = (3.2, 15.);
pub const EMPTY: (f64, f64) = (0., 1e11);
// Source limits and cable parasitics are scenario assumptions. Rcu includes
// the supply and return traces. The PTC is represented by its initial R.
pub const PC: Link = Link {
    name: "PC",
    cells: FRESH,
    cold: false,
    left: None,
    pulse: Pulse::None,
    live: false,
    flip: false,
    chip: false,
    host_out: false,
    settled: false,
    loss: 3e6,
    temp: 25.,
    leak: 0.1,
    input: 5.,
    source: 0.12,
    esr: 0.07,
    cable: 0.30,
    inductance: 0.50,
    fast: false,
};
pub const COLD: Link = Link {
    name: "USB cold start",
    cold: true,
    cells: EMPTY,
    ..PC
};
pub const FAST: Link = Link {
    name: "low source",
    cells: EMPTY,
    input: 4.75,
    cable: 0.50,
    inductance: 0.80,
    temp: 10.,
    fast: true,
    ..PC
};

/// Current in mA, positive out of the cells. Each half has two identical cells.
pub struct Wave {
    pub ms: Vec<f64>,
    pub right: Vec<f64>,
    pub left: Vec<f64>,
    pub qr: Vec<f64>,
    pub ql: Vec<f64>,
    pub led: Vec<f64>,
    /// D4 and D5 of the right XIAO, behind D21 and D22 of the board.
    pub pins: [Vec<f64>; 2],
    pub branch: Vec<f64>,
    pub host: Vec<f64>,
    pub cells: [Vec<f64>; 2],
    pub start: f64,
    pub release: f64,
}
// The plug dip is a transient on VBUS. The separate 3V3 rail can remain up.
impl Wave {
    pub fn range(&self, from: f64, to: f64) -> Range<usize> {
        self.ms.partition_point(|t| *t < from)..self.ms.partition_point(|t| *t <= to)
    }
    pub fn min(&self, y: &[f64], a: f64, b: f64) -> f64 {
        y[self.range(a, b)]
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
    }
    /// The look at the outlet that changes its contact, from the first one after `from`.
    fn look(&self, rule: &Rule, on: bool, from: f64) -> Option<f64> {
        let times: Vec<f64> = (0..)
            .map(|i| from + f64::from(i) * rule.look_ms)
            .take_while(|t| t < self.ms.last().unwrap())
            .collect();
        let share = |t: &f64| {
            [0, 1].map(|i| sample(&self.ms, &self.pins[i], *t) / sample(&self.ms, &self.qr, *t))
        };
        Some(times[rule.change(on, times.iter().map(share))?])
    }
    pub fn below_us(&self, threshold: f64) -> f64 {
        self.range(self.start - 0.02, self.start + 3.)
            .map(|i| {
                let (a, b) = (self.right[i], self.right[i + 1]);
                let span = (self.ms[i + 1] - self.ms[i]) * 1000.;
                if a.max(b) <= threshold {
                    span
                } else if a.min(b) >= threshold {
                    0.
                } else {
                    span * (threshold - a.min(b)) / (a - b).abs()
                }
            })
            .sum()
    }
}

impl Link {
    fn half(&self, side: &str) -> String {
        let stressed = self.pulse == Pulse::Cold;
        let board = half(stressed, self.loss, self.leak);
        let regulator = U6 {
            out_v: if stressed { 3.2175 } else { 3.3 },
            ..U6::default()
        };
        let (v, r) = if side == "l" {
            self.left.unwrap_or(self.cells)
        } else {
            self.cells
        };
        let rail = (v - board.pair.unwrap().bias(self.temp)).max(0.);
        let rslide = board.slide_ohm / if v > 0. { 1. } else { 1e-11 };
        format!(
            ".subckt half{side} vbus vdd batp draw ready\n{}Rslide batp a {rslide}\n{}{}Busbd vbus 0 I=2.4m*clip((v(vbus)-3.4)*5)\n{}.ends\n",
            sources(v, r, board.pair, &[]),
            board.netlist(rail, rail),
            xiao_supply(&regulator, rail, Charger::FromPad),
            load("v(draw)", "clip((v(vdd)-1.60)*10)")
        )
    }
    /// Panasonic AQY211EH timing is specified at 90% and 10% of fixture current.
    /// Model a 5 ohm fixture and vary the unspecified rise slope separately.
    fn start(&self, led: f64) -> f64 {
        led + 1.5 - 0.9 * if self.fast { 0.001 } else { 0.100 }
    }
    /// When the computer and the left half are plugged in.
    fn plugged(&self) -> (f64, f64) {
        if self.cold { (45., 2.) } else { (2., 45.) }
    }
    /// The first and the last cable to be pulled, and the end.
    fn pulled(&self) -> (f64, f64, f64) {
        if self.settled {
            (6., 26., 46.)
        } else {
            (FIRST, LAST, END)
        }
    }
    /// K1 lit from `led` to `off`, both in ms. Without them the outlet stays off.
    fn deck(&self, light: Option<(f64, f64)>) -> String {
        let (h, l) = self.plugged();
        let (first, last, end) = self.pulled();
        let (led, off) = light.unwrap_or((end, end));
        let (hu, lu) = if self.host_out {
            (first, last)
        } else {
            (last, first)
        };
        let gate = |a, b| {
            if self.settled {
                pwl(&[(0., 1.), (b, 1.), (b + 0.002, 0.)])
            } else {
                pwl(&[(0., 0.), (a, 0.), (a + 0.002, 1.), (b, 1.), (b + 0.002, 0.)])
            }
        };
        let start = self.start(led);
        let release = off + 0.1;
        let ctrl = if light.is_none() {
            "0".into()
        } else {
            let mut p = if self.settled {
                vec![(0., 1.)]
            } else {
                vec![
                    (0., 0.),
                    (start, 0.),
                    (start + if self.fast { 0.001 } else { 0.100 }, 1.),
                ]
            };
            p.extend([(release - 0.018, 1.), (release + 0.002, 0.)]);
            pwl(&p)
        };
        let drive = if light.is_none() {
            "0".into()
        } else if self.settled {
            pwl(&[(0., 1.), (off, 1.), (off + 0.001, 0.)])
        } else {
            pwl(&[
                (0., 0.),
                (led, 0.),
                (led + 0.001, 1.),
                (off, 1.),
                (off + 0.001, 0.),
            ])
        };
        let src = if self.settled || self.live {
            self.input.to_string()
        } else {
            pwl(&[(0., 0.), (h, 0.), (h + 0.5, self.input)])
        };
        let draw = |a: f64, b: f64| {
            let ma = if self.fast { 0.016 } else { 0.00773 };
            if self.settled {
                return pwl(&[(0., ma), (b + 5.998, ma), (b + 6., 0.)]);
            }
            let mut p = vec![(0., 0.), (a, 0.), (a + 0.35, ma), (b, ma)];
            let radio = 9.7e-6 / 0.0015;
            if self.pulse == Pulse::Late {
                p.extend([
                    (b + 0.003, ma),
                    (b + 4.5, ma),
                    (b + 4.503, ma + radio),
                    (b + 6., ma + radio),
                    (b + 6.01, 0.),
                ]);
            } else {
                let (tail, burst) = if self.pulse == Pulse::Cold {
                    (0.016, radio)
                } else {
                    (0.00773, 0.)
                };
                p.extend([
                    (b + 0.003, tail + burst),
                    (b + 1.5, tail + burst),
                    (b + 1.503, tail),
                    (b + 5.998, tail),
                    (b + 6., 0.),
                ]);
            }
            pwl(&p)
        };
        // The left half works on 5 V once K1 has closed.
        let left = if light.is_none() {
            ("0".into(), "0".into())
        } else {
            (draw(start, first), gate(start + 29.5, first))
        };
        let v = self.cells.0;
        let (limits, init, uic) = if self.settled {
            (
                "abstol=1p vntol=1u",
                format!(
                    ".nodeset v(br)={v} v(bl)={v} v(qr)=3.3 v(ql)=3.3 v(right)=4.97 v(left)=4.85 v(port)=4.99 v(xr.vbat)=4.2 v(xl.vbat)=4.2"
                ),
                "",
            )
        } else {
            ("abstol=1n vntol=10u", String::new(), "uic")
        };
        let dt = if self.fast { 2.5 } else { 10. };
        // Closing is decided long before the first cable is pulled.
        let end = if light.is_none() { first - 5. } else { end };
        let (fuse, copper) = if self.fast {
            (2.5, 0.299)
        } else {
            (3.5, 0.317)
        };
        let chip = if self.chip { 1. / 1000. } else { 0. };
        let sink = 1. / 5100.;
        let (ga, gb, ca, cb) = if self.flip {
            (0., sink, chip, 0.)
        } else {
            (sink, 0., 0., chip)
        };
        let bulk = if self.live { self.input } else { 0. };
        format!("Split Keyboard
.temp {}
.options method=gear maxord=2 reltol=0.00015 {limits} itl4=300 gmin=1e-13 tnom=25
.param bulk={bulk} ga={ga} gb={gb} ca={ca} cb={cb}
.param ilim=.50 rsrc={} cport=120u esr={} rcable={} lcable={}u fuse={fuse} copper={copper}
Vset set 0 {src}
Vplug plug 0 {}
Vccplug conn 0 {}
Vctl ctl 0 {ctrl}
Vdrive drive 0 {drive}
Vlogic logic qr 0
{OUTLET}
Bsource 0 port I=min({{ilim}},pos(v(set,port)/{{rsrc}}))
Cbulk buf 0 {{cport}} ic={{bulk}}
Rbulk port buf {{esr}}
Vboundary port pin 0
Bplug pin cord I=v(pin,cord)*(1p+50*v(plug)^2)
Ccord cord 0 1n
Rlead cord cable {{rcable-0.02}}
Lhost cable right {{lcable}}

Vlr lr 0 {}
Vll ll 0 {}
Vcr cr 0 {}
Vcl cl 0 {}
Xr right qr br lr cr halfr
Xl left ql bl ll cl halfl
{}{}
{init}
.save v(right) v(left) v(qr) v(ql) i(vboundary) i(llink) i(vsense) v(pina) v(pinb) i(v.xr.vbat) i(v.xl.vbat) i(v.xr.vbat2) i(v.xl.vbat2)
.tran {dt}u {end}m 0 {dt}u {uic}
.end",self.temp,self.source,self.esr,self.cable,self.inductance,gate(h,hu),gate(l,lu),
draw(h,hu),left.0,gate(h+29.5,hu),left.1,
self.half("r"),self.half("l"))
    }

    fn run(&self, light: Option<(f64, f64)>) -> Result<Wave> {
        let read = raw(&self.deck(light))?;
        let scale = |name: &str, k: f64| -> Result<Vec<_>> {
            Ok(read(name)?.into_iter().map(|x| x * k).collect())
        };
        let ms = scale("time", 1000.)?;
        let (first, _, end) = self.pulled();
        let (led, off) = light.unwrap_or((end, end));
        let end = if light.is_none() { first - 5. } else { end };
        ensure!(
            ms.last().is_some_and(|t| *t > end - 0.001),
            "incomplete outlet trace"
        );
        let cells = |side: &str| -> Result<Vec<f64>> {
            let a = scale(&format!("v.x{side}.vbat"), -1000.)?;
            let b = scale(&format!("v.x{side}.vbat2"), -1000.)?;
            ensure!(
                a.iter().zip(b).all(|(p, q)| (p - q).abs() < 1e-6),
                "unequal currents"
            );
            Ok(a)
        };
        Ok(Wave {
            ms,
            right: read("right")?,
            left: read("left")?,
            qr: read("qr")?,
            ql: read("ql")?,
            host: scale("vboundary", 1000.)?,
            branch: scale("llink", 1000.)?,
            led: scale("vsense", 1000.)?,
            pins: [read("pina")?, read("pinb")?],
            cells: [cells("r")?, cells("l")?],
            start: self.start(led),
            release: off,
        })
    }
    /// The firmware looks at the CC contacts from 20 ms after USB has come. A half without cells starts first, which
    /// takes longer, but nothing changes meanwhile.
    pub fn solve(&self) -> Result<Wave> {
        let rule = Rule::read()?;
        let looks = if self.settled {
            0.
        } else {
            self.plugged().0 + rule.look_ms
        };
        let led = if self.settled {
            0.
        } else {
            self.run(None)?
                .look(&rule, false, looks)
                .context("the outlet stays off")?
        };
        let (first, _, end) = self.pulled();
        let w = self.run(Some((led, end)))?;
        let lost = w.range(first, end).find(|&i| w.right[i] < 3.6);
        let lost = w.ms[lost.context("USB stays")?] + EVENT;
        // The looks go on in their own rhythm.
        let next = looks + ((first - looks) / rule.look_ms).ceil() * rule.look_ms;
        let off = w.look(&rule, true, next).unwrap_or(end).min(lost);
        ensure!(off < end - 5., "late outlet release");
        self.run(Some((led, off)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attach_and_hold() -> Result<()> {
        let w = PC.solve()?;
        let v = w.min(&w.right, w.start - 0.02, w.start + 3.);
        assert!((v - 4.887328).abs() < 0.002, "{v}");
        let w = Link {
            settled: true,
            loss: 100e6,
            ..PC
        }
        .solve()?;
        let na = -w.cells[0][w.range(4., 5.99).start] * 1e6;
        assert!((na - 33.98).abs() < 0.2, "{na}");
        Ok(())
    }
}
