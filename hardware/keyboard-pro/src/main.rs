//! cargo run --release -p keyboard-pro
//! Regenerates the STL files that the keyboards share.
use anyhow::Result;
use keyboard_pro::prints;

fn main() -> Result<()> {
    prints::write(&prints::shared())
}
