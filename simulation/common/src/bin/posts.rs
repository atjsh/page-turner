// Keycap post motion on the Choc V2 cross. Run cargo run -p sim-core --bin posts -- --slot 1.12.
use anyhow::{Result, ensure};
use clap::Parser;
use std::f64::consts::SQRT_2;

// Dimensions in mm from the switch outline drawing and each enclosure's cap generator.
// The 1.30 outer rib dimension bounds the opening needed over the narrower arms.
// Collar bore is an estimate from the outline. The ring moves with the stem.
const CROSS: f64 = 1.30;
const RING_ID: f64 = 5.70;
const RING_OD: f64 = 6.50;
const COLLAR_ID: f64 = 6.74;
const COLLAR_TOP: f64 = 5.70;
const RELIEF: f64 = 0.17;

#[derive(Parser)]
struct Measurements {
    /// As-printed slot across the last 0.80 of the four posts.
    #[arg(long, default_value_t = 1.12)]
    slot: f64,
    /// As-printed outside span, across the flats.
    #[arg(long, default_value_t = 3.63)]
    outside: f64,
    /// As-printed seat diameter minus the CAD diameter.
    #[arg(long, default_value_t = 0., allow_hyphen_values = true)]
    disc_error: f64,
    /// Maximum downward stroke, nominal 2.80 plus the upper tolerance 0.25.
    #[arg(long, default_value_t = 3.05)]
    travel: f64,
}

struct Cap {
    product: &'static str,
    corner: f64,
    seat: f64,
    z: f64,
}
const CAPS: [Cap; 2] = [
    Cap {
        product: "Page Turner Air",
        corner: 0.105,
        seat: 6.20,
        z: 8.55,
    },
    Cap {
        product: "Split Keyboard Air",
        corner: 0.,
        seat: 6.10,
        z: 8.62,
    },
];

struct Fit {
    opening: f64,
    post_gap: f64,
    bearing: f64,
    entry: f64,
    collar_gap: f64,
}

impl Cap {
    fn motion(&self, m: &Measurements) -> Fit {
        // Symmetric spreading. Translate a tip by half the interference on
        // each axis. No force law, plastic deformation or friction assumed.
        let opening = (CROSS - m.slot) / 2.;
        let post_radius = (m.outside / 2. + opening.max(0.) - self.corner) * SQRT_2 + self.corner;
        let diameter = self.seat + m.disc_error;
        Fit {
            opening,
            post_gap: RING_ID / 2. - post_radius,
            bearing: (diameter.min(RING_OD) - RING_ID) / 2.,
            entry: (COLLAR_TOP + m.travel - self.z).max(0.),
            collar_gap: (COLLAR_ID - diameter) / 2.,
        }
    }
}
impl Fit {
    fn clears(&self) -> bool {
        self.opening > 0.
            && self.opening <= RELIEF
            && self.post_gap > 0.
            && self.bearing > 0.
            && (self.entry == 0. || self.collar_gap > 0.)
    }
}

fn run() -> Result<bool> {
    let m = Measurements::parse();
    ensure!(
        m.slot > 0.
            && m.outside > m.slot + 2. * RELIEF
            && m.travel >= 0.
            && [m.slot, m.outside, m.disc_error, m.travel]
                .iter()
                .all(|x| x.is_finite()),
        "invalid dimensions"
    );
    let mut failed = false;
    println!("Symmetric movement per side in mm. Positive gaps clear. No grip force prediction.");
    for cap in CAPS {
        let f = cap.motion(&m);
        println!(
            "{} | tip movement {:.3} | relief left {:.3} | ring gap {:.3} | seat overlap {:.3} | collar entry {:.3} gap {:.3} | {}",
            cap.product,
            f.opening,
            RELIEF - f.opening,
            f.post_gap,
            f.bearing,
            f.entry,
            f.collar_gap,
            if f.clears() {
                "clear"
            } else {
                "outside fit envelope"
            }
        );
        failed |= !f.clears();
    }
    Ok(failed)
}
fn main() -> std::process::ExitCode {
    sim_core::cli::finish(run())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nominal_fit_and_both_slot_extremes() {
        let mut m = Measurements::parse_from(["posts"]);
        for cap in CAPS {
            m.slot = 1.12;
            let fit = cap.motion(&m);
            assert!(fit.clears() && fit.entry > 0. && (fit.opening - 0.09).abs() < 1e-6);
            for slot in [1.12 - 0.30, 1.12 + 0.30] {
                m.slot = slot;
                assert!(!cap.motion(&m).clears());
            }
        }
    }
}
