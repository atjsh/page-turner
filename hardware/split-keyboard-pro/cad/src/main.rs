//! cargo run --release -p split-keyboard-pro-cad -- prints | check | boards | check-boards | web | guide
mod left;
mod right;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn main() -> anyhow::Result<()> {
    keyboard_pro::cli::run(&[left::DESIGN, right::DESIGN])
}
