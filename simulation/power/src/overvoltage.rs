use crate::circuit::{Case, PLUG, PULL, base, deck};
use crate::judge::POF;
use crate::protection::Supply;
use crate::solve::{Trace, solve};
use anyhow::{Context, Result};
use rayon::prelude::*;

fn cases(alternate: bool, bypass: bool) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut add = |start: f64, end: f64, slider: bool, idle: bool, large_cap: bool| {
        let c = Case {
            name: format!(
                "{start}V-{end}V_{}_{}",
                if slider { "on" } else { "off" },
                if idle {
                    "idle"
                } else if large_cap {
                    "large"
                } else {
                    "active"
                }
            ),
            usb: vec![(0., 0.), (PLUG, start), (PULL, end)],
            slider,
            supply: Supply {
                alternate,
                bypass,
                inspect: true,
                early: end == 0. && start <= 5.5,
                large_cap,
                high_rail: start != 5.,
                idle,
                ..Supply::default()
            },
            ..base()
        };
        cases.push(c);
    };
    if bypass {
        add(5.5, 20., true, false, false);
        return cases;
    }
    for slider in [true, false] {
        for normal in [4.75, 5.5] {
            add(normal, 0., slider, false, false);
        }
        for bad in [9., 12., 20.] {
            add(bad, 0., slider, false, false);
            add(5.5, bad, slider, false, false);
        }
    }
    // No radio events or wired load after PLUG: e.g. a suspended host.
    add(5., 0., true, true, false);
    for end in [0., 20.] {
        add(5.5, end, true, false, true);
        add(5.5, end, true, true, false);
    }
    cases
}

