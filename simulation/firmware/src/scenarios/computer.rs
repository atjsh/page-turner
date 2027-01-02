//! Sleep, resets and slow computers, Studio, and both ways to new firmware.
use super::{function, ms, press_works};
use crate::{
    MS,
    files::Images,
    judge::{Verdict, compare, now_held, received},
    rig::{Event, Rig},
    studio,
    usb::Seen,
};
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

pub struct Sleep {
    pub power_in_suspend: bool,
    pub awake: [f64; 2],
    /// From the key to the end of the resume signal, None without wake.
    pub woke: Option<u64>,
    pub first_key_typed: bool,
    pub works: bool,
}

/// The computer sleeps, a key wakes it.
pub fn sleep(ready: &Rig, position: usize, allowed: bool) -> Sleep {
    let mut rig = ready.clone();
    rig.right.io.host.allow_wake = allowed;
    let t = rig.t;
    rig.right.io.host.suspend(t);
    rig.right.io.host.next = t;
    rig.right.io.update();
    rig.run(500 * MS);
    let before = (rig.right.awake, rig.left.as_ref().map_or(0, |l| l.awake));
    let power_in_suspend = rig.powered();
    rig.run(500 * MS);
    let part = |a: u64, b: u64| (a - b) as f64 / (500 * MS) as f64;
    let awake = [
        part(rig.right.awake, before.0),
        rig.left.as_ref().map_or(0., |l| part(l.awake, before.1)),
    ];
    let key = rig.t;
    rig.key(key, position, true);
    rig.key(key + 60 * MS, position, false);
    rig.run(300 * MS);
    let woke = rig
        .right
        .io
        .host
        .seen
        .iter()
        .find(|s| s.0 > key && s.1 == Seen::Resumed { by_device: true })
        .map(|s| s.0 - key);
    let first_key_typed = received(&rig, key).iter().any(|c| c.2);
    if woke.is_none() {
        let t = rig.t;
        rig.right.io.host.resume(t);
        rig.right.io.update();
        rig.run(200 * MS);
    }
    rig.wait(1000 * MS, Rig::talking);
    let works = now_held(&rig).is_empty() && press_works(&mut rig, 1) && press_works(&mut rig, 21);
    Sleep {
        power_in_suspend,
        awake,
        woke,
        first_key_typed,
        works,
    }
}

/// The computer resets the bus, as at its own restart, while a left key is held.
pub fn host_reset(ready: &Rig) -> (bool, u64) {
    let mut rig = ready.clone();
    rig.key(rig.t, 4, true);
    rig.run(50 * MS);
    let t = rig.t;
    let io = &mut rig.right.io;
    io.host.bus_reset(&mut io.usb, t);
    io.update();
    rig.key(rig.t + 10 * MS, 4, false);
    rig.run(70 * MS);
    rig.wait(2000 * MS, |r| r.right.io.host.configured && r.talking());
    let time = rig.t - t;
    rig.run(50 * MS);
    (press_works(&mut rig, 1) && press_works(&mut rig, 21), time)
}

/// A computer that asks every 10 ms, or does not ask at all for a while.
pub fn slow_host(ready: &Rig, interval: u64, pause: u64) -> Verdict {
    let mut rig = ready.clone();
    rig.right.io.host.interval = interval;
    let begin = rig.t;
    rig.right.io.host.pause = (begin + 100 * MS, begin + 100 * MS + pause);
    let mut typed = vec![];
    for i in 0..30u64 {
        let position = [1, 21, 2, 22, 3, 23][i as usize % 6];
        let t = begin + (20 + 70 * i) * MS;
        typed.extend([(t, position, true), (t + 45 * MS, position, false)]);
    }
    typed.iter().for_each(|k| rig.key(k.0, k.1, k.2));
    rig.run(2400 * MS + pause);
    compare(&rig, &typed, 0)
}

const Q: usize = 16;
fn letter_m(rig: &Rig) -> usize {
    if rig.images.split() { 50 } else { 49 }
}
pub(super) const F12: u8 = 0x45;

pub(super) fn bind(rig: &mut Rig, position: usize, behavior: u64, usage: u8) -> Result<()> {
    let binding = [
        studio::number(1, behavior),
        studio::number(2, 0x7_0000 | u64::from(usage)),
    ];
    let request = [
        studio::number(1, 0),
        studio::number(2, position as u64),
        studio::message(3, &binding),
    ];
    let answer = studio::ask(rig, 5, studio::message(2, &request))?;
    ensure!(
        matches!(studio::find(&answer, &[2]), Some(studio::Value::Number(0))),
        "set: {:?}",
        studio::parse(&answer)
    );
    Ok(())
}

