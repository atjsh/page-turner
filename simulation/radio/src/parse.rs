//! BabbleSim CSV and device logs. Run radio air <run> again 8000.
use std::{collections::BTreeSet, fs, io::Read, num::ParseIntError, path::Path};

use anyhow::{Context, Result, ensure};
use chrono::{NaiveTime, Timelike};
use clap::ValueEnum;
use regex::Regex;
use serde::Deserialize;

pub const ADVERTISING: &str = "0x8E89BED6";
pub const HOST_HID: &str = r"@(\S+).*?HOST HID (.+)";
pub const KEY_LEFT: u32 = 80;
pub const KEY_RIGHT: u32 = 79;

#[derive(Clone)]
pub struct RadioUse {
    pub start: f64,
    pub end: f64,
    pub address: String,
    pub receive: bool,
    pub heard: bool,
}

#[derive(Clone)]
pub struct RadioEvent {
    pub start: f64,
    pub end: f64,
    pub on: f64,
    pub heard: bool,
    pub address: String,
}

pub struct RunData {
    pub uses: Vec<RadioUse>,
    pub events: Vec<RadioEvent>,
    pub host_disconnects: Vec<(f64, String)>,
    pub keyboard_disconnects: Vec<(f64, String)>,
    pub subscribed_ms: Option<f64>,
    pub param_updates: Vec<(f64, String)>,
    pub requests: Vec<(f64, String)>,
    pub host_changes: usize,
    pub presses: Vec<(f64, u32)>,
    pub reports: Vec<(f64, u32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FaultKind {
    Lost,
    Late,
}

#[derive(Deserialize)]
struct Row {
    start_time: f64,
    abort_time: f64,
    phy_address: String,
    end_time: Option<f64>,
    status: Option<u32>,
    scan_duration: Option<f64>,
    payload_end: Option<f64>,
}

fn read_radio<R: Read>(input: R, receive: bool) -> Result<Vec<RadioUse>> {
    let mut rdr = csv::ReaderBuilder::new().from_reader(input);
    ensure!(!rdr.headers()?.is_empty(), "empty CSV");
    let mut out = Vec::new();
    for row in rdr.deserialize::<Row>() {
        let r = row?;
        // status 4: nothing found; status 1: valid CRC packet
        let (end, heard) = match (receive, r.status) {
            (false, _) => (r.end_time.context("end_time")?, false),
            (true, Some(4)) => (
                r.start_time + r.scan_duration.context("scan_duration")?,
                false,
            ),
            (true, Some(s)) => (r.payload_end.context("payload_end")?, s == 1),
            (true, None) => anyhow::bail!("status"),
        };
        let (start, end, address) = (r.start_time, end.min(r.abort_time), r.phy_address);
        ensure!(start.is_finite() && end.is_finite(), "bad time");
        out.push(RadioUse {
            start,
            end,
            address,
            receive,
            heard,
        });
    }
    Ok(out)
}

pub fn heard(uses: &[RadioUse]) -> BTreeSet<&str> {
    uses.iter()
        .filter(|u| u.heard && u.address != ADVERTISING)
        .map(|u| u.address.as_str())
        .collect()
}

pub fn event_chunks(uses: &[RadioUse]) -> impl Iterator<Item = &[RadioUse]> {
    uses.chunk_by(|a, b| b.start - a.end < 1000.0 && a.address == b.address)
}

pub fn group_events(uses: &[RadioUse]) -> Vec<RadioEvent> {
    event_chunks(uses)
        .map(|c| RadioEvent {
            start: c[0].start,
            end: c.last().unwrap().end,
            on: c[1..]
                .iter()
                .fold(c[0].end - c[0].start, |on, u| on + u.end - u.start),
            heard: c.iter().any(|u| u.heard),
            address: c[0].address.clone(),
        })
        .collect()
}

// The pause test accepts chords. Leave report validation to each caller.
pub fn hid_bytes(payload: &str) -> Result<Vec<u8>, ParseIntError> {
    payload
        .split_whitespace()
        .map(|x| u8::from_str_radix(x, 16))
        .collect()
}

// The first capture is the timestamp, the optional second the payload.
pub fn scan(log: &str, pat: &str) -> Result<Vec<(f64, String)>> {
    let re = Regex::new(pat)?;
    let mut out = Vec::new();
    for line in log.lines() {
        if let Some(c) = re.captures(line) {
            let t = NaiveTime::parse_from_str(&c[1], "%H:%M:%S%.f")?;
            let ms =
                f64::from(t.num_seconds_from_midnight()) * 1e3 + f64::from(t.nanosecond()) * 1e-6;
            out.push((ms, c.get(2).map_or("", |m| m.as_str().trim()).to_owned()));
        }
    }
    Ok(out)
}

/// The two-device runs retain the original host log2 despite its PHY index of 1.
#[derive(Clone, Copy)]
pub struct Device {
    phy: u8,
    log: u8,
}
impl Device {
    pub const PAGE: [Self; 2] = [Self { phy: 0, log: 0 }, Self { phy: 1, log: 2 }];
    pub const SPLIT: [Self; 3] = [
        Self { phy: 0, log: 0 },
        Self { phy: 1, log: 1 },
        Self { phy: 2, log: 2 },
    ];
    pub fn log(self, dir: &Path) -> Result<String> {
        let path = dir.join(format!("log{}", self.log));
        fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))
    }
    pub fn uses(self, dir: &Path) -> Result<Vec<RadioUse>> {
        let file = |kind: &str| dir.join(format!("d_2G4_{:02}.{kind}.csv", self.phy));
        let mut uses = Vec::new();
        for (kind, rx) in [("Rx", true), ("Tx", false)] {
            let path = file(kind);
            let input =
                fs::File::open(&path).with_context(|| format!("read {}", path.display()))?;
            let rows = read_radio(input, rx)?;
            ensure!(!rows.is_empty(), "empty {}", path.display());
            uses.extend(rows);
        }
        uses.sort_by(|a, b| a.start.total_cmp(&b.start));
        Ok(uses)
    }
}
/// Logs and radio use of the right half, the left half and the host. Solid Keyboard Air is one keyboard with the log
/// and the radio of the first of two devices, so its left half is empty.
pub fn three(dir: &Path, solid: bool) -> Result<([String; 3], [Vec<RadioUse>; 3])> {
    let [right, left, host] = Device::SPLIT;
    let [keyboard, computer] = Device::PAGE;
    let (right, left, host) = if solid {
        (keyboard, None, computer)
    } else {
        (right, Some(left), host)
    };
    Ok((
        [
            right.log(dir)?,
            left.map_or(Ok(String::new()), |d| d.log(dir))?,
            host.log(dir)?,
        ],
        [
            right.uses(dir)?,
            left.map_or(Ok(Vec::new()), |d| d.uses(dir))?,
            host.uses(dir)?,
        ],
    ))
}

