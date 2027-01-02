//! Boot ROM, firmware images, symbols, and the keys with what the computer must receive for them.
use anyhow::{Context, Result, ensure};
use std::{collections::HashMap, fs, path::Path};

pub struct Images {
    pub rom: Vec<u8>,
    pub right: Vec<u8>,
    pub left: Vec<u8>,
    /// Variables of the firmware that are only read: the state of the link and two queues. The compiler removes the first
    /// one from the stock firmware.
    pub received: Option<u32>,
    pub sender: u32,
    pub receiver: u32,
    /// By position in the keymap.
    pub keys: Vec<Place>,
    /// Page Turner Air: two keys without a matrix.
    pub direct: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Place {
    pub left: bool,
    pub row: usize,
    pub column: usize,
    /// HID usages without and with Fn. Fn itself has none.
    pub usage: [u8; 2],
}

fn word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

fn half(bytes: &[u8], at: usize) -> usize {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()).into()
}

/// The loaded parts of an ELF file below 16 KB.
fn rom(path: &Path) -> Result<Vec<u8>> {
    let b = fs::read(path).with_context(|| path.display().to_string())?;
    let mut rom = vec![0; 0x4000];
    for i in 0..half(&b, 44) {
        let p = word(&b, 28) + 32 * i;
        let (from, to, size) = (word(&b, p + 4), word(&b, p + 12), word(&b, p + 16));
        if word(&b, p) == 1 && to + size <= rom.len() {
            rom[to..to + size].copy_from_slice(&b[from..from + size]);
        }
    }
    Ok(rom)
}

pub fn uf2(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut flash = vec![0xff; 2 << 20];
    for block in bytes.chunks(512) {
        ensure!(
            word(block, 0) == 0x0a32_4655 && word(block, 28) == 0xe48b_ff56,
            "not UF2 for the RP2040"
        );
        let (at, size) = (word(block, 12) - 0x1000_0000, word(block, 16));
        flash[at..at + size].copy_from_slice(&block[32..32 + size]);
    }
    Ok(flash)
}

fn symbols(path: &Path) -> Result<HashMap<String, u32>> {
    let b = fs::read(path).with_context(|| path.display().to_string())?;
    let section = |i: usize| word(&b, 32) + 40 * i;
    let mut found = HashMap::new();
    for i in 0..half(&b, 48) {
        let s = section(i);
        if word(&b, s + 4) != 2 {
            continue;
        }
        let names = word(&b, section(word(&b, s + 24)) + 16);
        for entry in (word(&b, s + 16)..word(&b, s + 16) + word(&b, s + 20)).step_by(16) {
            let name = &b[names + word(&b, entry)..];
            let name = name.split(|c| *c == 0).next().unwrap();
            found.insert(
                String::from_utf8_lossy(name).into(),
                word(&b, entry + 4) as u32,
            );
        }
    }
    Ok(found)
}

/// Names in the keymap, names on the keys and HID usages of page 7.
const USAGES: &str = "ESC Esc 41,MINUS Minus 45,EQUAL Equal 46,BSLH Backslash 49,DEL Del 76,TAB Tab 43,LBKT LeftBracket 47,\
RBKT RightBracket 48,BSPC Backspace 42,LCTRL Control 224,SEMI Semicolon 51,SQT Quote 52,ENTER Enter 40,LSHIFT Shift 225,\
COMMA Comma 54,DOT Period 55,FSLH Slash 56,RSHIFT Shift 229,LALT Option 226,LGUI Command 227,SPACE Space 44,RGUI Command 231,\
RALT Option 230,GRAVE - 53,INS - 73,CAPS - 57,PSCRN - 70,SLCK - 71,PAUSE_BREAK - 72,HOME - 74,PG_UP - 75,PG_DN - 78,\
END - 77,UP - 82,DOWN - 81,LEFT - 80,RIGHT - 79,K_APP - 101";

fn usage(name: &str) -> Option<(u8, String)> {
    let number = |n: u8| if n == 0 { 39 } else { 29 + n };
    if let Some(n) = name.strip_prefix('N').and_then(|n| n.parse().ok()) {
        return Some((number(n), n.to_string()));
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()) {
        return Some((57 + n, String::new()));
    }
    if let [c @ b'A'..=b'Z'] = name.as_bytes() {
        return Some((c - b'A' + 4, name.into()));
    }
    USAGES.split(',').find_map(|row| {
        let mut row = row.split(' ');
        (row.next() == Some(name)).then(|| {
            let key = row.next().unwrap().to_string();
            (row.next().unwrap().parse().unwrap(), key)
        })
    })
}

