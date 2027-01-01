//! What the processor reads and writes: registers, memories and the cache in front of the flash.
use super::{Adc, Io, MISS, Reset, Timer, block};
use crate::{US, uart::Uart};
use rp2040_emu::{
    bus::ppb::Ppb,
    core::{CoreBus, Nvic},
};

impl Io {
    fn peek(&self, address: u32) -> u32 {
        let (b, offset) = (block(address), address & 0xfff);
        let plain = self.plain[b << 10 | (offset >> 2) as usize];
        match (b, offset) {
            (0, 0) => 0x2000_2927, // B2
            (0, 4) => 2,
            (2, 0x38) => 1 << (self.plain[2 << 10 | 0x30 >> 2] & 3),
            (2, 0x44) => 1 << (self.plain[2 << 10 | 0x3c >> 2] & 1),
            (2, 8 | 0x14 | 0x20 | 0x2c | 0x50 | 0x5c | 0x68 | 0x74) => 1,
            (3, 8) => !self.plain[3 << 10] & 0x1ff_ffff,
            (4, 12) => 0x1_ffff,
            (5, 0..0xf0) if offset & 4 == 0 => {
                let pin = offset >> 3;
                ((self.inputs >> pin & 1) * (1 << 17 | 1 << 19))
                    | (u32::from(self.output(pin) == Some(true)) << 9)
            }
            (5, 0xf0..0x100) => self.pin_events(offset >> 2 & 3),
            (5, 0x120..0x130) => self.pin_irq(offset >> 2 & 3),
            (9, 4) => 1 << 12 | u32::from(self.t >= self.steady) << 31,
            (10 | 11, 0) => plain | 1 << 31,
            (0x13, 0) => {
                self.adc.control | u32::from(self.adc.control & 1 != 0 && self.adc.done == 0) << 8
            }
            (0x13, 4) => self.adc.result,
            (0x13, 8) => {
                let n = self.adc.fifo.len() as u32;
                self.adc.fifo_control | u32::from(n == 0) << 8 | u32::from(n == 4) << 9 | n << 16
            }
            (0x13, 0x14) => u32::from(self.adc_ready()),
            (0x13, 0x18) => self.adc.enable,
            (0x13, 0x20) => u32::from(self.adc_ready()) & self.adc.enable,
            (0x15, 0x08) => self.timer.high,
            (0x15, 0x0c | 0x28) => self.micros() as u32,
            (0x15, 0x24) => (self.micros() >> 32) as u32,
            (0x15, 0x10..0x20) => self.timer.alarms[(offset >> 2 & 3) as usize],
            (0x15, 0x20) => self.timer.armed,
            (0x15, 0x34) => self.timer.raw,
            (0x15, 0x38) => self.timer.enable,
            (0x15, 0x3c) => self.timer.force,
            (0x15, 0x40) => self.timer.raw & self.timer.enable | self.timer.force,
            (0x16, 0x2c) => plain | (plain & 1 << 9) << 1,
            (0x17, 12) => plain | (plain & 1) << 1,
            (0x18, 0x18) => 1 << 31 | 1 << 12,
            (0x19, 0) => plain | 1 << 12,
            (0x1b, 0) => 1,
            _ => plain,
        }
    }

    fn load(&mut self, address: u32) -> u32 {
        self.wait += 2;
        let offset = address & 0xfff;
        match (block(address), offset) {
            (0xd, _) => self.uart.read(offset, self.t),
            (0x13, 12) => {
                let v = self.adc.fifo.pop_front().unwrap_or(0);
                self.update();
                v
            }
            (0x15, 0x0c) => {
                self.timer.high = (self.micros() >> 32) as u32;
                self.micros() as u32
            }
            (0x18, 0x1c) => self.random() as u32 & 1,
            (0xe..=0x12 | 0x14, _) => {
                self.note(address);
                self.peek(address)
            }
            _ => self.peek(address),
        }
    }

