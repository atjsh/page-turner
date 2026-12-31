//! The board file, the footprints and the rules.
use super::{
    Board, Part,
    foot::{Foot, Kind, TOOLING, wires},
    router::Tracks,
    sch,
    text::{n, uuid},
};
use crate::P;
use std::fmt::Write;

/// From the key frame to the sheet.
pub fn sheet([x, y]: P) -> P {
    [x + 10., 110. - y]
}
/// And back.
pub fn frame([x, y]: P) -> P {
    [x - 10., 110. - y]
}

/// Net name in the board for a net of the parts. All labels of the sheet are local.
fn net(name: &str) -> String {
    format!("/{name}")
}

fn line(layer: &str, a: P, b: P, width: f64, key: &str) -> String {
    let [x, y, x2, y2] = [a[0], -a[1], b[0], -b[1]].map(n);
    let stroke = format!("(stroke (width {}) (type solid))", n(width));
    format!(
        "    (fp_line (start {x} {y}) (end {x2} {y2}) {stroke} (layer \"{layer}\") (uuid \"{}\"))\n",
        uuid(key)
    )
}

fn rectangle(layer: &str, [a, b, c, d]: [f64; 4], width: f64, key: &str) -> String {
    let p = [[a, c], [b, c], [b, d], [a, d]];
    let side = |i: usize| {
        line(
            layer,
            p[i],
            p[(i + 1) % 4],
            width,
            &format!("{key}{layer}{i}"),
        )
    };
    (0..4).map(side).collect()
}

/// `part` is none for the library.
pub fn footprint(f: &Foot, part: Option<&Part>, board: &str) -> String {
    let key = part.map_or(f.name.to_owned(), |p| format!("{board}/{}", p.id));
    let turn = n(part.map_or(0., |p| p.turn));
    let mut s = match part {
        Some(p) => {
            let [x, y] = sheet(p.at).map(n);
            let id = uuid(&key);
            format!(
                "  (footprint \"Pro:{}\"\n    (layer \"F.Cu\")\n    (uuid \"{id}\")\n    (at {x} {y} {turn})\n",
                f.name
            )
        }
        None => format!(
            "  (footprint \"{}\"\n    (version 20260206)\n    (generator \"gen\")\n    (layer \"F.Cu\")\n",
            f.name
        ),
    };
    s += &format!("    (descr \"{}\")\n", f.text);
    let mut property = |name: &str, text: &str| {
        let id = uuid(&format!("{key}.{name}"));
        s += &format!(
            "    (property \"{name}\" \"{text}\" (at 0 0 {turn}) (layer \"F.Fab\") (hide yes) (uuid \"{id}\") (effects (font (size 1 1) (thickness 0.15))))\n"
        );
    };
    let (id, value) = part.map_or(("REF**", f.name), |p| (&p.id, &p.value));
    property("Reference", id);
    property("Value", value);
    property("Datasheet", "");
    property("Description", "");
    let electric = f.pads.iter().any(|p| !p.n.is_empty());
    if let Some(p) = part.filter(|_| electric) {
        property("MPN", p.mpn);
        property("LCSC", p.lcsc);
        let id = sch::symbol_id(board, &p.id);
        s += &format!(
            "    (path \"/{id}\")\n    (sheetname \"/\")\n    (sheetfile \"{board}.kicad_sch\")\n"
        );
    }
    let has = |kind: fn(&Kind) -> bool| f.pads.iter().any(|p| kind(&p.kind));
    let kind = if !electric {
        "board_only exclude_from_pos_files exclude_from_bom"
    } else if has(|k| *k == Kind::Smd) && !has(|k| matches!(k, Kind::Hole(..))) {
        "smd"
    } else {
        "through_hole"
    };
    s += &format!("    (attr {kind})\n");

    for (i, &[a, b, c, d, _]) in f.under.iter().enumerate() {
        s += &rectangle("B.Fab", [a, b, c, d], 0.1, &format!("{key}{i}"));
    }
    if let Some(top) = f.top {
        s += &rectangle("F.Fab", top, 0.1, &key);
        s += &rectangle("F.CrtYd", top, 0.05, &key);
    }
    for l in &f.silk {
        let dot = if l.0.starts_with("B.") { "" } else { "." };
        s += &line("B.SilkS", l.1, l.2, l.3, &format!("{key}{dot}{}", l.0));
    }

    for (i, p) in f.pads.iter().enumerate() {
        let (head, layers) = match p.kind {
            Kind::Hole(_, true) => ("thru_hole rect", "\"*.Cu\" \"*.Mask\""),
            Kind::Hole(_, false) => ("thru_hole circle", "\"*.Cu\" \"*.Mask\""),
            Kind::Under(_) => ("thru_hole circle", "\"*.Cu\" \"B.Mask\""),
            Kind::Smd => ("smd rect", "\"B.Cu\" \"B.Mask\" \"B.Paste\""),
            Kind::Bare => ("np_thru_hole circle", "\"*.Cu\" \"*.Mask\""),
        };
        let (drill, keep) = match p.kind {
            Kind::Hole(d, _) | Kind::Under(d) => {
                (format!(" (drill {})", n(d)), " (remove_unused_layers no)")
            }
            Kind::Bare if f.name == TOOLING => (
                format!(" (drill {})", n(p.w)),
                " (solder_mask_margin 0.148)",
            ),
            Kind::Bare => (format!(" (drill {})", n(p.w)), ""),
            Kind::Smd => (String::new(), ""),
        };
        let name = match part {
            // A pin of the sheet without a net.
            Some(q) if q.id == "SW1" && p.n == "3" => " (net \"unconnected-(SW1-C-Pad3)\")".into(),
            Some(q) => q
                .nets
                .get(p.n)
                .map_or(String::new(), |t| format!(" (net \"{}\")", net(t))),
            None => String::new(),
        };
        let [x, y, w, h] = [p.x, -p.y, p.w, p.h].map(n);
        let id = uuid(&format!("{key}.pad{i}"));
        s += &format!(
            "    (pad \"{}\" {head} (at {x} {y} {turn}) (size {w} {h}){drill} (layers {layers}){keep}{name} (uuid \"{id}\"))\n",
            p.n
        );
    }
    s += "    (embedded_fonts no)\n";
    if let Some((file, at, turn)) = &f.model {
        let [[x, y, z], [a, b, c]] = [at, turn].map(|v| v.map(n));
        s += &format!(
            "    (model \"{file}\" (offset (xyz {x} {y} {z})) (scale (xyz 1 1 1)) (rotate (xyz {a} {b} {c})))\n"
        );
    }
    s + "  )\n"
}

