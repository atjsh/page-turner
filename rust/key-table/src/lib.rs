//! Physical keys in firmware order. Run cargo test -p tools split_keyboard.
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Deserialize)]
pub struct Key {
    pub id: String,
    pub side: String,
    #[serde(rename = "key")]
    pub name: String,
    position: String,
    // Covers have no stem.
    pub stem_x: Option<f64>,
    pub stem_y: Option<f64>,
    pub turn: Option<u16>,
    // Keep the spelling for the literal TAP and RC checks in the firmware test.
    pub matrix_row: String,
    pub matrix_col: String,
}

/// Each index is a switch position. Covers occupy space but have no pins.
pub fn read(path: &Path) -> Result<Vec<Key>> {
    let mut ids = BTreeSet::new();
    let mut keys = BTreeMap::new();
    for row in csv::Reader::from_path(path)?.deserialize::<Key>() {
        let key = row?;
        let id = &key.id;
        ensure!(ids.insert(id.clone()), "Duplicate {id}");
        if key.name == "cover" {
            ensure!(key.position.is_empty(), "Cover {id} has position");
            ensure!(key.matrix_row.is_empty(), "Cover {id} has matrix_row");
            ensure!(key.matrix_col.is_empty(), "Cover {id} has matrix_col");
            continue;
        }
        let i = key.position.parse::<usize>()?;
        ensure!(!keys.contains_key(&i), "Duplicate matrix location for {id}");
        keys.insert(i, key);
    }
    ensure!(
        ids.len() == 72 && keys.keys().copied().eq(0..62),
        "Unexpected key or cover count"
    );
    Ok(keys.into_values().collect())
}