    fn store(&mut self, address: u32, raw: u32) {
        self.wait += 2;
        let (b, offset) = (block(address), address & 0xfff);
        let plain_address = address & !0x3000;
        let old = if b == 0xd {
            if offset == 0 {
                0
            } else {
                self.uart.read(offset, self.t)
            }
        } else {
            self.peek(plain_address)
        };
        let value = match address >> 12 & 3 {
            0 => raw,
            1 => old ^ raw,
            2 => old | raw,
            _ => old & !raw,
        };
        let index = b << 10 | (offset >> 2) as usize;
        match (b, offset) {
            (3, 0) => {
                let gone = value & !self.plain[index];
                self.plain[index] = value;
                if gone & 1 != 0 {
                    self.adc = Adc::default();
                }
                if gone & 1 << 21 != 0 {
                    self.timer = Timer {
                        start: self.t,
                        ..Default::default()
                    };
                }
                if gone & 1 << 22 != 0 {
                    self.uart = Uart::default();
                }
                if gone & 1 << 24 != 0 {
                    self.usb.reset();
                }
                if gone & 1 << 5 != 0 {
                    self.plain[5 << 10..6 << 10].fill(0);
                    (0..30).for_each(|i| self.plain[5 << 10 | (2 * i + 1)] = 0x1f);
                    self.edges = 0;
                }
                self.pins();
            }
            (5, 0xf0..0x100) => {
                for i in 0..8 {
                    let pin = (offset >> 2 & 3) * 8 + i;
                    if pin < 30 {
                        self.edges &= !(u64::from(raw >> (4 * i + 2) & 3) << (2 * pin));
                    }
                }
            }
            (6, 12) => {
                self.plain[index] = value;
                let level = match value >> 8 & 3 {
                    2 => Some(false),
                    3 => Some(true),
                    _ => None,
                };
                self.flash.select(level, self.t);
            }
            (9, 0) => {
                self.plain[index] = value;
                self.steady = if value >> 12 & 0xfff != 0xfab {
                    u64::MAX
                } else if self.steady == u64::MAX {
                    let count = u64::from(self.plain[9 << 10 | 3] & 0x3fff) * 256;
                    self.t + self.crystal + count * US / 12
                } else {
                    self.steady
                };
            }
            (0xd, _) => {
                self.uart.write(offset, value, self.t);
                let hz = self.peripheral_hz();
                self.uart.advance(self.t, hz);
            }
            (0x13, 0) => {
                self.adc.control = value & 0x1f_700b;
                if value & 5 == 5 && self.adc.done == 0 {
                    self.adc.done = self.t + 2 * US;
                }
            }
            (0x13, 8) => self.adc.fifo_control = value & 0xf00_000f,
            (0x13, 0x18) => self.adc.enable = value,
            (0x15, 0x10..0x20) => {
                let i = (offset >> 2 & 3) as usize;
                self.timer.alarms[i] = value;
                self.timer.armed |= 1 << i;
            }
            (0x15, 0x20) => self.timer.armed &= !raw,
            (0x15, 0x34) => self.timer.raw &= !raw,
            (0x15, 0x38) => self.timer.enable = value & 15,
            (0x15, 0x3c) => self.timer.force = value & 15,
            (0x16, 0 | 4) => {
                self.plain[index] = value & 0x7fff_ffff;
                let on = self.plain[0x16 << 10] & 1 << 30 != 0;
                let ticks = u64::from(self.plain[0x16 << 10 | 1] & 0xff_ffff) / 2; // RP2040-E1: two for each tick.
                self.dog = if on { self.t + ticks * US } else { u64::MAX };
                if offset == 0 && value >> 31 != 0 {
                    self.reset = Some(Reset::Watchdog);
                }
            }
            (0xe..=0x12 | 0x14, _) => {
                self.note(address);
                self.plain[index] = value;
            }
            _ => self.plain[index] = value,
        }
        match b {
            2 | 10 | 11 => self.clock(),
            5 | 7 => self.pins(),
            _ => {}
        }
        self.update();
    }

    fn sio_read(&mut self, offset: u32) -> u32 {
        let s = &mut self.sio;
        match offset {
            0 => 0,
            4 => self.inputs,
            8 => 0x3f & !(u32::from(self.boot) << 1),
            0x10 => s.out,
            0x20 => s.enable,
            0x30 => s.high[0],
            0x40 => s.high[1],
            0x50 => 2, // Empty FIFO with room.
            0x5c => s.locks,
            0x60 | 0x68 => s.dividend,
            0x64 | 0x6c => s.divisor,
            0x70 => {
                s.dirty = false;
                s.quotient
            }
            0x74 => s.remainder,
            0x78 => 1 | u32::from(s.dirty) << 1,
            0x100..0x180 => {
                let bit = 1 << (offset >> 2 & 31);
                let free = s.locks & bit == 0;
                s.locks |= bit;
                if free { bit } else { 0 }
            }
            _ => {
                self.note(0xd000_0000 + offset);
                0
            }
        }
    }