pub fn load_run(dir: &Path) -> Result<RunData> {
    let [keyboard, computer] = Device::PAGE;
    let host = computer.log(dir)?;
    let kbd = keyboard.log(dir)?;
    let uses = keyboard.uses(dir)?;
    let events = group_events(&uses);

    let mut reports = Vec::new();
    for (t, s) in scan(&host, r"@(\S+).*?PAGE_TEST key (\S+)")? {
        reports.push((t, s.parse()?));
    }
    let mut presses = Vec::new();
    for (t, k) in scan(&kbd, r"@(\S+).*?pressed: position .*keycode\s+(\S+)")? {
        let left = k.eq_ignore_ascii_case("0x70050");
        presses.push((t, if left { KEY_LEFT } else { KEY_RIGHT }));
    }
    Ok(RunData {
        uses,
        events,
        presses,
        reports,
        host_disconnects: scan(&host, r"@(\S+).*?\(reason ([^)]+)\)")?,
        keyboard_disconnects: scan(&kbd, r"@(\S+).*?\(reason ([^)]+)\)")?,
        subscribed_ms: scan(&host, r"@(\S+).*?\[CONSUMER SUBSCRIBED\]")?
            .first()
            .map(|x| x.0),
        param_updates: scan(&host, r"@(\S+).*?HOST params (.+)")?,
        requests: scan(&host, r"@(\S+).*?HOST request (.+)")?,
        host_changes: scan(&host, r"@(\S+).*?HOST (?:update|channels) ")?.len(),
    })
}

