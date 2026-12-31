//! The printed words on the underside, and whether nobody can take a wrong pad for them.
use super::{
    Board, Part, far,
    foot::{Kind, TIE, wires},
};
use crate::P;

/// A word on the underside with its place on the board.
pub struct Word {
    pub text: String,
    pub at: P,
    pub size: f64,
    /// Dark letters in a white field.
    pub strong: bool,
    /// The pad it names.
    pub pad: Option<P>,
}

/// JLCPCB prints no smaller letters and no thinner lines.
const LEAST: P = [1.0, 0.15];
/// Another pad must be this much farther from a name than its own.
const CLEARLY: f64 = 0.5;

impl Word {
    pub fn thick(&self) -> f64 {
        (self.size * 0.16).max(LEAST[1])
    }
    fn width(&self) -> f64 {
        0.95 * self.size * self.text.len() as f64
    }
    /// x, x, y, y with its field.
    pub fn rect(&self) -> [f64; 4] {
        let field = if self.strong { 0.23 } else { 0. };
        let (w, h) = (self.width() / 2. + field, self.size / 2. + field);
        let [x, y] = self.at;
        [x - w, x + w, y - h, y + h]
    }
}

/// The words of a part, places in its frame.
fn of(b: &Board, p: &Part) -> Vec<Word> {
    let word = |text: &str, at: P| Word {
        text: text.into(),
        at,
        size: 1.0,
        strong: false,
        pad: None,
    };
    let named = |words: &[&str], y: f64| {
        let pads = words.iter().zip(&p.foot.pads);
        let of = |(t, q): (&&str, &super::foot::Pad)| Word {
            pad: Some([q.x, q.y]),
            ..word(t, [q.x, y])
        };
        pads.map(of).collect()
    };
    match p.foot.name {
        t if t.starts_with("MX") => {
            let key = b.keys.iter().find(|k| k.at == p.at);
            let other = key.and_then(|k| b.design.names.iter().find(|n| n.0 == k.id));
            let text = p.value.replace("Bracket", "Br").replace("Backs", "Bs");
            vec![word(&text, [other.map_or(3.6, |n| n.1), -3.9])]
        }
        // The keys' diodes have no name, only their bar.
        "SOD-123" if p.id.len() > 3 => vec![],
        "SOD-123" | "R_0805" | "C_0805" | "C_1206" | "F_1206" | "SOT-23_under" => {
            // To the rear, but not under the sockets of the next row.
            let front = p.at[1] < super::SUPPLY - 1.;
            let y = if front || p.turn == 180. { -2.4 } else { 2.4 };
            vec![word(&p.id, [0., y])]
        }
        "SMD-4P_under" => vec![word(&p.id, [-5.9, 0.])],
        "Adafruit_4396_wires" => named(&["V", "A5", "B5", "G"], 1.6),
        "Cell_wires_plus_left" | "Cell_wires_minus_left" => named(&["+", "-"], 1.7),
        "SSSS811101_under" => vec![word("ON", [-5.6, 1.0])],
        t if t == b.design.module.foot => {
            let name = |(_, text, [x, y], side): (_, &str, P, f64)| {
                let strong = ["5V", "G"].contains(&text);
                let mut w = Word {
                    size: if strong { 1.2 } else { 1.0 },
                    strong,
                    pad: Some([x, y]),
                    ..word(text, [0., 0.])
                };
                let gap = if strong { 0. } else { 0.1 };
                w.at = [x + side * (TIE[1] + gap + w.rect()[1]), y];
                w
            };
            wires(&b.design.module).into_iter().map(name).collect()
        }
        _ => vec![],
    }
}

pub fn words(b: &Board) -> Vec<Word> {
    let placed = |p: &Part, w: Word| Word {
        at: p.place(w.at),
        pad: w.pad.map(|q| p.place(q)),
        ..w
    };
    let parts = b.parts.iter();
    parts
        .flat_map(|p| of(b, p).into_iter().map(|w| placed(p, w)))
        .collect()
}