fn check(c: &Case, tr: Trace) -> Result<(String, bool)> {
    let stats = crate::judge::judge(&tr);
    let pins = tr.pins.context("missing USB pin traces")?;
    let cold_fault = c.usb[1].1 > 5.5;
    let live_fault = c.usb[2].1 > 5.5;
    let (mut conn, mut vin, mut slew, mut bus, mut vdd) = (0f64, 0f64, 0f64, 0f64, 0f64);
    let (mut low, mut steady) = (f64::INFINITY, f64::INFINITY);
    let mut fail = Vec::new();
    let mut require = |ok: bool, how| {
        if !ok && !fail.contains(&how) {
            fail.push(how);
        }
    };
    let (mut peak, mut charge) = ([0f64; 2], [0f64; 2]);
    let mut recovered = false;
    let mut started = false;
    let mut off_at = None;
    let mut trip_at = None;
    let mut peak_at = 0.;
    let mut transfer = f64::INFINITY;
    let mut usb_rail = f64::INFINITY;
    let mut over_ms = 0.;
    let mut positive_ms = [0.; 2];
    let mut start_at = None;
    let mut drop_mv = 0f64;
    let mut plug_pulse_ms = 0.;
    let mut plug_pulse_uc = 0.;
    let mut pull_reverse = 0f64;
    let mut pull_charge = 0.;
    let mut pull_ms = 0.;
    anyhow::ensure!(
        tr.t_ms.last().unwrap() >= &(c.end() - 0.01),
        "truncated trace"
    );
    let running = if c.slider { 79. } else { PLUG + 50. };
    for k in 1..tr.t_ms.len() {
        let t = tr.t_ms[k];
        let dt = t - tr.t_ms[k - 1];
        let rail = tr.vdd_v[k];
        let vb = tr.vbus_v[k];
        if rail >= POF && !c.slider {
            start_at.get_or_insert(t - PLUG);
        }
        if c.slider && t >= PULL {
            transfer = transfer.min(rail);
        }
        let vi = pins.input[k];
        let delta = (vi - pins.input[k - 1]).abs() / (dt * 1000.);
        conn = conn.max(pins.connector[k].abs());
        vin = vin.max(vi.abs());
        slew = slew.max(delta);
        bus = bus.max(vb);
        require((-0.3..6.).contains(&pins.anode[k]), "ideal-input");
        if (79. ..PLUG).contains(&t) {
            drop_mv = drop_mv.max(1000. * (pins.anode[k] - rail));
        }
        vdd = vdd.max(rail);
        require(vb > -0.3 && vb < 5.8, "VBUS");
        require(rail > -0.3 && rail <= 3.6, "VDD");
        let powered = c.slider || (!cold_fault && t < PULL);
        started |= rail >= POF;
        if powered && started {
            require(rail >= POF, "power-fail");
        }
        if powered && t > running {
            low = low.min(rail);
            require(started, "no-start");
        }
        if !cold_fault && t < PULL {
            require(pins.trip[k] < 0.5, "false-trip");
            if t > PLUG + 50. {
                steady = steady.min(vb);
                usb_rail = usb_rail.min(rail);
                require((4.35..=5.5).contains(&vb), "supply");
            }
        } else if cold_fault {
            require(vb < 0.3 && pins.ready[k] < 0.5, "cold-fault");
        }
        if live_fault && t >= PULL {
            if pins.trip[k] > 0.5 {
                trip_at.get_or_insert(t);
            }
            if pins.ready[k] < 0.5 {
                off_at.get_or_insert(t);
            }
            if t > PULL + 0.02 {
                require(pins.ready[k] < 0.5, "cutoff");
            }
        }
        if t > c.end() - 50. {
            require(vb < 0.3, "discharge");
            recovered |= rail >= POF && tr.cell_ma[k] > 0.;
        }
        // Report the valid plug ramp separately, including its above-limit charge.
        let post = usize::from(cold_fault || !crate::judge::PLUG_RAMP.contains(&t));
        let ma = (-tr.cell_ma[k]).max(0.);
        let prev = -tr.cell_ma[k - 1];
        let now = -tr.cell_ma[k];
        let duration = |level| match (prev > level, now > level) {
            (true, true) => dt,
            (false, false) => 0.,
            _ => dt * (prev.max(now) - level) / (prev - now).abs(),
        };
        let active = duration(0.);
        if t >= PULL {
            pull_reverse = pull_reverse.max(ma);
            pull_charge += (ma + prev.max(0.)) * 0.5 * active;
            pull_ms += active;
        }
        positive_ms[post] += active;
        let pulse = duration(0.001);
        over_ms += pulse;
        if post == 0 {
            plug_pulse_ms += pulse;
            plug_pulse_uc += 0.5 * (prev.max(0.001) + now.max(0.001)) * pulse;
        }
        if post == 1 && ma > peak[post] {
            peak_at = t;
        }
        peak[post] = peak[post].max(ma);
        charge[post] += (ma + prev.max(0.)) * 0.5 * active;
    }
    require(
        !live_fault || (trip_at.is_some() && off_at.is_some()),
        "no-trip",
    );
    require(conn < 48. && vin < 60. && slew <= 100., "input");
    require(!c.slider || recovered, "no-recovery");
    // Energizer CR2032, Max Rev Charge = 1 uA. No pulse allowance specified.
    require(peak[1] <= 0.001, "reverse");
    if c.supply.turn_off_us.is_some() {
        // Regression limit for the 200 us stress run only. Allow 25 uA
        // (modeled peak ~19 uA) and 25 uA x 200 us = 5 nC above 1 uA.
        require(peak[0] <= 0.025 && plug_pulse_uc <= 0.005, "slow-off-pulse");
    } else {
        require(peak[0] <= 0.001, "plug-reverse");
    }
    let delay = off_at.zip(trip_at).map(|(off, trip)| (off - trip) * 1000.);
    let value = |v: f64| {
        if v.is_finite() {
            format!("{v:.5}")
        } else {
            String::new()
        }
    };
    let pairing = if c.pairs() {
        value(stats.min[1])
    } else {
        String::new()
    };
    let row = format!(
        "{},{conn:.4},{vin:.4},{slew:.4},{bus:.5},{},{},{vdd:.4},{:.6},{:.8},{:.6},{:.9},{peak_at:.6},{},{},{},{:.6},{:.7},{over_ms:.7},{},{:.7},{:.5},{pairing},{drop_mv:.4},{plug_pulse_ms:.7},{plug_pulse_uc:.9},{:.6},{pull_charge:.9},{pull_ms:.7},{}",
        c.name,
        value(steady),
        value(low),
        peak[0],
        charge[0],
        1000. * peak[1],
        charge[1],
        delay.map(value).unwrap_or_default(),
        value(usb_rail),
        value(transfer),
        if cold_fault { 0. } else { stats.on_usb_ma },
        positive_ms[1],
        start_at.map(value).unwrap_or_default(),
        positive_ms[0],
        stats.rise,
        pull_reverse * 1e3,
        fail.join("|")
    );
    Ok((row, !fail.is_empty()))
}

