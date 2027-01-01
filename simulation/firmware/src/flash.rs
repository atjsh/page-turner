//! W25Q16JV behind the SSI of the RP2040, as far as boot ROM, second stage and flash driver use it.
use crate::{MS, US};

#[derive(Clone)]
pub struct Flash {
    pub data: Vec<u8>,
    /// Typical (false) or longest (true) program and erase times of the data sheet.
    pub slow: bool,
    status2: u8,
    writable: bool,
    command: Vec<u8>,
    page: Vec<u8>,
    pub busy: u64,
    /// The pin override of IO_QSPI holds chip select low.
    forced: Option<bool>,
    burst: u64,
    regs: [u32; 64],
    answer: std::collections::VecDeque<u32>,
    pub erases: Vec<(u64, u32)>,
    pub broken_reads: u32,
}

impl Flash {
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data,
            slow: false,
            status2: 2, // The IQ type leaves the factory with quad enabled.
            writable: false,
            command: vec![],
            page: vec![],
            busy: 0,
            forced: None,
            burst: 0,
            regs: [0; 64],
            answer: Default::default(),
            erases: vec![],
            broken_reads: 0,
        }
    }

    /// Power on or reset of the chip around it. A running erase would be cut, which no scenario does.
    pub fn restart(&mut self) {
        self.regs = [0; 64];
        self.regs[5] = 4;
        self.forced = None;
        self.burst = 0;
        self.command.clear();
        self.answer.clear();
    }

    pub fn select(&mut self, level: Option<bool>, t: u64) {
        if self.forced == Some(false) && level != Some(false) {
            self.finish(t);
        }
        self.forced = level;
    }

    /// A read through the XIP window.
    pub fn xip(&mut self, t: u64) {
        if t < self.busy || self.forced == Some(false) || self.regs[2] & 1 == 0 {
            self.broken_reads += 1;
        }
    }

    pub fn read(&mut self, offset: u32, t: u64) -> u32 {
        match offset {
            0x24 => self.answer.len() as u32,
            0x28 => 6 | u32::from(t < self.burst) | (u32::from(!self.answer.is_empty()) << 3),
            0x58 => 0x5153_5049,
            0x5c => 0x3430_312a,
            0x60 => self.answer.pop_front().unwrap_or(0),
            _ => self.regs[(offset as usize >> 2) & 63],
        }
    }

    pub fn write(&mut self, offset: u32, value: u32, t: u64, clock: u64) {
        if offset != 0x60 {
            self.regs[(offset as usize >> 2) & 63] = value;
            if offset == 8 && value & 1 == 0 {
                self.answer.clear();
            }
            return;
        }
        let control = self.regs[0];
        let bits = u64::from((control >> 16) & 31) + 1;
        let time = bits * u64::from(self.regs[5].max(2)) * clock;
        if (control >> 21) & 3 != 0 || (control >> 8) & 3 != 0 {
            self.burst = t.max(self.burst) + 4 * time; // Mode bits of the second stage.
            return;
        }
        if self.forced.is_none() && t >= self.burst {
            self.finish(t); // The SSI raised chip select when its FIFO ran empty.
        }
        self.burst = t.max(self.burst) + time;
        let end = self.burst;
        let answer = if self.forced == Some(true) {
            0xff
        } else {
            self.exchange(value as u8, end)
        };
        self.answer.push_back(answer.into());
    }

    fn address(&self) -> usize {
        self.command[1..4]
            .iter()
            .fold(0, |a, &b| a << 8 | usize::from(b))
            % self.data.len()
    }

    fn exchange(&mut self, byte: u8, t: u64) -> u8 {
        let n = self.command.len();
        if n < 5 {
            self.command.push(byte);
        }
        let first = self.command[0];
        if n == 0 {
            return 0xff;
        }
        match first {
            5 => u8::from(t < self.busy) | (u8::from(self.writable) << 1),
            0x35 => self.status2,
            0x9f => *[0xef, 0x40, 0x15].get(n - 1).unwrap_or(&0),
            3 if n >= 4 => {
                let at = (self.address() + self.page.len()) % self.data.len();
                self.page.push(0);
                self.data[at]
            }
            2 if n >= 4 => {
                self.page.push(byte);
                0xff
            }
            _ => 0xff,
        }
    }

    fn finish(&mut self, t: u64) {
        let command = std::mem::take(&mut self.command);
        let page = std::mem::take(&mut self.page);
        if command.is_empty() || (t < self.busy && command[0] != 5) {
            return;
        }
        self.command = command;
        let pick = |typical: u64, longest: u64| if self.slow { longest } else { typical };
        let whole = self.command.len() >= 4;
        match self.command[0] {
            6 => self.writable = true,
            4 => self.writable = false,
            2 if whole && self.writable => {
                let at = self.address();
                for (i, b) in page.iter().enumerate() {
                    self.data[(at & !255) | ((at + i) & 255)] &= b;
                }
                self.busy = t + pick(400 * US, 3 * MS);
                self.writable = false;
            }
            code @ (0x20 | 0x52 | 0xd8) if whole && self.writable => {
                let (size, time) = match code {
                    0x20 => (4096, pick(45 * MS, 400 * MS)),
                    0x52 => (32768, pick(120 * MS, 1600 * MS)),
                    _ => (65536, pick(150 * MS, 2000 * MS)),
                };
                let at = self.address() & !(size - 1);
                self.data[at..at + size].fill(0xff);
                self.erases.push((t, at as u32));
                self.busy = t + time;
                self.writable = false;
            }
            _ => {}
        }
        self.command.clear();
    }
}
