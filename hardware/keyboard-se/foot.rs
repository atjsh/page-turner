//! One land pattern, on the underside and in the library.
use super::{P, Part};
#[path = "../keyboard-pro/src/board/text.rs"]
mod text;
use text::{n, uuid};

pub const LIB: &str = "SE";
pub const TABLE: &str = "(fp_lib_table (version 7) (lib (name \"SE\") (type \"KiCad\") (uri \"${KIPRJMOD}/../../../library/SE.pretty\") (options \"\") (descr \"\")))\n";

pub fn at([x, y]: P) -> String {
    format!("{} {}", n(20. + x), n(120. - y))
}
pub fn footprint(p: &Part) -> String {
    write(p, None)
}

/// On the front of a board, where nothing is mirrored.
#[allow(dead_code)]
pub fn front(p: &Part, board: &str) -> String {
    write(p, Some(board))
        .replace("\"B.", "\"F.")
        .replace(" (justify mirror)", "")
}

pub fn write(p: &Part, board: Option<&str>) -> String {
    let fp = p.foot;
    let mut s = String::new();
    let (side, sign, id, key) = if let Some(name) = board {
        let key = format!("{name}/{}", p.id);
        s += &format!(
            "  (footprint \"{LIB}:{fp}\" (layer \"B.Cu\") (uuid \"{}\") (at {})\n",
            uuid(&key),
            at(p.at)
        );
        ("B", -1., p.id.as_str(), key)
    } else {
        s += &format!(
            "(footprint \"{fp}\" (version 20260206) (generator \"gen\") (layer \"F.Cu\")\n"
        );
        ("F", 1., "REF**", fp.into())
    };
    let mechanical = p.pads.iter().all(|q| q.n.is_empty());
    let attrs = if mechanical {
        "board_only exclude_from_pos_files exclude_from_bom"
    } else if p.lcsc.is_empty() {
        "smd exclude_from_pos_files"
    } else {
        "smd"
    };
    s += &format!("    (attr {attrs})\n");
    for (prop, value) in [
        ("Reference", id),
        ("Value", if board.is_some() { p.value } else { fp }),
        ("MPN", p.mpn),
        ("LCSC", p.lcsc),
    ] {
        if board.is_none() && matches!(prop, "MPN" | "LCSC") {
            continue;
        }
        let uid = uuid(&format!("{key}/{prop}"));
        let mirror = if board.is_some() {
            " (justify mirror)"
        } else {
            ""
        };
        s += &format!(
            "    (property \"{prop}\" \"{value}\" (at 0 0 0) (layer \"{side}.Fab\") (hide yes) (uuid \"{uid}\") (effects (font (size 1 1) (thickness 0.15)){mirror}))\n"
        );
    }
    if let Some(name) = board.filter(|_| !mechanical) {
        let uid = uuid(&format!("{name}/sheet/{id}"));
        s += &format!("    (path \"/{uid}\") (sheetname \"/\") (sheetfile \"{name}.kicad_sch\")\n");
    }
    let paste = if p.lcsc.is_empty() {
        String::new()
    } else {
        format!(" \"{side}.Paste\"")
    };
    for (i, q) in p.pads.iter().enumerate() {
        let [x, y] = [q.at[0], sign * q.at[1]].map(n);
        let [w, h] = q.size.map(n);
        let (kind, extra) = match q.drill {
            None => (
                "smd roundrect",
                format!("(layers \"{side}.Cu\" \"{side}.Mask\"{paste}) (roundrect_rratio 0.12)"),
            ),
            Some([a, b]) => {
                let (shape, drill) = if a == b {
                    ("circle", n(a))
                } else {
                    ("oval", format!("oval {} {}", n(a), n(b)))
                };
                if q.n.is_empty() {
                    (
                        if a == b {
                            "np_thru_hole circle"
                        } else {
                            "np_thru_hole oval"
                        },
                        format!("(drill {drill}) (layers \"*.Cu\" \"*.Mask\")"),
                    )
                } else {
                    (
                        if shape == "circle" {
                            "thru_hole circle"
                        } else {
                            "thru_hole oval"
                        },
                        format!(
                            "(drill {drill}) (layers \"*.Cu\" \"{side}.Mask\"{paste}) (remove_unused_layers no)"
                        ),
                    )
                }
            }
        };
        let net = if board.is_some() && !q.net.is_empty() {
            format!(" (net \"/{}\")", q.net)
        } else if board.is_some() && !q.n.is_empty() {
            let pin = super::sheet::names(p)
                .split_whitespace()
                .nth(i)
                .expect("a pin name");
            format!(" (net \"unconnected-({id}-{pin}-Pad{})\")", q.n)
        } else {
            String::new()
        };
        let uid = uuid(&format!("{key}/pad{i}"));
        s += &format!(
            "    (pad \"{}\" {kind} (at {x} {y}) (size {w} {h}) {extra}{net} (uuid \"{uid}\"))\n",
            q.n
        );
    }
    s + "  )\n"
}
