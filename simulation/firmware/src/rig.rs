//! Both halves, the lead between them, the keys and a computer.
use crate::{
    MS, US,
    chip::Chip,
    files::{Images, Place},
    flash::Flash,
};
use std::{collections::VecDeque, sync::Arc};

/// Both chips run this long in turn. Changes of pins other than the UART reach the other half at its end.
const STEP: u64 = 10 * US;
/// From ENABLE to 3.3 V at the left chip: 1 ms rise of the TPS2553 and 1 ms for regulator and reset. Estimated.
const RISE: u64 = 2 * MS;
/// The left half lives on its capacitors: about 3.5 uF, 25 mA and 1 V of drop. Estimated.
const HOLD: u64 = 140 * US;
const TX_OFF: u32 = 14;
const ENABLE: u32 = 15;
const PROBE: u32 = 16;

/// What is in the link socket of the right half.
#[derive(Clone)]
pub enum Plug {
    Open,
    Left,
    /// Another device: counts at both converters, settled, from the time in seconds and the state of PROBE.
    Other(Arc<dyn Fn(f64, bool) -> [f64; 2] + Send + Sync>),
}

/// Disturbance of one direction of the lead.
#[derive(Clone, Default)]
pub struct Noise {
    /// Wrong bits in a second.
    pub bits: f64,
    /// Part of the characters that vanish.
    pub lost: f64,
    /// Times with a random level.
    pub bursts: Vec<(u64, u64)>,
    flip: (u64, u64),
}

#[derive(Clone)]
pub struct Rig {
    pub t: u64,
    pub right: Chip,
    pub left: Option<Chip>,
    pub images: Arc<Images>,
    /// Flash of the left half while it has no power.
    store: Flash,
    pub plug: Plug,
    /// Settled counts of the genuine left half with PROBE low and high.
    pub identity: [[f64; 2]; 2],
    analog: [f64; 2],
    /// The moment from which the left half has power, or since when it has none.
    supply: Option<u64>,
    lost_supply: Option<u64>,
    /// The left chip at start: ring oscillator, start of the crystal and rise of its supply.
    pub ring_hz: f64,
    pub crystal: u64,
    pub rise: u64,
    /// First byte of RAM of the left chip at start, otherwise random like the rest.
    pub first_byte: Option<u8>,
    pub noise: [Noise; 2],
    plan: VecDeque<(u64, usize, bool)>,
    pub log: Vec<(u64, Event)>,
    random: u64,
    /// Highest number of bytes waiting in the sender of the left half and the receiver of the right half.
    pub queued: [u32; 2],
    enabled: bool,
    /// Closed switches of the left half, also while it has no power.
    left_keys: [u8; 8],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Power(bool),
    LeftStart,
    LeftStop,
}

fn ring_length(chip: &Chip, at: u32) -> u32 {
    // struct ring_buf: buffer, put { head, tail, base }, get { head, tail, base }
    chip.word(at + 8).wrapping_sub(chip.word(at + 20))
}

impl Rig {
    pub fn new(images: &Arc<Images>, seed: u64) -> Self {
        let mut right = Chip::new(
            &images.rom,
            Flash::new(images.right.clone()),
            0,
            seed * 2 + 1,
        );
        right.io.direct = images.direct;
        Self {
            t: 0,
            right,
            left: None,
            store: Flash::new(images.left.clone()),
            images: images.clone(),
            plug: Plug::Left,
            identity: [[0., 0.], [625., 1500.]],
            analog: [0.; 2],
            supply: None,
            lost_supply: None,
            ring_hz: 6.5e6,
            crystal: MS,
            rise: RISE,
            first_byte: None,
            noise: Default::default(),
            plan: VecDeque::new(),
            log: vec![],
            random: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            queued: [0; 2],
            enabled: false,
            left_keys: [0; 8],
        }
    }

    /// Power from the computer, enumeration and the start of the left half.
    pub fn ready(images: &Arc<Images>) -> anyhow::Result<Self> {
        let mut rig = Self::new(images, 1);
        rig.right.io.host.attach(true, 0);
        rig.wait(3000 * MS, |r| r.left.is_some());
        rig.run(300 * MS);
        anyhow::ensure!(rig.left.is_some(), "the left half does not run");
        Ok(rig)
    }

