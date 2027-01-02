//! The parts as they stand in the case. x to the right and y to the USB port, seen from the keys.
use crate::{
    board,
    places::SOLID,
    se::{self, P, Pad, Part},
};
use std::sync::LazyLock;

/// The BOOT button, under a hole in the deck. It is within reach once the left keycap is off.
pub fn boot() -> P {
    let all = all();
    all.iter().find(|p| p.id == se::BUTTON).unwrap().at
}

static BOARD: LazyLock<Vec<Part>> = LazyLock::new(|| {
    let mut parts = board::electronics(SOLID);
    for p in &mut parts {
        p.at[0] = -p.at[0];
        for q in &mut p.pads {
            q.at[0] = -q.at[0];
        }
    }
    parts
});
/// The parts on the upper side.
pub fn all() -> Vec<Part> {
    let upper = BOARD.iter().filter(|p| !se::front(p));
    upper.cloned().collect()
}
/// Bare pads for a probe, on the lower side.
pub fn probes() -> Vec<Part> {
    let bare = BOARD.iter().filter(|p| p.id.starts_with("TP"));
    bare.cloned().collect()
}
/// Holes and lands of a switch, `SW2` on the left or `SW3`.
pub fn switch(key: &str) -> Vec<Pad> {
    let p = BOARD.iter().find(|p| p.id == key).unwrap();
    let pads = p.pads.iter().cloned();
    pads.map(|q| Pad {
        at: [p.at[0] + q.at[0], p.at[1] + q.at[1]],
        ..q
    })
    .collect()
}
