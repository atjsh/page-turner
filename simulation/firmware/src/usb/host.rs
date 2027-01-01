//! The computer: order of requests, polling, reset, sleep and the serial port.
use super::{Answer, CONNECTED, Device, RESET, RESUME, SUSPENDED};
use crate::{MS, US};
use std::collections::VecDeque;

/// What the host saw.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    Hid(Vec<u8>),
    Cdc(Vec<u8>),
    /// Descriptor type and index with its bytes.
    Descriptor(u16, Vec<u8>),
    Configured,
    Reset,
    Suspended,
    Resumed {
        by_device: bool,
    },
    /// A request that was refused or not answered in time.
    Failed([u8; 8]),
    /// A packet with the wrong data toggle: the host drops it.
    Dropped(usize),
    Bulk(Vec<u8>),
}

#[derive(Clone)]
struct Request {
    setup: [u8; 8],
    data: Vec<u8>,
    stage: Stage,
    since: u64,
}

#[derive(Clone, PartialEq)]
enum Stage {
    Setup,
    Data { done: usize, data1: bool },
    Status,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Bus {
    Detached,
    /// Waits until the time, then goes on.
    Settle(u64),
    Resetting(u64),
    Recover(u64),
    Running,
    Quiet(u64),
    Suspended,
    Resuming(u64, bool),
}

#[derive(Clone)]
pub struct Host {
    pub attached: bool,
    bus: Bus,
    address: u8,
    second: bool,
    toggles: u32,
    requests: VecDeque<Request>,
    pub next: u64,
    slot: u32,
    frame: u64,
    /// Frames between two polls of the keyboard.
    pub interval: u64,
    /// No poll of the keyboard in this time: a busy computer.
    pub pause: (u64, u64),
    /// Lets the device wake it, if the device says that it can.
    pub allow_wake: bool,
    pub wake_possible: bool,
    pub configured: bool,
    hid: usize,
    hid_interface: Option<u8>,
    bulk: Option<(usize, usize)>,
    cdc_interface: u8,
    /// An application has the serial port open.
    pub open: bool,
    pub write: VecDeque<Vec<u8>>,
    pub seen: Vec<(u64, Seen)>,
}

/// Time between two transactions of the host.
const SLOT: u64 = 50 * US;

impl Host {
    pub fn new() -> Self {
        Self {
            attached: false,
            bus: Bus::Detached,
            address: 0,
            second: false,
            toggles: 0,
            requests: VecDeque::new(),
            next: u64::MAX,
            slot: 0,
            frame: 0,
            interval: 1,
            pause: (0, 0),
            allow_wake: true,
            wake_possible: false,
            configured: false,
            hid: 0,
            hid_interface: None,
            bulk: None,
            cdc_interface: 0,
            open: false,
            write: VecDeque::new(),
            seen: vec![],
        }
    }

    pub fn attach(&mut self, on: bool, t: u64) {
        self.attached = on;
        self.bus = Bus::Detached;
        self.configured = false;
        self.next = t;
    }

    pub fn bus_reset(&mut self, device: &mut Device, t: u64) {
        self.bus = Bus::Resetting(t + 50 * MS);
        self.seen.push((t, Seen::Reset));
        self.address = 0;
        self.toggles = 0;
        self.configured = false;
        self.requests.clear();
        device.status |= RESET;
        device.set_status(SUSPENDED, false);
        self.next = t + 50 * MS;
    }

    pub fn suspend(&mut self, t: u64) {
        if self.allow_wake && self.wake_possible {
            self.ask([0, 3, 1, 0, 0, 0, 0, 0], vec![], t);
        }
        self.bus = Bus::Quiet(t + 3 * MS);
        self.next = t + 3 * MS;
    }

    pub fn resume(&mut self, t: u64) {
        self.bus = Bus::Resuming(t + 20 * MS, false);
        self.next = t;
    }

    pub fn ask(&mut self, setup: [u8; 8], data: Vec<u8>, t: u64) {
        self.requests.push_back(Request {
            setup,
            data,
            stage: Stage::Setup,
            since: t,
        });
    }

    fn descriptor(&mut self, kind: u8, index: u8, interface: u8, length: u16, t: u64) {
        let to = if kind == 0x22 { 0x81 } else { 0x80 };
        let language = if kind == 3 && index > 0 {
            [9, 4]
        } else {
            [interface, 0]
        };
        let [low, high] = length.to_le_bytes();
        self.ask(
            [to, 6, index, kind, language[0], language[1], low, high],
            vec![],
            t,
        );
    }

    /// Opens the serial port as an application does, with DTR, or closes it.
    pub fn port(&mut self, open: bool, t: u64) {
        let i = self.cdc_interface;
        if open {
            self.ask(
                [0x21, 0x20, 0, 0, i, 0, 7, 0],
                vec![0, 0xc2, 1, 0, 0, 0, 8],
                t,
            );
        }
        self.ask(
            [0x21, 0x22, if open { 3 } else { 0 }, 0, i, 0, 0, 0],
            vec![],
            t,
        );
        self.open = open;
    }

