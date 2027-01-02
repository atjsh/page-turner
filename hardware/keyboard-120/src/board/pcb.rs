//! The board file, the footprints and the rules.
use super::{
    Board, Part,
    foot::{Foot, LINE, TEXT, TOOLING, TOOLING_MASK, field::OPEN, socket},
    router, wired,
};
use crate::{P, cut};
use keyboard_pro::board::{
    router::Tracks,
    sch,
    text::{expression, n, uuid},
};
use std::collections::BTreeMap;

/// Tracks, their gaps, and pad and drill of a via.
pub struct Rules {
    pub signal: f64,
    pub power: f64,
    pub gap: f64,
    pub via: P,
}
/// Of a board of two layers. The vias of the contact fields are the same on all boards.
pub const TWO: Rules = Rules {
    signal: 0.25,
    power: 0.50,
    gap: 0.20,
    via: VIA,
};
pub const VIA: P = [0.6, 0.3];
/// Of a board of four layers, whose controller has its pads 0.2 apart.
const FOUR: Rules = Rules {
    signal: 0.15,
    power: 0.30,
    gap: 0.13,
    via: [0.45, 0.2],
};
pub fn rules(b: &Board) -> &'static Rules {
    match b.design.wired() {
        Some(_) => &FOUR,
        None => &TWO,
    }
}
/// Width and gap of the two data lines of the computer: 90 ohms over the ground of the stack below.
pub const PAIR: P = [0.15, 0.17];
/// Layers that are one plane each: the supply under the keys, and the ground next to the parts.
pub const PLANES: [[&str; 2]; 2] = [["In1.Cu", "3V3"], ["In2.Cu", "GND"]];
/// From a plane to copper of another net.
const PLANE_GAP: f64 = 0.18;
/// Rounding of the outline.
const CORNER: f64 = 1.0;

/// From the key frame to the sheet.
pub fn sheet([x, y]: P) -> P {
    [x + 20., 120. - y]
}
/// And back.
pub fn frame([x, y]: P) -> P {
    [x - 20., 120. - y]
}
fn at(p: P) -> String {
    let [x, y] = sheet(p).map(n);
    format!("{x} {y}")
}
fn net(name: &str) -> String {
    format!("/{name}")
}

/// Writes one footprint: on a board, or as it lies in the library, where a part of the underside is turned over.
struct Writer {
    key: String,
    side: &'static str,
    mirror: &'static str,
    /// Sign of y in the file.
    y: f64,
    s: String,
}
impl Writer {
    fn at(&self, [x, y]: P) -> String {
        format!("{} {}", n(x), n(self.y * y))
    }
    fn id(&self, name: &str) -> String {
        uuid(&format!("{}.{name}", self.key))
    }
    fn add(&mut self, text: &str) {
        self.s += &format!("    {text}\n");
    }
    fn property(&mut self, name: &str, text: &str, place: &str) {
        let (id, m) = (self.id(name), self.mirror);
        self.add(&format!(
            "(property \"{name}\" \"{text}\" {place} (uuid \"{id}\") (effects (font (size {TEXT:.1} {TEXT:.1}) (thickness {LINE})){m}))"
        ));
    }
}

