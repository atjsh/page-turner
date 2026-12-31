//! The key table of the Split Keyboard, `enclosure/keys.csv`.
use anyhow::{Context, Result};
use keycaps::fit::Key;
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub fn enclosure() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../enclosure")
}

/// A key, or a cover, which has no cap and no switch.
#[derive(Deserialize)]
pub struct Row {
    pub side: String,
    pub id: String,
    pub cap: Option<String>,
    pub cap_x: f64,
    pub cap_y: f64,
    pub turn: Option<f64>,
    pub cap_turn: Option<u16>,
}

impl Row {
    /// Index of the half: left, right.
    pub fn deck(&self) -> usize {
        usize::from(self.side == "R")
    }
    pub fn turned(&self) -> bool {
        self.cap_turn == Some(180)
    }
    pub fn key(&self) -> Result<Key> {
        let missing = || format!("{} has no cap or switch turn", self.id);
        Ok(Key {
            id: self.id.clone(),
            cap: self.cap.clone().with_context(missing)?,
            turned: self.turned(),
            x: self.cap_x,
            y: self.cap_y,
            switch_turn: self.turn.with_context(missing)?,
            deck: self.deck(),
        })
    }
}

pub fn read() -> Result<Vec<Row>> {
    let path = enclosure().join("keys.csv");
    let mut table = csv::Reader::from_path(&path).with_context(|| path.display().to_string())?;
    Ok(table.deserialize().collect::<std::result::Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The columns that describe the cap of a key agree with its shape.
    #[test]
    fn keys_agree_with_the_shapes() -> Result<()> {
        #[derive(Deserialize)]
        struct Drawn {
            id: String,
            cap: Option<String>,
            span_u: f64,
            cap_x: f64,
            dx: Option<f64>,
            dy: Option<f64>,
            stems: String,
            edge: String,
        }
        let rows = read()?;
        let mut table = csv::Reader::from_path(enclosure().join("keys.csv"))?;
        let mut keys = 0;
        for (row, drawn) in rows.iter().zip(table.deserialize::<Drawn>()) {
            let drawn = drawn?;
            let Some(cap) = &drawn.cap else { continue };
            keys += 1;
            let (id, k) = (&drawn.id, keycaps::shape(cap)?.placed(row.turned()));
            assert_eq!(k.units, drawn.span_u, "{id} span_u");
            assert_eq!(
                (Some(k.dx), Some(k.dy)),
                (drawn.dx, drawn.dy),
                "{id} dx, dy"
            );
            let letters = |s: &str| s.chars().collect::<BTreeSet<_>>();
            assert_eq!(letters(k.edges), letters(&drawn.edge), "{id} edge");
            let stems: Vec<f64> = drawn
                .stems
                .split_whitespace()
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?;
            match k.stems {
                None => assert!(stems.is_empty(), "{id} stems"),
                Some(own) => {
                    assert_eq!(stems.len(), 2, "{id} stems");
                    for (own, x) in own.into_iter().zip(stems) {
                        assert!((own - (x - drawn.cap_x)).abs() < 1e-5, "{id} stems");
                    }
                }
            }
        }
        assert_eq!((rows.len(), keys), (70, 62));
        Ok(())
    }
}
