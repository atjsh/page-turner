//! The printed words on the underside, and whether nobody can take a wrong part or pad for theirs.
use super::{Board, Part, foot::socket};
use crate::P;

/// Another part or pad must be this much farther from a word than its own.
const CLEARLY: f64 = 0.5;

/// x, x, y, y.
type Rect = [f64; 4];
struct Word<'a> {
    text: &'a str,
    r: Rect,
    part: &'a Part,
    /// Its pad, if it names one.
    pad: Option<usize>,
}

fn apart(a: Rect, b: Rect) -> f64 {
    let x = (a[0] - b[1]).max(b[0] - a[1]).max(0.);
    x.hypot((a[2] - b[3]).max(b[2] - a[3]).max(0.))
}
fn round([x, y]: P, [w, h]: P) -> Rect {
    [x - w / 2., x + w / 2., y - h / 2., y + h / 2.]
}
fn middle([a, b, c, d]: Rect) -> P {
    [(a + b) / 2., (c + d) / 2.]
}

fn words(p: &Part) -> Vec<Word<'_>> {
    let word = |text, at, pad| {
        let wide = 0.95 * super::foot::TEXT * str::len(text) as f64;
        let r = round(p.place(at), [wide, super::foot::TEXT]);
        Word {
            text,
            r,
            part: p,
            pad,
        }
    };
    // As many words as pads: each names its pad.
    let each = p.foot.words.len() == p.foot.pads.len();
    let words = p.foot.words.iter().enumerate();
    let words = words.map(|(i, (at, t))| word(*t, *at, each.then_some(i)));
    let name = p.label.map(|at| word(&p.id, at, None));
    words.chain(name).collect()
}
/// Pads, legs and holes.
fn pads(p: &Part) -> Vec<Rect> {
    let f = &p.foot;
    let pads = f.pads.iter().map(|q| (q.at, q.size));
    let leg = socket::SLOT.map(|v| v + 2. * socket::RIM);
    let legs = f.legs.iter().map(|l| (l.1, leg));
    let holes = f.holes.iter().map(|&[x, y, w, h]| ([x, y], [w, h]));
    let all = pads.chain(legs).chain(holes);
    all.map(|(at, size)| round(p.place(at), size)).collect()
}
fn lines(p: &Part) -> impl Iterator<Item = Rect> {
    p.foot.ink.iter().map(|&[a, b]| {
        let (a, b, w) = (p.place(a), p.place(b), super::foot::LINE / 2.);
        let side = |i: usize| [a[i].min(b[i]) - w, a[i].max(b[i]) + w];
        let ([a, b], [c, d]) = (side(0), side(1));
        [a, b, c, d]
    })
}

/// How much nearer a word is to its own part or pad than to the next.
fn lead(w: &Word, parts: &[&Part]) -> f64 {
    let all = parts.iter();
    match w.pad {
        Some(i) => {
            let far = |r: Rect| {
                let ([x, y], [u, v]) = (middle(r), middle(w.r));
                (x - u).hypot(y - v)
            };
            let own = pads(w.part)[i];
            let others = all.flat_map(|p| pads(p)).filter(|r| *r != own).map(far);
            others.fold(f64::MAX, f64::min) - far(own)
        }
        None => {
            let far = |p: &Part| {
                let all = pads(p).into_iter().chain(p.body());
                all.map(|r| apart(w.r, r)).fold(f64::MAX, f64::min)
            };
            let others = all.filter(|p| !std::ptr::eq(**p, w.part)).map(|p| far(p));
            others.fold(f64::MAX, f64::min) - far(w.part)
        }
    }
}

pub fn check(b: &Board) -> Vec<String> {
    // The fields lie on the other side.
    let parts: Vec<_> = b.parts.iter().filter(|p| !p.dome()).collect();
    let words: Vec<_> = parts.iter().flat_map(|p| words(p)).collect();
    let mut out = vec![];
    for (i, w) in words.iter().enumerate() {
        let name = format!("{} of {}", w.text, w.part.id);
        let [x, x2, y, y2] = w.r;
        if ![[x, y], [x2, y], [x2, y2], [x, y2]]
            .iter()
            .all(|p| b.inside(*p))
        {
            out.push(format!("{name} is not on the board"));
        }
        let mut meets = |what: &str, r: Rect, gap: f64| {
            if apart(w.r, r) < gap {
                out.push(format!("{name} meets {what}"));
            }
        };
        for o in &words[i + 1..] {
            meets(o.text, o.r, 0.2);
        }
        for p in &parts {
            pads(p)
                .into_iter()
                .for_each(|r| meets(&format!("a pad of {}", p.id), r, 0.15));
            lines(p).for_each(|r| meets(&format!("a line of {}", p.id), r, 0.15));
            // Under its own part, soldered by hand, a word serves until then.
            let own = std::ptr::eq(*p, w.part) && p.foot.hand;
            if let Some(r) = p.body().filter(|_| !own) {
                meets(&p.id, r, 0.1);
            }
        }
        if lead(w, &parts) < CLEARLY {
            out.push(format!("{name} can be taken for the next one"));
        }
    }
    out
}