/// `part` is none for the library.
pub fn footprint(f: &Foot, part: Option<&Part>, board: &str) -> String {
    let top = f.field.is_some() || (f.pads.is_empty() && f.legs.is_empty());
    let turned = part.is_none() && !top;
    let mut w = Writer {
        key: part.map_or(f.name.clone(), |p| format!("{board}/{}", p.id)),
        side: if top || turned { "F" } else { "B" },
        mirror: if top || turned {
            ""
        } else {
            " (justify mirror)"
        },
        y: if turned { 1. } else { -1. },
        s: String::new(),
    };
    let side = w.side;
    match part {
        Some(p) => {
            let (id, at) = (uuid(&w.key), at(p.at));
            w.s = format!(
                "  (footprint \"120:{}\"\n    (layer \"{side}.Cu\")\n    (uuid \"{id}\")\n    (at {at})\n",
                f.name
            );
        }
        None => {
            w.s = format!(
                "  (footprint \"{}\"\n    (version 20260206)\n    (generator \"gen\")\n    (layer \"F.Cu\")\n",
                f.name
            )
        }
    }
    w.add(&format!("(descr \"{}\")", f.text));
    let (id, value) = part.map_or(("REF**", &f.name[..]), |p| (&p.id, &p.value));
    let hidden = format!("(at 0 0 0) (layer \"{side}.Fab\") (hide yes)");
    let label = part.map_or((!f.pads.is_empty()).then_some(f.label), |p| p.label);
    let label = label.map(|p| format!("(at {} 0) (layer \"{side}.SilkS\")", w.at(p)));
    w.property("Reference", id, label.as_ref().unwrap_or(&hidden));
    w.property("Value", value, &hidden);
    w.property("Datasheet", "", &hidden);
    w.property("Description", "", &hidden);
    let electric = f.field.is_some() || !f.pads.is_empty();
    if let Some(p) = part.filter(|_| electric) {
        w.property("MPN", p.mpn, &hidden);
        w.property("LCSC", p.lcsc, &hidden);
        let id = sch::symbol_id(board, &p.id);
        w.add(&format!(
            "(path \"/{id}\") (sheetname \"/\") (sheetfile \"{board}.kicad_sch\")"
        ));
    }
    w.add(match () {
        _ if !electric => "(attr board_only exclude_from_pos_files exclude_from_bom)",
        _ if f.field.is_some() => "(attr smd exclude_from_pos_files allow_soldermask_bridges)",
        _ => "(attr smd)",
    });
    drawing(&mut w, f);
    pads(&mut w, f, part);
    w.s += "    (embedded_fonts no)\n";
    if let Some((file, turn)) = &f.model {
        w.add(&format!(
            "(model \"{file}\" (offset (xyz 0 0 0)) (scale (xyz 1 1 1)) (rotate (xyz 0 0 {turn})))"
        ));
    }
    w.s + "  )\n"
}

fn drawing(w: &mut Writer, f: &Foot) {
    let (side, mirror) = (w.side, w.mirror);
    for (i, [a, b]) in f.ink.iter().enumerate() {
        let (a, b, id) = (w.at(*a), w.at(*b), w.id(&format!("ink{i}")));
        w.add(&format!(
            "(fp_line (start {a}) (end {b}) (stroke (width {LINE}) (type solid)) (layer \"{side}.SilkS\") (uuid \"{id}\"))"
        ));
    }
    for (i, (p, word)) in f.words.iter().enumerate() {
        let (p, id) = (w.at(*p), w.id(&format!("word{i}")));
        w.add(&format!(
            "(fp_text user \"{word}\" (at {p} 0) (layer \"{side}.SilkS\") (uuid \"{id}\") (effects (font (size {TEXT:.1} {TEXT:.1}) (thickness {LINE})){mirror}))"
        ));
    }
    let Some(([a, b, c, d], _)) = f.body else {
        return;
    };
    for (layer, width, g) in [("Fab", 0.1, 0.), ("CrtYd", 0.05, 0.1)] {
        let (p, q, id) = (w.at([a - g, c - g]), w.at([b + g, d + g]), w.id(layer));
        w.add(&format!(
            "(fp_rect (start {p}) (end {q}) (stroke (width {width}) (type solid)) (fill no) (layer \"{side}.{layer}\") (uuid \"{id}\"))"
        ));
    }
}

