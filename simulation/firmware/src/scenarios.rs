//! What users do, and what the lead, the computer and wrong devices do.
mod computer;
pub mod page;
use crate::{
    MS, US,
    files::Images,
    judge::{Typed, Verdict, compare, now_held, received},
    rig::{Event, Plug, Rig},
};
pub use computer::*;
use rayon::prelude::*;
use std::sync::Arc;

pub const FN: usize = 55;
fn function(rig: &Rig) -> usize {
    if rig.images.split() { FN } else { 54 }
}

fn ms(t: u64) -> f64 {
    t as f64 / MS as f64
}

/// Starts of the left half and the time from link power to the first accepted frame.
pub fn start(
    images: &Arc<Images>,
    ring_hz: f64,
    crystal: u64,
    rise: u64,
    slow_flash: bool,
    seed: u64,
) -> Option<u64> {
    let mut rig = Rig::new(images, seed);
    (rig.ring_hz, rig.crystal, rig.rise) = (ring_hz, crystal, rise);
    rig.right.io.flash.slow = slow_flash;
    rig.right.io.host.attach(true, 0);
    rig.wait(1500 * MS, Rig::powered);
    let on = rig.t;
    rig.wait(400 * MS, |r| r.talking() || !r.powered());
    rig.talking().then(|| rig.t - on)
}

/// Both halves start with this value in the first byte of RAM. It is the cell for the next start of the boot ROM.
pub fn first_byte(images: &Arc<Images>, value: u8) -> bool {
    let mut rig = Rig::new(images, u64::from(value));
    rig.right.io.ram[0] = value;
    rig.first_byte = Some(value);
    rig.right.io.host.attach(true, 0);
    rig.wait(900 * MS, Rig::talking)
}

/// Each key alone, without and with Fn.
pub fn every_key(ready: &Rig) -> Verdict {
    let mut all = Verdict::default();
    let function = function(ready);
    for layer in 0..2 {
        let mut rig = ready.clone();
        let mut typed = vec![];
        let begin = rig.t;
        if layer == 1 {
            rig.key(begin, function, true);
        }
        for position in (0..rig.keys().len()).filter(|p| *p != function) {
            let t = begin + (20 + 45 * position as u64) * MS;
            typed.extend([(t, position, true), (t + 25 * MS, position, false)]);
        }
        typed.iter().for_each(|t| rig.key(t.0, t.1, t.2));
        rig.run((20 + 45 * 62) * MS);
        rig.key(rig.t, function, false);
        rig.run(50 * MS);
        all.add(compare(&rig, &typed, layer));
    }
    all
}

/// Random keys of both halves, up to `together` at once, with bouncing contacts.
pub fn typing(
    ready: &Rig,
    seed: u64,
    events: usize,
    gap: u64,
    together: usize,
    bounce: u64,
) -> (Verdict, Rig) {
    let mut rig = ready.clone();
    for _ in 0..=seed {
        rig.random();
    }
    rig.queued = [0; 2];
    let mut typed: Vec<Typed> = vec![];
    let mut down: Vec<(usize, u64)> = vec![];
    let mut t = rig.t + 5 * MS;
    while typed.len() < events {
        t += (gap as f64 * (0.2 + 1.6 * rig.random())) as u64;
        let release = down.len() >= together || !down.is_empty() && rig.random() < 0.5;
        if release {
            let i = (rig.random() * down.len() as f64) as usize;
            // A finger stays for at least 15 ms.
            t = t.max(down[i].1 + 15 * MS);
            typed.push((t, down.remove(i).0, false));
        } else {
            let position = (rig.random() * 62.) as usize;
            let usage = |p: usize| rig.images.keys[p].usage[0];
            // The two B and the two Space send the same usage, one at a time.
            let fresh = typed
                .iter()
                .rev()
                .find(|k| k.1 == position)
                .is_none_or(|k| k.0 + 15 * MS < t);
            if position == FN || !fresh || down.iter().any(|d| usage(d.0) == usage(position)) {
                continue;
            }
            down.push((position, t));
            typed.push((t, position, true));
        }
    }
    for (position, _) in down {
        t += 20 * MS;
        typed.push((t, position, false));
    }
    for (t, position, state) in typed.clone() {
        let time = (rig.random() * bounce as f64) as u64;
        rig.bouncing(t, position, state, time);
    }
    rig.run(t + 60 * MS - rig.t);
    (compare(&rig, &typed, 0), rig)
}

