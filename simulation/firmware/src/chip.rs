//! One RP2040: the Cortex-M0+ of `rp2040-emu`, and here the memories and every peripheral that the firmware and
//! the boot ROM touch. Times are picoseconds since the start of the world. Anything else is counted in `strange`.
//!
//! Not modelled: core 1, DMA, PIO, PWM, SPI, I2C, memory protection, bus contention, interrupts inside interrupts.
mod bus;
use crate::{
    MS, US,
    flash::Flash,
    uart::{Receiver, Uart},
    usb::{Device, Host},
};
use rp2040_emu::{
    bus::ppb::Ppb,
    core::{CortexM0Plus, Nvic},
};
use std::collections::BTreeMap;

pub const COLUMNS: u32 = 8;
/// Clock cycles of a line of 8 bytes from the flash: 8 clocks for address and mode, 4 idle, 16 for the data, at a
/// quarter of the system clock (default of the second stage) and some overhead. Estimated, not in the data sheet.
const MISS: u32 = 120;

pub struct Chip {
    cpu: CortexM0Plus,
    pub io: Io,
    pub resets: Vec<(u64, Reset)>,
    /// Time outside of WFI.
    pub awake: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reset {
    Power,
    Watchdog,
    Core,
}

#[derive(Clone)]
pub struct Io {
    pub t: u64,
    ps: u64,
    wait: u32,
    rom: Vec<u8>,
    pub ram: Vec<u8>,
    cache_ram: Vec<u8>,
    tags: Vec<[u32; 2]>,
    pub flash: Flash,
    /// Registers without an effect of their own, 1024 words for each block of 16 KB.
    plain: Vec<u32>,
    ppb: Ppb,
    nvic: Nvic,
    tick: Tick,
    fault: Option<u32>,
    event: bool,
    waiting: bool,
    lines: u32,
    due: u64,
    timer: Timer,
    adc: Adc,
    pub uart: Uart,
    pub receiver: Receiver,
    pub usb: Device,
    pub host: Host,
    sio: Sio,
    edges: u64,
    inputs: u32,
    /// Closed switches, a mask of rows for each column.
    pub keys: [u8; 8],
    /// The keys of the first column close the first pins to ground instead, without a matrix.
    pub direct: bool,
    /// Level at each ADC pin as a part of the supply.
    pub analog: [f64; 2],
    /// Offset and noise of the converter in counts.
    pub offset: f64,
    pub noise: f64,
    /// Ring oscillator, typical 6.5 MHz.
    pub ring_hz: f64,
    /// Time until the crystal swings, before the counter of the chip starts.
    pub crystal: u64,
    steady: u64,
    /// The BOOT button is held.
    pub boot: bool,
    reset: Option<Reset>,
    dog: u64,
    pub strange: BTreeMap<u32, u32>,
    random: u64,
}

#[derive(Clone, Default)]
struct Tick {
    on: bool,
    irq: bool,
    core_clock: bool,
    flag: bool,
    reload: u32,
    zero: u64,
    stopped: u32,
}

#[derive(Clone, Default)]
struct Timer {
    start: u64,
    alarms: [u32; 4],
    armed: u32,
    raw: u32,
    enable: u32,
    force: u32,
    high: u32,
}

#[derive(Clone, Default)]
struct Adc {
    control: u32,
    fifo_control: u32,
    enable: u32,
    result: u32,
    done: u64,
    fifo: std::collections::VecDeque<u32>,
}

#[derive(Clone, Default)]
struct Sio {
    out: u32,
    enable: u32,
    high: [u32; 2],
    dividend: u32,
    divisor: u32,
    quotient: u32,
    remainder: u32,
    dirty: bool,
    locks: u32,
}

impl Clone for Chip {
    /// Between two instructions the core holds nothing but its registers.
    fn clone(&self) -> Self {
        let mut cpu = CortexM0Plus::new();
        let r = &self.cpu.regs;
        (
            cpu.regs.r,
            cpu.regs.xpsr,
            cpu.regs.primask,
            cpu.regs.control,
        ) = (r.r, r.xpsr, r.primask, r.control);
        (cpu.regs.msp, cpu.regs.psp, cpu.cycles) = (r.msp, r.psp, self.cpu.cycles);
        if self.cpu.is_halted() {
            cpu.halt();
        }
        Self {
            cpu,
            io: self.io.clone(),
            resets: self.resets.clone(),
            awake: self.awake,
        }
    }
}

impl Chip {
    pub fn new(rom: &[u8], flash: Flash, t: u64, seed: u64) -> Self {
        let mut chip = Self {
            cpu: CortexM0Plus::new(),
            io: Io {
                t,
                ps: 0,
                wait: 0,
                rom: rom.to_vec(),
                ram: vec![0; 264 * 1024],
                cache_ram: vec![0; 16 * 1024],
                tags: vec![[u32::MAX; 2]; 1024],
                flash,
                plain: vec![0; 32 * 1024],
                ppb: Ppb::new(),
                nvic: Nvic::new(),
                tick: Tick::default(),
                fault: None,
                event: false,
                waiting: false,
                lines: 0,
                due: 0,
                timer: Timer::default(),
                adc: Adc::default(),
                uart: Uart::default(),
                receiver: Receiver::new(),
                usb: Device::new(),
                host: Host::new(),
                sio: Sio::default(),
                edges: 0,
                inputs: 0,
                keys: [0; 8],
                direct: false,
                analog: [0.; 2],
                offset: 0.,
                noise: 1.5,
                ring_hz: 6.5e6,
                crystal: MS,
                steady: u64::MAX,
                boot: false,
                reset: None,
                dog: u64::MAX,
                strange: BTreeMap::new(),
                random: seed | 1,
            },
            resets: vec![],
            awake: 0,
        };
        for i in 0..chip.io.ram.len() {
            chip.io.ram[i] = chip.io.random() as u8; // Memory holds anything after power on.
        }
        chip.restart(Reset::Power);
        chip
    }

