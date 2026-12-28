//! Charge of one Bluetooth event of the nRF52840, summed from its datasheet. Run cargo test -p sim-core event.
//! Nordic nRF52840 Product Specification v1.5, typical values at 3 V with the DC/DC converter, which the XIAO has
//! and Zephyr switches on. Nothing here is fitted to a measurement: the tests say how far measured keyboards are.

/// Currents in mA, p. 61. They include the clock.
pub const CPU: f64 = 3.3;
const SEND: f64 = 6.40;
pub const LISTEN: f64 = 6.26;
/// At 2 Mbit/s receiving takes this much more, and starting the radio takes this on top of the clock, p. 358.
const FASTER: f64 = 0.6;
const STARTS: [f64; 2] = [5.2, 3.7];
/// Crystal: mean over the five types on p. 99 (0.33 to 0.83) in the first ms, then with one timer, p. 62.
const CRYSTAL: [f64; 2] = [0.541, 0.646];
/// Zephyr starts the crystal this long before an event and stops it at the end (EVENT_OVERHEAD_XTAL_US).
const BEFORE_MS: f64 = 1.5;
/// EVENT_OVERHEAD_START_US, which Zephyr measured as end, start and scheduling, is 0.275. The rest is our estimate
/// for the interrupts that start the crystal and take the packet.
const CPU_MS: f64 = 0.350;
/// Fast ramp-up of the radio.
const START_MS: f64 = 0.040;

/// Times in us at 2 Mbit/s: sending, receiving, and from the first start-up to the end. Starts to send and receive.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub send: f64,
    pub receive: f64,
    pub starts: [f64; 2],
    pub span: f64,
}
const fn event(send: f64, receive: f64, starts: [f64; 2], span: f64) -> Event {
    Event {
        send,
        receive,
        starts,
        span,
    }
}
// Times as BabbleSim recorded them from this firmware: run radio air on split-wake.
/// The right half sends and listens in vain, as the left one skips most events.
pub const UNANSWERED: Event = event(43., 38., [1., 1.], 226.);
/// The same with a key in the answer.
pub const KEY_IN: Event = event(43., 157., [1., 1.], 390.);
/// A key goes out and is confirmed: 151 us from the left half, 119 us to the computer.
const fn key_out(send: f64) -> Event {
    event(send, 133., [1., 2.], 431. + send)
}
pub const HALF_KEY: Event = key_out(151.);
pub const COMPUTER_KEY: Event = key_out(119.);
/// An answer without data. It listens longer the longer ago it last heard the other clock.
pub fn answer(since_ms: f64) -> Event {
    let receive = 94. + 0.1 * since_ms;
    event(43., receive, [1., 1.], 193. + receive)
}

impl Event {
    /// uC at 3 V.
    pub fn charge(&self) -> f64 {
        let clock = CRYSTAL[1];
        CRYSTAL[0]
            + (BEFORE_MS - 1. + self.span / 1e3) * clock
            + CPU_MS * (CPU - clock)
            + (self.send * (SEND - clock) + self.receive * (LISTEN + FASTER - clock)) / 1e3
            + START_MS * (self.starts[0] * STARTS[0] + self.starts[1] * STARTS[1])
    }
}

/// The converter takes more current from a lower voltage: the slope of supply::load, set to 1 at 3 V.
pub fn at(volt: f64) -> f64 {
    let slope = |v: f64| (1. + 0.32 * (2.7 - v)).max(0.5);
    slope(volt) / slope(3.)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Measured by others, uC at the stated voltage, against the sum. All lie above it: see the ratios.
    #[test]
    fn measured_events_are_up_to_half_above_the_sum() {
        let (quiet, answered) = (UNANSWERED.charge(), answer(232.5).charge());
        let ratios = [
            // ZMK profiler, 3.3 V: 490 uA for the link between the halves at 7.5 ms, without the computer's.
            0.490 * 7.5 / at(3.3) / quiet,
            // ZMK's other half, 20 uA at 232.5 ms, of which about 5 uA are not radio.
            0.015 * 232.5 / at(3.3) / answered,
            // RMK pull request 1008, voltage not given: slopes over the interval, so without the current at rest.
            3.24 / quiet,
            4.32 / answered,
            // DevZone 78918, nRF52840 DK at 3 V, 277 uA at 20 ms and 1 Mbit/s.
            5.5 / event(80., 150., [1., 1.], 420.).charge(),
        ];
        for r in ratios {
            assert!((1.05..1.6).contains(&r), "{ratios:?}");
        }
    }
    #[test]
    fn longer_events_and_lower_voltages_cost_more() {
        assert!(KEY_IN.charge() > UNANSWERED.charge());
        assert!(answer(480.).charge() > answer(15.).charge());
        assert!(at(2.2) > 1.15 && at(3.3) < 0.9);
    }
}