/// Eight letters at once: the report holds six.
pub fn many(ready: &Rig) -> (usize, bool) {
    let mut rig = ready.clone();
    let positions = [16, 17, 18, 19, 21, 22, 23, 24];
    let t = rig.t;
    for (i, p) in positions.into_iter().enumerate() {
        rig.key(t + i as u64 * 10 * MS, p, true);
        rig.key(t + 200 * MS + i as u64 * 10 * MS, p, false);
    }
    rig.run(150 * MS);
    let held = now_held(&rig).len();
    rig.run(300 * MS);
    (held, now_held(&rig).is_empty())
}

pub struct Loss {
    /// Time from the disturbance until the computer saw the release, None if it never came.
    pub release: Option<u64>,
    /// The left half works again after the disturbance, without touching USB.
    pub recovered: bool,
    /// Time until then.
    pub back: u64,
}

/// A left key is held while the plug comes out with bouncing contacts, and goes back in later.
pub fn pulled(ready: &Rig, seed: u64, bounce: bool) -> Loss {
    let mut rig = ready.clone();
    for _ in 0..=seed {
        rig.random();
    }
    let position = (rig.random() * 7.) as usize;
    rig.key(rig.t, position, true);
    let phase = 40 * MS + (rig.random() * 90.) as u64 * MS + (rig.random() * 1000.) as u64 * US;
    rig.run(phase);
    let pulled = rig.t;
    if bounce {
        for _ in 0..(rig.random() * 20.) as usize {
            rig.plug = if rig.random() < 0.5 {
                Plug::Open
            } else {
                Plug::Left
            };
            let time = (rig.random() * 1500.) as u64 * US;
            rig.run(time);
        }
    }
    rig.plug = Plug::Open;
    let gone = rig.t;
    // The finger leaves the key while the lead is out.
    rig.key(rig.t + 20 * MS, position, false);
    rig.run(300 * MS);
    let free = now_held(&rig).is_empty();
    let release = received(&rig, pulled)
        .iter()
        .filter(|c| !c.2)
        .map(|c| c.0)
        .max();
    rig.plug = Plug::Left;
    let again = rig.t;
    let recovered = rig.wait(1500 * MS, Rig::talking);
    let back = rig.t - again;
    let works = recovered && press_works(&mut rig, 1);
    Loss {
        release: release.filter(|_| free).map(|t| t.saturating_sub(gone)),
        recovered: works,
        back,
    }
}

/// A key arrives once and goes away again.
pub fn press_works(rig: &mut Rig, position: usize) -> bool {
    let t = rig.t + MS;
    let typed = [(t, position, true), (t + 30 * MS, position, false)];
    typed.iter().for_each(|k| rig.key(k.0, k.1, k.2));
    rig.run(150 * MS);
    compare(rig, &typed, 0).clean()
}

/// The frames around one change of a left key are lost. Time until the computer is right again.
pub fn lost_change(ready: &Rig, position: usize, down: bool) -> Option<u64> {
    let mut rig = ready.clone();
    if !down {
        rig.key(rig.t, position, true);
        rig.run(150 * MS);
    }
    let change = rig.t;
    rig.key(change, position, down);
    // The contact has to rest for 5 ms before the half sends it.
    rig.run(4 * MS);
    rig.noise[0].lost = 1.;
    rig.run(8 * MS);
    rig.noise[0].lost = 0.;
    let early = received(&rig, change).len();
    rig.wait(300 * MS, |r| !received(r, change).is_empty());
    let (usage, got) = (rig.keys()[position].usage[0], received(&rig, change));
    (early == 0 && got.len() == 1 && (got[0].1, got[0].2) == (usage, down))
        .then(|| got[0].0 - change)
}