    pub fn restart(&mut self, kind: Reset) {
        self.resets.push((self.io.t, kind));
        let io = &mut self.io;
        io.ppb = Ppb::new();
        io.nvic = Nvic::new();
        io.tick = Tick::default();
        (io.fault, io.event, io.waiting, io.reset) = (None, false, false, None);
        if kind != Reset::Core {
            let scratch: Vec<u32> = (0..8).map(|i| io.plain[0x16 << 10 | (3 + i)]).collect();
            io.plain.fill(0);
            for (block, word, value) in [
                (2, 0x34 >> 2, 0x100),
                (2, 0x40 >> 2, 0x100),
                (3, 0, 0x1ff_ffff),
                (10, 0, 1),
                (10, 1, 0x2d),
                (10, 3, 0x77000),
                (11, 0, 1),
                (11, 1, 0x2d),
                (11, 3, 0x77000),
            ] {
                io.plain[block << 10 | word] = value;
            }
            for i in 0..32 {
                io.plain[7 << 10 | i] = 0x56;
                io.plain[8 << 10 | i] = 0x56;
                io.plain[5 << 10 | (2 * i + 1)] = 0x1f;
                io.plain[6 << 10 | (2 * i + 1)] = 0x1f;
            }
            if kind == Reset::Watchdog {
                for (i, v) in scratch.into_iter().enumerate() {
                    io.plain[0x16 << 10 | (3 + i)] = v;
                }
                io.plain[0x16 << 10 | 2] = 2;
            }
            io.flash.restart();
            io.tags.fill([u32::MAX; 2]);
            io.timer = Timer {
                start: io.t,
                ..Default::default()
            };
            io.adc = Adc::default();
            io.uart = Uart::default();
            io.receiver = Receiver::new();
            io.usb.reset();
            io.sio = Sio::default();
            io.dog = u64::MAX;
            io.steady = u64::MAX;
        }
        io.clock();
        io.pins();
        io.update();
        self.cpu.invalidate_decode_cache_all();
        self.cpu.reset_control_for_launch();
        let word = |at: usize| u32::from_le_bytes(io.rom[at..at + 4].try_into().unwrap());
        self.cpu.regs.msp = word(0);
        self.cpu.regs.set_sp(word(0));
        self.cpu.regs.set_pc(word(4) & !1);
        self.cpu.wake();
    }

