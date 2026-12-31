// Check a complete saved-bond run. Run radio judge <results> --split 1 or --solid 1.
use crate::parse::{HOST_HID, RadioUse, heard, hid_bytes, scan, three};
use anyhow::{Context, Result, ensure};
use std::path::Path;

pub struct Recording {
    pub lanes: [Vec<RadioUse>; 3],
    pub reports: Vec<(f64, u16)>,
    pub host_ms: f64,
    pub halves_ms: f64,
    pub sleep_ms: f64,
}

/// The 59 keys of Solid Keyboard Air that send something without Fn, in the order of their positions.
const SOLID: [u16; 59] = [
    0x29, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2d, 0x2e, 0x31,
    0x4c, // Esc to Del
    0x2b, 0x14, 0x1a, 0x08, 0x15, 0x17, 0x1c, 0x18, 0x0c, 0x12, 0x13, 0x2f, 0x30,
    0x2a, // Tab to Backspace
    0x100, 0x04, 0x16, 0x07, 0x09, 0x0a, 0x0b, 0x0d, 0x0e, 0x0f, 0x33, 0x34,
    0x28, // Ctrl to Enter
    0x200, 0x1d, 0x1b, 0x06, 0x19, 0x05, 0x11, 0x10, 0x36, 0x37, 0x38,
    0x2000, // Shift to Shift
    0x400, 0x800, 0x2c, 0x8000, 0x4000, // Alt, GUI, Space, GUI, Alt
];

fn expected(forget: bool, solid: bool) -> Vec<u16> {
    fn taps(hid: &mut Vec<u16>, keys: &[u16]) {
        for &k in keys {
            hid.extend([k, 0]);
        }
    }
    let mut hid = Vec::new();
    // Modifiers occupy the high byte. The waking A and H do not reach the host.
    if solid {
        if forget {
            taps(&mut hid, &[0x0d, 0x0e, 0x0f]);
        } else {
            taps(&mut hid, &SOLID);
            // Shift + 7, then F1, N and B with Fn held.
            hid.extend([0x200, 0x224, 0x200, 0]);
            taps(&mut hid, &[0x3a, 0x11, 0x05]);
        }
        return hid;
    }
    if forget {
        // Left Shift alone, then 1 with no Fn held on the right.
        hid.extend([0x200, 0, 0x1e, 0]);
    } else {
        taps(
            &mut hid,
            &[
                0x14, 0x1a, 8, 0x15, 0x17, 0x2c, 0x18, 0x0c, 0x12, 0x13, 0x2f,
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
    scan(host, HOST_HID)?
        .into_iter()
        .map(|(ms, payload)| {
            let bytes = hid_bytes(&payload)?;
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

/// For Solid Keyboard Air, halves_ms is host_ms and sleep_ms is when the computer loses the keyboard.
pub fn read(dir: &Path, solid: bool) -> Result<Recording> {
    let ([r, l, h], lanes) = three(dir, solid)?;
    let [central, peripheral, computer] = lanes.each_ref().map(|lane| heard(lane));
    ensure!(
        (solid
            || central
                .intersection(&peripheral)
                .any(|a| !computer.contains(a)))
            && central
                .intersection(&computer)
                .any(|a| !peripheral.contains(a)),
        "missing distinct PHY links"
    );
    let host_ms = ready(&h, r"@(\S+).*HOST keyboard subscribed err 0")?;
    let halves_ms = if solid {
        host_ms
    } else {
        ready(&r, r"@(\S+).*SPLIT positions subscribed err 0")?
    };
    // With packet loss the first attempts to connect may fail.
    let sleep_ms = if solid {
        // A forgetting keyboard stays on. Its link to the new computer lasts to the end.
        scan(&h, r"@(\S+).*\(reason ")?
            .last()
            .map_or(f64::INFINITY, |x| x.0)
    } else {
        scan(&r, r"@(\S+).*split_central_disconnected: Disconnected")?
            .last()
            .context("left half did not disconnect")?
            .0
    };
    let reports = hid(&h)?;
    let name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .context("run name")?;
    let forget = name.contains("-forget.");
    let wake = name.contains("-wake.");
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
    for log in if solid { vec![&r] } else { vec![&r, &l] } {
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

fn judge_one(dir: &Path, forget: bool, solid: bool) -> Result<()> {
    let rec = read(dir, solid)?;
    let want = expected(forget, solid);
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
    if solid {
        // pair and wake end with a keyboard that switches off, forget with one that stays.
        ensure!(
            rec.sleep_ms.is_finite() != forget && got[got.len() - 1].0 < rec.sleep_ms,
            "keyboard {} the computer",
            if forget { "lost" } else { "did not leave" }
        );
        let host = three(dir, solid)?.0;
        let params = scan(&host[2], r"@(\S+).*?HOST params (.+)")?;
        let params = params.last().context("no radio setting")?.1.clone();
        ensure!(
            params.starts_with("12 latency 30 "),
            "radio setting at the end: {params}"
        );
        println!(
            "{} | {} HID states | subscribed {:.3} ms | setting {params} | switched off {:.3} ms | radio events keyboard/host {} {}",
            dir.file_name().unwrap().to_string_lossy(),
            got.len(),
            rec.host_ms,
            rec.sleep_ms,
            crate::parse::group_events(&rec.lanes[0]).len(),
            crate::parse::group_events(&rec.lanes[2]).len(),
        );
        return Ok(());
    }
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

pub fn judge(root: &Path, seed: u32, solid: bool) -> Result<bool> {
    let mut failed = false;
    let product = if solid { "solid" } else { "split" };
    for stage in ["pair", "wake", "forget"] {
        let dir = root.join(format!("{product}-{stage}.{seed}"));
        if let Err(e) = judge_one(&dir, stage == "forget", solid) {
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
        assert_eq!(expected(false, false).len(), 54);
        assert_eq!(expected(true, false).len(), 26);
        assert_eq!(expected(false, true).len(), 128);
        assert_eq!(expected(true, true).len(), 6);
        let prefix = "@00:00:00.123456 host: HOST HID ";
        assert_eq!(
            hid(&format!("{prefix}02 00 24 00 00 00 00 00")).unwrap()[0].1,
            0x224
        );
        assert!(hid(&format!("{prefix}02 00")).is_err());
        assert!(hid(&format!("{prefix}GG")).is_err());
        assert!(hid(&format!("{prefix}02 00 24 04 00 00 00 00")).is_err());
    }
}
