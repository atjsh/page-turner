//! USB device controller of the RP2040 and a host that polls it like a computer: a frame of 1 ms, NAK until the
//! firmware has armed a buffer, data toggles, reset, suspend and resume.
mod host;
pub use host::{Host, Seen};

/// The register side.
#[derive(Clone)]
pub struct Device {
    pub ram: Vec<u8>,
    regs: [u32; 64],
    status: u32,
    buffers: u32,
    /// The buffer behind each of `buffers`, and where the other one is done as well.
    which: u32,
    second: u32,
    /// Latched changes of CONNECTED and VBUS_DETECTED.
    changed: u32,
    half: u32,
}

const SETUP: u32 = 1 << 17;
const RESET: u32 = 1 << 19;
const CONNECTED: u32 = 1 << 16;
const RESUME: u32 = 1 << 11;
const SUSPENDED: u32 = 1 << 4;
const SEQUENCE: u32 = 1 << 31;
const AVAILABLE: u32 = 1 << 10;
const FULL: u32 = 1 << 15;
const DATA1: u32 = 1 << 13;

#[derive(Debug, PartialEq)]
pub enum Answer {
    Silent,
    Nak,
    Stall,
    Data(Vec<u8>, bool),
    Ack,
}

impl Device {
    pub fn new() -> Self {
        Self {
            ram: vec![0; 4096],
            regs: [0; 64],
            status: 0,
            buffers: 0,
            which: 0,
            second: 0,
            changed: 0,
            half: 0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self {
            ram: std::mem::take(&mut self.ram),
            ..Self::new()
        };
    }

    fn control(&self) -> u32 {
        self.regs[0x4c >> 2]
    }

    pub fn pull_up(&self) -> bool {
        self.regs[0x40 >> 2] & 1 != 0 && self.control() & 1 << 16 != 0
    }

    fn word(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.ram[at..at + 4].try_into().unwrap())
    }

