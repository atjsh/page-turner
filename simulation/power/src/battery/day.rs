//! Key presses of a day and what they do to both halves. Run cargo test -p power battery.
use super::{Firmware, GUESSES, Pattern, World};

/// Xorshift, so that every run prints the same days.
pub struct Dice(pub u64);
impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Every guess falls below its typical value as often as above, and rarely near its ends.
    pub fn world(&mut self) -> World {
        std::array::from_fn(|i| {
            let [low, middle, high] = GUESSES[i].1;
            let end = if self.roll() < 0.5 { low } else { high };
            middle + (end - middle) * (1. - (1. - self.roll()).sqrt())
        })
    }
}

/// Pauses longer than `t` seconds per second of a working day, for 1 to 120 s. Richter 2009, chapter 2, 59,044
/// working days: keyboard use in % of the day is 6.37 + 0.68 log t + 3.96 log^2 t if shorter pauses count as use.
fn longer(t: f64) -> f64 {
    let ln10 = std::f64::consts::LN_10;
    (0.0068 + 2. * 0.0396 * (t.log10() + 1. / ln10)) / (t * ln10)
}
/// Between keys of a burst. The use of the day at t = 1 s is 7,000 to 8,000 such gaps.
const WITHIN_S: f64 = 0.22;
fn pause(dice: &mut Dice) -> f64 {
    let left = dice.roll() * longer(1.);
    if left < longer(120.) {
        // The formula ends here. This power law up to 4 h fills the rest of the day.
        return (120. * (left / longer(120.)).powf(-1. / 0.83)).min(14_400.);
    }
    let (mut a, mut b) = (1., 120.);
    for _ in 0..30 {
        let mid = f64::midpoint(a, b);
        if longer(mid) > left { a = mid } else { b = mid }
    }
    a
}

/// Seconds and side (0 left, 1 right) of every press of one day.
pub fn day(pattern: Pattern, one_hand: f64, breaks: f64, dice: &mut Dice) -> Vec<(f64, usize)> {
    let (hours, presses) = match pattern {
        Pattern::Light => (2.6, 2_670.),
        Pattern::Office => (8., 8_200.),
        Pattern::Heavy => (8., 20_000.),
    };
    let (mut pauses, mut sum) = (Vec::new(), presses * WITHIN_S);
    while sum < hours * 3600. {
        let mut gap = pause(dice);
        if pattern == Pattern::Heavy {
            gap = gap.min(breaks * 0.99);
        }
        gap = gap.min(hours * 3600. - sum + 1.);
        sum += gap;
        pauses.push(gap);
    }
    let burst = (presses / pauses.len() as f64).max(1.);
    let (mut out, mut t, mut owed) = (Vec::new(), 0., 0.);
    for gap in pauses {
        let hand = (dice.roll() < one_hand).then(|| usize::from(dice.roll() < 0.5));
        owed += burst;
        while owed >= 1. {
            owed -= 1.;
            out.push((t, hand.unwrap_or_else(|| usize::from(dice.roll() < 0.5))));
            t += WITHIN_S;
        }
        t += gap;
    }
    out
}

/// Per day, in seconds or as a number, for the left and right half.
#[derive(Default, Debug)]
pub struct Lived {
    pub on: [f64; 2],
    pub starts: [f64; 2],
    pub keys: [f64; 2],
    /// Both on, for each pace of the link.
    pub linked: Vec<f64>,
    /// The left half on alone. The right half on alone, searching as in the first 10 s and later.
    pub calling: f64,
    pub search: [f64; 2],
}
const LEFT: usize = 0;
const RIGHT: usize = 1;
pub fn live(
    firmware: &Firmware,
    pattern: Pattern,
    one_hand: f64,
    days: u32,
    dice: &mut Dice,
) -> Lived {
    let off = firmware.off_after * 60.;
    let share = 1. / f64::from(days);
    let mut l = Lived {
        linked: vec![0.; firmware.halves.len()],
        ..Default::default()
    };
    for _ in 0..days {
        let presses = day(pattern, one_hand, off, dice);
        let (mut until, mut last, mut searched) = ([0f64; 2], 0., 0.);
        let night = (86_400., usize::MAX);
        for &(t, side) in presses.iter().chain([&night]) {
            let on = until.map(|u| (u.min(t) - last).max(0.));
            let both = on[LEFT].min(on[RIGHT]);
            for (k, p) in firmware.halves.iter().enumerate() {
                let end = firmware
                    .halves
                    .get(k + 1)
                    .map_or(f64::INFINITY, |p| p.after);
                l.linked[k] += (both.min(end) - p.after).max(0.) * share;
            }
            if both > 0. {
                searched = 0.;
            }
            let alone = on[RIGHT] - both;
            let fast = alone.min(f64::max(10. - searched, 0.));
            searched += alone;
            l.search[0] += fast * share;
            l.search[1] += (alone - fast) * share;
            l.calling += (on[LEFT] - both) * share;
            l.on[LEFT] += on[LEFT] * share;
            l.on[RIGHT] += on[RIGHT] * share;
            last = t;
            if side > RIGHT {
                break;
            }
            if until[side] > t {
                l.keys[side] += share;
                // The right half also counts the keys of the left one.
                if until[RIGHT] > t {
                    until[RIGHT] = t + off;
                }
            } else {
                l.starts[side] += share;
                searched = 0.;
            }
            until[side] = t + off;
        }
    }
    l
}