/// One left key held while the lead is pulled, for the picture: what the computer saw, and link power.
pub type Changes = Vec<(f64, bool)>;
pub fn story(ready: &Rig) -> (Changes, Changes) {
    let mut rig = ready.clone();
    let begin = rig.t;
    for (t, down) in [(100, true), (420, false), (1000, true), (1100, false)] {
        rig.key(begin + t * MS, 18, down);
    }
    rig.run(250 * MS);
    rig.plug = Plug::Open;
    rig.run(350 * MS);
    rig.plug = Plug::Left;
    rig.run(700 * MS);
    let at = |t: u64| ms(t.max(begin) - begin);
    let power = rig.log.iter().filter_map(|l| match l.1 {
        Event::Power(on) => Some((at(l.0), on)),
        _ => None,
    });
    (
        received(&rig, begin)
            .iter()
            .map(|c| (at(c.0), c.2))
            .collect(),
        power.collect(),
    )
}

#[derive(Clone, Copy, Debug)]
pub enum Fault {
    Bits(f64),
    Lost(f64),
    Burst(u64),
}

pub struct Disturbed {
    /// Longest time that the computer had the left keys wrong.
    pub wrong: u64,
    /// Key changes that were never made, as seen by the computer.
    pub ghosts: usize,
    pub stuck: bool,
    /// Link power went off.
    pub cuts: usize,
    pub recovered: bool,
}

/// Slow typing on the left half while the lead is disturbed.
pub fn disturbed(ready: &Rig, seed: u64, fault: Fault) -> Disturbed {
    let mut rig = ready.clone();
    for _ in 0..=seed {
        rig.random();
    }
    let begin = rig.t;
    let length = 3000 * MS;
    for noise in &mut rig.noise {
        match fault {
            Fault::Bits(rate) => noise.bits = rate,
            Fault::Lost(part) => noise.lost = part,
            Fault::Burst(_) => {}
        }
    }
    if let Fault::Burst(time) = fault {
        let mut t = begin;
        while t < begin + length {
            t += (100. + rig.random() * 300.) as u64 * MS;
            rig.noise[0].bursts.push((t, t + time));
        }
    }
    let mut typed: Vec<Typed> = vec![];
    let mut t = begin + 20 * MS;
    while t < begin + length {
        let position = (rig.random() * 7.) as usize;
        typed.push((t, position, true));
        t += (40. + rig.random() * 200.) as u64 * MS;
        typed.push((t, position, false));
        t += 150 * MS;
    }
    typed.iter().for_each(|k| rig.key(k.0, k.1, k.2));
    rig.run(t - rig.t);
    rig.noise = Default::default();
    rig.run(400 * MS);
    let usage = |p: usize| rig.keys()[p].usage[0];
    let got = received(&rig, begin);
    let (mut wrong, mut ghosts) = (0, 0);
    for pair in typed.windows(2) {
        // Wrong from the change of the key until the last correction before the next one.
        let (from, position, down) = pair[0];
        let last = got
            .iter()
            .filter(|g| g.1 == usage(position) && g.0 >= from && g.0 < pair[1].0 + 8 * MS)
            .collect::<Vec<_>>();
        let right = last.iter().rev().find(|g| g.2 == down && g.0 < pair[1].0);
        wrong = wrong.max(right.map_or(pair[1].0 - from, |g| g.0 - from));
    }
    for change in &got {
        ghosts += usize::from(!typed.iter().any(|k| usage(k.1) == change.1));
    }
    let stuck = !now_held(&rig).is_empty();
    let cuts = power_cuts(&rig, begin);
    Disturbed {
        wrong,
        ghosts,
        stuck,
        cuts,
        recovered: press_works(&mut rig, 2),
    }
}

