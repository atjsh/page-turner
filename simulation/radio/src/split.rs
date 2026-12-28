// Check a complete saved-bond run. Run radio judge <results> --split 1.
use crate::parse::{ADVERTISING, Device, RadioUse, scan};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;
use std::path::Path;

pub struct Recording {
    pub lanes: [Vec<RadioUse>; 3],
    pub reports: Vec<(f64, u16)>,
    pub host_ms: f64,
    pub halves_ms: f64,
    pub sleep_ms: f64,
}

fn expected(forget: bool) -> Vec<u16> {
    fn taps(hid: &mut Vec<u16>, keys: &[u16]) {
        for &k in keys {
            hid.extend([k, 0]);
        }
    }
    let mut hid = Vec::new();
    // Modifiers occupy the high byte. The waking A and H do not reach the host.
    if forget {
        // Left Shift alone, then 1 with no Fn held on the right.
        hid.extend([0x200, 0, 0x1e, 0]);
    } else {
        taps(
            &mut hid,
            &[
                0x14, 0x1a, 8, 0x15, 0x17, 0x1c, 0x2c, 0x18, 0x0c, 0x12, 0x13, 0x2f,
            ],
        );
        // Left Shift + right 7. Right Fn + left 1 sends F1.
        hid.extend([0x200, 0x224, 0x200, 0, 0x3a, 0]);
    }
    taps(&mut hid, &[4, 0x16, 7, 9, 0x0a, 0x1d, 0x1b, 6, 0x19, 5]);
    taps(&mut hid, if forget { &[0x0d] } else { &[0x0d, 0x0e, 0x0f] });
    hid
}

fn hid(host: &str) -> Result<Vec<(f64, u16)>> {
    ensure!(
        !host.contains("HOST unexpected HID"),
        "malformed HID report"
    );
    scan(host, r"@(\S+).*?HOST HID (.+)")?
        .into_iter()
        .map(|(ms, payload)| {
            let bytes = payload
                .split_whitespace()
                .map(|x| u8::from_str_radix(x, 16))
                .collect::<Result<Vec<_>, _>>()?;
            ensure!(
                bytes.len() == 8 && bytes[1] == 0 && bytes[3..] == [0; 5],
                "unexpected HID payload {payload}"
            );
            Ok((ms, u16::from_be_bytes([bytes[0], bytes[2]])))
        })
        .collect()
}

fn ready(log: &str, pattern: &str) -> Result<f64> {
    Ok(scan(log, pattern)?
        .first()
        .with_context(|| format!("missing {pattern}"))?
        .0)
}

pub fn read(dir: &Path) -> Result<Recording> {
    let [right, left, host] = Device::SPLIT;
    let r = right.log(dir)?;
    let l = left.log(dir)?;
    let h = host.log(dir)?;
    let lanes = [right.uses(dir)?, left.uses(dir)?, host.uses(dir)?];
    let received = lanes.each_ref().map(|v| {
        v.iter()
            .filter(|p| p.heard && p.address != ADVERTISING)
            .map(|p| p.address.as_str())
            .collect::<BTreeSet<_>>()
    });
    let [central, peripheral, computer] = received;
    ensure!(
        central
            .intersection(&peripheral)
            .any(|a| !computer.contains(a))
            && central
                .intersection(&computer)
                .any(|a| !peripheral.contains(a)),
        "missing distinct PHY links"
    );
    let host_ms = ready(&h, r"@(\S+).*HOST keyboard subscribed err 0")?;
    let halves_ms = ready(&r, r"@(\S+).*SPLIT positions subscribed err 0")?;
    // With packet loss the first attempts to connect may fail.
    let sleep_ms = scan(&r, r"@(\S+).*split_central_disconnected: Disconnected")?
        .last()
        .context("left half did not disconnect")?
        .0;
    let reports = hid(&h)?;
    let name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .context("run name")?;
    let forget = name.starts_with("split-forget.");
    let wake = name.starts_with("split-wake.");
    let paired = scan(&h, r"@(\S+).*Pairing complete")?;
    ensure!(
        paired.len() == usize::from(!wake),
        "unexpected host pairing count {}",
        paired.len()
    );
    if wake {
        ensure!(
            !r.contains("Pairing complete") && !l.contains("Pairing complete"),
            "paired again at wake"
        );
    }
    if forget {
        let cleared = ready(&r, r"@(\S+).*zmk_ble_clear_bonds\(\)")?;
        ensure!(cleared < paired[0].0, "new host paired before clearing");
    }
    // Each half first reads its cells under load for 50 ms, see cells.c.
    for log in [&r, &l] {
        ensure!(
            ready(log, r"@(\S+).*ev .* state 1")? < 200.,
            "missing wake press"
        );
    }
    ensure!(halves_ms < sleep_ms, "no time for left reports");
    Ok(Recording {
        lanes,
        reports,
        host_ms,
        halves_ms,
        sleep_ms,
    })
}

fn judge_one(dir: &Path, forget: bool) -> Result<()> {
    let rec = read(dir)?;
    let want = expected(forget);
    let got = &rec.reports;
    for (&(ms, key), &expected) in got.iter().zip(&want) {
        ensure!(
            key == expected,
            "at {ms:.3} ms got {key:04x}, expected {expected:04x}"
        );
    }
    ensure!(
        got.len() == want.len(),
        "{} of {} states",
        got.len(),
        want.len()
    );
    ensure!(
        got[0].0 >= rec.host_ms.max(rec.halves_ms),
        "report before subscription"
    );
    let alone = got.len() - if forget { 2 } else { 6 };
    ensure!(
        got[alone - 1].0 < rec.sleep_ms && rec.sleep_ms < got[alone].0,
        "right-only presses out of sequence"
    );
    println!(
        "{} | {} HID states | subscribed host {:.3} ms, halves {:.3} ms | left disconnected {:.3} ms | radio events R/L/host {:?}",
        dir.file_name().unwrap().to_string_lossy(),
        got.len(),
        rec.host_ms,
        rec.halves_ms,
        rec.sleep_ms,
        rec.lanes
            .each_ref()
            .map(|v| crate::parse::group_events(v).len())
    );
    Ok(())
}

pub fn judge(root: &Path, seed: u32) -> Result<bool> {
    let mut failed = false;
    for stage in ["pair", "wake", "forget"] {
        let dir = root.join(format!("split-{stage}.{seed}"));
        if let Err(e) = judge_one(&dir, stage == "forget") {
            eprintln!("{}: {e:#}", dir.display());
            failed = true;
        }
    }
    Ok(failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chords_and_releases() {
        assert_eq!(expected(false).len(), 56);
        assert_eq!(expected(true).len(), 26);
        let prefix = "@00:00:00.123456 host: HOST HID ";
        assert_eq!(
            hid(&format!("{prefix}02 00 24 00 00 00 00 00")).unwrap()[0].1,
            0x224
        );
        assert!(hid(&format!("{prefix}02 00 24 04 00 00 00 00")).is_err());
    }
}