pub(super) fn save(rig: &mut Rig) -> Result<()> {
    let answer = studio::ask(rig, 5, studio::number(4, 1))?;
    ensure!(
        matches!(
            studio::find(&answer, &[4, 1]),
            Some(studio::Value::Number(1))
        ),
        "save: {:?}",
        studio::parse(&answer)
    );
    Ok(())
}

pub(super) fn is_open(rig: &mut Rig) -> Result<bool> {
    let answer = studio::ask(rig, 3, studio::number(2, 1))?;
    Ok(matches!(
        studio::find(&answer, &[2]),
        Some(studio::Value::Number(1))
    ))
}

/// M is held while the computer gives power: Studio is open without Fn, and that press types nothing.
pub fn held_at_start(images: &Arc<Images>) -> Result<bool> {
    let mut rig = Rig::new(images, 9);
    let m = letter_m(&rig);
    rig.key(0, m, true);
    rig.right.io.host.attach(true, 0);
    ensure!(rig.wait(1500 * MS, Rig::talking), "no start");
    rig.run(200 * MS);
    let t = rig.t;
    rig.right.io.host.port(true, t);
    rig.right.io.update();
    rig.run(50 * MS);
    let open = is_open(&mut rig)?;
    rig.key(rig.t, m, false);
    rig.run(50 * MS);
    Ok(open && received(&rig, 0).is_empty() && press_works(&mut rig, m))
}

/// Opens the serial port, holds Fn and M for 3 s and returns the number of the behavior of Q.
fn unlock(rig: &mut Rig) -> Result<u64> {
    let t = rig.t;
    rig.right.io.host.port(true, t);
    rig.right.io.update();
    rig.run(50 * MS);
    ensure!(!is_open(rig)?, "Studio was open before");
    let m = letter_m(rig);
    let f = function(rig);
    rig.key(rig.t, f, true);
    rig.key(rig.t + 20 * MS, m, true);
    rig.run(3100 * MS);
    rig.key(rig.t, m, false);
    rig.key(rig.t + 5 * MS, f, false);
    rig.run(50 * MS);
    ensure!(is_open(rig)?, "Studio stays locked");
    plain(rig, Q)
}

/// The number of the behavior of a plain key.
pub(super) fn plain(rig: &mut Rig, position: usize) -> Result<u64> {
    let map = studio::ask(rig, 5, studio::number(1, 1))?;
    let Some(studio::Value::Bytes(layer)) = studio::find(&map, &[1, 1]) else {
        anyhow::bail!("no layer")
    };
    let bindings: Vec<_> = studio::parse(&layer)?
        .into_iter()
        .filter(|f| f.0 == 3)
        .collect();
    ensure!(
        bindings.len() == rig.keys().len(),
        "{} bindings",
        bindings.len()
    );
    let studio::Value::Bytes(q) = &bindings[position].1 else {
        anyhow::bail!("binding")
    };
    match studio::find(q, &[1]) {
        Some(studio::Value::Number(behavior)) => Ok(behavior),
        _ => anyhow::bail!("behavior"),
    }
}

/// Q becomes F12 in Studio, save, power off and on. True if Q then types F12.
pub fn change_key(ready: &Rig) -> Result<bool> {
    let mut rig = ready.clone();
    let behavior = unlock(&mut rig)?;
    bind(&mut rig, Q, behavior, F12)?;
    save(&mut rig)?;
    rig.power_cycle();
    ensure!(
        rig.wait(3000 * MS, Rig::talking),
        "no start after the power cycle"
    );
    rig.run(100 * MS);
    let t = rig.t;
    rig.key(t, Q, true);
    rig.key(t + 30 * MS, Q, false);
    rig.run(100 * MS);
    Ok(received(&rig, t)
        .iter()
        .map(|c| (c.1, c.2))
        .eq([(F12, true), (F12, false)]))
}

pub struct Wear {
    pub saves: usize,
    pub cuts: usize,
    pub released: usize,
    pub overruns: u32,
    pub works: bool,
}

/// Saves again and again with a left key held until the settings need a fresh sector, so the flash erases.
pub fn erase(ready: &Rig, slow: bool) -> Result<Wear> {
    let mut rig = ready.clone();
    rig.right.io.flash.slow = slow;
    let behavior = unlock(&mut rig)?;
    rig.key(rig.t, 4, true);
    rig.run(50 * MS);
    let (begin, before) = (rig.t, rig.right.io.flash.erases.len());
    let mut saves = 0;
    while rig.right.io.flash.erases.len() == before {
        bind(&mut rig, Q, behavior, F12 - (saves % 2) as u8)?;
        save(&mut rig)?;
        saves += 1;
        ensure!(saves < 2000, "no erase after {saves} saves");
    }
    rig.run(600 * MS);
    let cuts = power_cuts(&rig, begin);
    let released = received(&rig, begin).iter().filter(|c| !c.2).count();
    rig.key(rig.t, 4, false);
    rig.run(100 * MS);
    let works = now_held(&rig).is_empty() && press_works(&mut rig, 1) && press_works(&mut rig, 21);
    Ok(Wear {
        saves,
        cuts,
        released,
        overruns: rig.right.io.uart.overruns,
        works,
    })
}