/// The expectation comes from the source of the keymap and is compared with the names in the key table.
fn keys(root: &Path, solid: bool) -> Result<Vec<Place>> {
    let mut keys = vec![Place::default(); 62];
    let text = fs::read_to_string(root.join("firmware/common/keyboard.keymap"))?;
    let text = &text[text.find("keymap {").context("no keymap")?..];
    let layers: Vec<Vec<&str>> = text
        .split("bindings = <")
        .skip(1)
        .map(|t| t.split(">;").next().unwrap().split('&').skip(1).collect())
        .collect();
    ensure!(
        layers.len() == 2 && layers.iter().all(|l| l.len() == 62),
        "keymap"
    );
    let mut names = vec![String::new(); 62];
    for (i, key) in keys.iter_mut().enumerate() {
        for layer in 0..2 {
            let words: Vec<&str> = layers[layer][i]
                .split([' ', ')', '\n'])
                .filter(|w| !w.is_empty())
                .collect();
            key.usage[layer] = match words[..] {
                ["kp", name, ..] => {
                    let (code, print) = usage(name).with_context(|| format!("usage of {name}"))?;
                    if layer == 0 {
                        names[i] = print;
                    }
                    code
                }
                // A short press of these types the letter. Forgetting the computer is gone without radio.
                ["update" | "new_pc" | "unlock", ..] | ["trans", ..] => key.usage[0],
                ["mo", ..] => {
                    names[i] = "Fn".into();
                    0
                }
                _ => anyhow::bail!("binding {words:?}"),
            };
        }
    }
    let mut found = 0;
    let family = if solid {
        // AGAIN adds a second Space and B to the split keymap.
        for i in [59, 48] {
            names.remove(i);
            keys.remove(i);
        }
        "solid"
    } else {
        "split"
    };
    for key in
        key_table::read(&root.join(format!("hardware/{family}-keyboard-air/enclosure/keys.csv")))?
    {
        let Ok(position) = key.position.parse::<usize>() else {
            continue;
        };
        ensure!(
            names[position] == key.name,
            "{}: keymap {}, key table {}",
            key.id,
            names[position],
            key.name
        );
        let left = !solid && key.side == "L";
        keys[position].left = left;
        keys[position].row = key.matrix_row.parse::<usize>()? + if solid { 0 } else { 2 };
        keys[position].column =
            key.matrix_col.parse::<usize>()? - if solid || left { 0 } else { 6 };
        found += 1;
    }
    ensure!(found == keys.len(), "{found} keys");
    Ok(keys)
}

impl Images {
    pub fn solid(root: &Path, boot: &Path, file: &Path) -> Result<Self> {
        Ok(Self {
            rom: rom(boot)?,
            right: uf2(&fs::read(file)?)?,
            left: vec![],
            received: None,
            sender: 0,
            receiver: 0,
            keys: keys(root, true)?,
            direct: false,
        })
    }
    /// Left and right arrow at the first two pins.
    pub fn page(boot: &Path, file: &Path) -> Result<Self> {
        let key = |row, arrow| Place {
            row,
            usage: [arrow; 2],
            ..Place::default()
        };
        Ok(Self {
            rom: rom(boot)?,
            right: uf2(&fs::read(file)?)?,
            left: vec![],
            received: None,
            sender: 0,
            receiver: 0,
            keys: vec![key(0, 80), key(1, 79)],
            direct: true,
        })
    }
    pub fn split(&self) -> bool {
        !self.left.is_empty()
    }
    /// `folder` holds air_right-zmk.uf2, .elf and the same for the left half.
    pub fn read(root: &Path, boot: &Path, folder: &Path) -> Result<Self> {
        let image = |side: &str| uf2(&fs::read(folder.join(format!("air_{side}-zmk.uf2")))?);
        let right = symbols(&folder.join("air_right-zmk.elf"))?;
        let left = symbols(&folder.join("air_left-zmk.elf"))?;
        let find = |from: &HashMap<String, u32>, name: &str| {
            from.get(name)
                .copied()
                .with_context(|| format!("symbol {name}"))
        };
        Ok(Self {
            rom: rom(boot)?,
            right: image("right")?,
            left: image("left")?,
            received: right.get("received").copied(),
            sender: find(&left, "chosen_tx_buf")?,
            receiver: find(&right, "rx_buf")?,
            keys: keys(root, false)?,
            direct: false,
        })
    }
}
