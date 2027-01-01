//! The plan in full size for a printer: pages of A4 on their side.
use super::draw::*;
use super::picture::{Kind, PART};
use super::*;

const PAPER: P = [297., 210.];
/// Where two pages of one piece meet, and how far each goes beyond it.
const JOIN: f64 = 143.;
const OVER: [f64; 2] = [14., 28.];
/// Nothing is printed nearer to the edge of the paper.
const MARGIN: f64 = 12.;

/// A line of 100 mm to check the scale.
fn bar(d: &mut Drawing, [x, y]: P, upright: bool) {
    let p = |a: f64, b: f64| {
        if upright {
            [x + b, y + a]
        } else {
            [x + a, y + b]
        }
    };
    d.path(&[p(0., 0.), p(100., 0.)], line(0.25, BLACK));
    for a in [0., 100.] {
        d.path(&[p(a, -2.), p(a, 2.)], line(0.25, BLACK));
    }
    let at = if upright { [x, y + 50.] } else { [x + 50., y] };
    d.rect(
        [at[0] - 9., at[0] + 9., at[1] - 2.5, at[1] + 2.5],
        fill(WHITE),
    );
    d.text(at, 4., "100 mm");
}

impl Plan<'_> {
    pub fn print(&self, title: &str) -> Result<Vec<u8>> {
        let low = -6.;
        let parts = [
            [-9., JOIN + OVER[0], low, 128.],
            [JOIN - OVER[1], PART + 8., low, 128.],
            [PART - 4., 434., low, 128.],
        ];
        let whole = self.halves.len() == 1;
        let pages = parts.iter().enumerate().map(|(i, part)| {
            let mut d = Drawing::default();
            self.ground(&mut d, Kind::Korean, true);
            self.lines(&mut d, "123456789", 0.5);
            self.targets(&mut d);
            let [x, y] = self.single[0].from;
            d.disc([x - SQUARE, y + 3.], 2.5, false, &self.last());
            if whole && i < 2 {
                d.path(&[[JOIN, low], [JOIN, 128.]], line(0.15, BLACK));
                for y in [low + 3., 125.] {
                    d.path(&[[JOIN - 6., y], [JOIN + 6., y]], line(0.25, BLACK));
                    d.circle([JOIN, y], 2., line(0.25, BLACK));
                }
            }
            d.page(*part, PAPER, |d, [left, low]| {
                bar(d, [left + MARGIN + 30., low + MARGIN + 6.], false);
                bar(d, [left + MARGIN + 6., low + MARGIN + 30.], true);
                let text = format!("{title}   {} / {}", i + 1, parts.len());
                d.text([left + PAPER[0] - 70., low + MARGIN + 6.], 4., &text);
            })
        });
        Ok(pdf(title, PAPER, &pages.collect::<Vec<_>>()))
    }
}
