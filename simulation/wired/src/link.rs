use super::*;
use sim_core::sample;
pub const PINS: [&str; 4] = ["tip", "ring1", "ring2", "gnd"];

// Split the conductor at the two contacts. A plug can short different
// conductors at either end before it reaches its final position.
pub fn cable(d: &mut String, c: Corner, right: &str, left: &str) -> Result<()> {
    for (i, pin) in PINS.iter().enumerate() {
        writeln!(d, "Cjackr{i} a{i} 0 5p\nCjackl{i} b{i} 0 5p")?;
        writeln!(
            d,
            "Sr{i} r{pin} a{i} {right} 0 plug
Rwire{i} a{i} w{i} {}
Lwire{i} w{i} b{i} {}u
Sl{i} b{i} l{pin} {left} 0 plug",
            c.len * c.wire * (1. + 0.0039 * (c.temp - 25.)),
            c.len * (0.3 + 0.5 * c.pf / 200.)
        )?;
        if i != 3 {
            for e in ["a", "b"] {
                writeln!(d, "C{e}{i} {e}{i} {e}3 {}p", 0.5 * c.len * c.pf)?;
            }
        }
    }
    for e in ["a", "b"] {
        writeln!(d, "C{e}cross {e}0 {e}1 {}p", 0.125 * c.len * c.pf)?;
    }
    writeln!(d, "Vclosed closed 0 1\nVopen open 0 0")?;
    Ok(())
}
pub fn pair(l: &Board, r: &Board, c: Corner, a: Stim, b: Stim) -> Result<String> {
    let mut d = c.header();
    half(&mut d, r, "r", c, a)?;
    half(&mut d, l, "l", c, b)?;
    Ok(d)
}
pub fn start(l: &Board, r: &Board, c: Corner, empty: bool) -> Result<()> {
    let mut d = pair(
        l,
        r,
        c,
        Stim {
            usb: Some(c.usb),
            on: true,
            start: true,
            ..Stim::default()
        },
        Stim {
            start: true,
            ..Stim::default()
        },
    )?;
    cable(&mut d, c, "closed", if empty { "open" } else { "closed" })?;
    let p = run(d, 2500., 2.)?;
    if !empty && c.usb == 4.4 && c.load == 0.06 && c.r > 0.5 {
        trace(
            "boot",
            &p,
            &["r3v3", "l5v", "l3v3", "lgnd", "@bru9", "vrusb"],
        )?;
    }
    stress::pins(&p, l, "l")?;
    stress::pins(&p, r, "r")?;
    let t = p.values("time")?;
    let v = relative(&p, "l", "3v3")?;
    let j = t.partition_point(|x| *x < (c.slew + 0.06) * 1e-3);
    let i = p.values("@bru9")?;
    let (a, b) = model::limits(r)?;
    let limit = (a + b - (b - a) * c.spread) / 2.;
    let duration = t
        .windows(2)
        .zip(i)
        .filter(|(_, x)| **x >= limit * 0.999)
        .map(|(w, _)| w[1] - w[0])
        .sum::<f64>();
    ensure!(
        duration < 0.003 && (empty || v[j..].iter().all(|x| *x > 2.7)),
        "latched or flash undervoltage: {c:?}"
    );
    println!(
        "link empty{empty} {:.2}V {:.1}mA R{:.4} peak_mA {:.3} ilim {:.3} limited_us {:.3} USB_mA {:.3} right {:.4} vin {:.4} left {:.4} core {:.4} start_ms {:.3} gnd {:.4}",
        c.usb,
        c.load * 1000.,
        c.r,
        peak(i) * 1e3,
        limit * 1e3,
        duration * 1e6,
        -low(p.values("vrusb")?) * 1e3,
        low(p.values("r3v3")?),
        low(&relative(&p, "l", "5v")?[j..]),
        low(&v[j..]),
        low(&relative(&p, "l", "1v1")?[j..]),
        1e3 * t[v.iter().position(|x| *x >= 3.).unwrap_or(t.len() - 1)],
        peak(p.values("lgnd")?)
    );
    Ok(())
}
pub fn hosts(l: &Board, r: &Board, c: Corner, left: f64) -> Result<()> {
    let mut d = pair(
        l,
        r,
        c,
        Stim {
            usb: Some(c.usb),
            on: true,
            ..Stim::default()
        },
        Stim {
            usb: Some(left),
            on: true,
            hot: true,
            ..Stim::default()
        },
    )?;
    cable(&mut d, c, "closed", "closed")?;
    let p = run(d, 1200., 0.3)?;
    stress::pins(&p, l, "l")?;
    stress::pins(&p, r, "r")?;
    println!(
        "hosts R{} L{} reverse_uA R{:.3} L{:.3} settled_uA R{:.3} L{:.3} left_max {:.3}",
        c.usb,
        left,
        peak(p.values("vrusb")?) * 1e6,
        peak(p.values("vlusb")?) * 1e6,
        p.values("vrusb")?.last().unwrap() * 1e6,
        p.values("vlusb")?.last().unwrap() * 1e6,
        peak(&relative(&p, "l", "5v")?)
    );
    Ok(())
}
pub fn uart(l: &Board, r: &Board, c: Corner) -> Result<()> {
    let mut d = pair(
        l,
        r,
        c,
        Stim {
            usb: Some(c.usb),
            on: true,
            uart: true,
            ..Stim::default()
        },
        Stim {
            on: true,
            uart: true,
            ..Stim::default()
        },
    )?;
    cable(&mut d, c, "closed", "closed")?;
    let p = run(d, 589., 0.1)?;
    if c.usb == 4.4 {
        trace("uart", &p, &["rsense", "lsense", "lgnd", "rbit", "lbit"])?;
    }
    let t = p.values("time")?;
    for (s, offset) in [("r", 509.68), ("l", 501.)] {
        let v = relative(&p, s, "sense")?;
        let begin = t.partition_point(|x| *x < 500e-6);
        let bit = 1e6 / 115200.;
        let mut high = 9f64;
        let mut lo = -9f64;
        let mut ready = 0f64;
        for n in 0..8 {
            let a = (offset + bit * n as f64) * 1e-6;
            let y = sample(t, &v, a + bit * 0.5e-6);
            if n % 2 == 0 {
                high = high.min(y);
            } else {
                lo = lo.max(y);
            }
            for i in 0..=50 {
                let y = sample(t, &v, a + bit * i as f64 * 1e-8);
                if if n % 2 == 0 { y < 2.14 } else { y > 0.89 } {
                    ready = ready.max(bit * (i + 1) as f64 * 0.01);
                }
            }
        }
        println!(
            "eye {s} {:.2}V {:.2}m high {:.4} low {:.4} ready_us {:.4} min {:.4} max {:.4} gnd {:.4}",
            c.usb,
            c.len,
            high,
            lo,
            ready,
            low(&v[begin..]),
            peak(&v[begin..]),
            peak(&p.values("lgnd")?[begin..])
        );
    }
    Ok(())
}
