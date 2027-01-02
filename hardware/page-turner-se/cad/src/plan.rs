//! Plan of the board for the shared code. There is no matrix, so nothing belongs to its keys.
use crate::{
    case::board_edge,
    se::{P, Part},
};
use keyboard::keys::Key;
pub type Rect = [f64; 4];
pub const DIODE: f64 = 0.;

pub fn edge(_: usize) -> Vec<P> {
    board_edge()
        .into_iter()
        .rev()
        .map(|[x, y]| [-x, y])
        .collect()
}
pub fn cuts(_: usize, _: f64) -> Vec<Vec<P>> {
    vec![]
}
/// Strips along the edge that the router leaves free, as it keeps less than 0.3 from the edge itself.
pub fn notches(r: usize) -> Vec<Rect> {
    let p = edge(r);
    let sides = p.iter().zip(p.iter().cycle().skip(1));
    let straight = sides.filter(|(a, b)| (a[0] - b[0]).abs().min((a[1] - b[1]).abs()) < 1e-6);
    straight
        .map(|(a, b)| {
            let side = |k: usize| [a[k].min(b[k]) - 0.167, a[k].max(b[k]) + 0.167];
            let ([x, x2], [y, y2]) = (side(0), side(1));
            [x, x2, y, y2]
        })
        .collect()
}
pub fn stand(_: &Key) -> Vec<Rect> {
    vec![]
}
pub fn housing(_: &Key) -> Vec<Rect> {
    vec![]
}
pub fn stabilisers(_: &Key, _: usize) -> Vec<Part> {
    vec![]
}
pub fn switch(_: usize, _: &Key, _: usize, _: usize) -> Part {
    unreachable!()
}
pub fn diode(_: usize, _: &Key) -> [f64; 3] {
    unreachable!()
}