/// Distance of two rectangles.
fn apart(a: [f64; 4], b: [f64; 4]) -> f64 {
    let x = (a[0] - b[1]).max(b[0] - a[1]).max(0.);
    x.hypot((a[2] - b[3]).max(b[2] - a[3]).max(0.))
}
fn distance(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Each name belongs to its own pad: that one is clearly the nearest, or a line joins the two and meets no other.
fn mistaken(words: &[Word], pads: &[(P, f64)], lines: &[[P; 2]]) -> Vec<String> {
    let wrong = |w: &&Word| {
        let Some(own) = w.pad else { return false };
        let others = || pads.iter().filter(|p| distance(p.0, own) > 0.01);
        let clear = others().all(|p| distance(p.0, w.at) - distance(own, w.at) >= CLEARLY);
        let tied = lines.iter().any(|&[a, b]| {
            let meets = |a: P, b: P| {
                let r = pads.iter().find(|p| distance(p.0, own) < 0.01);
                distance(a, own) < r.map_or(0., |p| p.1) + 0.2 && far(&w.rect(), b) < 0.2
            };
            let free = |p: &(P, f64)| {
                let along = (0..=20).map(|i| f64::from(i) / 20.);
                let mut on = along.map(|t| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
                on.all(|q| distance(q, p.0) > p.1 + 0.2)
            };
            (meets(a, b) || meets(b, a)) && others().all(free)
        });
        !clear && !tied
    };
    let wrong = words.iter().filter(wrong);
    wrong
        .map(|w| format!("the name {} can be taken for another pad", w.text))
        .collect()
}

/// Every word can be printed and read, and names the right pad.
pub fn check(b: &Board) -> Vec<String> {
    let words = words(b);
    let mut out = vec![];
    let mut solid = vec![];
    for p in &b.parts {
        for q in &p.foot.pads {
            solid.push((format!("a pad of {}", p.id), p.rect(q.rect())));
        }
        for &[a, b, c, d, _] in &p.foot.under {
            solid.push((p.id.clone(), p.rect([a, b, c, d])));
        }
    }
    solid.extend(b.slots.iter().map(|s| ("a slot".to_owned(), *s)));
    for (i, w) in words.iter().enumerate() {
        let r = w.rect();
        let others = words[i + 1..].iter().map(|o| (&o.text, o.rect()));
        let all = solid.iter().map(|(n, q)| (n, *q)).chain(others);
        for (name, q) in all.filter(|(_, q)| apart(r, *q) < 0.1) {
            out.push(format!(
                "{} at {:.1?} meets {name} at {q:.1?}",
                w.text, w.at
            ));
        }
        if !super::inside(&b.edge, [r[0], w.at[1]]) || !super::inside(&b.edge, [r[1], w.at[1]]) {
            out.push(format!("{} is not on the board", w.text));
        }
        if w.size < LEAST[0] || w.thick() < LEAST[1] {
            out.push(format!("{} is too small to print", w.text));
        }
    }
    let silk = b
        .parts
        .iter()
        .flat_map(|p| p.foot.silk.iter().map(move |l| (p, l)));
    let thin = silk.clone().filter(|(_, l)| l.3 < LEAST[1]);
    out.extend(thin.map(|(p, _)| format!("a printed line of {} is too thin", p.id)));
    let hand = b.parts.iter().filter(|p| p.lcsc.is_empty());
    let pads = hand.flat_map(|p| {
        let pads = p.foot.pads.iter().filter(|q| q.kind != Kind::Bare);
        pads.map(|q| (p.place([q.x, q.y]), q.w / 2.))
    });
    let lines: Vec<_> = silk.map(|(p, l)| [p.place(l.1), p.place(l.2)]).collect();
    out.extend(mistaken(&words, &pads.collect::<Vec<_>>(), &lines));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(x: f64) -> [Word; 1] {
        [Word {
            text: "5V".into(),
            at: [x, 0.],
            size: 1.0,
            strong: false,
            pad: Some([0., 0.]),
        }]
    }
    const PADS: [(P, f64); 2] = [([0., 0.], 0.65), ([3.1, 0.], 0.65)];

    #[test]
    fn between_two_pads() {
        assert_eq!(mistaken(&name(1.5), &PADS, &[]).len(), 1);
        assert!(mistaken(&name(1.25), &PADS, &[]).is_empty());
    }
    #[test]
    fn line_to_the_pad() {
        let word = name(2.4);
        assert!(
            mistaken(
                &word,
                &[PADS[0], ([4.6, 0.], 0.65)],
                &[[[0.7, 0.], [1.3, 0.]]]
            )
            .is_empty()
        );
        // To the wrong pad, and over another one.
        assert_eq!(
            mistaken(&name(1.5), &PADS, &[[[2.4, 0.], [2.3, 0.]]]).len(),
            1
        );
        let beyond = name(5.);
        assert_eq!(mistaken(&beyond, &PADS, &[[[0.7, 0.], [4., 0.]]]).len(), 1);
    }
}
