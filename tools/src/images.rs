//! Checks the images of all products for the XIAO: address range, UF2 family and that both files hold the same bytes.
//! Its tests also compare the keys that the firmware types with the key tables.
use anyhow::{Context, Result, bail, ensure};
use ihex::{Reader, Record};
use std::collections::BTreeMap;
use std::{fs, ops::Range, path::Path};

// The XIAO keeps its own bootloader and SoftDevice s140 7.3.0 below the application.
const APP: Range<u32> = 0x27000..0xec000;
const UF2_FAMILY: u32 = 0xada5_2840;
type Mem = BTreeMap<u32, u8>;

pub fn check_folder(root: &Path) -> Result<()> {
    let mut found = 0;
    let mut files: Vec<_> = fs::read_dir(root)?
        .map(|f| Ok(f?.path()))
        .collect::<Result<_>>()?;
    files.sort();
    for hex in files
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "hex"))
    {
        let uf2 = hex.with_extension("uf2");
        let out = (|| {
            verify(
                &load_hex(&fs::read_to_string(hex)?)?,
                &load_uf2(&fs::read(&uf2)?)?,
            )
        })()
        .with_context(|| hex.display().to_string())?;
        println!("{}: {out}", uf2.file_name().unwrap().to_string_lossy());
        found += 1;
    }
    ensure!(found > 0, "no images in {}", root.display());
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

fn verify(app: &Mem, uf2: &Mem) -> Result<String> {
    let min = *app.keys().next().context("empty HEX")?;
    let max = *app.keys().next_back().unwrap();
    ensure!(min == APP.start && max < APP.end, "app {min:#x}..={max:#x}");
    for (&a, &b) in app {
        ensure!(uf2.get(&a) == Some(&b), "UF2 differs from HEX at {a:#x}");
    }
    for (&a, &b) in uf2 {
        ensure!(
            app.contains_key(&a) || matches!(b, 0 | 0xff),
            "UF2 {b:#04x}@{a:#x}"
        );
    }
    Ok(format!(
        "{min:#x} to {max:#x}, {} bytes. UF2 matches HEX, storage and bootloader are clear.",
        app.len()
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
            verify(&app, &uf2)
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
            verify(&app, &uf2)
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

    // The snapshot is what ZMK typed for the presses in native_sim.keymap: every key alone, then with Fn held.
    #[test]
    fn split_keyboard_air_types_its_key_table() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let read = |file: &str| fs::read_to_string(root.join(file)).unwrap();
        let keys =
            key_table::read(&root.join("hardware/split-keyboard-air/enclosure/keys.csv")).unwrap();

        let numbers = |text: &str, from: &str| -> Vec<String> {
            text.split(from)
                .filter(|t| t.starts_with(|c: char| c.is_ascii_digit()))
                .map(|t| t.split(')').next().unwrap().replace(' ', ""))
                .collect()
        };
        let tests = "firmware/split-keyboard-air/tests/keys/";
        let pressed = numbers(&read(&format!("{tests}native_sim.keymap")), " TAP(");
        let table: Vec<_> = keys
            .iter()
            .map(|k| format!("{},{}", k.matrix_row, k.matrix_col))
            .collect();
        assert_eq!(pressed[..62], table);
        let layout =
            "firmware/split-keyboard-air/boards/split_keyboard_air/split_keyboard_air.dtsi";
        assert_eq!(numbers(&read(layout), " RC(")[..62], table);

        let snapshot = read(&format!("{tests}keycode_events.snapshot"));
        let typed: Vec<u32> = snapshot
            .lines()
            .filter(|l| l.starts_with("pressed: usage_page 0x07"))
            .map(|l| u32::from_str_radix(&l.split("keycode 0x").nth(1).unwrap()[..2], 16).unwrap())
            .collect();
        let base: Vec<_> = keys.iter().filter_map(usage).collect();
        assert_eq!(base.len(), 61);
        assert_eq!(typed[..61], base);
        // With Fn, a key either keeps its letter or has one of these.
        let fn_keys: Vec<_> = keys.iter().filter(|k| k.name != "Fn").collect();
        assert_eq!(typed.len(), 61 + fn_keys.len());
        for (key, &code) in fn_keys.iter().zip(&typed[61..]) {
            let fn_code = match key.name.as_str() {
                "Esc" => 0x35,
                "Minus" => 0x44,
                "Equal" => 0x45,
                "0" => 0x43,
                "Del" => 0x49,
                "Tab" => 0x39,
                "I" => 0x46,
                "O" => 0x47,
                "P" => 0x48,
                "LeftBracket" => 0x52,
                "Backspace" => 0x4c,
                "K" => 0x4a,
                "L" => 0x4b,
                "Semicolon" => 0x50,
                "Quote" => 0x4f,
                "Z" => 0x65,
                "Comma" => 0x4d,
                "Period" => 0x4e,
                "Slash" => 0x51,
                name => name
                    .parse::<u32>()
                    .map_or_else(|_| usage(key).unwrap(), |n| 0x39 + n),
            };
            assert_eq!(code, fn_code, "Fn and {}{}", key.side, key.name);
        }
    }

    // The Pro keyboards run the same firmware.
    #[test]
    fn pro_keyboards_have_the_keys_of_air() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../hardware");
        let keys = |product: String| {
            let table = key_table::read(&root.join(product).join("enclosure/keys.csv")).unwrap();
            let real = table.into_iter().filter(|k| k.name != "cover");
            real.map(|k| (k.name, k.side, k.matrix_row, k.matrix_col))
                .collect::<Vec<_>>()
        };
        for product in ["split", "solid"] {
            let [air, pro] = ["air", "pro"].map(|line| keys(format!("{product}-keyboard-{line}")));
            assert!(air.len() >= 60 && air == pro, "{product}");
        }
    }

    // HID usage of a key by its side and name in the table. Fn types nothing.
    fn usage(key: &key_table::Key) -> Option<u32> {
        let name = key.name.as_str();
        let right = if key.side == "R" { 4 } else { 0 };
        Some(match name {
            "Fn" if key.side == "R" => return None,
            "0" => 0x27,
            "Enter" => 0x28,
            "Esc" => 0x29,
            "Backspace" => 0x2a,
            "Tab" => 0x2b,
            "Space" => 0x2c,
            "Minus" => 0x2d,
            "Equal" => 0x2e,
            "LeftBracket" => 0x2f,
            "RightBracket" => 0x30,
            "Backslash" => 0x31,
            "Semicolon" => 0x33,
            "Quote" => 0x34,
            "Comma" => 0x36,
            "Period" => 0x37,
            "Slash" => 0x38,
            "Del" => 0x4c,
            "Control" => 0xe0 + right,
            "Shift" => 0xe1 + right,
            "Option" => 0xe2 + right,
            "Command" => 0xe3 + right,
            _ => match name.as_bytes() {
                [digit @ b'1'..=b'9'] => 0x1e + u32::from(digit - b'1'),
                [letter @ b'A'..=b'Z'] => 0x04 + u32::from(letter - b'A'),
                _ => panic!("unknown key {name}"),
            },
        })
    }
}