fn pads(w: &mut Writer, f: &Foot, part: Option<&Part>) {
    let side = w.side;
    let net = |k: &str| match part {
        // A pin of the sheet without a net.
        Some(p) if p.id == "SW1" && k == "3" => " (net \"unconnected-(SW1-C-Pad3)\")".into(),
        Some(p) => match (p.nets.get(k), socket::open(k).filter(|_| p.id == "A3")) {
            (Some(t), _) => format!(" (net \"{}\")", net(t)),
            (_, Some(t)) => format!(" (net \"unconnected-({}-{t}-Pad{k})\")", p.id),
            _ => String::new(),
        },
        None => String::new(),
    };
    // Paste only where JLCPCB fits the part: pads for the iron stay flat.
    let paste = if f.hand {
        String::new()
    } else {
        format!(" \"{side}.Paste\"")
    };
    for (i, q) in f.pads.iter().enumerate() {
        let (at, id, net, [x, y]) = (
            w.at(q.at),
            w.id(&format!("pad{i}")),
            net(q.n),
            q.size.map(n),
        );
        w.add(&format!(
            "(pad \"{}\" smd roundrect (at {at}) (size {x} {y}) (layers \"{side}.Cu\" \"{side}.Mask\"{paste}) (roundrect_rratio 0.12){net} (uuid \"{id}\"))",
            q.n
        ));
    }
    for (i, (k, p, long)) in f.legs.iter().enumerate() {
        let (at, id, net) = (w.at(*p), w.id(&format!("leg{i}")), net(k));
        let ([a, b], [x, y]) = ([socket::SLOT, *long], socket::ring(*long).map(n));
        w.add(&format!(
            "(pad \"{k}\" thru_hole oval (at {at}) (size {x} {y}) (drill oval {a} {b}) (layers \"*.Cu\" \"*.Mask\"{paste}) (remove_unused_layers no){net} (uuid \"{id}\"))"
        ));
    }
    for (i, &[x, y, a, b]) in f.holes.iter().enumerate() {
        let (at, id, [a, b]) = (w.at([x, y]), w.id(&format!("hole{i}")), [a, b].map(n));
        let (kind, drill) = match a == b {
            true => ("circle", a.clone()),
            false => ("oval", format!("oval {a} {b}")),
        };
        let mask = match f.name == TOOLING {
            true => format!(" (solder_mask_margin {TOOLING_MASK})"),
            false => String::new(),
        };
        w.add(&format!(
            "(pad \"\" np_thru_hole {kind} (at {at}) (size {a} {b}) (drill {drill}) (layers \"*.Cu\" \"*.Mask\"){mask} (uuid \"{id}\"))"
        ));
    }
    let Some(field) = &f.field else {
        return;
    };
    for (k, comb) in ["1", "2"].into_iter().zip(&field.combs) {
        // The pad stands where the track meets it, at the end of its lead.
        let a = *comb[0].path.last().expect("a lead");
        let lines = comb.iter().flat_map(|l| {
            let piece = |p: &[P]| {
                let [p, q] = [p[0], p[1]].map(|p| w.at([p[0] - a[0], p[1] - a[1]]));
                format!(" (gr_line (start {p}) (end {q}) (width {}))", n(l.width))
            };
            l.path.windows(2).map(piece).collect::<Vec<_>>()
        });
        let (lines, at, id) = (
            lines.collect::<String>(),
            w.at(a),
            w.id(&format!("comb{k}")),
        );
        let (net, width) = (net(k), n(comb[0].width));
        w.add(&format!(
            "(pad \"{k}\" smd custom (at {at}) (size {width} {width}) (layers \"F.Cu\"){net} (options (clearance outline) (anchor circle)) (primitives{lines}) (uuid \"{id}\"))"
        ));
    }
    for (i, (k, p)) in field.vias.iter().enumerate() {
        let (at, id, net, [d, hole]) = (w.at(*p), w.id(&format!("via{i}")), net(k), VIA);
        w.add(&format!(
            "(pad \"{k}\" thru_hole circle (at {at}) (size {d} {d}) (drill {hole}) (layers \"*.Cu\") (remove_unused_layers no){net} (uuid \"{id}\"))"
        ));
    }
    let (id, d) = (w.id("mask"), n(2. * OPEN));
    w.add(&format!(
        "(pad \"\" smd circle (at 0 0) (size {d} {d}) (layers \"F.Mask\") (uuid \"{id}\"))"
    ));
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
    (25 "Edge.Cuts" user) (27 "Margin" user)
    (31 "F.CrtYd" user "F.Courtyard") (29 "B.CrtYd" user "B.Courtyard") (35 "F.Fab" user) (33 "B.Fab" user)
  )
  (setup
    (stackup
      (layer "F.SilkS" (type "Top Silk Screen") (color "White"))
      (layer "F.Mask" (type "Top Solder Mask") (color "Green") (thickness 0.01))
      (layer "F.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 1" (type "core") (thickness 1.51) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "B.Cu" (type "copper") (thickness 0.035))
      (layer "B.Mask" (type "Bottom Solder Mask") (color "Green") (thickness 0.01))
      (layer "B.SilkS" (type "Bottom Silk Screen") (color "White"))
      (copper_finish "ENIG")
      (dielectric_constraints no)
    )
    (pad_to_mask_clearance 0)
    (allow_soldermask_bridges_in_footprints no)
    (tenting (front yes) (back yes))
  )
