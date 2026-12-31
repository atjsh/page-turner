//! Small helpers for KiCad's text files.

/// A fixed identifier for a name, so that every run writes the same file.
pub fn uuid(name: &str) -> String {
    let hash = |seed: u64| {
        let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        name.bytes()
            .fold(seed, step)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
    };
    let (a, b) = (hash(0xcbf2_9ce4_8422_2325), hash(0x8422_2325_cbf2_9ce4));
    format!(
        "{:08x}-{:04x}-5{:03x}-8{:03x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        (b >> 48) & 0xfff,
        b & 0xffff_ffff_ffff
    )
}

/// A length without useless digits.
pub fn n(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// The expression `(symbol "name" ...)` out of a library.
pub fn expression<'a>(lib: &'a str, head: &str) -> Option<&'a str> {
    let start = lib.find(head)?;
    let (mut depth, mut quoted, mut last) = (0, false, ' ');
    for (i, c) in lib[start..].char_indices() {
        match c {
            '"' if last != '\\' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return Some(&lib[start..=start + i]);
                }
            }
            _ => {}
        }
        last = c;
    }
    None
}