    fn sio_write(&mut self, offset: u32, v: u32) {
        let s = &mut self.sio;
        let apply = |old: u32, how: u32| match how {
            0 => v,
            1 => old | v,
            2 => old & !v,
            _ => old ^ v,
        };
        match offset {
            0x10..0x20 => s.out = apply(s.out, offset >> 2 & 3),
            0x20..0x30 => s.enable = apply(s.enable, offset >> 2 & 3),
            0x30..0x50 => {
                let which = usize::from(offset >= 0x40);
                s.high[which] = apply(s.high[which], offset >> 2 & 3);
            }
            0x50 | 0x54 => {}
            0x60 | 0x68 => s.dividend = v,
            0x64 | 0x6c => s.divisor = v,
            0x70 => s.quotient = v,
            0x74 => s.remainder = v,
            0x100..0x180 => s.locks &= !(1 << (offset >> 2 & 31)),
            _ => self.note(0xd000_0000 + offset),
        }
        let s = &mut self.sio;
        match offset {
            0x10..0x30 => self.pins(),
            0x60 | 0x64 => {
                s.dirty = true;
                s.quotient = s.dividend.checked_div(s.divisor).unwrap_or(u32::MAX);
                s.remainder = s.dividend.checked_rem(s.divisor).unwrap_or(s.dividend);
            }
            0x68 | 0x6c => {
                s.dirty = true;
                let (a, b) = (s.dividend as i32, s.divisor as i32);
                s.quotient = if b == 0 {
                    if a < 0 { 1 } else { u32::MAX }
                } else {
                    a.wrapping_div(b) as u32
                };
                s.remainder = if b == 0 { a } else { a.wrapping_rem(b) } as u32;
            }
            _ => {}
        }
    }

    fn system_read(&mut self, address: u32) -> u32 {
        match address & 0xffff {
            0xe010 => {
                let flag = std::mem::take(&mut self.tick.flag);
                let b = |on: bool, n: u32| u32::from(on) << n;
                b(self.tick.on, 0) | b(self.tick.irq, 1) | b(self.tick.core_clock, 2) | b(flag, 16)
            }
            0xe014 => self.tick.reload,
            0xe018 => {
                if !self.tick.on {
                    return self.tick.stopped;
                }
                let left = self.tick.zero.saturating_sub(self.t) / self.tick_clock();
                if left > u64::from(self.tick.reload) {
                    0
                } else {
                    left as u32
                }
            }
            0xe100 | 0xe180 => self.nvic.enabled,
            0xe200 | 0xe280 => self.nvic.pending,
            a @ 0xe400..0xe420 => u32::from_le_bytes(std::array::from_fn(|i| {
                self.nvic.get_priority((a - 0xe400 + i as u32) as u8)
            })),
            0xed04 => self.ppb.icsr | self.active(),
            0xed90 => 8 << 8, // Eight regions, accepted but not enforced.
            _ => self.ppb.read32(address),
        }
    }

    fn active(&self) -> u32 {
        if self.ppb.active == 0 {
            0
        } else {
            63 - self.ppb.active.leading_zeros()
        }
    }

    fn system_write(&mut self, address: u32, v: u32) {
        match address & 0xffff {
            0xe010 => {
                let on = v & 1 != 0;
                let left = self.system_read(0xe018);
                self.tick.irq = v & 2 != 0;
                self.tick.core_clock = v & 4 != 0;
                if on && !self.tick.on {
                    self.tick.zero = self.t
                        + (u64::from(if left == 0 {
                            self.tick.reload + 1
                        } else {
                            left
                        })) * self.tick_clock();
                } else if !on {
                    self.tick.stopped = left;
                }
                self.tick.on = on;
                self.tick.flag = false;
            }
            0xe014 => self.tick.reload = v & 0xff_ffff,
            0xe018 => {
                self.tick.flag = false;
                self.tick.stopped = 0;
                self.tick.zero = self.t + (u64::from(self.tick.reload) + 1) * self.tick_clock();
            }
            0xe100 => self.nvic.enabled |= v,
            0xe180 => self.nvic.enabled &= !v,
            0xe200 => self.nvic.pending |= v,
            0xe280 => self.nvic.pending &= !v,
            a @ 0xe400..0xe420 => {
                for (i, p) in v.to_le_bytes().into_iter().enumerate() {
                    self.nvic.set_priority((a - 0xe400) as u8 + i as u8, p);
                }
            }
            0xed0c if v >> 16 == 0x5fa && v & 4 != 0 => self.reset = Some(Reset::Core),
            _ => self.ppb.write32(address, v),
        }
        self.update();
    }

    fn cached(&mut self, address: u32) {
        let line = address >> 3 & 0x1f_ffff;
        let set = &mut self.tags[(line & 1023) as usize];
        if set[0] == line {
            return;
        }
        if set[1] != line {
            self.wait += MISS;
            self.flash.xip(self.t);
        }
        set.swap(0, 1);
        set[0] = line;
    }

    /// Memory behind an address, None for registers.
    fn memory(&mut self, address: u32) -> Option<(&mut Vec<u8>, usize)> {
        let at = (address & 0xff_ffff) as usize;
        match address >> 24 {
            0 if at < self.rom.len() => Some((&mut self.rom, at)),
            0x10..=0x13 => {
                self.cached(address);
                let size = self.flash.data.len();
                Some((&mut self.flash.data, at % size))
            }
            0x15 if at < 0x4000 => Some((&mut self.cache_ram, at)),
            0x20 if at < self.ram.len() => Some((&mut self.ram, at)),
            0x50 if (0x10_0000..0x10_1000).contains(&at) => Some((&mut self.usb.ram, at & 0xfff)),
            _ => None,
        }
    }