    fn set_word(&mut self, at: usize, v: u32) {
        self.ram[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn set_status(&mut self, bits: u32, on: bool) {
        let old = self.status;
        self.status = if on { old | bits } else { old & !bits };
        self.changed |= (old ^ self.status) & (CONNECTED | 1);
    }

    pub fn read(&self, offset: u32) -> u32 {
        match offset {
            0x50 => self.status,
            0x58 => self.buffers,
            0x5c => self.which,
            0x64 => self.regs[0x60 >> 2], // An abort is done at once.
            0x8c => self.raw(),
            0x98 => self.raw() & self.regs[0x90 >> 2] | self.regs[0x94 >> 2],
            _ => self.regs[(offset as usize >> 2) & 63],
        }
    }

    /// `raw` is the word on the bus, `value` the one after set or clear aliases.
    pub fn write(&mut self, offset: u32, value: u32, raw: u32) {
        match offset {
            0x50 => {
                self.status &= !(raw & 0xff0e_0810);
                self.changed &= !raw;
            }
            0x58 => {
                let again = self.second & raw;
                self.buffers = self.buffers & !raw | again;
                self.which ^= again;
                self.second &= !raw;
            }
            0x78 => {
                self.regs[0x78 >> 2] = value;
                self.set_status(1, value & 12 == 12);
            }
            _ => self.regs[(offset as usize >> 2) & 63] = value,
        }
    }

    fn raw(&self) -> u32 {
        let s = self.status;
        let bit = |on: bool, n: u32| u32::from(on) << n;
        bit(self.buffers != 0, 4)
            | bit(s & SEQUENCE != 0, 5)
            | bit(self.changed & 1 != 0, 11)
            | bit(s & RESET != 0, 12)
            | bit(self.changed & CONNECTED != 0, 13)
            | bit(s & SUSPENDED != 0, 14)
            | bit(s & RESUME != 0, 15)
            | bit(s & SETUP != 0, 16)
    }

    pub fn irq(&self) -> bool {
        self.read(0x98) != 0
    }

    /// Buffer control, its half in use and the address of the data.
    fn buffer(&mut self, ep: usize, out: bool) -> (usize, u32, usize) {
        let control = if ep == 0 {
            0
        } else {
            self.word(8 * ep + usize::from(out) * 4)
        };
        let index = ep * 2 + usize::from(out);
        let at = 0x80 + 4 * index;
        if self.word(at) & 1 << 12 != 0 {
            self.half &= !(1 << index); // The firmware starts again with the first buffer.
            self.set_word(at, self.word(at) & !(1 << 12));
        }
        let half = if control & 1 << 30 != 0 {
            self.half >> index & 1
        } else {
            0
        };
        let base = if ep == 0 {
            0x100
        } else {
            control as usize & 0xffc0
        };
        (at, 16 * half, base + 64 * half as usize)
    }

    fn complete(&mut self, ep: usize, out: bool, value: u32, shift: u32, at: usize) {
        let keep = self.word(at) & !(0xffff << shift);
        self.set_word(at, keep | value << shift);
        let index = ep * 2 + usize::from(out);
        let control = if ep == 0 {
            self.control()
        } else {
            self.word(8 * ep + usize::from(out) * 4)
        };
        if ep != 0 && control & 1 << 30 != 0 {
            self.half ^= 1 << index;
        }
        if control & 1 << 29 != 0 || control & 1 << 28 != 0 && shift == 16 {
            if self.buffers >> index & 1 != 0 {
                self.second |= 1 << index;
            } else {
                self.buffers |= 1 << index;
                self.which = self.which & !(1 << index) | u32::from(shift == 16) << index;
            }
        }
    }

    fn here(&self, address: u8) -> bool {
        self.pull_up() && self.regs[0] & 127 == address.into()
    }

    fn stalls(&self, ep: usize, out: bool, half: u32) -> bool {
        half & 1 << 11 != 0 && (ep != 0 || self.regs[0x68 >> 2] & (1 << u32::from(out)) != 0)
    }

    pub fn token_in(&mut self, address: u8, ep: usize) -> Answer {
        if !self.here(address) {
            return Answer::Silent;
        }
        let (at, shift, data) = self.buffer(ep, false);
        let half = self.word(at) >> shift & 0xffff;
        if self.stalls(ep, false, half) {
            return Answer::Stall;
        }
        if half & AVAILABLE == 0 || half & FULL == 0 {
            return Answer::Nak;
        }
        let bytes = self.ram[data..data + (half & 0x3ff) as usize].to_vec();
        self.complete(ep, false, half & !(AVAILABLE | FULL), shift, at);
        Answer::Data(bytes, half & DATA1 != 0)
    }

    pub fn token_out(&mut self, address: u8, ep: usize, bytes: &[u8], data1: bool) -> Answer {
        if !self.here(address) {
            return Answer::Silent;
        }
        let (at, shift, data) = self.buffer(ep, true);
        let half = self.word(at) >> shift & 0xffff;
        if self.stalls(ep, true, half) {
            return Answer::Stall;
        }
        if half & AVAILABLE == 0 || half & FULL != 0 {
            return Answer::Nak;
        }
        if (half & DATA1 != 0) != data1 {
            self.status |= SEQUENCE;
            return Answer::Ack; // The controller acknowledges a repeated packet and drops it.
        }
        let n = bytes.len().min((half & 0x3ff) as usize);
        self.ram[data..data + n].copy_from_slice(&bytes[..n]);
        self.complete(
            ep,
            true,
            half & !(AVAILABLE | 0x3ff) | FULL | n as u32,
            shift,
            at,
        );
        Answer::Ack
    }

    fn setup(&mut self, address: u8, bytes: &[u8; 8]) -> bool {
        if !self.here(address) {
            return false;
        }
        self.ram[..8].copy_from_slice(bytes);
        self.regs[0x68 >> 2] = 0;
        self.status |= SETUP;
        true
    }
}