pub fn run(alternate: bool, bypass: bool, slow_off: bool) -> Result<bool> {
    if bypass {
        return run_cases(cases(alternate, true));
    }
    let mut tests = Vec::new();
    for (volt, ohm) in [
        (3.3, 10.),
        (3.2, 15.),
        (3., 20.),
        (2.9, 45.),
        (2.8, 60.),
        (2.7, 80.),
    ] {
        let mut group = cases(alternate, false);
        group.retain(|c| c.slider || volt == 3.);
        if volt == 3. {
            for uf in [440., 528.] {
                for idx in [0, 8] {
                    let mut c = group[idx].clone();
                    c.name.push_str(&format!("_{uf}u"));
                    c.uf = uf;
                    group.push(c);
                }
            }
        }
        // Also exercise the low setpoint during active transfers and idle
        // cutoff, in addition to the high setpoint and cold adapter.
        for (idx, idle) in [(0, false), (7, false), (7, true)] {
            let mut c = group[idx].clone();
            c.name.push_str(if idle { "_quiet_low" } else { "_low" });
            c.supply.idle = idle;
            c.supply.high_rail = false;
            c.supply.large_cap = true;
            group.push(c);
        }
        for mut c in group {
            c.volt = volt;
            c.ohm = ohm;
            c.name = format!("{volt}V-{ohm}R_{}", c.name);
            c.supply.turn_off_us = slow_off.then_some(200.);
            tests.push(c);
        }
    }
    run_cases(tests)
}

fn run_cases(cases: Vec<Case>) -> Result<bool> {
    println!(
        "case,connector_v,in_v,slew_v_us,vbus_max,usb_min,running_min,vdd_max,plug_ma,plug_uc,other_ua,other_uc,other_peak_ms,off_us,usb_rail_min,transfer_min,cell_on_usb_ma,reverse_ms,over_1ua_ms,start_ms,plug_reverse_ms,rise_ms,pairing_min,drop_mv,plug_over_1ua_ms,plug_over_1ua_uc,pull_rev_ua,pull_rev_uc,pull_rev_ms,violations"
    );
    let results: Vec<_> = cases
        .into_par_iter()
        .map(|c| {
            deck(&c, false)
                .and_then(|body| solve(&body))
                .and_then(|tr| check(&c, tr))
                .with_context(|| c.name)
        })
        .collect();
    let mut failed = false;
    for result in results {
        let (row, violation) = result?;
        println!("{row}");
        failed |= violation;
    }
    Ok(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_needs_both_firmware_checks() {
        let mut c = base();
        assert!(c.pairs());
        c.ohm = 90.;
        assert!(!c.pairs()); // quiet passes, loaded fails
        c.ohm = 10.;
        c.volt = 2.8;
        assert!(!c.pairs()); // loaded passes, quiet fails
    }

    #[test]
    fn reject_two_ms_turn_off() -> Result<()> {
        let mut c = cases(false, false).remove(7);
        c.supply.turn_off_us = Some(2000.);
        let trace = solve(&deck(&c, false)?)?;
        assert!(crate::judge::judge(&trace).into_cell_ua > 1.);
        let (row, failed) = check(&c, trace.clone())?;
        eprintln!("{row}");
        assert!(failed && row.contains("slow-off-pulse"));
        c.supply.turn_off_us = None;
        let (row, failed) = check(&c, trace)?;
        assert!(failed && row.contains("plug-reverse"));
        Ok(())
    }
}
