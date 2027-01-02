//! cargo run --release -p solid-keyboard-120-cad -- prints | check | boards | check-boards | web
fn main() -> anyhow::Result<()> {
    keyboard_120::cli::run(&[solid_keyboard_120_cad::DESIGN])
}
