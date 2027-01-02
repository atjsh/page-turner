//! The small parts of an SE board for the guides and the website.
use crate::se::Part;
use cad::{M, block, union};
use keyboard_pro::{
    mx::THICK,
    web::{self, SOLDER},
};

const PAD: f64 = 0.03;

/// Pads of all parts on the underside and the small parts themselves.
pub fn fitted(parts: &[Part], low: f64) -> Vec<(&'static str, M)> {
    let mut all = vec![];
    for p in parts {
        let ([x, y], [w, d, high]) = (p.at, p.body);
        let pads = p.pads.iter().filter(|q| !q.n.is_empty()).map(|q| {
            let ([u, v], [a, b]) = (q.at, q.size.map(|n| n / 2.));
            // A leg goes through the board, and solder fills its slot.
            let top = if q.drill.is_some() { THICK + PAD } else { 0. };
            block(
                x + u - a,
                x + u + a,
                y + v - b,
                y + v + b,
                low - PAD,
                low + top,
            )
        });
        all.push((SOLDER, union(&pads.collect::<Vec<_>>())));
        if w == 0. || p.id.starts_with(['J', 'S']) {
            continue;
        }
        // Two ends of solder, unless it has terminals all round.
        let long = w.max(d);
        let [a, b] = [long / 2., w.min(d) / 2.];
        let body = block(-a, a, -b, b, -high, 0.);
        let turn = if d > w { 90. } else { 0. };
        let parts = if p.id.starts_with(['U', 'Y']) {
            vec![("Package", body)]
        } else {
            web::soldered(&p.id, &body, [-a, a, -b, b]).into()
        };
        let place = |q: M| q.rotate(0., 0., turn).translate(x, y, low);
        all.extend(parts.into_iter().map(|(name, q)| (name, place(q))));
    }
    all
}