"#;

/// The outline with rounded corners. A short step takes a smaller radius, the same on both sides of a corner.
fn outline(b: &Board) -> String {
    let (name, k) = (b.design.name, b.edge.len());
    let long = |a: P, c: P| (c[0] - a[0]).hypot(c[1] - a[1]);
    let corner = |i: usize| b.edge[i % k];
    let cut = |a: P, c: P, o: f64| {
        let l = long(a, c);
        [a[0] + o * (c[0] - a[0]) / l, a[1] + o * (c[1] - a[1]) / l]
    };
    let mut s = String::new();
    for i in 0..k {
        let (a, c, d, e) = (corner(i + k - 1), corner(i), corner(i + 1), corner(i + 2));
        let radius = |a, c, d| CORNER.min(long(a, c) * 0.45).min(long(c, d) * 0.45);
        let (own, next) = (radius(a, c, d), radius(c, d, e));
        let (p, q, r) = (cut(c, a, own), cut(c, d, own), cut(d, c, next));
        let m = [p[0] + q[0] - c[0], p[1] + q[1] - c[1]];
        let v = std::f64::consts::FRAC_1_SQRT_2;
        let mid = [m[0] + (c[0] - m[0]) * v, m[1] + (c[1] - m[1]) * v];
        let mut add = |kind: &str, points: &[(&str, P)]| {
            let points = points
                .iter()
                .map(|(word, p)| format!("({word} {}) ", at(*p)));
            let (points, id) = (
                points.collect::<String>(),
                uuid(&format!("{name}.{kind}{i}")),
            );
            s += &format!(
                "  ({kind} {points}(stroke (width 0.05) (type default)) (layer \"Edge.Cuts\") (uuid \"{id}\"))\n"
            );
        };
        add("gr_arc", &[("start", p), ("mid", mid), ("end", q)]);
        add("gr_line", &[("start", q), ("end", r)]);
    }
    s
}

/// Corners of the pieces that are cut out of the sheet singly or in pairs.
fn squares(b: &Board) -> String {
    let mut s = String::new();
    for (k, [x, y], [w, h]) in cut::frames(b) {
        for (i, [u, v]) in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
            .into_iter()
            .enumerate()
        {
            let c = [x + w * u, y + h * v];
            let ends = [[c[0] - 1.5 * u, c[1]], [c[0], c[1] - 1.5 * v]];
            for (j, e) in ends.into_iter().enumerate() {
                // Print that reaches the edge of the board is left out.
                let near = |p: P| {
                    [-0.3, 0.3]
                        .iter()
                        .all(|d| b.inside([p[0] + d, p[1]]) && b.inside([p[0], p[1] + d]))
                };
                if near(c) && near(e) {
                    let id = uuid(&format!("{}.square{k}{i}{j}", b.design.name));
                    s += &format!(
                        "  (gr_line (start {}) (end {}) (stroke (width {LINE}) (type default)) (layer \"F.SilkS\") (uuid \"{id}\"))\n",
                        at(c),
                        at(e)
                    );
                }
            }
        }
    }
    s
}