/// Words on the underside: what belongs where, with the place in the frame of the part and the size.
fn labels(b: &Board, p: &Part) -> Vec<(String, P, f64)> {
    let named = |words: &[&str], y: f64, size: f64| {
        let pads = words.iter().zip(&p.foot.pads);
        pads.map(|(t, q)| (t.to_string(), [q.x, y], size)).collect()
    };
    match p.foot.name {
        t if t.starts_with("MX") => {
            let key = b.keys.iter().find(|k| k.at == p.at);
            let other = key.and_then(|k| b.design.names.iter().find(|n| n.0 == k.id));
            let word = p.value.replace("Bracket", "Br").replace("Backs", "Bs");
            vec![(word, [other.map_or(3.6, |n| n.1), -3.9], 1.0)]
        }
        // The keys' diodes have no name, only their bar.
        "SOD-123" if p.id.len() > 3 => vec![],
        "SOD-123" | "R_0805" | "C_0805" | "C_1206" | "F_1206" | "SOT-23_under" => {
            let y = if p.turn == 180. { -2.4 } else { 2.4 };
            vec![(p.id.clone(), [0., y], 0.9)]
        }
        "SMD-4P_under" => vec![(p.id.clone(), [0., 0.], 1.0)],
        "Adafruit_4396_wires" => named(&["V", "A5", "B5", "G"], 1.6, 0.8),
        "Cell_wires_plus_left" | "Cell_wires_minus_left" => named(&["+", "-"], 1.7, 1.0),
        "SSSS811101_under" => vec![("ON".into(), [-5.6, 1.0], 1.0)],
        t if t == b.design.module.foot => {
            let word = |(_, name, [x, y], side): (_, &str, P, f64)| {
                let out = if name.len() > 1 { 1.5 } else { 1.25 };
                (name.to_string(), [x + side * out, y], 0.8)
            };
            wires(&b.design.module).into_iter().map(word).collect()
        }
        _ => vec![],
    }
}

