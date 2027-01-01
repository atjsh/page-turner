use super::*;
use link::{cable, pair};
use sim_core::sample;

fn probe(d: String, name: &str, r: &Board) -> Result<()> {
    let p = run(d, 161000., 150.)?;
    stress::pins(&p, r, "r")?;
    if name == "left" {
        trace("probe", &p, &["radc0", "radc1", "r3v3", "rprobe"])?;
    }
    let t = p.values("time")?;
    let code = |n: &str, ms: f64| -> Result<i32> {
        let a = sample(t, p.values(n)?, ms * 1e-3);
        Ok((4095. * a / sample(t, p.values("r3v3")?, ms * 1e-3))
            .round()
            .clamp(0., 4095.) as i32)
    };
    let mut good = true;
    for ms in (5..=160).step_by(5) {
        let [a, b] = [code("radc0", ms as f64)?, code("radc1", ms as f64)?];
        good &= match ms {
            5..=40 => a < 300 && b < 300,
            45..=80 => true,
            _ => (375..=890).contains(&a) && (1050..=1950).contains(&b) && b - a >= 320,
        };
    }
    ensure!(
        good == matches!(name, "left" | "TRS"),
        "unexpected ID for {name}"
    );
    println!(
        "probe {name} {good} adc {},{} -> {},{} -> {},{} ring {:.4} tip_mA {:.4}",
        code("radc0", 35.)?,
        code("radc1", 35.)?,
        code("radc0", 85.)?,
        code("radc1", 85.)?,
        code("radc0", 160.)?,
        code("radc1", 160.)?,
        peak(p.values("rring2")?),
        1e3 * peak(p.values("@rrr12")?).max(-low(p.values("@rrr12")?))
    );
    Ok(())
}
pub fn test(l: &Board, r: &Board, c: Corner) -> Result<()> {
    let host = || Stim {
        probe: true,
        usb: Some(c.usb),
        ..Stim::default()
    };
    for kind in [
        "left",
        "TRS",
        "two-right",
        "two-left",
        "service-first",
        "charger",
    ] {
        let a = match kind {
            "charger" => Stim {
                usb: Some(c.usb),
                ..Stim::default()
            },
            "two-left" => Stim::default(),
            _ => host(),
        };
        let b = match kind {
            "two-right" => host(),
            "service-first" => Stim {
                usb: Some(5.),
                on: true,
                ..Stim::default()
            },
            _ => Stim::default(),
        };
        let mut d = pair(
            if kind == "two-right" { r } else { l },
            if kind == "two-left" { l } else { r },
            c,
            a,
            b,
        )?;
        cable(&mut d, c, "closed", "closed")?;
        if kind == "TRS" {
            writeln!(d, "Rtrs b2 b3 .01")?;
        }
        if kind == "two-left" {
            let p = run(d, 100., 1.)?;
            println!("two-left V {:.5}", peak(p.values("r5v")?));
        } else {
            probe(d, kind, r)?;
        }
    }
    // Active line output through a TRS adapter, including the sub-bass
    // region where C19 and C20 no longer average the peaks away.
    for (amp, hz) in [(1.414, 20), (2.828, 20), (5., 20), (5., 200)] {
        let mut d = c.header();
        half(&mut d, r, "r", c, host())?;
        writeln!(
            d,
            "Va song 0 sin(0 {amp} {hz})\nRa song rtip 32\nRb song rring1 32\nRc rring2 0 .02"
        )?;
        let p = run(d, 150000., 25.)?;
        stress::pins(&p, r, "r")?;
        let v = p.values("radc0")?;
        println!(
            "line {amp}Vpk {hz}Hz ADC raw {:.4}..{:.4} jack_mA {:.2}",
            low(v),
            peak(v),
            peak(p.values("@ra")?).max(-low(p.values("@ra")?)) * 1e3
        );
    }
    for ohm in [16., 32., 300.] {
        for kind in ["headphones", "CTIA", "OMTP", "line", "partial"] {
            let hot = kind == "partial";
            let mut d = c.header();
            let stim = if hot {
                Stim {
                    usb: Some(c.usb),
                    on: true,
                    off: Some(30.5),
                    ..Stim::default()
                }
            } else {
                host()
            };
            half(&mut d, r, "r", c, stim)?;
            match kind {
                "line" => writeln!(
                    d,
                    "Vmusic music 0 sin(0 5 1000)\nRline music rtip {ohm}\nRother music rring1 {ohm}\nRcommon rring2 0 .02"
                )?,
                "partial" => {
                    // Tip on R2, first ring on sleeve. Two transducers in series.
                    writeln!(
                        d,
                        "Vinsert insert 0 pwl(0 0 499u 0 500u 1)\nSplug rring2 tip insert 0 plug\nRear tip common {ohm}\nRear2 common 0 {ohm}"
                    )?;
                    let p = run(d, 32000., 10.)?;
                    let t = p.values("time")?;
                    let i = p.values("@rear")?;
                    let mj = t
                        .windows(2)
                        .zip(i)
                        .map(|(w, i)| 1e3 * ohm * i * i * (w[1] - w[0]))
                        .sum::<f64>();
                    println!(
                        "live ear {ohm} mA {:.3} mW {:.3} mJ {:.3} Iu9 {:.4}",
                        1e3 * peak(i),
                        1e3 * ohm * peak(i).powi(2),
                        mj,
                        peak(p.values("@bru9")?)
                    );
                    continue;
                }
                _ => {
                    let common = if kind == "CTIA" { "rring2" } else { "0" };
                    let mic = if kind == "headphones" { 0.02 } else { 2200. };
                    writeln!(
                        d,
                        "Rear rtip {common} {ohm}\nRear2 rring1 {common} {ohm}\nRmic rring2 0 {mic}"
                    )?;
                }
            }
            probe(d, &format!("{kind}{ohm}"), r)?;
        }
    }
    Ok(())
}
