use anyhow::{Context, Result, bail, ensure};
use ihex::{Reader, Record};
use std::collections::{BTreeMap, BTreeSet};
use std::{fs, ops::Range, path::Path};

const APP: Range<u32> = 0x26000..0xec000;
const UF2_FAMILY: u32 = 0xada5_2840;
type Mem = BTreeMap<u32, u8>;

pub fn check_folder(root: &Path) -> Result<()> {
    let hex = |n| {
        let p = root.join(n);
        (|| load_hex(&fs::read_to_string(&p)?))().with_context(|| p.display().to_string())
    };
    let p = root.join("zmk.uf2");
    let uf2 = (|| load_uf2(&fs::read(&p)?))().with_context(|| p.display().to_string())?;
    let out = verify(&hex("bootloader.hex")?, &hex("zmk.hex")?, &uf2)?;
    print!("{out}");
    Ok(())
}

fn load_hex(text: &str) -> Result<Mem> {
    let (mut mem, mut upper) = (Mem::new(), 0u32);
    for rec in Reader::new(text) {
        match rec? {
            Record::Data { offset, value } => {
                let base = upper.checked_add(offset.into()).context("HEX overflow")?;
                for (i, b) in value.into_iter().enumerate() {
                    let a = base.checked_add(i as u32).context("HEX overflow")?;
                    ensure!(mem.insert(a, b).is_none(), "duplicate HEX at {a:#x}");
                }
            }
            Record::ExtendedSegmentAddress(s) => upper = u32::from(s) << 4,
            Record::ExtendedLinearAddress(l) => upper = u32::from(l) << 16,
            Record::StartSegmentAddress { .. } | Record::StartLinearAddress(_) => {}
            Record::EndOfFile => return Ok(mem),
        }
    }
    bail!("missing HEX end record")
}

fn load_uf2(bytes: &[u8]) -> Result<Mem> {
    let len = bytes.len();
    ensure!(len > 0 && len.is_multiple_of(512), "bad UF2 size {len}");
    let count = u32::try_from(len / 512).context("UF2 count overflow")?;
    let mut map = Mem::new();
    for (i, blk) in bytes.chunks_exact(512).enumerate() {
        let w = |o| u32::from_le_bytes(blk[o..o + 4].try_into().unwrap());
        let [m0, m1, fl, addr, sz, idx, tot, fam] = std::array::from_fn(|k| w(k * 4));
        let (end_m, end) = (w(508), addr.checked_add(sz).context("UF2 overflow")?);
        let ok = (m0, m1, end_m) == (0x0a32_4655, 0x9e5d_5157, 0x0ab1_6f30)
            && (fl & 0x2001, fam, idx, tot) == (0x2000, UF2_FAMILY, i as u32, count)
            && (1..=476).contains(&sz)
            && addr >= APP.start
            && end <= APP.end;
        ensure!(ok, "blk {i}: fam={fam:#x} end={end_m:#x} {addr:#x}+{sz}");
        for (j, &b) in blk[32..32 + sz as usize].iter().enumerate() {
            let a = addr + j as u32;
            ensure!(map.insert(a, b).is_none(), "blk {i}: overlap at {a:#x}");
        }
    }
    Ok(map)
}

