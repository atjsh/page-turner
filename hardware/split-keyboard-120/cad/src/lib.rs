//! The two halves of Split Keyboard 120, which its wired variant takes over.
pub mod left;
pub mod right;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
/// The keys are those of Split Keyboard Air.
const KEYS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../split-keyboard-air/enclosure/keys.csv"
);
