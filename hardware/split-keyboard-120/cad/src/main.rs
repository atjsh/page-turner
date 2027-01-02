//! cargo run --release -p split-keyboard-120-cad -- prints | check | boards | check-boards | web
mod left;
mod right;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
/// The keys are those of Split Keyboard Air.
const KEYS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../split-keyboard-air/enclosure/keys.csv"
);

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[left::DESIGN, right::DESIGN])
}
