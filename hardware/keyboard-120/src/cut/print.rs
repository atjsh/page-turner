//! The plan in full size for a printer: pages of A4 on their side.
use super::draw::*;
use super::picture::Kind;
use super::*;

const PAPER: P = [297., 210.];
/// Nothing is printed nearer to the edge of the paper, but for the long side of the sheet, which fills the page.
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
        d.path(&[p(a, -1.5), p(a, 1.5)], line(0.25, BLACK));
    }
    if upright {
        return d.text([x + 6., y + 104.5], 4., "100 mm");
    }
    let at = [x + 50., y];
    d.rect(
        [at[0] - 9., at[0] + 9., at[1] - 2.5, at[1] + 2.5],
        fill(WHITE),
    );
    d.text(at, 4., "100 mm");
}

impl Plan<'_> {
    /// Where the foil is scratched: between the rows, but not along a cut. x, x, y.
    pub fn scratches(&self) -> Vec<[f64; 3]> {
        let [low, mid, high] = ROWS;
        let all = [[LEFT, BACK, high], [OPEN, RIGHT, mid], [OPEN, SHIFT, low]];
        let [out, inner] = BETWEEN;
        let parted = self.halves.len() == 2;
        let split = |[a, b, y]: [f64; 3]| match parted && y != mid {
            true => vec![[a, inner, y], [out, b, y]],
            false => vec![[a, b, y]],
        };
        all.into_iter().flat_map(split).collect()
    }
    pub fn print(&self, title: &str) -> Result<Vec<u8>> {
        let (low, high) = (-6., 128.);
        let parts = [[-4., 290., low, high], [RIGHT - 4., 434., low, high]];
        let pages = parts.iter().enumerate().map(|(i, part)| {
            let mut d = Drawing::default();
            self.ground(&mut d, Kind::Korean);
            for [x, end, y] in self.scratches() {
                d.path(&[[x, y], [end, y]], line(0.2, BLACK));
            }
            self.lines(&mut d, "123456", 0.5);
            self.targets(&mut d);
            self.mark_singles(&mut d, 2.);
            if i == 0 {
                bar(&mut d, [-2., 20.], true);
            }
            d.page(*part, PAPER, |d, [left, low]| {
                bar(d, [left + MARGIN + 30., low + MARGIN + 6.], false);
                if i == 1 {
                    bar(d, [left + MARGIN + 6., low + MARGIN + 30.], true);
                }
                let text = format!("{title}   {} / {}", i + 1, parts.len());
                d.text([left + PAPER[0] - 70., low + MARGIN + 6.], 4., &text);
            })
        });
        Ok(pdf(title, PAPER, &pages.collect::<Vec<_>>()))
    }
}
