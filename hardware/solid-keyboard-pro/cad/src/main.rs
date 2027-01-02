//! cargo run --release -p solid-keyboard-pro-cad -- prints | check | boards | check-boards | web | guide
mod design;

fn main() -> anyhow::Result<()> {
    keyboard_pro::cli::run(&[design::DESIGN])
}