/// Counts of a device with PROBE low and high. Returns how often link power was switched on, and for how long.
pub fn device(
    images: &Arc<Images>,
    low: [f64; 2],
    high: [f64; 2],
    noise: f64,
    time: u64,
    seed: u64,
) -> (usize, u64) {
    let mut rig = Rig::new(images, seed);
    rig.right.io.host.attach(true, 0);
    rig.right.io.noise = noise;
    rig.plug = Plug::Other(Arc::new(move |_, probe| if probe { high } else { low }));
    rig.run(time);
    power_times(&rig, 0)
}

/// A device with steady counts at the converter goes into the socket of a running right half.
pub fn accepted(alone: &Rig, high: [f64; 2]) -> bool {
    let mut rig = alone.clone();
    rig.right.io.noise = 0.;
    rig.plug = Plug::Other(Arc::new(move |_, probe| if probe { high } else { [0.; 2] }));
    rig.wait(260 * MS, Rig::powered)
}

pub fn power_times(rig: &Rig, since: u64) -> (usize, u64) {
    let (mut starts, mut on, mut from) = (0, 0, None);
    for (t, event) in rig.log.iter().filter(|l| l.0 >= since) {
        match event {
            Event::Power(true) => {
                starts += 1;
                from = Some(*t);
            }
            Event::Power(false) => on += from.take().map_or(0, |f| t - f),
            _ => {}
        }
    }
    (starts, on + from.map_or(0, |f| rig.t - f))
}

/// A three-pole lead: looks like the left half, shorts its supply. Then the genuine lead.
pub fn three_poles(images: &Arc<Images>) -> (usize, u64, bool) {
    let mut rig = Rig::new(images, 5);
    rig.right.io.host.attach(true, 0);
    let identity = rig.identity;
    rig.plug = Plug::Other(Arc::new(move |_, probe| identity[usize::from(probe)]));
    rig.run(4000 * MS);
    let (starts, on) = power_times(&rig, 0);
    rig.plug = Plug::Open;
    rig.run(200 * MS);
    rig.plug = Plug::Left;
    let recovered = rig.wait(1000 * MS, Rig::talking) && press_works(&mut rig, 1);
    (starts, on, recovered)
}

/// The left half with settled counts at a corner of the circuit and noise of the converter.
pub fn identified(
    images: &Arc<Images>,
    low: [f64; 2],
    high: [f64; 2],
    noise: f64,
    seed: u64,
) -> bool {
    let mut rig = Rig::new(images, seed);
    rig.right.io.host.attach(true, 0);
    rig.right.io.noise = noise;
    rig.identity = [low, high];
    rig.wait(1500 * MS, Rig::talking)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Half {
    Left,
    Right,
}

/// A half starts again while a left and a right key are held.
pub fn restarted(ready: &Rig, half: Half, seed: u64) -> (bool, u64, bool) {
    let mut rig = ready.clone();
    for _ in 0..=seed {
        rig.random();
    }
    rig.key(rig.t, 3, true);
    rig.key(rig.t, 22, true);
    let phase = 50 * MS + (rig.random() * 90_000.) as u64 * US;
    rig.run(phase);
    let begin = rig.t;
    match half {
        Half::Left => {
            if let Some(left) = &mut rig.left {
                left.restart(crate::chip::Reset::Power);
            }
        }
        Half::Right => rig.power_cycle(),
    }
    rig.run(5 * MS);
    rig.key(rig.t, 3, false);
    rig.key(rig.t, 22, false);
    let back = rig.wait(2500 * MS, |r| r.t > begin + 60 * MS && r.talking());
    let time = rig.t - begin;
    rig.run(150 * MS);
    let free = now_held(&rig).is_empty()
        || half == Half::Right && received(&rig, begin).iter().all(|c| !c.2);
    (
        free,
        time,
        back && press_works(&mut rig, 1) && press_works(&mut rig, 21),
    )
}

/// Runs a scenario for many seeds at once.
pub fn each<T: Send>(seeds: u64, f: impl Fn(u64) -> T + Sync + Send) -> Vec<T> {
    (0..seeds).into_par_iter().map(f).collect()
}