fn verify(boot: &Mem, app: &Mem, uf2: &Mem) -> Result<String> {
    let min = *app.keys().next().context("empty zmk.hex")?;
    let max = *app.keys().next_back().unwrap();
    ensure!(min == APP.start && max < APP.end, "app {min:#x}..={max:#x}");
    ensure!(
        boot.contains_key(&0) && boot.contains_key(&0xf4000),
        "boot 0x0/0xf4000"
    );
    let mut pages = BTreeSet::new();
    for &a in boot.keys() {
        let ok = matches!(a, 0..0x26000 | 0xf4000..0x10_0000 | 0x1000_1000..0x1000_2000);
        ensure!(!app.contains_key(&a) && ok, "bad boot addr {a:#x}");
        if a >= APP.start {
            pages.insert(format!("'{:#x}'", a >> 12));
        }
    }
    for (&a, &b) in app {
        ensure!(uf2.get(&a) == Some(&b), "UF2 differs from HEX at {a:#x}");
    }
    for (&a, &b) in uf2 {
        ensure!(
            app.contains_key(&a) || matches!(b, 0 | 0xff),
            "UF2 {b:#04x}@{a:#x}"
        );
    }
    let (n, ps) = (app.len(), Vec::from_iter(pages).join(", "));
    Ok(format!(
        "Application {min:#x} to {max:#x}, {n} bytes\nBootloader pages [{ps}]\nUF2 matches HEX. Storage is clear.\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_image(segments: &[(u32, &[u8])]) -> String {
        let mut recs = Vec::new();
        for &(addr, data) in segments {
            recs.push(Record::ExtendedLinearAddress((addr >> 16) as u16));
            recs.push(Record::Data {
                offset: addr as u16,
                value: data.to_vec(),
            });
        }
        recs.push(Record::EndOfFile);
        ihex::create_object_file_representation(&recs).unwrap()
    }

    fn uf2_block(addr: u32, data: &[u8], idx: u32, count: u32, family: u32) -> [u8; 512] {
        let mut b = [0u8; 512];
        let hdr = [
            0x0a32_4655,
            0x9e5d_5157,
            0x2000,
            addr,
            data.len() as u32,
            idx,
            count,
            family,
        ];
        for (i, w) in hdr.into_iter().enumerate() {
            b[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        b[32..32 + data.len()].copy_from_slice(data);
        b[508..512].copy_from_slice(&0x0ab1_6f30u32.to_le_bytes());
        b
    }

    fn boot_map() -> Mem {
        load_hex(&hex_image(&[(0, &[1]), (0xf4000, &[2])])).unwrap()
    }

    #[test]
    fn rejects_broken_hex_checksum() {
        let mut text = hex_image(&[(APP.start, &[1, 2, 3, 4])])
            .trim_end()
            .to_owned()
            .into_bytes();
        let last = text.last_mut().unwrap();
        *last = if *last == b'0' { b'1' } else { b'0' };
        assert!(
            load_hex(&String::from_utf8(text).unwrap())
                .unwrap_err()
                .to_string()
                .contains("checksum")
        );
    }

    #[test]
    fn rejects_wrong_uf2_family() {
        assert!(
            load_uf2(&uf2_block(APP.start, &[1, 2], 0, 1, 0x1234))
                .unwrap_err()
                .to_string()
                .contains("fam=")
        );
    }

    #[test]
    fn rejects_uf2_data_differing_from_hex() {
        let app = load_hex(&hex_image(&[(APP.start, &[1, 2, 3, 4])])).unwrap();
        let uf2 = load_uf2(&uf2_block(APP.start, &[1, 9, 3, 4], 0, 1, UF2_FAMILY)).unwrap();
        assert!(
            verify(&boot_map(), &app, &uf2)
                .unwrap_err()
                .to_string()
                .contains("differs")
        );
    }

    #[test]
    fn rejects_application_reaching_storage() {
        let app = load_hex(&hex_image(&[(APP.start, &[1]), (APP.end, &[2])])).unwrap();
        let uf2 = load_uf2(&uf2_block(APP.start, &[1], 0, 1, UF2_FAMILY)).unwrap();
        assert!(
            verify(&boot_map(), &app, &uf2)
                .unwrap_err()
                .to_string()
                .contains("0xec000")
        );
    }

    #[test]
    fn rejects_overlapping_uf2_blocks() {
        let mut uf2 = Vec::with_capacity(1024);
        uf2.extend_from_slice(&uf2_block(APP.start, &[1, 2, 3, 4], 0, 2, UF2_FAMILY));
        uf2.extend_from_slice(&uf2_block(APP.start + 2, &[3, 4], 1, 2, UF2_FAMILY));
        assert!(load_uf2(&uf2).unwrap_err().to_string().contains("overlap"));
    }
}