    fn register_read(&mut self, address: u32) -> u32 {
        match address >> 16 {
            0x1400 => {
                if address & 0xff == 8 {
                    3
                } else {
                    0
                }
            }
            0x1800 => {
                self.wait += 2;
                self.flash.read(address & 0xff, self.t)
            }
            0x4000..=0x4006 => self.load(address),
            0x5011 => self.usb.read(address & 0xfff),
            0xd000 => self.sio_read(address & 0xfff),
            0xe000 => self.system_read(address),
            0x5000..=0x503f => {
                self.note(address);
                0
            }
            _ => {
                self.fault = Some(address);
                0
            }
        }
    }

    fn register_write(&mut self, address: u32, v: u32) {
        match address >> 16 {
            0x1400 => {
                if address & 0xff == 4 {
                    self.tags.fill([u32::MAX; 2]);
                }
            }
            0x1800 => {
                self.wait += 2;
                self.flash.write(address & 0xff, v, self.t, self.ps);
            }
            0x4000..=0x4006 => self.store(address, v),
            0x5011 => {
                let offset = address & 0xfff;
                let old = self.usb.read(offset);
                let value = match address >> 12 & 3 {
                    0 => v,
                    1 => old ^ v,
                    2 => old | v,
                    _ => old & !v,
                };
                self.usb.write(offset, value, v);
                self.update();
            }
            0xd000 => self.sio_write(address & 0xfff, v),
            0xe000 => self.system_write(address, v),
            0x5000..=0x503f => self.note(address),
            _ => self.fault = Some(address),
        }
    }

    fn get<const N: usize>(&mut self, address: u32) -> [u8; N] {
        if !(address as usize).is_multiple_of(N) {
            self.fault = Some(address);
            return [0; N];
        }
        if let Some((bytes, at)) = self.memory(address) {
            return bytes[at..at + N].try_into().unwrap();
        }
        let word = self.register_read(address & !3).to_le_bytes();
        let at = (address & 3) as usize;
        word[at..at + N].try_into().unwrap()
    }

    fn put<const N: usize>(&mut self, address: u32, bytes: [u8; N]) {
        if !(address as usize).is_multiple_of(N) {
            self.fault = Some(address);
            return;
        }
        if (matches!(address >> 28, 2 | 5) || address >> 24 == 0x15)
            && let Some((memory, at)) = self.memory(address)
        {
            memory[at..at + N].copy_from_slice(&bytes);
            return;
        }
        // A narrow write reaches the registers on all lanes.
        self.register_write(
            address & !3,
            u32::from_le_bytes(std::array::from_fn(|i| bytes[i % N])),
        );
    }
}

impl CoreBus for Io {
    fn read8(&mut self, a: u32) -> u8 {
        self.get::<1>(a)[0]
    }
    fn read16(&mut self, a: u32) -> u16 {
        u16::from_le_bytes(self.get(a))
    }
    fn read32(&mut self, a: u32) -> u32 {
        u32::from_le_bytes(self.get(a))
    }
    fn write8(&mut self, a: u32, v: u8) {
        self.put(a, [v]);
    }
    fn write16(&mut self, a: u32, v: u16) {
        self.put(a, v.to_le_bytes());
    }
    fn write32(&mut self, a: u32, v: u32) {
        self.put(a, v.to_le_bytes());
    }
    fn set_active_pc(&mut self, pc: u32) {
        if pc >> 24 == 0x10 {
            self.cached(pc);
        }
    }
    fn bus_fault(&self) -> bool {
        self.fault.is_some()
    }
    fn bus_fault_addr(&self) -> u32 {
        self.fault.unwrap_or(0)
    }
    fn clear_bus_fault(&mut self) {
        if let Some(a) = self.fault.take() {
            self.note(a);
        }
    }
    fn ppb(&self, _: usize) -> &Ppb {
        &self.ppb
    }
    fn ppb_mut(&mut self, _: usize) -> &mut Ppb {
        &mut self.ppb
    }
    fn nvic(&self, _: usize) -> &Nvic {
        &self.nvic
    }
    fn nvic_mut(&mut self, _: usize) -> &mut Nvic {
        &mut self.nvic
    }
    fn active_core(&self) -> usize {
        0
    }
    fn event_flag(&self, _: usize) -> bool {
        self.event
    }
    fn consume_event_flag(&mut self, _: usize) -> bool {
        std::mem::take(&mut self.event)
    }
    fn set_wfe_waiting(&mut self, _: usize, on: bool) {
        self.waiting = on;
    }
    fn signal_sev(&mut self) {
        self.event = true;
    }
}
