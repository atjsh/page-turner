//! Page Turner Pro SE: two keys, each press turns one page.
use super::{computer::*, each, left_update, ms};
use crate::{MS, files::Images, judge::received, rig::Rig, usb::Seen};
use anyhow::{Result, ensure};
use std::{fs, path::Path, sync::Arc};

const LEFT: usize = 0;
const RIGHT: usize = 1;
const SECOND: u64 = 1000 * MS;

/// One press of this length. True if the computer saw exactly one short press of that arrow.
fn turns(rig: &mut Rig, key: usize, hold: u64, bounce: u64) -> bool {
    let (t, arrow) = (rig.t, rig.keys()[key].usage[0]);
    rig.bouncing(t, key, true, bounce);
    rig.bouncing(t + hold, key, false, bounce);
    rig.run(hold + bounce + 60 * MS);
    let got = received(rig, t);
    got.iter()
        .map(|c| (c.1, c.2))
        .eq([(arrow, true), (arrow, false)])
        && got.iter().all(|c| c.0 < t + bounce + 30 * MS)
}

/// Keys go down and up at these times while the cable goes in. Runs until the computer knows the keyboard, or to the limit.
fn plugged(images: &Arc<Images>, seed: u64, keys: &[(u64, usize, bool)], limit: u64) -> Rig {
    let mut rig = Rig::new(images, seed);
    for (t, key, down) in keys {
        rig.key(*t * MS, *key, *down);
    }
    rig.right.io.host.attach(true, 0);
    rig.wait(limit, |r| r.right.io.host.configured);
    rig
}

fn studio_open(rig: &mut Rig) -> Result<bool> {
    let t = rig.t;
    rig.right.io.host.port(true, t);
    rig.right.io.update();
    rig.run(50 * MS);
    is_open(rig)
}

fn drive(rig: &Rig) -> bool {
    rig.right.io.host.seen.iter().any(|s| is_boot_rom(&s.1))
}

/// Hold a second, let go, hold again.
fn gesture(key: usize) -> [(u64, usize, bool); 4] {
    [
        (0, key, true),
        (1000, key, false),
        (1150, key, true),
        (1900, key, false),
    ]
}

/// The computer sleeps. The press that wakes it turns no page, the next one does.
fn wakes(ready: &Rig, key: usize) -> Option<u64> {
    let mut rig = ready.clone();
    let t = rig.t;
    rig.right.io.host.allow_wake = true;
    rig.right.io.host.suspend(t);
    rig.right.io.host.next = t;
    rig.right.io.update();
    rig.run(SECOND);
    let pressed = rig.t;
    rig.key(pressed, key, true);
    rig.key(pressed + 60 * MS, key, false);
    rig.run(SECOND);
    let woke = rig
        .right
        .io
        .host
        .seen
        .iter()
        .find(|s| s.0 > pressed && s.1 == Seen::Resumed { by_device: true })?
        .0
        - pressed;
    (received(&rig, pressed).is_empty() && turns(&mut rig, key, 60 * MS, 0)).then_some(woke)
}

pub fn run(rom: &Path, file: &Path, seeds: u64) -> Result<()> {
    let images = Arc::new(Images::page(rom, file)?);
    let start = each(4 * seeds, |seed| {
        let mut rig = plugged(&images, seed, &[], SECOND);
        let t = rig.t;
        rig.run(100 * MS);
        (t, turns(&mut rig, LEFT, 50 * MS, 0))
    });
    ensure!(start.iter().all(|s| s.1), "start");
    println!(
        "known to the computer {:.0} ms after the cable at most",
        ms(start.iter().map(|s| s.0).max().unwrap())
    );
    let ready = Rig::alone(&images, 1);
    for key in [LEFT, RIGHT] {
        for (hold, bounce) in [(20, 0), (60, 4), (1500, 4)] {
            let good = each(4 * seeds, |seed| {
                let mut rig = ready.clone();
                for _ in 0..=seed {
                    rig.random();
                }
                (0..5).all(|_| turns(&mut rig, key, hold * MS, bounce * MS))
            });
            ensure!(
                good.iter().all(|g| *g),
                "key {key} held for {hold} ms, bounce {bounce} ms"
            );
        }
    }
    println!("both keys: one page for each press of 20, 60 and 1500 ms, with 4 ms of bounce");
    for key in [LEFT, RIGHT] {
        let woke = wakes(&ready, key);
        ensure!(woke.is_some(), "wake with key {key}");
        println!(
            "key {key} wakes the computer in {:.1} ms",
            ms(woke.unwrap())
        );
    }
    let mut rig = ready.clone();
    ensure!(!studio_open(&mut rig)?, "Studio was open before");

    let mut rig = plugged(&images, 2, &gesture(LEFT), 4 * SECOND);
    rig.run(SECOND);
    ensure!(studio_open(&mut rig)?, "left gesture: Studio is locked");
    ensure!(received(&rig, 0).is_empty(), "left gesture types");
    let behavior = plain(&mut rig, LEFT)?;
    bind(&mut rig, LEFT, behavior, F12)?;
    save(&mut rig)?;
    rig.power_cycle();
    ensure!(
        rig.wait(SECOND, |r| r.right.io.host.configured),
        "no start after saving"
    );
    rig.run(100 * MS);
    let t = rig.t;
    rig.key(t, LEFT, true);
    rig.key(t + 50 * MS, LEFT, false);
    rig.run(150 * MS);
    ensure!(
        received(&rig, t)
            .iter()
            .map(|c| (c.1, c.2))
            .eq([(F12, true), (F12, false)]),
        "saved key lost"
    );
    println!(
        "left key at the cable: Studio opens, nothing typed, a changed key is there after a restart"
    );

    let mut rig = plugged(&images, 3, &gesture(RIGHT), 10 * MS);
    ensure!(rig.wait(4 * SECOND, drive), "right gesture: no drive");
    println!(
        "right key at the cable: drive of the boot ROM after {:.1} s",
        ms(rig.t) / 1000.
    );

    // Only held, or both keys: an ordinary start that types nothing.
    for keys in [
        vec![(0, LEFT, true), (5000, LEFT, false)],
        vec![(0, RIGHT, true), (5000, RIGHT, false)],
        vec![
            (0, LEFT, true),
            (0, RIGHT, true),
            (5000, LEFT, false),
            (5000, RIGHT, false),
        ],
    ] {
        let mut rig = plugged(&images, 4, &keys, 4 * SECOND);
        rig.run(5200 * MS - rig.t.min(5200 * MS));
        ensure!(
            rig.right.io.host.configured && !drive(&rig) && !studio_open(&mut rig)?,
            "held keys {keys:?}"
        );
        ensure!(
            received(&rig, 0).is_empty() && turns(&mut rig, RIGHT, 50 * MS, 0),
            "after held keys {keys:?}"
        );
    }
    println!("a key only held at the cable: ordinary start");
    println!(
        "BOOT, empty flash, UF2 copied: runs after {:.0} ms",
        left_update(&images, &fs::read(file)?)?
    );
    Ok(())
}
