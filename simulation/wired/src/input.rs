use super::*;
use sim_core::sample;

// Reduce each ADC network to a Norton source at the cable (kΩ, mA).
// D90 open leaves the two probe resistors in series between the channels.
pub fn identify(l: &Board, r: &Board) -> Result<()> {
    let pair = |b: &Board, i: usize| -> Result<[f64; 2]> {
        Ok([
            b[&format!("R{i}")].si()? * 1e-3,
            b[&format!("R{}", i + 1)].si()? * 1e-3,
        ])
    };
    let (pull, upper, lower, ids) = (pair(r, 12)?, pair(r, 14)?, pair(r, 16)?, pair(l, 24)?);

    let series = pair(r, 8)?;
    let protected = [
        r["R14"].pins.values().any(|n| n == "drive"),
        r["R15"].pins.values().any(|n| n == "sense"),
    ];
    for name in ["left", "phones", "CTIA", "line", "two-right", "open"] {
        for on in [false, true] {
            let mut lo = [9999f64; 3];
            let mut hi = [-9999f64; 3];
            for m in 0..(1 << 18) {
                let sign = |j: i32| if m & (1 << j) == 0 { -1. } else { 1. };
                let v = 3.3 + 0.1 * sign(0);
                let refv = v - 0.25 * (1. + sign(1));
                let common = if name == "CTIA" {
                    v * 0.5 * (1. + sign(2))
                } else {
                    0.
                };
                let mut g = [0.; 2];
                let mut b = [0.; 2];
                let mut p = [0.; 2];
                let mut scale = [0.; 2];
                let mut bias = [0.; 2];
                for i in 0..2 {
                    let k = 3 + 6 * i as i32;
                    let r = |x: f64, j| x * (1. + 0.01 * sign(k + j));
                    p[i] = r(pull[i], 0);
                    let top = r(upper[i], 1);
                    let bot = r(lower[i], 2);
                    let id = match name {
                        "left" => r(ids[i], 3),
                        "line" => {
                            if sign(k + 3) > 0. {
                                0.100
                            } else {
                                0.001
                            }
                        }
                        "CTIA" | "phones" => {
                            if sign(k + 3) > 0. {
                                0.300
                            } else {
                                0.016
                            }
                        }
                        "two-right" => {
                            if sign(k + 3) > 0. {
                                1e9
                            } else {
                                upper[i] * 0.99
                            }
                        }
                        _ => 1e9,
                    };
                    let adc = sign(k + 4) * 0.001;
                    let near = if i == 0 { 0.01215 } else { 0.00715 };
                    let rem = 0.0243 - near;
                    let line = if on || name == "two-right" {
                        rem * sign(16 + i as i32)
                    } else {
                        0.
                    };
                    let local = if on || name == "two-right" {
                        near * sign(k + 5)
                    } else {
                        (near - 0.002) * sign(k + 5)
                    };
                    let rs = if protected[i] { series[i] * 1.01 } else { 0. };
                    scale[i] = bot / (rs + top + bot);
                    bias[i] = (adc * (top + rs) + local * rs) * scale[i];
                    g[i] = 1. / id + 1. / (top + bot + rs);
                    b[i] = line
                        + common / id
                        + adc * scale[i]
                        + local * (top + bot) / (rs + top + bot);
                    if on {
                        g[i] += 1. / p[i];
                        b[i] += refv / p[i];
                    }
                }
                let h = if on { 0. } else { 1. / (p[0] + p[1]) };
                let x = |i: usize| {
                    let wire =
                        ((g[1 - i] + h) * b[i] + h * b[1 - i]) / (g[0] * g[1] + h * (g[0] + g[1]));
                    // RP2040 Fig 117 and Table 587. Characterisation, no guaranteed total error.
                    let rms = 4095. / (2. * 2f64.sqrt()) * 10f64.powf(-60.9 / 20.);
                    let err =
                        sign(15) * (8. + 6. * rms + 1.).ceil() * if i == 0 { 1. } else { -1. };
                    ((wire * scale[i] + bias[i]) * 4095. / v + err).clamp(0., 4095.)
                };
                let xs = [x(0), x(1), x(1) - x(0)];
                for i in 0..3 {
                    lo[i] = lo[i].min(xs[i]);
                    hi[i] = hi[i].max(xs[i]);
                }
            }
            println!(
                "{name} {on} {:.1}..{:.1} {:.1}..{:.1} {:.1}..{:.1}",
                lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]
            );
        }
    }
    Ok(())
}
pub fn matrix(c: Corner, [row, col]: [f64; 2], columns: usize) -> Result<()> {
    let mut d = c.header();
    let pull = 65000. + 15000. * c.spread;
    // 0.15 × 0.035 mm copper, 50 ohm microstrip at 6 ps/mm, plus pad and input capacitance.
    let pf = 15. + row * 0.12;
    writeln!(
        d,
        "Rrow row 0 {pull}
Crow row 0 {pf}p
Lrow row sense {}n
Rtrace sense bus {}
Vcol src 0 pulse(0 {} 1u 20n 20n 10u 40u)
Rpin src trace {}
Lpin trace col {}n
Ccol col 0 {}p",
        row * 0.3,
        row * 0.0033,
        c.tx,
        80. + col * 0.0033,
        col * 0.3,
        15. + col * 0.12
    )?;
    for k in 0..columns {
        writeln!(d, "Dkey{k} {} bus bat", if k == 0 { "col" } else { "0" })?;
    }
    let p = run(d, 30., 0.02)?;
    let t = p.values("time")?;
    let v = p.values("row")?;
    ensure!(
        sample(t, v, 6e-6) >= 2. && sample(t, v, 26e-6) <= 0.8,
        "matrix did not settle before scan"
    );
    println!(
        "matrix V{} T{} pF{pf:.1} high {:.4} low {:.4} rise_us {:.3} fall_us {:.3}",
        c.tx,
        c.temp,
        sample(t, v, 6e-6),
        sample(t, v, 26e-6),
        t[v.iter().position(|x| *x >= 2.).context("no high")?] * 1e6 - 1.,
        t[v.iter().rposition(|x| *x > 0.8).unwrap()] * 1e6 - 11.
    );
    Ok(())
}