    /// Runs until the time. The last instruction may end a few cycles later.
    pub fn run(&mut self, until: u64) {
        while self.io.t < until {
            if self.io.t >= self.io.due {
                self.io.events();
            }
            if let Some(kind) = self.io.reset {
                self.restart(kind);
            }
            let io = &mut self.io;
            io.nvic.pending |= io.lines & !((io.ppb.active >> 16) as u32);
            if self.cpu.is_halted() || io.waiting {
                if io.nvic.pending_and_enabled() != 0 || io.ppb.icsr & (1 << 28 | 1 << 26) != 0 {
                    self.cpu.wake();
                    io.waiting = false;
                } else {
                    io.t = io.due.clamp(io.t, until);
                    continue;
                }
            }
            let cycles = self.cpu.step(io) + std::mem::take(&mut io.wait);
            let time = u64::from(cycles.max(1)) * io.ps;
            io.t += time;
            self.awake += time;
        }
    }

    pub fn pc(&self) -> u32 {
        self.cpu.regs.pc()
    }

    pub fn crashed(&self) -> bool {
        self.cpu.is_in_hardfault()
    }

    pub fn word(&self, address: u32) -> u32 {
        let at = (address - 0x2000_0000) as usize;
        u32::from_le_bytes(self.io.ram[at..at + 4].try_into().unwrap())
    }
}

/// Number of the 16 KB block of an APB address.
fn block(address: u32) -> usize {
    (address >> 14 & 31) as usize
}

impl Io {
    fn random(&mut self) -> u64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        self.random
    }

    fn note(&mut self, address: u32) {
        *self.strange.entry(address).or_default() += 1;
    }

    // Clocks

    fn pll(&self, block: usize) -> f64 {
        let r = |i: usize| self.plain[block << 10 | i];
        if r(1) & 1 != 0 || r(2) == 0 {
            return 0.;
        }
        12e6 / f64::from(r(0) & 63) * f64::from(r(2))
            / f64::from((r(3) >> 16 & 7) * (r(3) >> 12 & 7))
    }

    fn system_hz(&self) -> f64 {
        let r = |i: usize| self.plain[2 << 10 | i >> 2];
        let reference = match r(0x30) & 3 {
            0 => self.ring_hz,
            2 => 12e6,
            _ => self.pll(11),
        } / f64::from((r(0x34) >> 8 & 3).max(1));
        let system = match (r(0x3c) & 1, r(0x3c) >> 5 & 7) {
            (0, _) => reference,
            (_, 0) => self.pll(10),
            (_, 1) => self.pll(11),
            (_, 2) => self.ring_hz,
            _ => 12e6,
        };
        system / (f64::from(r(0x40)) / 256.).max(1.)
    }

    pub fn peripheral_hz(&self) -> f64 {
        match self.plain[2 << 10 | 0x48 >> 2] >> 5 & 7 {
            0 => 1e12 / self.ps as f64,
            1 => self.pll(10),
            2 => self.pll(11),
            3 => self.ring_hz,
            _ => 12e6,
        }
    }

    fn clock(&mut self) {
        let hz = self.system_hz();
        self.ps = if hz > 1e5 {
            (1e12 / hz).round() as u64
        } else {
            1_000_000
        };
    }

    // Pins

    /// Level that the chip drives, None if it does not.
    pub fn output(&self, pin: u32) -> Option<bool> {
        let sio = self.plain[5 << 10 | (2 * pin + 1) as usize] & 31 == 5;
        (sio && self.sio.enable >> pin & 1 != 0).then_some(self.sio.out >> pin & 1 != 0)
    }

    /// Levels of all pins. Current flows from a driven column through key and diode into the row.
    pub fn pins(&mut self) {
        let old = self.inputs;
        let mut level = 0;
        for pin in 0..30 {
            let pad = self.plain[7 << 10 | (pin + 1) as usize];
            let high = self.output(pin).unwrap_or(pad & 8 != 0);
            level |= u32::from(high) << pin;
        }
        for (c, rows) in self.keys.iter().enumerate() {
            if self.direct {
                level &= !(u32::from(*rows) << (8 * c));
            } else if self.output(COLUMNS + c as u32) == Some(true) {
                level |= u32::from(*rows);
            }
        }
        self.inputs = level;
        for pin in 0..30 {
            let bit = |v: u32| v >> pin & 1 != 0;
            if bit(old) != bit(level) {
                self.edges |= 1 << (2 * pin + u32::from(bit(level)));
            }
        }
        self.update();
    }

