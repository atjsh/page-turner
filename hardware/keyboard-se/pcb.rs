//! Four layers. Outer layers for routes, In2 uninterrupted ground and In1 for 3V3.
use super::se::{P, Part, front};
use super::sheet;
use keyboard_pro::board::{
    jlc,
    router::Tracks,
    text::{n, uuid},
};
use std::collections::BTreeMap;
#[path = "foot.rs"]
mod foot;
use foot::at;
pub use foot::{LIB, TABLE};

/// The land pattern for the library.
pub fn footprint(p: &Part) -> String {
    let mut p = p.clone();
    if front(&p) {
        p.pads.iter_mut().for_each(|q| q.at[1] = -q.at[1]);
    }
    foot::footprint(&p)
}

pub struct Board<'a> {
    pub name: &'a str,
    pub edge: &'a [P],
    pub cuts: &'a [Vec<P>],
    pub parts: &'a [Part],
    pub keepouts: &'a [[f64; 4]],
    /// Text for the hands: its middle, and whether it is on the side of the parts.
    pub names: Vec<(String, P, bool)>,
}

pub fn frame([x, y]: P) -> P {
    [x - 20., 120. - y]
}

pub const PROJECT: &str = r#"{
 "board":{"design_settings":{"rules":{
   "min_clearance":0.13,"min_copper_edge_clearance":0.3,"min_hole_clearance":0.2,
   "min_hole_to_hole":0.25,"min_track_width":0.13,"min_through_hole_diameter":0.2,
   "min_via_annular_width":0.12,"min_via_diameter":0.45,
   "solder_mask_to_copper_clearance":0
 }}},
 "net_settings":{"classes":[{"name":"Default","clearance":0.13,"track_width":0.15,"via_diameter":0.45,"via_drill":0.2,"priority":2147483647}],"meta":{"version":5}},
 "meta":{"version":3}
}
"#;

const HEAD: &str = r#"(kicad_pcb (version 20260206) (generator "gen") (generator_version "10.0")
  (general (thickness 1.6) (legacy_teardrops no)) (paper "A3")
  (layers
    (0 "F.Cu" signal) (4 "In1.Cu" power) (6 "In2.Cu" power) (2 "B.Cu" signal)
    (13 "F.Paste" user) (15 "B.Paste" user)
    (5 "F.SilkS" user "F.Silkscreen") (7 "B.SilkS" user "B.Silkscreen") (1 "F.Mask" user) (3 "B.Mask" user)
    (25 "Edge.Cuts" user) (27 "Margin" user)
    (31 "F.CrtYd" user "F.Courtyard") (29 "B.CrtYd" user "B.Courtyard") (35 "F.Fab" user) (33 "B.Fab" user)
  )
  (setup (pad_to_mask_clearance 0) (tenting (front yes) (back yes)))
"#;
fn rect([a, b, c, d]: [f64; 4]) -> [P; 4] {
    [[a, c], [b, c], [b, d], [a, d]]
}
fn polygon(points: &[P]) -> String {
    points.iter().map(|&p| format!(" (xy {})", at(p))).collect()
}