    pub fn run(&mut self, device: &mut Device, t: u64) {
        let up = self.attached && device.pull_up();
        if !up && self.bus != Bus::Detached {
            self.bus = Bus::Detached;
            self.configured = false;
            self.requests.clear();
            device.set_status(CONNECTED, false);
        }
        match self.bus {
            Bus::Detached => {
                self.next = t + MS;
                if up {
                    self.second = false;
                    self.bus = Bus::Settle(t + 100 * MS);
                }
            }
            Bus::Settle(until) => {
                self.next = until;
                if t >= until {
                    self.bus_reset(device, t);
                }
            }
            Bus::Resetting(until) => {
                self.next = until;
                if t >= until {
                    device.set_status(CONNECTED, true);
                    self.bus = Bus::Recover(t + 10 * MS);
                    self.next = t + 10 * MS;
                }
            }
            Bus::Recover(until) => {
                self.next = until;
                if t >= until {
                    self.bus = Bus::Running;
                    self.slot = 0;
                    if self.second {
                        self.ask([0, 5, 7, 0, 0, 0, 0, 0], vec![], t);
                    } else {
                        self.descriptor(1, 0, 0, 64, t);
                    }
                }
            }
            Bus::Quiet(until) if self.requests.is_empty() => {
                self.next = until.max(t + MS);
                if t >= until {
                    device.set_status(SUSPENDED, true);
                    self.seen.push((t, Seen::Suspended));
                    self.bus = Bus::Suspended;
                }
            }
            Bus::Suspended => {
                self.next = t + MS;
                if device.regs[0x4c >> 2] & 1 << 12 != 0 {
                    device.regs[0x4c >> 2] &= !(1 << 12);
                    if self.wake_possible && self.allow_wake {
                        self.bus = Bus::Resuming(t + 20 * MS, true);
                    }
                }
            }
            Bus::Resuming(until, by_device) => {
                self.next = until;
                if !by_device && device.status & RESUME == 0 && t < until {
                    device.status |= RESUME;
                }
                if t >= until {
                    self.seen.push((t, Seen::Resumed { by_device }));
                    self.bus = Bus::Running;
                    self.slot = 0;
                    self.next = t;
                    if self.wake_possible {
                        self.ask([0x80, 0, 0, 0, 0, 0, 2, 0], vec![], t);
                        self.ask([0, 1, 1, 0, 0, 0, 0, 0], vec![], t);
                    }
                }
            }
            Bus::Running | Bus::Quiet(_) => self.transact(device, t),
        }
    }

    fn transact(&mut self, device: &mut Device, t: u64) {
        self.next = t + SLOT;
        if self.slot == 0 {
            self.frame += 1;
            device.regs[0x48 >> 2] = self.frame as u32 & 0x7ff;
            if self.configured
                && self.hid != 0
                && self.frame.is_multiple_of(self.interval)
                && !(self.pause.0..self.pause.1).contains(&t)
                && let Some(bytes) = self.poll(device, self.hid, t)
            {
                self.seen.push((t, Seen::Hid(bytes)));
            }
        }
        self.slot = (self.slot + 1) % (MS / SLOT) as u32;
        if let Some(mut request) = self.requests.pop_front() {
            if let Some(answer) = self.step(device, &mut request, t) {
                self.finish(request.setup, answer, t);
            } else {
                self.requests.push_front(request);
            }
            if self.bus != Bus::Running && !matches!(self.bus, Bus::Quiet(_)) {
                return;
            }
        }
        let Some((input, output)) = self.bulk else {
            return;
        };
        if !self.configured || !self.open {
            return;
        }
        if let Some(bytes) = self.poll(device, input, t) {
            self.seen.push((
                t,
                if self.cdc_interface == 255 {
                    Seen::Bulk(bytes)
                } else {
                    Seen::Cdc(bytes)
                },
            ));
        }
        if let Some(bytes) = self.write.front() {
            let toggle = self.toggles >> (16 + output) & 1 != 0;
            if device.token_out(self.address, output, bytes, toggle) == Answer::Ack {
                self.toggles ^= 1 << (16 + output);
                self.write.pop_front();
            }
        }
    }

    fn poll(&mut self, device: &mut Device, ep: usize, t: u64) -> Option<Vec<u8>> {
        let Answer::Data(bytes, data1) = device.token_in(self.address, ep) else {
            return None;
        };
        if data1 != (self.toggles >> ep & 1 != 0) {
            self.seen.push((t, Seen::Dropped(ep)));
            return None;
        }
        self.toggles ^= 1 << ep;
        Some(bytes)
    }