const HEAD: &str = r#"(kicad_pcb
  (version 20260206)
  (generator "gen")
  (generator_version "10.0")
  (general (thickness 1.6) (legacy_teardrops no))
  (paper "A3")
  (layers
    (0 "F.Cu" signal) (2 "B.Cu" signal) (13 "F.Paste" user) (15 "B.Paste" user)
    (5 "F.SilkS" user "F.Silkscreen") (7 "B.SilkS" user "B.Silkscreen") (1 "F.Mask" user) (3 "B.Mask" user)
    (17 "Dwgs.User" user "User.Drawings") (25 "Edge.Cuts" user) (27 "Margin" user)
    (31 "F.CrtYd" user "F.Courtyard") (29 "B.CrtYd" user "B.Courtyard") (35 "F.Fab" user) (33 "B.Fab" user)
  )
  (setup
    (stackup
      (layer "F.SilkS" (type "Top Silk Screen") (color "White"))
      (layer "F.Paste" (type "Top Solder Paste"))
      (layer "F.Mask" (type "Top Solder Mask") (color "Green") (thickness 0.01))
      (layer "F.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 1" (type "core") (thickness 1.51) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "B.Cu" (type "copper") (thickness 0.035))
      (layer "B.Mask" (type "Bottom Solder Mask") (color "Green") (thickness 0.01))
      (layer "B.Paste" (type "Bottom Solder Paste"))
      (layer "B.SilkS" (type "Bottom Silk Screen") (color "White"))
      (copper_finish "HAL lead-free")
      (dielectric_constraints no)
    )
    (pad_to_mask_clearance 0)
    (allow_soldermask_bridges_in_footprints no)
  )
"#;

/// The outline and the slots.
fn cuts(b: &Board) -> String {
    let mut s = String::new();
    let mut add = |kind: &str, at: &[(&str, P)], id: String| {
        let points = at.iter().map(|(word, p)| {
            let [x, y] = sheet(*p).map(n);
            format!("({word} {x} {y}) ")
        });
        let points: String = points.collect();
        let id = uuid(&id);
        s += &format!(
            "  ({kind} {points}(stroke (width 0.05) (type solid)) (layer \"Edge.Cuts\") (uuid \"{id}\"))\n"
        );
    };
    let name = b.design.name;
    for (i, a) in b.edge.iter().enumerate() {
        let c = b.edge[(i + 1) % b.edge.len()];
        add(
            "gr_line",
            &[("start", *a), ("end", c)],
            format!("{name}.edge{i}"),
        );
    }
    for (i, &[x, x2, y, y2]) in b.slots.iter().enumerate() {
        let (r, k) = (0.5, 0.5 * (1. - std::f64::consts::FRAC_1_SQRT_2));
        let lines = [
            [[x + r, y], [x2 - r, y]],
            [[x2, y + r], [x2, y2 - r]],
            [[x2 - r, y2], [x + r, y2]],
            [[x, y2 - r], [x, y + r]],
        ];
        let middle = [
            [x2 - k, y + k],
            [x2 - k, y2 - k],
            [x + k, y2 - k],
            [x + k, y + k],
        ];
        for j in 0..4 {
            let ([a, c], next) = (lines[j], lines[(j + 1) % 4][0]);
            let id = format!("{name}.slot{i}.{j}");
            add("gr_line", &[("start", a), ("end", c)], id.clone());
            add(
                "gr_arc",
                &[("start", c), ("mid", middle[j]), ("end", next)],
                id + "c",
            );
        }
    }
    s
}

