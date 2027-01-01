//! The schematic: power at the left, the matrix at the right.
use super::text::{expression, n, uuid};
use crate::P;
use anyhow::{Context, Result};
use std::{collections::BTreeMap, fs};

/// Symbols of every board in Pro.kicad_sym. Its XIAO comes on top, and the parts of a USB outlet beside its socket.
const USED: [&str; 8] = [
    "R",
    "C",
    "D",
    "D_Schottky",
    "Battery_Cell",
    "SW_Push",
    "SW_SPDT",
    "Q_PMOS_GSD",
];
const OUTLET: [&str; 2] = ["Polyfuse", "AQY211EH"];

/// What the sheet of a board shows.
pub struct Drawing<'a> {
    pub name: &'a str,
    pub title: &'a str,
    /// Symbols of the XIAO, of the diode of a key and of the USB socket for the left half, this one with its name.
    pub xiao: &'static str,
    pub diode: &'static str,
    pub outlet: Option<[&'static str; 2]>,
    /// Library of the footprints.
    pub feet: &'static str,
    pub parts: Vec<Item<'a>>,
    pub keys: Vec<Spot<'a>>,
}
/// A part of the circuit.
pub struct Item<'a> {
    pub id: &'a str,
    pub value: &'a str,
    pub foot: &'a str,
    pub mpn: &'a str,
    pub lcsc: &'a str,
    pub nets: &'a BTreeMap<&'static str, String>,
}
/// A key in the matrix. Its switch and diode have the same number.
pub struct Spot<'a> {
    pub id: &'a str,
    pub number: usize,
    pub row: usize,
    pub col: usize,
}
impl Drawing<'_> {
    fn part(&self, id: &str) -> Result<&Item<'_>> {
        let part = self.parts.iter().find(|p| p.id == id);
        part.with_context(|| format!("no part {id}"))
    }
}

/// Pins of a symbol: number to place and direction into the body.
fn pins(symbol: &str) -> Result<BTreeMap<String, [f64; 3]>> {
    let mut out = BTreeMap::new();
    let mut rest = symbol;
    while let Some(i) = rest.find("(pin ") {
        rest = &rest[i..];
        let one = expression(rest, "(pin ").context("a pin does not end")?;
        let after = |k: &str| {
            one.split_once(k)
                .map(|s| s.1)
                .context("a pin lacks something")
        };
        let at = after("(at ")?.split([' ', ')']).take(3).map(str::parse);
        let at: Vec<f64> = at.collect::<Result<_, _>>()?;
        let number = after("(number \"")?.split('"').next().unwrap_or_default();
        out.insert(number.to_owned(), [at[0], at[1], at[2]]);
        rest = &rest[4..];
    }
    Ok(out)
}

pub fn symbol_id(board: &str, id: &str) -> String {
    uuid(&format!("{board}/sheet/{id}"))
}

struct Sheet<'a> {
    b: &'a Drawing<'a>,
    symbols: BTreeMap<&'static str, String>,
    s: String,
    count: usize,
}

