//! cargo run --release -p keyboard
//! Regenerates the STL files that the keyboards share.
use anyhow::{Result, ensure};
use keyboard::prints;

fn main() -> Result<()> {
    for (name, q) in prints::shared() {
        ensure!(
            q.status().is_ok() && q.decompose().len() == 1,
            "{name} is not one closed solid"
        );
        let path = prints::path(&name);
        std::fs::create_dir_all(path.parent().expect("a folder"))?;
        cad::write(path, &q)?;
        println!("{name:18} {:8.4} cm³", q.volume() / 1000.);
    }
    Ok(())
}