impl Board<'_> {
    pub fn pcb(&self, t: &Tracks) -> String {
        let mut s = HEAD.to_string();
        let id = |word: &str, i| uuid(&format!("{}/{word}/{i}", self.name));
        for p in self.parts {
            s += &if front(p) {
                foot::front(p, self.name)
            } else {
                foot::write(p, Some(self.name))
            };
        }
        let mut count = 0;
        for path in std::iter::once(self.edge).chain(self.cuts.iter().map(Vec::as_slice)) {
            for (&a, &b) in path.iter().zip(path.iter().cycle().skip(1)) {
                if a == b {
                    continue;
                }
                s += &format!(
                    "  (gr_line (start {}) (end {}) (stroke (width 0.05) (type default)) (layer \"Edge.Cuts\") (uuid \"{}\"))\n",
                    at(a),
                    at(b),
                    id("edge", count)
                );
                count += 1;
            }
        }
        for (i, &r) in self.keepouts.iter().enumerate() {
            s += &format!(
                "  (zone (layers \"F.Cu\" \"In1.Cu\" \"In2.Cu\" \"B.Cu\") (uuid \"{}\") (hatch edge 0.5) (connect_pads (clearance 0)) (min_thickness 0.15) (keepout (tracks not_allowed) (vias not_allowed) (pads allowed) (copperpour not_allowed) (footprints allowed)) (fill (thermal_gap 0.5) (thermal_bridge_width 0.5)) (polygon (pts{})))\n",
                id("keep", i),
                polygon(&rect(r))
            );
        }
        for (i, (text, p, parts)) in self.names.iter().enumerate() {
            let (layer, side) = if *parts {
                ("B.SilkS", " (justify mirror)")
            } else {
                ("F.SilkS", "")
            };
            s += &format!(
                "  (gr_text \"{text}\" (at {} 0) (layer \"{layer}\") (uuid \"{}\") (effects (font (size 1.1 0.7) (thickness 0.13)){side}))\n",
                at(*p),
                id("name", i)
            );
        }
        for (i, (layer, net)) in [("In1.Cu", "3V3"), ("In2.Cu", "GND")]
            .into_iter()
            .enumerate()
        {
            s += &format!(
                "  (zone (net \"/{net}\") (layer \"{layer}\") (uuid \"{}\") (hatch edge 0.5) (connect_pads yes (clearance 0.18)) (min_thickness 0.15) (fill yes (thermal_gap 0.3) (thermal_bridge_width 0.3)) (polygon (pts{})))\n",
                id("plane", i),
                polygon(self.edge)
            );
        }
        for (i, w) in t.wires.iter().enumerate() {
            s += &format!(
                "  (segment (start {}) (end {}) (width {}) (layer \"{}\") (net \"/{}\") (uuid \"{}\"))\n",
                at(w.from),
                at(w.to),
                n(w.width),
                w.layer,
                w.net,
                id("w", i)
            );
        }
        for (i, (net, p)) in t.vias.iter().enumerate() {
            s += &format!(
                "  (via (at {}) (size 0.45) (drill 0.2) (layers \"F.Cu\" \"B.Cu\") (net \"/{net}\") (uuid \"{}\"))\n",
                at(*p),
                id("v", i)
            );
        }
        s + ")\n"
    }
    pub fn bom(&self) -> String {
        jlc::list(
            self.parts
                .iter()
                .filter(|p| !p.lcsc.is_empty())
                .map(|p| [&p.id, p.mpn, p.foot, p.lcsc]),
        )
    }
    pub fn positions(&self, turn: fn(&Part) -> i32) -> String {
        let mut s = String::from("Designator,Mid X,Mid Y,Layer,Rotation\n");
        for p in self.parts.iter().filter(|p| !p.lcsc.is_empty()) {
            let [x, y] = p.at;
            s += &format!(
                "{},{:.3}mm,{:.3}mm,Bottom,{}\n",
                p.id,
                x + 20.,
                y - 120.,
                turn(p)
            );
        }
        s
    }

    /// Freerouting sees the two signal layers. Through vias also touch the inner pours in KiCad.
    pub fn dsn(&self, t: &Tracks) -> String {
        let um = |x: f64| (x * 1000.).round() as i64;
        let xy = |[x, y]: P| format!(" {} {}", um(x), um(y));
        let layers = ["F.Cu", "B.Cu"];
        let mut s = format!(
            "(pcb {}\n (parser (string_quote \") (space_in_quoted_tokens on) (host_cad gen) (host_version 1))\n (resolution um 10) (unit um)\n (structure (layer F.Cu (type signal)) (layer B.Cu (type signal))\n",
            self.name
        );
        let mut place = String::new();
        let mut images = String::new();
        let mut stacks = BTreeMap::new();
        let mut nets = BTreeMap::<&str, String>::new();
        let points = |a: &[P]| {
            a.iter()
                .copied()
                .chain(std::iter::once(a[0]))
                .map(xy)
                .collect::<String>()
        };
        s += &format!("  (boundary (path pcb 0{}))\n", points(self.edge));
        for (i, poly) in self.cuts.iter().enumerate() {
            for layer in layers {
                s += &format!(
                    "  (keepout c{i}{layer} (polygon {layer} 350{}))\n",
                    points(poly)
                );
            }
        }
        for (i, &[x, x2, y, y2]) in self.keepouts.iter().enumerate() {
            for layer in layers {
                s += &format!(
                    "  (keepout k{i}{layer} (rect {layer}{}{}))\n",
                    xy([x, y]),
                    xy([x2, y2])
                );
            }
        }
        for p in self.parts {
            let id = &p.id;
            let mut pins = String::new();
            for (i, q) in p.pads.iter().enumerate() {
                if q.n.is_empty() {
                    let [x, y] = [p.at[0] + q.at[0], p.at[1] + q.at[1]];
                    for layer in layers {
                        let [w, h] = q.size.map(|v| v / 2. + 0.1);
                        let shape = if w == h {
                            format!("circle {layer} {}{}", um(2. * w), xy([x, y]))
                        } else {
                            format!("rect {layer}{}{}", xy([x - w, y - h]), xy([x + w, y + h]))
                        };
                        s += &format!("  (keepout {id}_{i}{layer} ({shape}))\n");
                    }
                    continue;
                }
                let [w, h] = q.size.map(|v| um(v / 2.));
                let through = q.drill.is_some();
                let (end, side) = match (through, front(p)) {
                    (true, _) => ("T1", ""),
                    (_, false) => ("T0", "B.Cu"),
                    (_, true) => ("F", "F.Cu"),
                };
                let stack = format!("P{w}x{h}{end}");
                let shape = |l: &str| format!("(shape (rect {l} -{w} -{h} {w} {h}))");
                stacks.insert(
                    stack.clone(),
                    if through {
                        layers.map(shape).join(" ")
                    } else {
                        shape(side)
                    },
                );
                pins += &format!(" (pin {stack} {i}{})", xy(q.at));
                if !q.net.is_empty() {
                    *nets.entry(q.net).or_default() += &format!(" {id}-{i}");
                }
            }
            if pins.is_empty() {
                continue;
            }
            images += &format!("  (image I{id}{pins})\n");
            place += &format!("  (component I{id} (place {id}{} front 0))\n", xy(p.at));
        }
        s += &format!(
            "  (via Via) (rule (width 150) (clearance 135) (clearance 300 (type default_board_edge))))\n (placement\n{place} )\n (library\n{images}"
        );
        for (name, shape) in stacks {
            s += &format!("  (padstack {name} {shape} (attach off))\n");
        }
        s += "  (padstack Via (shape (circle F.Cu 450)) (shape (circle B.Cu 450)) (attach off))\n )\n (network\n";
        for (net, pins) in &nets {
            s += &format!("  (net \"{net}\" (pins{pins}))\n");
        }
        let power = [
            "3V3", "GND", "5V", "1V1", "OUT", "VBUS1", "FEED", "RING2", "SERVICE",
        ];
        // The right half feeds the link from the opposite end of the board.
        let feeder = self.name == "right";
        if feeder {
            s += "  (class feeder \"5V\" (circuit (use_via Via)) (rule (width 500) (clearance 160)))\n";
        }
        for (class, width, wide) in [("signal", 150, false), ("power", 200, true)] {
            let members = nets
                .keys()
                .filter(|n| power.contains(n) == wide && !(feeder && **n == "5V"))
                .map(|n| format!(" \"{n}\""))
                .collect::<String>();
            s += &format!(
                "  (class {class}{members} (circuit (use_via Via)) (rule (width {width}) (clearance 135)))\n"
            );
        }
        s += " )\n (wiring\n";
        for w in &t.wires {
            s += &format!(
                "  (wire (path {} {}{}{}) (net \"{}\") (type protect))\n",
                w.layer,
                um(w.width),
                xy(w.from),
                xy(w.to),
                w.net
            );
        }
        for (net, p) in &t.vias {
            s += &format!("  (via Via{} (net \"{net}\") (type protect))\n", xy(*p));
        }
        s + " )\n)\n"
    }
}