pub fn power_cuts(rig: &Rig, since: u64) -> usize {
    rig.log
        .iter()
        .filter(|l| l.0 > since && l.1 == Event::Power(false))
        .count()
}

/// A key is released while the computer sleeps (true) or does not ask for 200 ms. Still down at the computer afterwards?
pub fn released_unseen(ready: &Rig, sleeping: bool) -> bool {
    let mut rig = ready.clone();
    rig.key(rig.t, 21, true);
    rig.run(50 * MS);
    let t = rig.t;
    if sleeping {
        rig.right.io.host.suspend(t);
    } else {
        rig.right.io.host.pause = (t, t + 200 * MS);
    }
    rig.key(t + 100 * MS, 21, false);
    rig.run(600 * MS);
    !now_held(&rig).is_empty()
}

/// Fn and B for 3 s: the right half appears as the drive of the boot ROM.
pub fn right_update(ready: &Rig, position: usize) -> Option<u64> {
    let mut rig = ready.clone();
    let t = rig.t;
    rig.key(t, function(ready), true);
    rig.key(t + 20 * MS, position, true);
    rig.wait(6000 * MS, |r| {
        r.right
            .io
            .host
            .seen
            .iter()
            .any(|s| s.0 > t && is_boot_rom(&s.1))
    })
    .then(|| rig.t - t)
}

pub(super) fn is_boot_rom(seen: &Seen) -> bool {
    matches!(seen, Seen::Descriptor(0x100, d) if d.len() == 18 && d[8..12] == [0x8a, 0x2e, 3, 0])
}

/// BOOT held at power on, then the UF2 file is copied to the drive of the boot ROM block by block. Starts from empty flash.
pub fn left_update(images: &Arc<Images>, file: &[u8]) -> Result<f64> {
    let flash = crate::flash::Flash::new(vec![0xff; 2 << 20]);
    let mut chip = crate::chip::Chip::new(&images.rom, flash, 0, 3);
    chip.io.boot = true;
    chip.io.host.attach(true, 0);
    chip.run(1500 * MS);
    ensure!(
        chip.io.host.seen.iter().any(|s| is_boot_rom(&s.1)),
        "no drive of the boot ROM"
    );
    chip.io.boot = false;
    chip.io.host.open = true;
    for (i, block) in file.chunks(512).enumerate() {
        let sector = 0x1000 + i as u32;
        let mut command = b"USBC".to_vec();
        command.extend((i as u32).to_le_bytes());
        command.extend(512u32.to_le_bytes());
        command.extend([0, 0, 10, 0x2a, 0]);
        command.extend(sector.to_be_bytes());
        command.extend([0, 0, 1]);
        command.resize(31, 0);
        chip.io.host.write.push_back(command);
        chip.io
            .host
            .write
            .extend(block.chunks(64).map(<[u8]>::to_vec));
        let (seen, end) = (chip.io.host.seen.len(), chip.io.t + 5000 * MS);
        while !chip.io.host.seen[seen..]
            .iter()
            .any(|s| matches!(&s.1, Seen::Bulk(b) if b.starts_with(b"USBS") && b[12] == 0))
        {
            ensure!(
                chip.io.t < end,
                "block {i} was not accepted: {:?} pc {:x} busy {} erases {:?} write {} strange {:x?}",
                chip.io.host.seen.last(),
                chip.pc(),
                chip.io.flash.busy,
                chip.io.flash.erases,
                chip.io.host.write.len(),
                chip.io.strange
            );
            let t = chip.io.t;
            chip.run(t + MS / 5);
            if chip.resets.len() > 1 {
                break;
            }
        }
    }
    let end = chip.io.t + 1000 * MS;
    chip.run(end);
    ensure!(
        chip.resets.len() > 1,
        "the boot ROM did not restart the chip"
    );
    let image = if images.split() {
        &images.left
    } else {
        &images.right
    };
    let used = image
        .iter()
        .rposition(|b| *b != 0xff)
        .context("empty image")?
        + 1;
    ensure!(
        chip.io.flash.data[..used] == image[..used],
        "flash differs from the file"
    );
    ensure!(
        if images.split() {
            chip.io.uart.sent.len() > 10
        } else {
            chip.io.host.configured
        },
        "the new firmware does not send"
    );
    Ok(ms(chip.io.t))
}