/// Per-key minimum-cost alignment so missing or extra reports never shift later pairs.
pub fn match_taps(
    presses: &[(f64, u32)],
    reports: &[(f64, u32)],
) -> (Vec<Option<usize>>, Vec<usize>) {
    const CAP: f64 = 1500.0;
    const DRIFT: f64 = 5.0; // ms, each log uses its own device clock
    let (mut matched, mut extra) = (vec![None; presses.len()], Vec::new());
    for key in [KEY_LEFT, KEY_RIGHT] {
        let ps: Vec<_> = (0..presses.len())
            .filter(|&i| presses[i].1 == key)
            .collect();
        let rs: Vec<_> = (0..reports.len())
            .filter(|&j| reports[j].1 == key)
            .collect();
        let (mut m, mut n) = (ps.len(), rs.len());
        let mut dp = vec![vec![(0.0, 0u8); n + 1]; m + 1];
        for i in 0..=m {
            for j in 0..=n {
                let mut b = if i > 0 {
                    (dp[i - 1][j].0 + CAP, 1)
                } else {
                    (0.0, 0)
                };
                if j > 0 && (i == 0 || dp[i][j - 1].0 + CAP < b.0) {
                    b = (dp[i][j - 1].0 + CAP, 2);
                }
                if i > 0 && j > 0 {
                    let d = reports[rs[j - 1]].0 - presses[ps[i - 1]].0;
                    if (-DRIFT..=CAP).contains(&d) && dp[i - 1][j - 1].0 + d.abs() < b.0 {
                        b = (dp[i - 1][j - 1].0 + d.abs(), 0);
                    }
                }
                dp[i][j] = b;
            }
        }
        while m > 0 || n > 0 {
            match dp[m][n].1 {
                0 => {
                    matched[ps[m - 1]] = Some(rs[n - 1]);
                    m -= 1;
                    n -= 1;
                }
                1 => m -= 1,
                _ => {
                    extra.push(rs[n - 1]);
                    n -= 1;
                }
            }
        }
    }
    extra.sort_unstable();
    (matched, extra)
}

pub fn interval_changes(updates: &[(f64, String)]) -> Vec<(f64, u32, u32)> {
    let mut out = Vec::<(f64, u32, u32)>::new();
    for (ms, raw) in updates {
        let mut p = raw.split_whitespace();
        let (Ok(iv), Ok(lat)) = (
            p.next().unwrap_or("").parse(),
            p.nth(1).unwrap_or("").parse(),
        ) else {
            continue;
        };
        if out.last().is_none_or(|x| x.1 != iv || x.2 != lat) {
            out.push((*ms, iv, lat));
        }
    }
    if out.len() <= 1 { Vec::new() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_extra_do_not_shift() {
        let p = [(1000.0, KEY_LEFT), (1100.0, KEY_RIGHT), (1200.0, KEY_LEFT)];
        let r = [(1125.0, KEY_RIGHT), (1150.0, KEY_RIGHT), (1225.0, KEY_LEFT)];
        assert_eq!(match_taps(&p, &r), (vec![None, Some(0), Some(2)], vec![1]));
    }

    #[test]
    fn clock_drift_is_not_a_lost_tap() {
        let p = [(1000.0, KEY_LEFT)];
        let r = [(999.5, KEY_LEFT)];
        assert_eq!(match_taps(&p, &r), (vec![Some(0)], vec![]));
    }

    #[test]
    fn malformed_csv_errors() {
        assert!(read_radio(&b""[..], true).is_err());
        assert!(read_radio(&b"start_time,end_time\n1,2\n"[..], false).is_err());
        let bad = b"start_time,abort_time,phy_address,end_time\nx,10,0x1,5\n";
        assert!(read_radio(&bad[..], false).is_err());
    }
}
