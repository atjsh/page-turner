//! The few ZMK Studio messages that change a key, as an application sends them through the serial port.
use crate::{MS, rig::Rig, usb::Seen};
use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub enum Value {
    Number(u64),
    Bytes(Vec<u8>),
}

fn varint(mut v: u64, out: &mut Vec<u8>) {
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}

pub fn number(field: u64, v: u64) -> Vec<u8> {
    let mut out = vec![];
    varint(field << 3, &mut out);
    varint(v, &mut out);
    out
}

pub fn message(field: u64, parts: &[Vec<u8>]) -> Vec<u8> {
    let (mut out, body) = (vec![], parts.concat());
    varint(field << 3 | 2, &mut out);
    varint(body.len() as u64, &mut out);
    out.extend(body);
    out
}

pub fn parse(bytes: &[u8]) -> Result<Vec<(u64, Value)>> {
    let mut rest = bytes.iter();
    let take = |rest: &mut std::slice::Iter<u8>| -> Result<u64> {
        let (mut v, mut shift) = (0, 0);
        loop {
            let b = *rest.next().context("short message")?;
            v |= u64::from(b & 127) << shift;
            shift += 7;
            if b < 128 {
                return Ok(v);
            }
        }
    };
    let mut fields = vec![];
    while !rest.as_slice().is_empty() {
        let tag = take(&mut rest)?;
        let value = take(&mut rest)?;
        fields.push((
            tag >> 3,
            if tag & 7 == 2 {
                let bytes = rest
                    .as_slice()
                    .get(..value as usize)
                    .context("short field")?
                    .to_vec();
                rest = rest.as_slice()[value as usize..].iter();
                Value::Bytes(bytes)
            } else {
                Value::Number(value)
            },
        ));
    }
    Ok(fields)
}

/// The field at the end of a path of messages.
pub fn find(bytes: &[u8], path: &[u64]) -> Option<Value> {
    let (first, rest) = path.split_first()?;
    let value = parse(bytes).ok()?.into_iter().find(|f| f.0 == *first)?.1;
    match value {
        Value::Bytes(b) if !rest.is_empty() => find(&b, rest),
        value => rest.is_empty().then_some(value),
    }
}

/// Frames that came through the serial port since a time.
fn answers(rig: &Rig, since: u64) -> Vec<Vec<u8>> {
    let (mut frames, mut frame, mut escaped) = (vec![], None::<Vec<u8>>, false);
    let bytes = rig
        .right
        .io
        .host
        .seen
        .iter()
        .filter(|s| s.0 >= since)
        .filter_map(|(_, s)| match s {
            Seen::Cdc(bytes) => Some(bytes),
            _ => None,
        });
    for &b in bytes.flatten() {
        match (b, &mut frame) {
            (_, Some(f)) if escaped => {
                f.push(b);
                escaped = false;
            }
            (0xab, _) => frame = Some(vec![]),
            (0xac, _) => escaped = true,
            (0xad, _) => frames.extend(frame.take()),
            (_, Some(f)) => f.push(b),
            _ => {}
        }
    }
    frames
}

/// Sends a request of a subsystem and returns the answer of that subsystem, or the error of the protocol.
pub fn ask(rig: &mut Rig, subsystem: u64, request: Vec<u8>) -> Result<Vec<u8>> {
    let since = rig.t;
    let body = [number(1, since / MS), message(subsystem, &[request])].concat();
    let mut frame = vec![0xab];
    for b in body {
        if (0xab..=0xad).contains(&b) {
            frame.push(0xac);
        }
        frame.push(b);
    }
    frame.push(0xad);
    rig.right
        .io
        .host
        .write
        .extend(frame.chunks(64).map(<[u8]>::to_vec));
    let mut found = None;
    rig.wait(3000 * MS, |rig| {
        if rig.t / MS % 2 == 0 {
            return false;
        }
        found = answers(rig, since)
            .iter()
            .find_map(|a| match find(a, &[1]) {
                Some(Value::Bytes(b)) => Some(b),
                _ => None,
            });
        found.is_some()
    });
    let answer = found.context("no answer from Studio")?;
    match find(&answer, &[subsystem]) {
        Some(Value::Bytes(b)) => Ok(b),
        _ => anyhow::bail!("Studio refused: {:?}", parse(&answer)?),
    }
}