    /// The computer knows the keyboard, the link socket is empty.
    pub fn alone(images: &Arc<Images>, seed: u64) -> Self {
        let mut rig = Self::new(images, seed);
        rig.plug = Plug::Open;
        rig.right.io.host.attach(true, 0);
        rig.wait(1000 * MS, |r| r.right.io.host.configured);
        rig.run(20 * MS);
        rig
    }

    pub fn random(&mut self) -> f64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn keys(&self) -> &[Place] {
        &self.images.keys
    }

    pub fn powered(&self) -> bool {
        self.right.io.output(ENABLE) == Some(true)
    }

    /// Power is on and the right half has accepted a frame.
    pub fn talking(&self) -> bool {
        if !self.images.split() {
            return self.right.io.host.configured;
        }
        self.powered()
            && self
                .images
                .received
                .is_some_and(|at| self.right.io.ram[(at - 0x2000_0000) as usize] != 0)
    }

    pub fn key(&mut self, at: u64, position: usize, down: bool) {
        let place = self
            .plan
            .iter()
            .rposition(|p| p.0 <= at)
            .map_or(0, |i| i + 1);
        self.plan.insert(place, (at, position, down));
    }

    /// A contact that bounces for up to `bounce` before it rests.
    pub fn bouncing(&mut self, at: u64, position: usize, down: bool, bounce: u64) {
        let mut t = at;
        let mut state = down;
        while t < at + bounce {
            self.key(t, position, state);
            state = !state;
            t += 20 * US + (self.random() * 400.) as u64 * US;
        }
        self.key(at + bounce, position, down);
    }

    /// Takes the power from both halves, keeps what is in the flash, and starts again.
    pub fn power_cycle(&mut self) {
        let t = self.t;
        self.stop_left();
        let mut flash = self.right.io.flash.clone();
        flash.restart();
        let seed = self.random.wrapping_add(1);
        self.right = Chip::new(&self.images.rom, flash, t, seed);
        self.right.io.direct = self.images.direct;
        self.right.io.host.attach(true, t);
        self.analog = [0.; 2];
        self.enabled = false;
    }

    fn stop_left(&mut self) {
        if let Some(mut left) = self.left.take() {
            left.io.flash.restart();
            self.store = left.io.flash;
            self.log.push((self.t, Event::LeftStop));
        }
    }

    pub fn run(&mut self, time: u64) {
        let end = self.t + time;
        while self.t < end {
            self.step();
        }
    }

    /// Runs until the condition or the limit, true if it came.
    pub fn wait(&mut self, limit: u64, mut done: impl FnMut(&Self) -> bool) -> bool {
        let end = self.t + limit;
        while !done(self) {
            if self.t >= end {
                return false;
            }
            self.step();
        }
        true
    }

    fn step(&mut self) {
        let (from, to) = (self.t, self.t + STEP);
        let mut changed = false;
        while self.plan.front().is_some_and(|p| p.0 <= from) {
            let (_, position, down) = self.plan.pop_front().unwrap();
            let place = self.images.keys[position];
            let keys = if place.left {
                &mut self.left_keys
            } else {
                &mut self.right.io.keys
            };
            let bit = 1 << place.row;
            if down {
                keys[place.column] |= bit
            } else {
                keys[place.column] &= !bit
            }
            changed = true;
        }
        if changed {
            self.right.io.pins();
            if let Some(left) = &mut self.left {
                left.io.keys = self.left_keys;
                left.io.pins();
            }
        }
        if self.images.split() {
            self.supply(from);
            self.convert();
        }
        self.right.run(to);
        if let Some(left) = &mut self.left {
            left.run(to);
        }
        for chip in [Some(&self.right), self.left.as_ref()]
            .into_iter()
            .flatten()
        {
            assert!(
                !chip.crashed(),
                "hard fault at {} ms, pc {:x}",
                to / MS,
                chip.pc()
            );
            assert!(
                chip.io.strange.is_empty() && chip.io.flash.broken_reads == 0,
                "not modelled: {:x?}",
                chip.io.strange
            );
        }
        if !self.images.split() {
            self.t = to;
            return;
        }
        self.lines(from, to);
        let (sender, receiver) = (self.images.sender, self.images.receiver);
        if from % MS < STEP && self.talking() {
            self.queued[1] = self.queued[1].max(ring_length(&self.right, receiver));
        }
        if let Some(left) = &self.left
            && left.io.uart.received + left.io.uart.sent.len() as u64 > 0
        {
            self.queued[0] = self.queued[0].max(ring_length(left, sender));
        }
        self.t = to;
    }

