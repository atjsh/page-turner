//! KiCad drawing of the controller, ports and local half of the matrix.
use super::se::Part;
use std::collections::BTreeMap;
#[path = "../keyboard-pro/src/board/text.rs"]
mod text;
use text::{expression, n, uuid};

pub struct Key<'a> {
    pub id: &'a str,
    pub number: usize,
    pub row: usize,
    pub col: usize,
    pub switch: &'a str,
    pub foot: &'a str,
    pub mpn: &'a str,
    pub lcsc: &'a str,
    pub diode: &'a str,
}

fn kind(p: &Part) -> &str {
    match &p.id[..1] {
        _ if p.id.starts_with("SW") => "SW_Push",
        "C" => "C",
        "R" => "R",
        "D" => "D_Schottky",
        "T" => "Probe",
        "J" if p.mpn == "TYPE-C-31-M-12" => "USB_C",
        _ => p.mpn,
    }
}
pub(crate) fn names(p: &Part) -> &'static str {
    match kind(p) {
        "RP2040" => {
            "IOVDD GP0 GP1 GP2 GP3 GP4 GP5 GP6 GP7 IOVDD GP8 GP9 GP10 GP11 GP12 GP13 GP14 GP15 TESTEN XIN XOUT IOVDD DVDD SWCLK SWDIO RUN GP16 GP17 GP18 GP19 GP20 GP21 IOVDD GP22 GP23 GP24 GP25 GP26 GP27 GP28 GP29 IOVDD ADC_AVDD VREG_VIN VREG_VOUT USB_DM USB_DP USB_VDD IOVDD DVDD QSPI_SD3 QSPI_SCLK QSPI_SD0 QSPI_SD2 QSPI_SD1 QSPI_CS GND"
        }
        "W25Q16JVUXIQ" => "CS IO1 IO2 GND IO0 CLK IO3 VCC EP",
        "ME6211C33M5G-N" => "IN GND CE NC OUT",
        "PJ-3585-SMT" => "Ring2 Sleeve Ring1 Tip Detect",
        "PJ-320D-4A" => "Sleeve Tip Ring1 Ring2",
        "SI2301CDS-T1-GE3" => "G S D",
        "USB_C" => "GND VBUS SBU2 CC1 D- D+ D- D+ SBU1 CC2 VBUS GND Shell",
        "USBLC6-2SC6" => "IO1 GND IO2 IO2 VBUS IO1",
        "SN74LVC1G125DCKR" => "OE A GND Y VCC",
        "SN74LVC1G17DCKR" => "NC A GND Y VCC",
        "TPS2553DBVR-1" => "IN GND EN FAULT ILIM OUT",
        "ABM8-272-T3" => "X1 GND X2 GND",
        "Wires" => "W1 W2 W3 W4 W5 W6 W7 W8 W9 W10 W11 W12",
        "Probe" => "TP",
        _ => unreachable!(),
    }
}
fn pin_type(kind: &str, pin: &str) -> &'static str {
    match (kind, pin) {
        ("RP2040", "VREG_VOUT") | ("ME6211C33M5G-N" | "TPS2553DBVR-1", "OUT") => "power_out",
        ("RP2040", "IOVDD" | "DVDD" | "USB_VDD" | "ADC_AVDD" | "VREG_VIN") | (_, "VCC") => {
            "power_in"
        }
        ("SN74LVC1G125DCKR" | "SN74LVC1G17DCKR", "A" | "OE") | (_, "EN" | "CE") => "input",
        ("SN74LVC1G125DCKR", "Y") => "tri_state",
        ("SN74LVC1G17DCKR", "Y") => "output",
        _ => "passive",
    }
}
fn sym(p: &Part) -> String {
    let k = kind(p);
    let prefix = p.id.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut unique = vec![];
    for pad in &p.pads {
        if !pad.n.is_empty() && !unique.contains(&pad.n) {
            unique.push(pad.n);
        }
    }
    let labels: Vec<_> = names(p).split_whitespace().collect();
    assert_eq!(labels.len(), unique.len());
    let half = labels.len().div_ceil(2);
    let top = n(half as f64 * 1.27 + 1.27);
    let mut s = format!(
        r#"(symbol "{k}" (pin_names (offset 0.762)) (exclude_from_sim no) (in_bom yes) (on_board yes)
(property "Reference" "{prefix}" (at 0 {top} 0) (effects (font (size 1.27 1.27))))
(property "Value" "{k}" (at 0 -{top} 0) (effects (font (size 1.27 1.27))))
(symbol "{k}_1_1"
(rectangle (start -12.7 {top}) (end 12.7 -{top}) (stroke (width 0.254) (type default)) (fill (type background)))
"#
    );
    for (i, (num, label)) in unique.into_iter().zip(labels).enumerate() {
        let (x, turn) = if i < half { (-16.51, 0) } else { (16.51, 180) };
        let y = n((half as f64 - 1. - 2. * (i % half) as f64) * 1.27);
        let ty = pin_type(k, label);
        s += &format!(
            "(pin {ty} line (at {x} {y} {turn}) (length 3.81) (name \"{label}\" (effects (font (size 1.016 1.016)))) (number \"{num}\" (effects (font (size 0.8 0.8)))))\n"
        );
    }
    s + "))\n"
}

fn symbols() -> BTreeMap<String, String> {
    let mut lib = BTreeMap::new();
    for k in ["C", "R", "SW_Push", "D_Schottky"] {
        let symbol = expression(
            include_str!("../library/Pro.kicad_sym"),
            &format!("(symbol \"{k}\""),
        )
        .unwrap();
        lib.insert(k.to_owned(), symbol.to_owned());
    }
    for p in super::se::parts([0.; 2], [0.; 2], Some([0.; 2]))
        .into_iter()
        .chain(super::se::compact([0.; 2], [0.; 2], None))
        .chain([super::se::wires("", [0.; 2], [""; 12], [[0.; 2]; 12])])
    {
        lib.entry(kind(&p).to_owned()).or_insert_with(|| sym(&p));
    }
    lib
}
pub fn library() -> String {
    format!(
        "(kicad_symbol_lib (version 20251024) (generator \"kicad_symbol_editor\")\n{})\n",
        symbols().into_values().collect::<String>()
    )
}
pub const TABLE: &str = "(sym_lib_table (version 7) (lib (name \"SE\") (type \"KiCad\") (uri \"${KIPRJMOD}/../../../keyboard-se/SE.kicad_sym\") (options \"\") (descr \"\")))\n";

pub fn schematic(name: &str, title: &str, library: &str, parts: &[Part], matrix: &[Key]) -> String {
    let lib = symbols();
    let mut cache = String::new();
    let wired = parts.iter().any(|p| kind(p) == "Wires");
    for (k, s) in lib.iter().filter(|(k, _)| wired || *k != "Wires") {
        cache += &s.replacen(
            &format!("(symbol \"{k}\""),
            &format!("(symbol \"SE:{k}\""),
            1,
        );
    }
    let root = uuid(name);
    let mut s = format!(
        "(kicad_sch (version 20251024) (generator \"eeschema\") (uuid \"{root}\") (paper \"A2\") (title_block (title \"{title}\"))\n(lib_symbols\n{cache})\n"
    );
    for (word, x, y) in [
        (title, 20, 16),
        ("Power and scan controller", 20, 29),
        ("USB-C and TRRS", 196, 29),
        ("Switches", 312, 29),
        ("Decoupling and timing", 20, 191),
        ("Bias and termination", 20, 291),
    ] {
        let id = uuid(&format!("{name}/{word}"));
        s += &format!(
            "(text \"{word}\" (exclude_from_sim no) (at {x} {y} 0) (effects (font (size 2.54 2.54)) (justify left bottom)) (uuid \"{id}\"))\n"
        );
    }
    let mut draw = |kind: &str,
                    id: &str,
                    value: &str,
                    foot: &str,
                    mpn: &str,
                    lcsc: &str,
                    at: [f64; 2],
                    nets: &[(&str, &str)]| {
        let uid = uuid(&format!("{name}/sheet/{id}"));
        let [x, y] = at.map(n);
        let mut rest = &lib[kind][..];
        let (mut high, mut wide) = (0f64, 0f64);
        while let Some(i) = rest.find("(pin ") {
            let pin = expression(&rest[i..], "(pin ").unwrap();
            rest = &rest[i + pin.len()..];
            let num = pin
                .split_once("(number \"")
                .unwrap()
                .1
                .split('"')
                .next()
                .unwrap();
            let mut a = pin
                .split_once("(at ")
                .unwrap()
                .1
                .split(')')
                .next()
                .unwrap()
                .split_whitespace()
                .map(|t| t.parse::<f64>().unwrap());
            let (dx, dy) = (a.next().unwrap(), a.next().unwrap());
            high = high.max(dy.abs());
            wide = wide.max(dx.abs());
            let (px, py) = (n(at[0] + dx), n(at[1] - dy));
            let tag = uuid(&format!("{name}/{id}/{num}"));
            let net = nets.iter().find(|p| p.0 == num).unwrap().1;
            if net.is_empty() {
                s += &format!("(no_connect (at {px} {py}) (uuid \"{tag}\"))\n");
            } else {
                // Below a part the name runs down, away from the pin.
                let (turn, side) = match (dx, dy) {
                    (dx, _) if dx < 0. => (180, "right"),
                    (0., dy) if dy < 0. => (270, "right"),
                    _ => (0, "left"),
                };
                s += &format!(
                    "(label \"{net}\" (at {px} {py} {turn}) (effects (font (size 1.27 1.27)) (justify {side} bottom)) (uuid \"{tag}\"))\n"
                );
            }
        }
        s += &format!(
            "(symbol (lib_id \"SE:{kind}\") (at {x} {y} 0) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no) (uuid \"{uid}\")\n"
        );
        let fp = format!("{library}:{foot}");
        // Beside a part whose pins point up and down, else above and below it.
        let beside = wide == 0.;
        for (key, v, offset) in [
            ("Reference", id, -high - 5.08),
            ("Value", value, high + 5.08),
            ("Footprint", &fp[..], 0.),
            ("MPN", mpn, 0.),
            ("LCSC", lcsc, 0.),
        ] {
            let hide = if offset == 0. { " (hide yes)" } else { "" };
            let (px, py, side) = match beside && offset != 0. {
                true => (
                    n(at[0] + 2.54),
                    n(at[1] + 1.27 * offset.signum()),
                    " (justify left)",
                ),
                false => (x.clone(), n(at[1] + offset), ""),
            };
            s += &format!(
                "(property \"{key}\" \"{v}\" (at {px} {py} 0){hide} (effects (font (size 1.27 1.27)){side}))\n"
            );
        }
        s += &format!(
            "(instances (project \"{name}\" (path \"/{root}\" (reference \"{id}\") (unit 1)))))\n"
        );
    };
    for p in parts {
        let i =
            p.id.trim_start_matches(char::is_alphabetic)
                .parse::<usize>()
                .unwrap()
                - 1;
        let at = match p.id.as_str() {
            "U1" => [50., 85.],
            "U2" => [115., 50.],
            "U3" => [115., 85.],
            "Y1" => [115., 120.],
            "U4" => [158., 163.],
            "U8" => [158., 130.],
            "U9" => [231., 163.],
            "D90" => [280., 163.],
            "J1" => [204., 55.],
            "J2" => [272., 55.],
            "U5" => [204., 91.],
            "U6" => [272., 91.],
            "U7" => [204., 123.],
            "Q1" => [272., 123.],
            "D91" => [35., 155.],
            "D92" => [75., 155.],
            "D93" => [108., 155.],
            "D94" => [55., 174.],
            "J3" => [350., 60.],
            super::se::BUTTON => [545., 327.],
            "SW2" | "SW3" => [330.2 + 43.18 * (i - 1) as f64, 50.8],
            _ if p.id.starts_with("TP") => [335. + 42. * i as f64, 327.],
            _ => [
                32. + 48. * (i % 6) as f64,
                if p.id.starts_with('C') { 208. } else { 308. } + 21. * (i / 6) as f64,
            ],
        };
        let nets: Vec<_> = p.pads.iter().map(|q| (q.n, q.net)).collect();
        draw(
            kind(p),
            &p.id,
            p.value,
            p.foot,
            p.mpn,
            p.lcsc,
            at.map(|v| (v / 1.27).round() * 1.27),
            &nets,
        );
    }
    let pitch = if matrix.iter().any(|k| k.row >= 6 || k.col >= 6) {
        33.02
    } else {
        43.18
    };
    for k in matrix {
        let node = format!("K_{}", k.id);
        let [x, y] = [330.2 + pitch * k.col as f64, 50.8 + pitch * k.row as f64];
        draw(
            "SW_Push",
            &format!("SW{}", k.number),
            k.switch,
            k.foot,
            k.mpn,
            k.lcsc,
            [x, y],
            &[("1", &format!("C{}", k.col)), ("2", &node)],
        );
        draw(
            "D_Schottky",
            &format!("D{}", k.number),
            "BAT54W",
            k.diode,
            "BAT54W",
            "C7502705",
            [x, y + 17.78],
            &[("1", &format!("S{}", k.row)), ("2", &node)],
        );
    }
    s + "(sheet_instances (path \"/\" (page \"1\"))) (embedded_fonts no))\n"
}
