use super::*;
use link::{PINS, cable, pair};

// Every non-trivial partition of the four conductors, including disjoint shorts.
const BRIDGES: [&str; 14] = [
    "0012", "0102", "0120", "0112", "0121", "0122", "0011", "0101", "0110", "0001", "0010", "0100",
    "0111", "0000",
];
fn bridges(d: &mut String, e: &str, pattern: &str, gate: &str) -> Result<()> {
    for (i, n) in pattern.chars().enumerate() {
        let j = pattern.find(n).unwrap();
        if i != j {
            writeln!(d, "S{gate}{i} {e}{j} {e}{i} {gate} 0 plug")?;
        }
    }
    Ok(())
}
fn measure(d: String, l: &Board, r: &Board, label: &str, end: f64, dt: f64) -> Result<()> {
    let p = run(d, end, dt).with_context(|| label.to_owned())?;
    stress::pins(&p, l, "l")?;
    stress::pins(&p, r, "r")?;
    let t = p.values("time")?;
    let j = t.partition_point(|x| *x < 0.000499);
    let i = &p.values("@rrr23")?[j..];
    let u = &p.values("@bru9")?[j..];
    let millijoule = t[j..]
        .windows(2)
        .zip(i)
        .map(|(w, y)| y * y * (w[1] - w[0]) * 1e3)
        .sum::<f64>()
        * r["R23"].si()?;
    if label == "TRS" {
        if peak(u) > 0.159 {
            trace("trs", &p, &["@bru9", "rout", "rring2", "r3v3"])?;
        }
        ensure!(i.last().unwrap().abs() < 1e-5, "TRS did not latch");
    }
    println!(
        "fault {label} Ir23 {:.4} E_mJ {:.5} Iu9 {:.4} Vright {:.4} Vleft {:.4} Vsense {:.4} Vdrive {:.4} Vout {:.4} Ilast {:.5}",
        peak(i).max(-low(i)),
        millijoule,
        peak(u),
        low(&p.values("r3v3")?[j..]),
        low(&relative(&p, "l", "3v3")?[j..]),
        peak(&p.values("rsense")?[j..]),
        peak(&p.values("rdrive")?[j..]),
        peak(&p.values("rout")?[j..]),
        i.last().unwrap()
    );
    Ok(())
}
pub fn slide(l: &Board, r: &Board, c: Corner) -> Result<()> {
    for e in ["a", "b"] {
        for mask in BRIDGES {
            let short = mask.as_bytes()[2] == mask.as_bytes()[3];
            let mut d = pair(
                l,
                r,
                c,
                Stim {
                    on: true,
                    typing: true,
                    short,
                    usb: Some(c.usb),
                    ..Stim::default()
                },
                Stim {
                    on: true,
                    typing: true,
                    ..Stim::default()
                },
            )?;
            cable(&mut d, c, "closed", "closed")?;
            writeln!(d, "Vmove move 0 pwl(0 0 499.99u 0 500u 1)")?;
            bridges(&mut d, e, mask, "move")?;
            measure(
                d,
                l,
                r,
                &format!("{e}{mask}"),
                if short { 12000. } else { 700. },
                if short { 5. } else { 0.4 },
            )?;
        }
        // Sleeve to tip on withdrawal, back in reverse order. Both contact bounce
        // and a slow dwell with the tip touching each outer spring.
        let mut d = pair(
            l,
            r,
            c,
            Stim {
                on: true,
                typing: true,
                usb: Some(c.usb),
                off: Some(30.5),
                ..Stim::default()
            },
            Stim {
                on: true,
                typing: true,
                ..Stim::default()
            },
        )?;
        let (a, b) = if e == "a" {
            ("seat", "closed")
        } else {
            ("closed", "seat")
        };
        cable(&mut d, c, a, b)?;
        writeln!(
            d,
            "Vseat seat 0 pwl(0 1 499.99u 1 500u 0 510u 0 510.01u 1 550u 1 550.01u 0 65m 0 65.0001m 1)"
        )?;
        for (i, offset) in [1, 2, 3, 2, 1].iter().enumerate() {
            let k = 1 + 12 * i;
            let side = if e == "a" { "r" } else { "l" };
            writeln!(
                d,
                "Vslide{i} slide{i} 0 pwl(0 0 {k}m 0 {k}.0001m 1 {}m 1 {}.0001m 0)",
                k + 11,
                k + 11
            )?;
            for j in 0..4 - offset {
                writeln!(
                    d,
                    "Sslide{i}{j} {e}{j} {side}{} slide{i} 0 plug",
                    PINS[j + offset]
                )?;
            }
        }
        measure(d, l, r, &format!("bounce{e}"), 67000., 12.)?;
    }
    Ok(())
}
pub fn trs(l: &Board, r: &Board, c: Corner) -> Result<()> {
    let mut d = pair(
        l,
        r,
        c,
        Stim {
            on: true,
            start: true,
            usb: Some(c.usb),
            ..Stim::default()
        },
        Stim::default(),
    )?;
    cable(&mut d, c, "closed", "closed")?;
    bridges(&mut d, "b", "0122", "closed")?;

    measure(d, l, r, "TRS", 12000., 5.)
}
