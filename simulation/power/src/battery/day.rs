//! Key presses of a day and what they do to both halves. Run cargo test -p power battery.
use super::{Design, GUESSES, Pattern, Waits, World};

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
            let [low, middle, high] = GUESSES[i].at;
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

/// Per day for the left and right half: seconds, starts and keys.
#[derive(Default, Clone, Debug)]
pub struct Lived {
    pub on: [f64; 2],
    /// Linked, for each pace.
    pub linked: [Vec<f64>; 2],
    pub alone: [f64; 2],
    pub starts: [f64; 2],
    pub keys: [f64; 2],
}
pub fn live(design: &Design, pattern: Pattern, one_hand: f64, days: u32, dice: &mut Dice) -> Lived {
    let off = design.off_after * 60.;
    let n = design.halves.len();
    let mut l = Lived {
        linked: [vec![0.; n], vec![0.; n]],
        ..Default::default()
    };
    for _ in 0..days {
        let presses = day(pattern, one_hand, off, dice);
        let (mut until, mut last) = ([0f64; 2], 0.);
        let night = (86_400., 2);
        for &(t, side) in presses.iter().chain([&night]) {
            let on = until.map(|u| (u.min(t) - last).max(0.));
            let both = on[0].min(on[1]);
            for (h, on) in on.into_iter().enumerate() {
                let linked = if design.waits == Waits::Receiver {
                    on
                } else {
                    both
                };
                l.on[h] += on;
                l.alone[h] += on - linked;
                for (k, p) in design.halves.iter().enumerate() {
                    let end = design.halves.get(k + 1).map_or(f64::INFINITY, |p| p.after);
                    l.linked[h][k] += (linked.min(end) - p.after).max(0.);
                }
            }
            last = t;
            if side == 2 {
                break;
            }
            if until[side] > t {
                l.keys[side] += 1.;
                // The half that keeps the link also counts the other's keys.
                if let Some(k) = design.keeper().filter(|&k| until[k] > t) {
                    until[k] = t + off;
                }
            } else {
                l.starts[side] += 1.;
            }
            until[side] = t + off;
        }
    }
    let d = f64::from(days);
    for h in 0..2 {
        l.on[h] /= d;
        l.alone[h] /= d;
        l.starts[h] /= d;
        l.keys[h] /= d;
        l.linked[h].iter_mut().for_each(|s| *s /= d);
    }
    l
}
