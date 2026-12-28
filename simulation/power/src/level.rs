// Recovered VDD under the right half's two links. Run power level split-right.
use crate::parts::{U6, half, step};
use crate::solve::solve;
use anyhow::Result;
use rayon::prelude::*;
use sim_core::{
    cli::Part,
    draw::sample,
    supply::{Supply, load},
};

// Recovered CR2032 reference from firmware/page-turner/coin.h. Per-holder
// resistances interpolate the pulse tests in circuit.rs, extrapolated near depletion.
const POINTS: [(u16, u8, f64, f64); 12] = [
    (2350, 0, 95., 115.),
    (2450, 0, 75., 105.),
    (2500, 1, 65., 100.),
    (2600, 4, 48., 90.),
    (2700, 10, 36., 80.),
    (2770, 19, 30., 66.),
    (2800, 23, 27., 60.),
    (2840, 31, 25., 54.),
    (2860, 35, 23., 51.),
    (2890, 65, 22., 47.),
    (2920, 90, 20., 40.),
    (3000, 100, 15., 20.),
];
struct Reading {
    active: f64,
    min: f64,
    max: f64,
    low: f64,
    connected: f64,
    resting: f64,
}
fn reading(volt: f64, ohm: f64, high_vf: bool, corner: bool) -> Result<Reading> {
    let mut board = half(corner, 3e6, 0.1);
    board.pair.as_mut().unwrap().weak = high_vf;
    let supply = Supply {
        board: &board,
        u6: U6::default(),
        volt,
        ohm,
        slider: &[(0., 1.)],
        contact: &[],
        usb: &[(0., 0.)],
        rail_v: volt - 0.22,
    };
    let mut deck = supply.netlist() + &crate::link::idle_outlet();
    // 10.1 uC events: every 15 ms to the left half, every fourth of them to the host, which is what the radio
    // simulation shows while typing. Then the left half only, then a quiet interval without radio activity.
    deck += "Vrf rf 0 PULSE(0 6.733333m 0 1u 1u 1.499m 15m 41)
Vhost user 0 PULSE(0 6.733333m 7.5m 1u 1u 1.499m 60m 7)
Vkeys keys 0 PULSE(0 .315m 0 1u 1u 100m 200m 2)
";
    deck += &load("v(rf)+v(user)+v(keys)", &step("v(vdd)-1.6", 10.));
    let wave = solve(&deck, 930., 0.1)?;
    let mv = |t| 1000. * sample(&wave.t_ms, &wave.vdd_v, t);
    // Sweep ADC phase in 0.1 ms increments. Skip samples in radio windows.
    let recovered = |start: f64, period: f64| {
        (0..5)
            .map(|i| start + 51. * i as f64)
            .filter(|t| t % period > 1.501)
            .map(mv)
            .fold(0., f64::max)
    };
    let mut peaks: Vec<_> = (0..1000)
        .map(|i| recovered(90. + i as f64 / 10., 7.5))
        .collect();
    peaks.sort_by(f64::total_cmp);
    let low = wave.vdd_v[wave.at(100.)..wave.at(400.)]
        .iter()
        .copied()
        .fold(9., f64::min);
    Ok(Reading {
        active: peaks[500],
        min: peaks[0],
        max: peaks[999],
        low: 1000. * low,
        connected: recovered(405., 15.),
        resting: mv(930.),
    })
}

pub fn run(part: Part) -> Result<bool> {
    println!(
        "mV per cell | % | 5 samples 51 ms apart, VDD mV | typical median [phase range] | high VF | high VF and R | trough typical/worst | central only | no radio"
    );
    let cases = part.slice(&POINTS)?;
    let rows: Result<Vec<_>> = cases
        .par_iter()
        .map(|&(v, _, r, h)| {
            let test = |ohm, weak, corner| reading(v as f64 / 1000., ohm, weak, corner);
            Ok((
                test(r, false, false)?,
                test(r, true, false)?,
                test(h, true, true)?,
            ))
        })
        .collect();
    for (&(v, pct, _, _), (a, b, c)) in cases.iter().zip(rows?) {
        println!(
            "{v} {pct:3} | {:.0} [{:.0}..{:.0}] | {:.0} | {:.0} | {:.0}/{:.0} | {:.0} | {:.0}",
            a.active, a.min, a.max, b.active, c.active, a.low, c.low, a.connected, a.resting
        );
    }
    Ok(false)
}
