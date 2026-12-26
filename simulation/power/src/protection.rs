use crate::circuit::{PLUG, PULL, pwl};
use std::fmt::Write;

/// MAX17615 and MAX17613A, Electrical Characteristics & Applications Information.
/// https://www.analog.com/media/en/technical-documentation/data-sheets/max17615.pdf
/// https://www.analog.com/media/en/technical-documentation/data-sheets/max17613a-max17613c.pdf
#[derive(Clone, Copy, Debug, Default)]
pub struct Supply {
    pub alternate: bool,
    pub early: bool,
    pub large_cap: bool,
    pub high_rail: bool,
    pub turn_off_us: Option<f64>,
    pub idle: bool,
    pub inspect: bool,
    pub bypass: bool,
}

// 2.76k / 1k, ±0.2% each including drift. ±100 nA at the divider tap.
// The MAX17615 specifies this leakage at 25 C only.
fn threshold(ratio: f64, top_k: f64, rising: bool, early: bool) -> f64 {
    let reference = if rising { 1.50 } else { 1.45 };
    let sign = if early { -1. } else { 1. };
    let error = sign * 0.002;
    (reference + sign * 0.03) * (1. + ratio * (1. + error) / (1. - error))
        + sign * 0.0001 * top_k * (1. + error)
}

impl Supply {
    // LT3060IDC-3.3. Bounded source, no current path from OUT to IN.
    // Approximate divider current by 10 uA at 3.3 V. Do not count on
    // regulator ground current to discharge VBUS during a transfer.
    pub fn regulator(self) -> String {
        let target = if self.high_rail { 3.366 } else { 3.234 };
        format!(
            "Breg vbus reg I=min(.1,max(0,min(10*({target}-v(reg)),(v(vbus,reg)-.51)*2)))
Bground vbus 0 I=4m*v(ready)*v(plugged)*min(1,max(0,v(vbus)/3))
Creg reg 0 2.2u ic=0
Rreg reg 0 330k"
        )
    }

    pub fn netlist(self, usb: &[(f64, f64)]) -> String {
        // UVLO divider, max on resistance (>8 V test), supply current, shutdown
        // leakage proxy, current limit (3.00k / 29.4k), max turn-on time.
        let (uv, ron, iq, leak, limit, rise) = if self.alternate {
            (2., 0.23, 1.2, 2., 4.5 / 29.4 * 1.035, 3.3)
        } else {
            (1.91, 2.7, 1.3, 5., 0.105, 0.45)
        };
        let ov_r = threshold(2.76, 2.76, true, self.early);
        let ov_f = threshold(2.76, 2.76, false, self.early);
        let uv_r = threshold(uv, uv * 10., true, false);
        let uv_f = threshold(uv, uv * 10., false, false);
        let src = pwl(usb, 0.0001);
        let contact = pwl(
            &usb.iter()
                .map(|&(t, v)| (t, f64::from(v > 0.)))
                .collect::<Vec<_>>(),
            0.0001,
        );
        // 10 uF output MLCC modeled at 6.8 and 12 uF.
        // Keep modeled source resistance including cable below Nordic's 6 ohms.
        let c = if self.large_cap { 12. } else { 6.8 };
        let r = if self.early { 1.515 } else { 1.485 };
        let mut s = format!(
            "Vusb host 0 {src}
Vcontact plugged 0 {contact}
Bsource vh 0 V=v(host)+(1-v(plugged))*v(conn)
Rcab vh wire .35
Lcab wire conn 1u ic=0
Rdamp conn vin 1.287
Cin vin 0 4.7u ic=0
Ruv vin 0 {}k
Rov vin 0 3.76k
Biq vin 0 I={iq}m*min(1,max(0,v(vin)/4))
Cbus vbus 0 {c}u ic=0
Rbus vbus 0 8.2k
Vref one 0 1
Suv one ok vin 0 under
Rok ok 0 1meg
.model under SW(Ron=1 Roff=1e12 Vt={} Vh={})
Sov one trip vin 0 over
Rtrip trip 0 1meg
.model over SW(Ron=1 Roff=1e12 Vt={} Vh={})",
            (1. + uv) * 10.,
            (uv_r + uv_f) / 2.,
            (uv_r - uv_f) / 2.,
            (ov_r + ov_f) / 2.,
            (ov_r - ov_f) / 2.
        );
        // The 50% point gives the specified 1.3 us maximum OVP delay. During
        // this interval take no credit for current limiting or switch resistance.
        // Power-up qualification (17.6 ms) and slew are behavioral approximations.
        writeln!(
            s,
            "
Rdelay trip delay 1.8755k
Cdelay delay 0 1n ic=0
Bgood valid 0 V=v(ok)*min(1,max(0,(.501-v(delay))*500))
Bdeb valid timer I=v(valid,timer)*(v(valid)>.5?1u:0.1)
Ctimer timer 0 17.6n ic=0
Bready ready 0 V=v(valid)*min(1,max(0,(v(timer)-.63212)*17.6/{rise}/.36788))
Bpass vin vbus I=v(ready)*max(0,(v(trip)>.5?v(vin,vbus)/{r}:min({limit},v(vin,vbus)/({r}+{ron}))))
Bleak vin vbus I={leak}u*(1-v(ready))*min(1,max(0,v(vin,vbus)))"
        )
        .unwrap();
        if self.bypass {
            s.push_str("Rshort vin vbus .01\n");
        }
        // Resolve the actual switch ramp even when USB is present at t = 0.
        let plug = if usb[0].1 > 0. { 0. } else { PLUG };
        if usb.len() > 1 || plug == 0. {
            s.push_str("Vtick tick 0 pwl(0 0");
            for t in [plug, PULL] {
                for n in u64::from(t == 0.)..=400 {
                    write!(s, " {}n {}", t as u64 * 1_000_000 + n * 50, n % 2).unwrap();
                }
                if t == plug {
                    for n in 0..=2000 {
                        write!(s, " {}u {}", plug as u64 * 1000 + 17500 + 2 * n, n % 2).unwrap();
                    }
                }
            }
            s.push_str(")\n");
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divider_corners() {
        let low = threshold(2.76, 2.76, true, true);
        let high = threshold(2.76, 2.76, true, false);
        assert!(low > 5.5 && low < high && high < 5.8);
    }
}
