//! PL011 with its two FIFOs, and the line in bits: the receiver samples a level 16 times a bit.
use std::collections::VecDeque;

#[derive(Clone, Default)]
pub struct Uart {
    regs: [u32; 32],
    tx: VecDeque<u8>,
    /// End of the frame in the shifter.
    shift: u64,
    /// Arrival of the byte that met an idle line.
    last: u64,
    /// Frames put on the line: start, byte, length of a bit.
    pub sent: VecDeque<(u64, u8, u64)>,
    rx: VecDeque<u32>,
    pub overruns: u32,
    pub received: u64,
}

const LCR: usize = 0x2c >> 2;
const CR: usize = 0x30 >> 2;

impl Uart {
    pub fn bit(&self, peripheral_hz: f64) -> u64 {
        let divider = f64::from(self.regs[9]) + f64::from(self.regs[10]) / 64.;
        if divider == 0. {
            0
        } else {
            (16e12 * divider / peripheral_hz) as u64
        }
    }

    fn depth(&self) -> usize {
        if self.regs[LCR] & 16 != 0 { 32 } else { 1 }
    }

    /// Moves queued bytes onto the line up to now.
    pub fn advance(&mut self, t: u64, hz: f64) {
        let bit = self.bit(hz);
        while bit > 0 && self.shift <= t && self.regs[CR] & 0x101 == 0x101 {
            let Some(b) = self.tx.pop_front() else { break };
            let start = self.shift.max(self.last);
            self.sent.push_back((start, b, bit));
            self.shift = start + 10 * bit;
        }
    }

    pub fn next(&self) -> u64 {
        if self.tx.is_empty() {
            u64::MAX
        } else {
            self.shift
        }
    }

    pub fn read(&mut self, offset: u32, t: u64) -> u32 {
        match offset {
            0 => self.rx.pop_front().unwrap_or(0),
            0x18 => {
                u32::from(t < self.shift || !self.tx.is_empty()) << 3
                    | u32::from(self.rx.is_empty()) << 4
                    | u32::from(self.tx.len() >= self.depth()) << 5
                    | u32::from(self.rx.len() >= self.depth()) << 6
                    | u32::from(self.tx.is_empty()) << 7
            }
            0x3c => self.raw(),
            0x40 => self.raw() & self.regs[0x38 >> 2],
            0xfe0.. => [0x11, 0x10, 0x34, 0, 0x0d, 0xf0, 5, 0xb1][(offset as usize - 0xfe0) >> 2],
            _ => self.regs[(offset as usize >> 2) & 31],
        }
    }

    pub fn write(&mut self, offset: u32, value: u32, t: u64) {
        if offset == 0 {
            if self.tx.len() < self.depth() {
                if self.tx.is_empty() && self.shift <= t {
                    self.last = t;
                }
                self.tx.push_back(value as u8);
            }
        } else {
            self.regs[(offset as usize >> 2) & 31] = value;
        }
    }

    fn raw(&self) -> u32 {
        let level = if self.depth() == 1 { 1 } else { 4 };
        u32::from(self.rx.len() >= level) << 4
            | u32::from(self.tx.len() <= 16) << 5
            | u32::from(!self.rx.is_empty()) << 6
    }

    pub fn irq(&self) -> bool {
        self.raw() & self.regs[0x38 >> 2] != 0
    }

    pub fn receive(&mut self, entry: u32) {
        if self.regs[CR] & 0x201 != 0x201 {
            return;
        }
        self.received += 1;
        if self.rx.len() >= self.depth() {
            self.overruns += 1;
        } else {
            self.rx.push_back(entry);
        }
    }
}

/// The receiving shift register.
#[derive(Clone)]
pub struct Receiver {
    state: State,
    next: u64,
}

#[derive(Clone)]
enum State {
    /// Waits for the line to rest high after a break or a framing error.
    Low,
    Rest,
    Frame {
        samples: u32,
        bits: u32,
    },
}

impl Receiver {
    pub fn new() -> Self {
        Self {
            state: State::Low,
            next: 0,
        }
    }

    /// Samples the line up to `end`. `level` gives its state at a time, `out` takes finished characters.
    pub fn run(
        &mut self,
        start: u64,
        end: u64,
        bit: u64,
        mut level: impl FnMut(u64) -> bool,
        mut out: impl FnMut(u32),
    ) {
        if bit == 0 {
            return;
        }
        self.next = self.next.max(start);
        while self.next < end {
            let high = level(self.next);
            self.next += bit / 16;
            match &mut self.state {
                State::Low if high => self.state = State::Rest,
                State::Rest if !high => {
                    self.state = State::Frame {
                        samples: 0,
                        bits: 0,
                    }
                }
                State::Frame { samples, bits } => {
                    *samples += 1;
                    if *samples % 16 != 8 {
                        continue;
                    }
                    match *samples / 16 {
                        0 if high => self.state = State::Rest, // No real start bit.
                        0 => {}
                        n @ 1..=8 => *bits |= u32::from(high) << (n - 1),
                        _ => {
                            let bits = *bits;
                            let error = if high {
                                0
                            } else {
                                1 << 8 | u32::from(bits == 0) << 10
                            };
                            out(bits | error);
                            self.state = if high { State::Rest } else { State::Low };
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