/// The head of a board of four layers, built like JLC04161H-3313.
fn four() -> String {
    let inner = PLANES.map(|[layer, _]| layer);
    let order = format!(
        "(0 \"F.Cu\" signal) (4 \"{}\" power) (6 \"{}\" power) (2",
        inner[0], inner[1]
    );
    let core = "      (layer \"dielectric 1\" (type \"core\") (thickness 1.51) (material \"FR4\") (epsilon_r 4.5) (loss_tangent 0.02))\n";
    let sheet = |i: usize, kind: &str, thick: f64, er: f64| {
        format!(
            "      (layer \"dielectric {i}\" (type \"{kind}\") (thickness {thick}) (material \"FR4\") (epsilon_r {er}) (loss_tangent 0.02))\n"
        )
    };
    let copper = |i: usize| {
        format!(
            "      (layer \"{}\" (type \"copper\") (thickness 0.0152))\n",
            inner[i]
        )
    };
    let inside = [
        sheet(1, "prepreg", 0.0994, 4.1),
        copper(0),
        sheet(2, "core", 1.265, 4.6),
        copper(1),
        sheet(3, "prepreg", 0.0994, 4.1),
    ];
    HEAD.replace("(0 \"F.Cu\" signal) (2", &order)
        .replace(core, &inside.concat())
}

/// The planes, with the copper that KiCad has filled in.
fn planes(b: &Board, fills: &BTreeMap<String, String>) -> String {
    let edge: String = b.edge.iter().map(|p| format!("(xy {}) ", at(*p))).collect();
    let plane = |[layer, word]: [&str; 2]| {
        let (id, net) = (uuid(&format!("{}.{layer}", b.design.name)), net(word));
        let fill = fills.get(layer).map_or("", |f| f);
        format!(
            "  (zone (net \"{net}\") (layer \"{layer}\") (uuid \"{id}\") (name \"{word}\") (hatch edge 0.5) (connect_pads yes (clearance {PLANE_GAP})) (min_thickness 0.2) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts {edge})){fill})\n"
        )
    };
    PLANES.map(plane).concat()
}

/// What KiCad has filled into the planes of a stored board, by layer.
pub fn fills(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (i, _) in text.match_indices("(filled_polygon") {
        let Some(part) = expression(&text[i..], "(filled_polygon") else {
            continue;
        };
        let Some(layer) = part.split('"').nth(1) else {
            continue;
        };
        let words: Vec<_> = part.split_whitespace().collect();
        let fill: &mut String = out.entry(layer.to_owned()).or_default();
        *fill += &format!("\n    {}", words.join(" "));
    }
    out
}

