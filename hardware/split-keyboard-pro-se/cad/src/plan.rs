//! MX land patterns and Cherry stabilisers as on the wireless Pro.
use crate::{
    board::{PLACED, SOCKET, bare, net},
    places::*,
    se::{Pad, Part},
};
use keyboard::{keys::Key, rot};
use keyboard_pro::board::foot::{self, Socket};
pub type Rect = [f64; 4];
pub const DIODE: f64 = 1.35;

pub fn switch(r: usize, k: &Key, n: usize, col: usize) -> Part {
    let f = foot::mx(
        if matches!((r, k.id.as_str()), (0, "L35") | (1 | SOLID, "R08")) {
            Socket::Cell
        } else {
            Socket::Usual
        },
    );
    let mid = rot(f.middle, k.turn);
    let pads = f
        .pads
        .iter()
        .map(|q| {
            let [x, y] = rot([q.x, q.y], k.turn);
            let at = [x - mid[0], y - mid[1]];
            if q.n.is_empty() {
                return bare(at, q.w);
            }
            let size = if k.turn % 180 == 0 {
                [q.w, q.h]
            } else {
                [q.h, q.w]
            };
            Pad {
                n: q.n,
                at,
                size,
                drill: None,
                net: if q.n == "1" {
                    net(format!("C{col}"))
                } else {
                    net(format!("K_{}", k.id))
                },
            }
        })
        .collect();
    Part {
        id: format!("SW{n}"),
        value: net(k.name.clone()),
        foot: match (k.turn, f.name) {
            (0, "MX_Kailh_beside_cell") => "MX_short_0",
            (180, "MX_Kailh_beside_cell") => "MX_short_180",
            (180, _) => "MX_180",
            (0, _) => "MX_0",
            (90, _) => "MX_90",
            _ => unreachable!(),
        },
        mpn: SOCKET,
        lcsc: PLACED,
        at: [k.stem[0] + mid[0], k.stem[1] + mid[1]],
        body: [0., 0., 1.85],
        pads,
    }
}
pub fn stabilisers(k: &Key, n: usize) -> Vec<Part> {
    let y = k.stem[1];
    let f = foot::stabiliser(y < 15.);
    k.stabiliser
        .into_iter()
        .flatten()
        .zip(["A", "B"])
        .map(|(x, end)| Part {
            id: format!("ST{n}{end}"),
            value: f.name,
            foot: f.name,
            lcsc: "",
            mpn: "",
            at: [x, y],
            body: [0.; 3],
            pads: f.pads.iter().map(|p| bare([p.x, p.y], p.w)).collect(),
        })
        .collect()
}
pub fn housing(k: &Key) -> Vec<Rect> {
    foot::mx(Socket::Usual)
        .under
        .iter()
        .map(|&[a, b, c, d, _]| {
            let [x, y] = k.stem;
            let [a, c] = rot([a, c], k.turn);
            let [b, d] = rot([b, d], k.turn);
            [x + a.min(b), x + a.max(b), y + c.min(d), y + c.max(d)]
        })
        .collect()
}
pub fn stand(k: &Key) -> Vec<Rect> {
    k.stabiliser
        .into_iter()
        .flatten()
        .flat_map(|x| {
            let y = k.stem[1];
            [y - 6.985, y + 8.255].map(|y| [x - 2., x + 2., y - 2., y + 2.])
        })
        .collect()
}
pub fn edge(r: usize) -> Vec<P> {
    let w = design(r).width();
    let (l, e) = (2.5, w - 2.5);
    let mut out = vec![[l, 3.]];
    for x in real(r)
        .filter(|k| k.stem[1] < 15.)
        .flat_map(|k| k.stabiliser)
        .flatten()
    {
        let mut slot = keyboard_pro::board::front_slot(x);
        slot.reverse();
        out.extend(slot);
    }
    out.push([e, 3.]);
    if r == 0 {
        let (x, y) = (USB[r] - 1.4, MOUTH[r]);
        out.extend([[e, y - 5.7], [x, y - 5.7], [x, y + 5.7], [e, y + 5.7]]);
    }
    out.extend([[e, REAR - 1.], [e - 1., REAR]]);
    let mut notches = vec![];
    if r != 0 {
        notches.push([USB[r], 5.6, 93.]);
    }
    if r != SOLID {
        notches.push([LINK[r], 2.9, RIM - 3.05]);
    }

    notches.sort_by(|a, b| b[0].total_cmp(&a[0]));
    for [x, h, y] in notches {
        out.extend([[x + h, REAR], [x + h, y], [x - h, y], [x - h, REAR]]);
    }
    out.extend([[l + 1., REAR], [l, REAR - 1.]]);
    out
}
pub fn cuts(_: usize, _: f64) -> Vec<Vec<P>> {
    vec![]
}
pub fn diode(r: usize, k: &Key) -> [f64; 3] {
    let [x, y] = k.stem;
    if r == 1 && k.id == "R01" {
        return [14., 82., 90.];
    }
    if r == 0 {
        match k.id.as_str() {
            "L06" => return [118.4, 75., 0.],
            "L15" => return [126.5, 64., 0.],
            "L25" => return [134., 43.4, 90.],
            _ => {}
        }
    }
    if r == SOLID {
        match k.id.as_str() {
            "L00" => return [5., 75., 90.],
            "L01" => return [30., 75., 0.],
            "L10" => return [28., 66.675, 90.],
            "R07" => return [251.7, 75.6, 0.],
            _ => {}
        }
    }
    keyboard_pro::board::diode_at(design(r), &k.id, [x, y])
}
pub fn notches(_: usize) -> Vec<Rect> {
    vec![]
}
