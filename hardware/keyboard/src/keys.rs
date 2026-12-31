//! The table of the keys, keys.csv.
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

/// A key or a cover in place of one.
#[derive(Default)]
pub struct Key {
    pub id: String,
    /// "cover" for a cover.
    pub name: String,
    /// Name of the cap's shape. For a cover the name of the print it shares with other
    /// keyboards. Empty in a table without that column.
    pub cap: String,
    /// The cap lies turned by 180 degrees.
    pub turned: bool,
    /// Middle of the cap.
    pub x: f64,
    pub y: f64,
    /// Middle of the switch. 0 for covers.
    pub stem: [f64; 2],
    /// Of the switch, counterclockwise from pins on the left.
    pub turn: i32,
    /// Case edges the key lies at, of "f", "b", "l", "r".
    pub edges: String,
    /// x of both stems of the stabiliser of a wide key.
    pub stabiliser: Option<[f64; 2]>,
    /// Width in units.
    pub span: f64,
    /// Left end of its pitch.
    pub start: f64,
}

impl Key {
    pub fn cover(&self) -> bool {
        self.name == "cover"
    }
    /// The wire of the stabiliser lies to the rear. A turned cap has it in front.
    pub fn wire_rear(&self) -> bool {
        !self.turned
    }
}

#[derive(Deserialize)]
struct Row {
    key: String,
    span_u: f64,
    x_start: f64,
    cap_x: f64,
    cap_y: f64,
    stem_x: Option<f64>,
    stem_y: Option<f64>,
    stems: String,
    turn: Option<i32>,
    cap_turn: Option<i32>,
    edge: String,
    id: String,
    #[serde(default)]
    cap: String,
}

/// The rows of the table in their order.
pub fn keys(path: impl AsRef<Path>) -> Result<Vec<Key>> {
    let path = path.as_ref();
    let mut table = csv::Reader::from_path(path).with_context(|| path.display().to_string())?;
    table
        .deserialize()
        .map(|row| {
            let row: Row = row?;
            let stems: Vec<f64> = row
                .stems
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            let stabiliser = match stems[..] {
                [] => None,
                [a, b] => Some([a, b]),
                _ => anyhow::bail!("{}: a stabiliser has two stems", row.id),
            };
            Ok(Key {
                name: row.key,
                cap: row.cap,
                turned: row.cap_turn == Some(180),
                x: row.cap_x,
                y: row.cap_y,
                stem: [row.stem_x.unwrap_or(0.), row.stem_y.unwrap_or(0.)],
                turn: row.turn.unwrap_or(0),
                edges: row.edge,
                stabiliser,
                span: row.span_u,
                start: row.x_start,
                id: row.id,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// The columns are found by name, `cap` may be missing and covers leave most of them empty.
    #[test]
    fn table_of_split() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../split-keyboard-air/enclosure/keys.csv"
        );
        let keys = super::keys(path).unwrap();
        assert_eq!(keys.iter().filter(|k| !k.cover()).count(), 62);
        assert!(keys.iter().all(|k| k.cover() == (k.stem == [0., 0.])));
    }
}