pub fn pcb(b: &Board, tracks: &Tracks, fills: &BTreeMap<String, String>) -> String {
    let name = b.design.name;
    let wired = b.design.wired();
    let mut s = wired.map_or(HEAD.to_owned(), |_| four());
    for p in b.parts.iter().filter(|p| p.foot.library.is_empty()) {
        s += &footprint(&p.foot, Some(p), name);
    }
    if let Some(w) = wired {
        for p in wired::bought(w) {
            s += &wired::land::write(&p, Some(name));
        }
        s += &planes(b, fills);
    }
    s += &outline(b);
    let words = [("Antenna", "\"F.Cu\" \"B.Cu\""), ("XIAO", "\"B.Cu\"")];
    let module = words.into_iter().zip(b.module.into_iter().flatten());
    for ((word, layers), [x, x2, y, y2]) in module {
        let points = [[x, y], [x2, y], [x2, y2], [x, y2]].map(|p| format!("(xy {}) ", at(p)));
        let (id, points) = (uuid(&format!("{name}.{word}")), points.concat());
        s += &format!(
            "  (zone (layers {layers}) (uuid \"{id}\") (name \"{word}\") (hatch edge 0.5) (connect_pads (clearance 0)) (min_thickness 0.25) (keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour not_allowed) (footprints allowed)) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts {points})))\n"
        );
    }
    s += &squares(b);
    for p in b.parts.iter().filter(|p| !p.foot.library.is_empty()) {
        // The footprints of the library are without words.
        for (i, (place, word)) in p.foot.words.iter().enumerate() {
            let (place, id) = (
                at(p.place(*place)),
                uuid(&format!("{name}/{}.word{i}", p.id)),
            );
            s += &format!(
                "  (gr_text \"{word}\" (at {place} 0) (layer \"B.SilkS\") (uuid \"{id}\") (effects (font (size {TEXT:.1} {TEXT:.1}) (thickness {LINE})) (justify mirror)))\n"
            );
        }
    }
    for (i, w) in tracks.wires.iter().enumerate() {
        let id = uuid(&format!("{name}.w{i}"));
        s += &format!(
            "  (segment (start {}) (end {}) (width {}) (layer \"{}\") (net \"{}\") (uuid \"{id}\"))\n",
            at(w.from),
            at(w.to),
            n(w.width),
            w.layer,
            net(&w.net)
        );
    }
    let [d, hole] = rules(b).via;
    for (i, (word, p)) in tracks.vias.iter().enumerate() {
        let id = uuid(&format!("{name}.v{i}"));
        s += &format!(
            "  (via (at {}) (size {d}) (drill {hole}) (layers \"F.Cu\" \"B.Cu\") (net \"{}\") (uuid \"{id}\"))\n",
            at(*p),
            net(word)
        );
    }
    s + ")\n"
}

/// Positions for JLCPCB, y to the rear as in the gerber files.
pub fn positions<'a>(parts: impl Iterator<Item = &'a Part>) -> String {
    let mut s = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
    for p in parts {
        let [x, y] = sheet(p.place([0., p.foot.middle]));
        s += &format!("{},{x:.3}mm,{:.3}mm,Bottom,{}\n", p.id, -y, p.foot.turn);
    }
    s
}

/// Rules of JLCPCB for an ordinary board, or stricter.
pub fn project(b: &Board) -> String {
    let Rules {
        signal,
        power,
        gap,
        via: [d, hole],
    } = *rules(b);
    let fine = b.design.wired().is_some();
    let pick = |two: f64, four: f64| if fine { four } else { two };
    let rules = [
        ("min_clearance", gap),
        ("min_copper_edge_clearance", 0.3),
        ("min_hole_clearance", pick(0.25, 0.2)),
        ("min_hole_to_hole", 0.25),
        ("min_track_width", pick(0.2, signal)),
        ("min_through_hole_diameter", hole),
        ("min_via_annular_width", pick(0.15, 0.125)),
        ("min_via_diameter", pick(0.5, d)),
        ("min_silk_clearance", 0.0),
        ("min_text_height", TEXT),
        ("min_text_thickness", LINE),
        ("solder_mask_to_copper_clearance", 0.0),
    ];
    let rules = rules.map(|(k, v)| format!("        \"{k}\": {v}"));
    let wide = router::power(b).map(|n| {
        let net = net(n);
        format!("{{ \"netclass\": \"Power\", \"pattern\": \"{net}\" }}")
    });
    let class = |name: &str, width: f64, priority: i64| {
        format!(
            "{{ \"name\": \"{name}\", \"clearance\": {gap}, \"track_width\": {width}, \"via_diameter\": {d}, \"via_drill\": {hole}, \"priority\": {priority} }}"
        )
    };
    format!(
        r#"{{
  "board": {{ "design_settings": {{
      "rules": {{
{}
      }}
  }} }},
  "net_settings": {{
    "classes": [
      {},
      {}
    ],
    "netclass_patterns": [
      {}
    ],
    "meta": {{ "version": 5 }}
  }},
  "meta": {{ "filename": "{}.kicad_pro", "version": 3 }}
}}
"#,
        rules.join(",\n"),
        class("Default", signal, 2147483647),
        class("Power", power, 0),
        wide.collect::<Vec<_>>().join(",\n      "),
        b.design.name
    )
}
