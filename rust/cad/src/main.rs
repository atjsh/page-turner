//! Writes the way of the cell into its holder for the guides and the website: cargo run --release -p cad
use anyhow::Result;
use cad::cell;

fn main() -> Result<()> {
    let tracks = cell::tracks()?;
    let found = cell::check(&tracks)?;
    println!("housing, spring, leaf in mm3 and the widest gap in mm: {found:.4?}");
    cell::passes(found)?;
    let lines = tracks.as_object().expect("tracks").iter();
    let lines: Vec<_> = lines
        .map(|(name, track)| format!("  \"{name}\": {track}"))
        .collect();
    std::fs::write(cell::FILE, format!("{{\n{}\n}}\n", lines.join(",\n")))?;
    Ok(())
}