impl Sheet<'_> {
    fn id(&mut self) -> String {
        self.count += 1;
        uuid(&format!("{}/item/{}", self.b.name, self.count))
    }
    fn wire(&mut self, a: P, b: P) {
        let id = self.id();
        let ([x, y], [x2, y2]) = (a.map(n), b.map(n));
        self.s += &format!(
            "  (wire (pts (xy {x} {y}) (xy {x2} {y2})) (stroke (width 0.2) (type default)) (uuid \"{id}\"))\n"
        );
    }
    fn dot(&mut self, p: P) {
        let id = self.id();
        let [x, y] = p.map(n);
        self.s +=
            &format!("  (junction (at {x} {y}) (diameter 0.9) (color 0 0 0 0) (uuid \"{id}\"))\n");
    }
    fn label(&mut self, text: &str, p: P, turn: f64) {
        let id = self.id();
        let side = if turn == 180. { "right" } else { "left" };
        let [x, y, turn] = [p[0], p[1], turn].map(n);
        self.s += &format!(
            "  (label \"{text}\" (at {x} {y} {turn}) (effects (font (size 1.27 1.27)) (justify {side} bottom)) (uuid \"{id}\"))\n"
        );
    }
    fn text(&mut self, text: &str, p: P, size: f64) {
        let id = self.id();
        let [x, y, size] = [p[0], p[1], size].map(n);
        self.s += &format!(
            "  (text \"{text}\" (exclude_from_sim no) (at {x} {y} 0) (effects (font (size {size} {size})) (justify left)) (uuid \"{id}\"))\n"
        );
    }
    fn symbol(&mut self, kind: &str, part: &Item, at: P, turn: f64, words: [P; 2]) {
        let name = self.b.name;
        let foot = format!("{}:{}", self.b.feet, part.foot);
        // Upright text also beside a turned symbol.
        let upright = if turn == 90. { "90" } else { "0" };
        let hide = " (hide yes)";
        let props = [
            ("Reference", part.id, words[0], ""),
            ("Value", part.value, words[1], ""),
            ("Footprint", &foot, [0., 0.], hide),
            ("Datasheet", "", [0., 0.], hide),
            ("Description", "", [0., 0.], hide),
            ("MPN", part.mpn, [0., 0.], hide),
            ("LCSC", part.lcsc, [0., 0.], hide),
        ];
        let props = props.map(|(key, value, [x, y], hide)| {
            let [x, y] = [at[0] + x, at[1] + y].map(n);
            format!(" (property \"{key}\" \"{value}\" (at {x} {y} {upright}){hide} (effects (font (size 1.27 1.27))))")
        });
        let (id, sheet, props) = (symbol_id(name, part.id), uuid(name), props.concat());
        let [x, y, turn] = [at[0], at[1], turn].map(n);
        self.s += &format!(
            "  (symbol (lib_id \"Pro:{kind}\") (at {x} {y} {turn}) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no) (uuid \"{id}\"){props} (instances (project \"{name}\" (path \"/{sheet}\" (reference \"{}\") (unit 1)))))\n",
            part.id
        );
    }
    /// A symbol whose pins get a short wire and the name of their net.
    fn named(&mut self, kind: &'static str, id: &str, at: P, words: [P; 2]) -> Result<()> {
        let b = self.b;
        let part = b.part(id)?;
        self.symbol(kind, part, at, 0., words);
        for (number, [x, y, turn]) in pins(&self.symbols[kind])? {
            let p = [at[0] + x, at[1] - y];
            let (s, c) = turn.to_radians().sin_cos();
            let q = [p[0] - 2.54 * c.round(), p[1] + 2.54 * s.round()];
            if let Some(net) = part.nets.get(&number[..]) {
                self.wire(p, q);
                self.label(net, q, if c > 0.5 { 180. } else { 0. });
            } else {
                let id = self.id();
                let [x, y] = p.map(n);
                self.s += &format!("  (no_connect (at {x} {y}) (uuid \"{id}\"))\n");
            }
        }
        Ok(())
    }

    fn supply(&mut self, xiao: &'static str) -> Result<()> {
        let above = [[0., -5.08], [0., 5.08]];
        let right = [[5.08, -1.27], [6.35, 1.27]];
        let further = [[6.35, -1.27], [7.62, 1.27]];
        self.text(self.b.title, [20.32, 17.78], 3.);
        self.text(
            "Circuit as in the Air keyboards with surface-mounted parts. The cells and USB feed the 3V3 pin of the XIAO.",
            [20.32, 24.13],
            1.5,
        );
        for (kind, id, at, words) in [
            ("Battery_Cell", "BT1", [30.48, 45.72], right),
            ("Battery_Cell", "BT2", [30.48, 66.04], right),
            ("D_Schottky", "D1", [68.58, 40.64], above),
            ("D_Schottky", "D2", [68.58, 60.96], above),
            ("C", "C1", [96.52, 45.72], further),
            ("C", "C3", [116.84, 45.72], further),
            ("R", "R4", [121.92, 66.04], right),
            ("SW_SPDT", "SW1", [99.06, 66.04], [[0., -6.35], [0., 7.62]]),
            (
                "Q_PMOS_GSD",
                "Q1",
                [40.64, 93.98],
                [[10.16, -1.27], [10.16, 1.27]],
            ),
            ("R", "R1", [78.74, 93.98], right),
            ("C", "C2", [109.22, 93.98], further),
            (xiao, "A1", [68.58, 139.7], [[0., -26.67], [0., 26.67]]),
        ] {
            self.named(kind, id, at, words)?;
        }
        let Some([socket, outlet]) = self.b.outlet else {
            return Ok(());
        };
        self.text("USB outlet for the left half", [20.32, 180.34], 2.);
        for (kind, id, at, words) in [
            (socket, outlet, [48.26, 200.66], [[0., -11.43], [0., 11.43]]),
            (
                "Polyfuse",
                "F1",
                [93.98, 195.58],
                [[6.35, -1.27], [12.7, 1.27]],
            ),
            (
                "AQY211EH",
                "K1",
                [48.26, 233.68],
                [[0., -13.97], [0., -11.43]],
            ),
            ("R", "R2", [93.98, 215.9], right),
            ("R", "R3", [93.98, 236.22], right),
            ("D_Schottky", "D21", [48.26, 256.54], above),
            ("D_Schottky", "D22", [93.98, 256.54], above),
        ] {
            self.named(kind, id, at, words)?;
        }
        Ok(())
    }

    /// Columns down, rows across. Current runs from the column through switch and diode to the row.
    fn matrix(&mut self) -> Result<()> {
        let b = self.b;
        let (x0, y0, dx, dy) = (152.4, 38.1, 27.94, 25.4);
        let last = |of: fn(&Spot) -> usize| b.keys.iter().map(of).max().unwrap_or(0);
        let (rows, cols) = (last(|k| k.row), last(|k| k.col));
        let has = |col: usize, row: usize| b.keys.iter().any(|k| k.col == col && k.row == row);
        for c in 0..=cols {
            let x = x0 + dx * c as f64;
            self.wire([x, y0 - 10.16], [x, y0]);
            self.label(&format!("C{c}"), [x, y0 - 10.16], 0.);
            let mut from = y0;
            for r in (1..=rows).filter(|&r| has(c, r)) {
                let to = y0 + dy * r as f64;
                self.wire([x, from], [x, to]);
                from = to;
            }
        }
        for r in 0..=rows {
            let y = y0 + dy * r as f64 + 7.62;
            let mut from = x0 - 12.7;
            self.label(&format!("S{r}"), [from, y], 0.);
            for c in (0..=cols).filter(|&c| has(c, r)) {
                let to = x0 + dx * c as f64 + 10.16;
                self.wire([from, y], [to, y]);
                from = to;
            }
        }
        for k in &b.keys {
            let (x, y) = (x0 + dx * k.col as f64, y0 + dy * k.row as f64);
            let part = |kind: &str| b.part(&format!("{kind}{}", k.number));
            // A long name of a key begins beside the column.
            let long = (0.55 * part("SW")?.value.len() as f64 - 4.4).max(0.);
            let above = [[0., -7.24], [long, -4.7]];
            let beside = [[4.6, -1.27], [6.6, 1.27]];
            self.symbol("SW_Push", part("SW")?, [x + 5.08, y], 0., above);
            self.symbol(b.diode, part("D")?, [x + 10.16, y + 3.81], 90., beside);
            self.label(&format!("K_{}", k.id), [x + 10.16, y], 0.);
            if b.keys.iter().any(|q| q.col == k.col && q.row > k.row) || k.row > 0 {
                self.dot([x, y]);
            }
            if b.keys.iter().any(|q| q.row == k.row && q.col > k.col) {
                self.dot([x + 10.16, y + 7.62]);
            }
        }
        Ok(())
    }
}

