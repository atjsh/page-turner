//! Electronics of the Solid Keyboard SE with the two switches of Page Turner Air instead of a matrix.
//! x and y as in KiCad, where the board is seen from below: the controller is on its back.
use crate::{board::SOCKET, case::KEY};
use keyboard_pro::board::foot;
#[path = "../../../keyboard-se/core.rs"]
mod shared;
pub use shared::*;

pub const KEYS: [(&str, &str, f64); 2] = [("SW2", "LEFT", KEY), ("SW3", "RIGHT", -KEY)];

/// The sockets and the bare pads for a probe.
pub fn front(p: &Part) -> bool {
    p.id.starts_with("TP") || KEYS.iter().any(|k| k.0 == p.id)
}

/// A switch in its socket as on the Pro keyboards: holes, lands, nets.
fn switch((id, name, x): (&str, &'static str, f64)) -> Part {
    let f = foot::mx(foot::Socket::Usual);
    let [u, v] = [-f.middle[0], f.middle[1]];
    let pad = |q: &foot::Pad| Pad {
        n: q.n,
        net: match q.n {
            "1" => name,
            "2" => "GND",
            _ => "",
        },
        at: [-q.x - u, q.y - v],
        size: [q.w, q.h],
        drill: q.n.is_empty().then_some([q.w; 2]),
    };
    Part {
        id: id.into(),
        value: name,
        foot: "MX_hand",
        // Soldered by hand, without paste.
        lcsc: "",
        mpn: SOCKET,
        at: [x + u, v],
        body: [0., 0., 1.85],
        pads: f.pads.iter().map(pad).collect(),
    }
}

pub fn solid(centre: P, port: P) -> Vec<Part> {
    let mut parts = shared::solid(centre, port);
    for p in &mut parts {
        for q in &mut p.pads {
            q.net = match q.net {
                "S0" => "LEFT",
                "S1" => "RIGHT",
                n if n.len() == 2 && n.starts_with(['S', 'C']) && n != "CS" => "",
                n => n,
            };
        }
    }
    parts.extend(KEYS.map(switch));
    parts
}