    /// One transaction of a request. Some when it is over, Some(None) when it failed.
    fn step(&mut self, device: &mut Device, r: &mut Request, t: u64) -> Option<Option<Vec<u8>>> {
        let length = usize::from(u16::from_le_bytes([r.setup[6], r.setup[7]]));
        let input = r.setup[0] & 0x80 != 0;
        if t > r.since + 1000 * MS {
            return Some(None);
        }
        match r.stage {
            Stage::Setup => {
                if device.setup(self.address, &r.setup) {
                    r.stage = if length == 0 {
                        Stage::Status
                    } else {
                        Stage::Data {
                            done: 0,
                            data1: true,
                        }
                    };
                }
            }
            Stage::Data { done, data1 } if input => match device.token_in(self.address, 0) {
                Answer::Stall => return Some(None),
                Answer::Data(bytes, toggle) => {
                    if toggle != data1 {
                        self.seen.push((t, Seen::Dropped(0)));
                        return None;
                    }
                    r.data.extend_from_slice(&bytes);
                    r.stage = if bytes.len() < 64 || r.data.len() >= length {
                        Stage::Status
                    } else {
                        Stage::Data {
                            done,
                            data1: !data1,
                        }
                    };
                }
                _ => {}
            },
            Stage::Data { done, data1 } => {
                let end = (done + 64).min(length);
                match device.token_out(self.address, 0, &r.data[done..end], data1) {
                    Answer::Stall => return Some(None),
                    Answer::Ack if end == length => r.stage = Stage::Status,
                    Answer::Ack => {
                        r.stage = Stage::Data {
                            done: end,
                            data1: !data1,
                        }
                    }
                    _ => {}
                }
            }
            Stage::Status => {
                let answer = if input && length > 0 {
                    device.token_out(self.address, 0, &[], true)
                } else {
                    device.token_in(self.address, 0)
                };
                match answer {
                    Answer::Stall => return Some(None),
                    Answer::Ack | Answer::Data(..) => {
                        return Some(Some(std::mem::take(&mut r.data)));
                    }
                    _ => {}
                }
            }
        }
        None
    }

    /// The order of questions of a desktop system.
    fn finish(&mut self, setup: [u8; 8], answer: Option<Vec<u8>>, t: u64) {
        let Some(data) = answer else {
            self.seen.push((t, Seen::Failed(setup)));
            return;
        };
        if setup[1] == 6 {
            self.seen.push((
                t,
                Seen::Descriptor(u16::from_le_bytes([setup[2], setup[3]]), data.clone()),
            ));
        }
        match (setup[0], setup[1], setup[3]) {
            (0x80, 6, 1) if !self.second => {
                self.second = true;
                self.bus = Bus::Settle(t); // A second reset before the address.
                self.next = t + SLOT;
            }
            (0, 5, _) => {
                self.address = setup[2];
                self.next = t + 2 * MS;
                self.descriptor(1, 0, 0, 18, t);
            }
            (0x80, 6, 1) => self.descriptor(2, 0, 0, 9, t),
            (0x80, 6, 2) if data.len() == 9 => {
                self.descriptor(2, 0, 0, u16::from_le_bytes([data[2], data[3]]), t);
            }
            (0x80, 6, 2) => {
                self.parse(&data);
                for index in 0..=3 {
                    self.descriptor(3, index, 0, 255, t);
                }
                self.ask([0, 9, 1, 0, 0, 0, 0, 0], vec![], t);
            }
            (0, 9, _) => {
                self.toggles = 0;
                self.configured = true;
                self.seen.push((t, Seen::Configured));
                if let Some(i) = self.hid_interface {
                    self.ask([0x21, 10, 0, 0, i, 0, 0, 0], vec![], t);
                    self.descriptor(0x22, 0, i, 1024, t);
                }
            }
            _ => {}
        }
    }

    fn parse(&mut self, descriptors: &[u8]) {
        (self.hid, self.bulk, self.hid_interface) = (0, None, None);
        self.wake_possible = descriptors[7] & 0x20 != 0;
        let (mut rest, mut interface) = (descriptors, [0u8; 3]);
        let (mut input, mut output) = (None, None);
        while rest.len() > 2 && rest[0] > 1 {
            match rest[1] {
                4 => {
                    interface = [rest[2], rest[5], rest[6]];
                    match interface[1] {
                        2 => self.cdc_interface = rest[2],
                        3 => self.hid_interface = Some(rest[2]),
                        _ => {}
                    }
                }
                5 => {
                    let ep = usize::from(rest[2] & 15);
                    match (interface[1], rest[2] & 0x80 != 0) {
                        (3, true) => self.hid = ep,
                        (10, true) => input = Some(ep),
                        (10, false) => output = Some(ep),
                        // Mass storage of the boot ROM.
                        (8, true) => (input, self.cdc_interface) = (Some(ep), 255),
                        (8, false) => output = Some(ep),
                        _ => {}
                    }
                }
                _ => {}
            }
            rest = &rest[usize::from(rest[0]).min(rest.len())..];
        }
        self.bulk = input.zip(output);
    }
}