pub fn pcb(b: &Board, tracks: &Tracks) -> String {
    let name = b.design.name;
    let mut s = HEAD.to_owned();
    for p in &b.parts {
        s += &footprint(&p.foot, Some(p), name);
    }
    let words = b.parts.iter().flat_map(|p| {
        let words = labels(b, p).into_iter();
        words.map(|(text, at, size)| (text, sheet(p.place(at)).map(n), size))
    });
    for (i, (text, [x, y], size)) in words.enumerate() {
        let (id, thick) = (
            uuid(&format!("{name}.label{i}")),
            n((size * 0.16).max(0.13)),
        );
        s += &format!(
            "  (gr_text \"{text}\" (at {x} {y} 0) (layer \"B.SilkS\") (uuid \"{id}\") (effects (font (size {size} {size}) (thickness {thick})) (justify mirror)))\n"
        );
    }
    s += &cuts(b);
    let [x, y] = sheet([b.design.heading, 91.2]).map(n);
    for (layer, extra) in [("F.SilkS", ""), ("B.SilkS", " (justify mirror)")] {
        let id = uuid(&format!("{name}{layer}"));
        s += &format!(
            "  (gr_text \"{}\" (at {x} {y} 0) (layer \"{layer}\") (uuid \"{id}\") (effects (font (size 1 1) (thickness 0.15)){extra}))\n",
            b.design.title
        );
    }
    for (i, &[x, x2, y, y2]) in b.empty.iter().enumerate() {
        let points = [[x, y], [x2, y], [x2, y2], [x, y2]].map(|p| {
            let [x, y] = sheet(p).map(n);
            format!("(xy {x} {y}) ")
        });
        let (id, points) = (uuid(&format!("{name}.empty{i}")), points.concat());
        let word = if i == 0 { "Antenna" } else { "Slot" };
        s += &format!(
            "  (zone (layers \"F.Cu\" \"B.Cu\") (uuid \"{id}\") (name \"{word}\") (hatch edge 0.5) (connect_pads (clearance 0)) (min_thickness 0.25) (keepout (tracks not_allowed) (vias not_allowed) (pads not_allowed) (copperpour not_allowed) (footprints allowed)) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts {points})))\n"
        );
    }
    for (i, w) in tracks.wires.iter().enumerate() {
        let ([x, y], [x2, y2]) = (sheet(w.from).map(n), sheet(w.to).map(n));
        let id = uuid(&format!("{name}.w{i}"));
        s += &format!(
            "  (segment (start {x} {y}) (end {x2} {y2}) (width {}) (layer \"{}\") (net \"{}\") (uuid \"{id}\"))\n",
            n(w.width),
            w.layer,
            net(&w.net)
        );
    }
    for (i, (word, at)) in tracks.vias.iter().enumerate() {
        let [x, y] = sheet(*at).map(n);
        let id = uuid(&format!("{name}.v{i}"));
        s += &format!(
            "  (via (at {x} {y}) (size 0.6) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net \"{}\") (uuid \"{id}\"))\n",
            net(word)
        );
    }
    s + ")\n"
}

/// Rules of JLCPCB for an ordinary board of two layers, with a little room. Joints under the body of a switch are
/// wanted, `Board::conflicts` checks their room.
pub fn project(name: &str) -> String {
    let rules = [
        ("min_clearance", 0.15),
        ("min_track_width", 0.15),
        ("min_copper_edge_clearance", 0.3),
        ("min_hole_clearance", 0.2),
        ("min_hole_to_hole", 0.45),
        ("min_through_hole_diameter", 0.3),
        ("min_via_annular_width", 0.13),
        ("min_via_diameter", 0.5),
        ("min_text_height", 0.8),
        ("min_text_thickness", 0.12),
        ("min_silk_clearance", 0.0),
    ];
    let rules = rules
        .map(|(k, v)| format!("        \"{k}\": {v}"))
        .join(",\n");
    let ignored = [
        "pth_inside_courtyard",
        "npth_inside_courtyard",
        "silk_overlap",
        "silk_edge_clearance",
    ];
    let ignored = ignored.map(|k| format!("\"{k}\": \"ignore\"")).join(", ");
    let mut s = String::new();
    write!(
        s,
        r#"{{
  "board": {{ "design_settings": {{
      "rules": {{
{rules}
      }},
      "rule_severities": {{ {ignored} }}
  }} }},
  "net_settings": {{ "classes": [ {{ "name": "Default", "clearance": 0.18, "track_width": 0.25, "via_diameter": 0.6, "via_drill": 0.3 }} ], "meta": {{ "version": 5 }} }},
  "meta": {{ "filename": "{name}.kicad_pro", "version": 3 }}
}}
"#
    )
    .expect("a string");
    s
}

/// Table with our library.
pub fn table(kind: &str, file: &str) -> String {
    format!(
        "({kind}\n  (version 7)\n  (lib (name \"Pro\") (type \"KiCad\") (uri \"${{KIPRJMOD}}/../../../library/{file}\") (options \"\") (descr \"\"))\n)\n"
    )
}
