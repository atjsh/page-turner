//! Keys of the Split and Solid Keyboard Air in firmware order and assembly wiring tables.
//! Run cargo test -p tools split_keyboard_air.
use anyhow::{Result, bail, ensure};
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
    /// The print of its keycap, hardware/keycaps/stl/cap-<cap>.stl. For a cover see `shared_covers`.
    pub cap: String,
    pub position: String,
    // Covers have no stem.
    pub stem_x: Option<f64>,
    pub stem_y: Option<f64>,
    pub turn: Option<u16>,
    // Keep the spelling for the literal TAP and RC checks in the firmware test.
    pub matrix_row: String,
    pub matrix_col: String,
}

#[derive(Deserialize)]
pub struct Diode {
    pub key: String,
    pub shape: u8,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub way_x: f64,
    pub way_y: f64,
    pub tab_x: f64,
    pub tab_y: f64,
}

#[derive(Deserialize)]
pub struct WireRow {
    pub half: String,
    pub wire: String,
    pub step: String,
    pub from: String,
    pub to: String,
    pub route: String,
    pub bench: String,
}

/// The covers whose print other keyboards use too: ID and name of the print, hardware/keyboard/stl/cover-<name>.stl.
pub fn shared_covers(path: &Path) -> Result<Vec<(String, String)>> {
    let mut covers = vec![];
    for row in csv::Reader::from_path(path)?.deserialize::<Key>() {
        let key = row?;
        if key.name == "cover" && !key.cap.is_empty() {
            covers.push((key.id, key.cap));
        }
    }
    Ok(covers)
}

impl WireRow {
    /// The points of its way in the key frame.
    pub fn way(&self) -> Result<Vec<[f64; 3]>> {
        let point = |text: &str| {
            let p: Vec<f64> = text
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            let Ok(p) = <[f64; 3]>::try_from(p) else {
                bail!("a point has three coordinates");
            };
            Ok(p)
        };
        self.route.split("; ").map(point).collect()
    }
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
        matches!((ids.len(), keys.len()), (70, 62) | (62, 60))
            && keys.keys().copied().eq(0..keys.len()),
        "Unexpected key or cover count"
    );
    Ok(keys.into_values().collect())
}