pub fn schematic(b: &Drawing) -> Result<String> {
    let (name, xiao) = (b.name, b.xiao);
    let library = fs::read_to_string(super::library().join("Pro.kicad_sym"))?;
    let outlet = b.outlet.map(|[socket, _]| [socket, OUTLET[0], OUTLET[1]]);
    let mut symbols = BTreeMap::new();
    let mut lib = String::new();
    for word in USED
        .iter()
        .copied()
        .chain([xiao])
        .chain(outlet.into_iter().flatten())
    {
        let head = format!("(symbol \"{word}\"");
        let symbol = expression(&library, &head).with_context(|| format!("no symbol {word}"))?;
        lib += &symbol.replacen(&head, &format!("(symbol \"Pro:{word}\""), 1);
        lib += "\n";
        symbols.insert(word, symbol.to_owned());
    }
    let mut sheet = Sheet {
        b,
        symbols,
        s: String::new(),
        count: 0,
    };
    sheet.supply(xiao)?;
    sheet.matrix()?;
    Ok(format!(
        "(kicad_sch\n  (version 20251024)\n  (generator \"eeschema\")\n  (uuid \"{}\")\n  (paper \"A3\")\n  (title_block (title \"{}\"))\n  (lib_symbols\n{lib}  )\n{}  (sheet_instances (path \"/\" (page \"1\")))\n  (embedded_fonts no)\n)\n",
        uuid(name),
        b.title,
        sheet.s
    ))
}