    fn supply(&mut self, t: u64) {
        let on = self.powered();
        if on != self.enabled {
            self.enabled = on;
            self.log.push((t, Event::Power(on)));
        }
        if on && matches!(self.plug, Plug::Left) {
            self.lost_supply = None;
            let since = *self.supply.get_or_insert(t);
            if self.left.is_none() && t >= since + self.rise {
                let seed = self.random.wrapping_add(7);
                let mut left = Chip::new(&self.images.rom, self.store.clone(), t, seed);
                left.io.ring_hz = self.ring_hz;
                left.io.crystal = self.crystal;
                left.io.keys = self.left_keys;
                left.io.ram[0] = self.first_byte.unwrap_or(left.io.ram[0]);
                self.left = Some(left);
                self.log.push((t, Event::LeftStart));
            }
        } else {
            let since = *self.lost_supply.get_or_insert(t);
            if t >= since + HOLD {
                self.supply = None;
                self.stop_left();
            }
        }
    }

    /// Settling of both dividers, 5.1 and 5.2 ms.
    fn convert(&mut self) {
        let probe = self.right.io.output(PROBE) == Some(true);
        let goal = match &self.plug {
            Plug::Left => self.identity[usize::from(probe)],
            Plug::Open => {
                if probe {
                    [1700.; 2]
                } else {
                    [0.; 2]
                }
            }
            Plug::Other(f) => f(self.t as f64 / 1e12, probe),
        };
        for i in 0..2 {
            let constant = [5.083, 5.198][i] * MS as f64;
            self.analog[i] += (goal[i] - self.analog[i]) * (STEP as f64 / constant);
            self.right.io.analog[i] = self.analog[i] / 4096.;
        }
    }

    fn lines(&mut self, from: u64, to: u64) {
        let linked = matches!(self.plug, Plug::Left);
        let probe = self.right.io.output(PROBE) == Some(true);
        let random = [self.random(), self.random(), self.random(), self.random()];
        let word = self.random;
        for (n, [hit, when, _, lose]) in [random, [random[2], random[3], random[0], random[1]]]
            .into_iter()
            .enumerate()
        {
            let noise = &mut self.noise[n];
            if hit < noise.bits * STEP as f64 / 1e12 {
                let start = from + (when * STEP as f64) as u64;
                noise.flip = (start, start + 8_680_000);
            }
            // 0: left to right, 1: right to left
            let (sender, receiver) = if n == 0 {
                (self.left.as_mut(), Some(&mut self.right))
            } else {
                (Some(&mut self.right), self.left.as_mut())
            };
            let mut frames: [(u64, u8, u64); 4] = [(0, 0, 0); 4];
            let mut idle = false;
            if let Some(sender) = sender {
                let sent = &mut sender.io.uart.sent;
                while sent.front().is_some_and(|f| f.0 + 10 * f.2 + STEP < from) {
                    sent.pop_front();
                }
                if noise.lost > 0.
                    && let Some(i) = sent.iter().position(|f| f.0 >= from && f.0 < to)
                    && lose < noise.lost
                {
                    sent.remove(i);
                }
                for (slot, frame) in frames.iter_mut().zip(sent.iter()) {
                    *slot = *frame;
                }
                idle = linked && sender.io.output(TX_OFF) == Some(false);
            }
            let Some(receiver) = receiver else { continue };
            let open_level = n == 0 && !linked && probe; // Only PROBE pulls an open line up.
            let bursting = noise.bursts.iter().any(|b| b.0 < to && b.1 > from);
            let level = |t: u64| {
                if bursting && noise.bursts.iter().any(|b| b.0 <= t && t < b.1) {
                    return (t / 3_000_000).wrapping_mul(word | 1) >> 40 & 1 != 0;
                }
                if !idle {
                    return open_level;
                }
                let bit = frames
                    .iter()
                    .find(|f| f.2 != 0 && f.0 <= t && t < f.0 + 10 * f.2)
                    .is_none_or(|f| match (t - f.0) / f.2 {
                        0 => false,
                        9 => true,
                        n => f.1 >> (n - 1) & 1 != 0,
                    });
                bit != (noise.flip.0 <= t && t < noise.flip.1)
            };
            let io = &mut receiver.io;
            let bit = io.uart.bit(io.peripheral_hz());
            let mut got = vec![];
            io.receiver.run(from, to, bit, level, |c| got.push(c));
            for c in got {
                io.uart.receive(c);
            }
            io.update();
        }
    }
}
