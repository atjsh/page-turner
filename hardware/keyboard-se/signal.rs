//! rustc --edition 2024 signal.rs && ./signal
//! Bounds for a passive data cable, before probing the first assemblies.
use std::f64::consts::PI;

// Series cable inductance (µH), resistance (Ω), effective ceramic (µF), ideal voltage step.
fn peak(l: f64, r: f64, c: f64) -> f64 {
    let damping = r * 0.5 * (c / l).sqrt();
    let overshoot = if damping >= 1. {
        0.
    } else {
        (-PI * damping / (1. - damping * damping).sqrt()).exp()
    };
    5.5 * (1. + overshoot)
}

fn main() {
    let mut raw: f64 = 0.;
    let mut damped: f64 = 0.;
    for l in [0.2, 0.5, 1., 2.] {
        for r in [0.08, 0.25, 0.7] {
            for c in [0.35, 0.7, 1., 1.2] {
                raw = raw.max(peak(l, r, c));
                damped = damped.max(peak(l, r + 3.3 * 0.99, c));
            }
        }
    }
    println!("VBUS peak bare {raw:.3} V, with 3R3 {damped:.3} V");
    assert!(raw > 6.5 && damped < 6.);
    // 4.4 V at the USB jack. Two 3R3s, cable loop, switch + FET, assumed D93 drop.
    for load in [0.040, 0.060] {
        let right = 4.4 - 3.333 * load * 2.;
        let left = right - load * (3.333 + 0.7 + 0.14 + 0.15) - 0.32;
        println!("{load:.3} A each: LDO inputs {right:.3} / {left:.3} V");
        assert!(left > 3.3 + 0.12);
    }
    let (min, max) = (25230. / 202f64.powf(1.016), 22980. / 198f64.powf(0.94));
    let energy = 0.5 * 1.2 * 5.5 * 5.5;
    println!("TPS2553-1 limit {min:.1}..{max:.1} mA, C22 alone {energy:.1} µJ");
    assert!(min > 60. && max < 160.);
    // Upper bounds assume hard driven voltages, ignoring diode clamping and output resistance.
    for (bridge, volts, ohms) in [
        ("T-R1", 3.6, 2970.0_f64),
        ("T-S or R1-S", 3.6, 1485.),
        ("T-R2 or R1-R2", 5.5, 1485.),
        ("negative audio", 3.6 + 5., 1485.),
    ] {
        let amps = volts / ohms;
        println!(
            "{bridge}: {:.2} mA, {:.1} mW",
            amps * 1e3,
            amps * volts * 1e3
        );
        assert!(amps < 0.006 && amps * volts < 0.0625);
    }
    // Bounds for a 12-bit ratiometric ADC. Four independent 1% resistors and D90.
    for (id, low, high) in [(5100., 520., 720.), (10000., 770., 1040.)] {
        let mut codes = (4095.0_f64, 0.0_f64);
        for bits in 0..64 {
            let end = |bit: u32, a: f64, b: f64| if bits & (1 << bit) == 0 { a } else { b };
            let r = |i| end(i, 0.99, 1.01);
            let top = 100000. * r(0);
            let bottom = 100000. * r(1);
            let probe = 10000. * r(2);
            let load = 1. / (1. / (id * r(3)) + 1. / (top + bottom));
            let fraction = 1. - end(4, 0.15, 0.4) / end(5, 3.2, 3.4);
            let code = 4095. * fraction * load / (load + probe) * bottom / (top + bottom);
            codes = (codes.0.min(code), codes.1.max(code));
        }
        println!(
            "ID {id} Ω: {:.0}..{:.0} counts before leakage and ADC error",
            codes.0, codes.1
        );
        assert!(codes.0 > low && codes.1 < high);
    }
    // Worst loaded line: T to 5k1, peer held low through both probe resistors, ADC divider.
    // Lump 400 pF of cable and 30 pF at the receiver. U8 has Schmitt inputs.
    let bit_ns: f64 = 1e9 / 115200.;
    let load = 1. / (1. / 5049. + 1. / 19800. + 1. / 198000.);
    let drive = 1515. + 50.;
    let tau_ns = 0.430 / (1. / drive + 1. / load) + 1515. * 0.030;
    let rise_ns = 2.197 * tau_ns;
    let high = 3.2 * load / (load + drive) * (1. - (-bit_ns / (2. * tau_ns)).exp());
    let low = 3.4 * drive / (drive + 19800.) + 3.4 * (-bit_ns / (2. * tau_ns)).exp();
    println!("UART 10–90% {rise_ns:.0} ns, bit {bit_ns:.0} ns, mid-bit {low:.2}..{high:.2} V");
    assert!(high > 2.2 && low < 0.8 && rise_ns < bit_ns * 0.25);
    // IPC-2141 microstrip approximation without solder mask. Confirm with the fabricator.
    let (h, w, t, gap, er) = (0.0994_f64, 0.15, 0.035, 0.17, 4.1_f64);
    let z = 87. / (er + 1.41).sqrt() * (5.98 * h / (0.8 * w + t)).ln();
    let pair = 2. * z * (1. - 0.48 * (-0.96 * gap / h).exp());
    let delay = 110. * er.sqrt() / 299.792;
    println!("USB pair {pair:.1} Ω, one-way delay ≤{delay:.2} ns over 110 mm");
    assert!((76.5..103.5).contains(&pair));
}
