//! The board for the shared code of the wired keyboards: one board without a matrix.
use crate::case;
pub use crate::se::P;
use keyboard::keys::Key;
use std::path::PathBuf;

pub const SOLID: usize = 2;
pub const USB: [f64; 3] = [0.; 3];
pub const MOUTH: [f64; 3] = [case::MOUTH; 3];
pub const LINK: [f64; 3] = [0.; 3];
pub const RIM: f64 = 0.;
pub const SCREW_HOLE: f64 = 0.;
pub const SCREWS: [&[P]; 3] = [&[]; 3];
pub const TOOL_HOLE: f64 = 1.152;
pub const TOOLING: [[P; 3]; 3] = [[[-16.3, -12.2], [16.3, -12.2], [10.6, 13.9]]; 3];
pub fn side(_: usize) -> &'static str {
    "board"
}
pub fn root(_: usize) -> PathBuf {
    case::here().join("..")
}
pub fn real(_: usize) -> impl Iterator<Item = &'static Key> {
    [].into_iter()
}
pub fn matrix(_: usize) -> anyhow::Result<Vec<(usize, String, usize, usize)>> {
    Ok(vec![])
}
