//! cargo run --release -p split-keyboard-120-cad -- prints | check | boards | check-boards | web
use split_keyboard_120_cad::{left, right};

fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[left::DESIGN, right::DESIGN])
}
