use anyhow::{Context, Result, bail, ensure};
use lexpr::Value;
use pcb_check::{all, field, text};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Default)]
pub struct Part {
    pub value: String,
    pub pins: BTreeMap<String, String>,
}
pub type Board = BTreeMap<String, Part>;

pub fn label<'a>(v: &'a Value, k: &'static str) -> Result<&'a str> {
    text(field(v, k)?, 1)
}

pub fn parse(path: &Path) -> Result<Board> {
    let doc = lexpr::from_str(&fs::read_to_string(path)?)?;
    let mut board = Board::new();
    for c in all(field(&doc, "components")?, "comp") {
        let id = label(c, "ref")?;
        let value = label(c, "value")?.to_owned();
        ensure!(
            board
                .insert(
                    id.into(),
                    Part {
                        value,
                        ..Part::default()
                    }
                )
                .is_none(),
            "duplicate {id}"
        );
    }
    for net in all(field(&doc, "nets")?, "net") {
        let name = label(net, "name")?.trim_start_matches('/');
        for n in all(net, "node") {
            let id = label(n, "ref")?;
            let pin = label(n, "pin")?;
            let name = if name.starts_with("unconnected-") {
                format!("nc{id}_{pin}")
            } else {
                name.to_lowercase()
            };
            ensure!(
                name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "bad net {name}"
            );
            ensure!(
                board
                    .get_mut(id)
                    .context("missing component")?
                    .pins
                    .insert(pin.into(), name)
                    .is_none(),
                "duplicate {id}.{pin}"
            );
        }
    }
    Ok(board)
}

pub fn read(path: &Path, right: bool) -> Result<Board> {
    let board = parse(path)?;
    let pins = |id: &str, list: &str| -> Result<()> {
        let p = &board.get(id).context(id.to_owned())?.pins;
        for (i, n) in list.split_whitespace().enumerate() {
            let actual = &p[&(i + 1).to_string()];
            ensure!(
                actual == n || (n == "-" && actual.starts_with("nc")),
                "{id}.{} expected {n}, found {actual}",
                i + 1
            );
        }
        ensure!(p.len() == list.split_whitespace().count(), "{id} pin count");
        Ok(())
    };
    let mut cpu="3v3 tx rx s0 s1 s2 s3 s4 s5 3v3 c0 c1 c2 c3 c4 c5 tx_off enable gnd xin xout 3v3 1v1 swclk swdio run probe - - - - - 3v3 - - - - adc0 adc1 - - 3v3 3v3 3v3 1v1 dm dp 3v3 3v3 1v1 io3 clk io0 io2 io1 cs gnd".to_string();
    if !right {
        for n in ["s5", "enable", "probe", "adc0", "adc1"] {
            cpu = cpu.replace(n, "-");
        }
    }
    pins("U1", &cpu)?;
    pins("U2", "cs io1 io2 gnd io0 clk io3 3v3 gnd")?;
    pins("U3", "5v gnd 5v - 3v3")?;
    pins("U4", "tx_off tx gnd drive 3v3")?;
    pins("U8", "- sense gnd rx 3v3")?;
    pins("U6", "drive gnd sense sense - drive")?;
    pins("Y1", "xin gnd xtal gnd")?;
    if right {
        pins("U5", "usb_p gnd usb_m usb_m vbus1 usb_p")?;
        pins("U7", "in1 gnd in2 in2 vbus1 in1")?;
        pins("U9", "5v gnd enable - limit out")?;
        pins("Q1", "gnd out feed")?;
    }
    let (usb, jack) = if right { ("J1", "J2") } else { ("J2", "J1") };
    pins(jack, "ring2 gnd ring1 tip -")?;
    let p = &board[usb].pins;
    for (i, n) in [
        ("A1", "gnd"),
        ("A12", "gnd"),
        ("SH", "gnd"),
        ("A4", "vbus1"),
        ("A9", "vbus1"),
        ("A5", "in1"),
        ("B5", "in2"),
        ("A6", "usb_p"),
        ("B6", "usb_p"),
        ("A7", "usb_m"),
        ("B7", "usb_m"),
    ] {
        ensure!(p[i] == n, "{usb}.{i}");
    }
    for pin in ["A8", "B8"] {
        ensure!(p[pin].starts_with("nc"));
    }
    for (id, n, m) in [
        ("R4", "dm", "usb_m"),
        ("R5", "dp", "usb_p"),
        ("R6", "in1", "gnd"),
        ("R7", "in2", "gnd"),
        ("R2", "cs", "3v3"),
        ("R3", "run", "3v3"),
        ("R26", "boot", "cs"),
        ("C13", "3v3", "gnd"),
        ("C14", "1v1", "gnd"),
    ] {
        let p = &board[id].pins;
        ensure!(
            p.values().any(|s| s == n) && p.values().any(|s| s == m),
            "{id} nets"
        );
    }
    let button = &board["SW1"].pins;
    ensure!(
        button["1"] == "boot" && button["2"] == "gnd",
        "BOOT button nets"
    );
    let mut keys = 0;
    for (id, switch) in &board {
        if let Some(number) = id.strip_prefix("SW").filter(|_| id != "SW1") {
            let diode = board
                .get(&format!("D{number}"))
                .context("missing key diode")?;
            ensure!(switch.pins["1"].starts_with('c') && diode.pins["1"].starts_with('s'));
            ensure!(diode.value == "BAT54W" && switch.pins["2"] == diode.pins["2"]);
            keys += 1;
        }
    }
    ensure!(keys == if right { 34 } else { 28 }, "{keys} keys");
    for id in ["R6", "R7"] {
        ensure!((board[id].si()? / 5100. - 1.).abs() <= 0.19);
    }
    for id in ["R4", "R5"] {
        ensure!(board[id].si()? == 27.);
    }
    for id in ["C13", "C14"] {
        ensure!(board[id].si()? >= 1e-6);
    }
    Ok(board)
}

impl Part {
    pub fn si(&self) -> Result<f64> {
        let s = &self.value;
        for (k, m) in [
            ('p', 1e-12),
            ('n', 1e-9),
            ('u', 1e-6),
            ('R', 1.),
            ('k', 1e3),
        ] {
            if s.contains(k) {
                let v = s.replace(k, ".").parse::<f64>()? * m;
                ensure!(v > 0. && v.is_finite());
                return Ok(v);
            }
        }
        bail!("unknown unit {s}")
    }
}

#[test]
fn units() {
    for (s, v) in [("3R3", 3.3), ("5k1", 5100.), ("15p", 15e-12), ("27R", 27.)] {
        assert_eq!(
            Part {
                value: s.into(),
                ..Part::default()
            }
            .si()
            .unwrap(),
            v
        );
    }
}