    fn pin_events(&self, bank: u32) -> u32 {
        let mut v = 0;
        for i in 0..8 {
            let pin = bank * 8 + i;
            if pin < 30 {
                let level = if self.inputs >> pin & 1 != 0 { 2 } else { 1 };
                v |= (level | ((self.edges >> (2 * pin) & 3) as u32 * 4)) << (4 * i);
            }
        }
        v
    }

    fn pin_irq(&self, bank: u32) -> u32 {
        let r = |base: u32| self.plain[5 << 10 | ((base >> 2) + bank) as usize];
        self.pin_events(bank) & r(0x100) | r(0x110)
    }

    // Time

    fn micros(&self) -> u64 {
        (self.t - self.timer.start) / US
    }

    fn events(&mut self) {
        let t = self.t;
        if self.tick.on && t >= self.tick.zero {
            self.tick.flag = true;
            if self.tick.irq {
                self.ppb.icsr |= 1 << 26;
            }
            let period = self.tick_clock() * (u64::from(self.tick.reload) + 1);
            while self.tick.zero <= t {
                self.tick.zero += period;
            }
        }
        for i in 0..4 {
            if self.timer.armed >> i & 1 != 0 && t >= self.alarm(i) {
                self.timer.armed &= !(1 << i);
                self.timer.raw |= 1 << i;
            }
        }
        if self.adc.done != 0 && t >= self.adc.done {
            self.sample();
        }
        if t >= self.dog {
            self.dog = u64::MAX;
            self.reset = Some(Reset::Watchdog);
        }
        if t >= self.uart.next() {
            let hz = self.peripheral_hz();
            self.uart.advance(t, hz);
        }
        if t >= self.host.next {
            self.host.run(&mut self.usb, t);
        }
        self.update();
    }

    fn alarm(&self, i: usize) -> u64 {
        // The target was still ahead when the alarm was armed.
        let now = self.micros();
        let ahead = self.timer.alarms[i].wrapping_sub(now as u32);
        let target = if ahead > u32::MAX / 2 {
            now.saturating_sub(u64::from(ahead.wrapping_neg()))
        } else {
            now + u64::from(ahead)
        };
        self.timer.start + target * US
    }

    fn tick_clock(&self) -> u64 {
        if self.tick.core_clock { self.ps } else { US }
    }

    fn sample(&mut self) {
        let channel = (self.adc.control >> 12 & 7) as usize;
        let noise = (self.random() % 2001) as f64 / 1000. - 1.;
        let level = self.analog.get(channel).copied().unwrap_or(0.);
        let value = (level * 4096. + self.offset + noise * self.noise)
            .round()
            .clamp(0., 4095.) as u32;
        self.adc.result = value;
        self.adc.done = 0;
        let control = self.adc.fifo_control;
        if control & 1 != 0 {
            if self.adc.fifo.len() == 4 {
                self.adc.fifo_control |= 1 << 11;
            } else {
                self.adc
                    .fifo
                    .push_back(if control & 2 != 0 { value >> 4 } else { value });
            }
        }
    }

    fn adc_ready(&self) -> bool {
        self.adc.fifo.len() as u32 >= (self.adc.fifo_control >> 24 & 15).max(1)
    }

    /// Interrupt lines and the time of the next event.
    pub fn update(&mut self) {
        let bit = |on: bool, n: u32| u32::from(on) << n;
        let timer = self.timer.raw & self.timer.enable | self.timer.force;
        self.lines = timer
            | bit(self.usb.irq(), 5)
            | bit((0..4).any(|b| self.pin_irq(b) != 0), 13)
            | bit(self.uart.irq(), 20)
            | bit(self.adc.enable & 1 != 0 && self.adc_ready(), 22);
        let mut due = self.host.next.min(self.uart.next()).min(self.dog);
        if self.tick.on {
            due = due.min(self.tick.zero);
        }
        for i in 0..4 {
            if self.timer.armed >> i & 1 != 0 {
                due = due.min(self.alarm(i));
            }
        }
        if self.adc.done != 0 {
            due = due.min(self.adc.done);
        }
        self.due = due;
    }
}
