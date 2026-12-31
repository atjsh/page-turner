//! The keycaps against the published decks and covers.
use crate::case::{KEYS, case, enclosure};
use anyhow::Result;
use cad::{M, switch};
use keyboard::{
    covers, prints,
    shell::{NECK, WALL_TOP},
};
use keycaps::fit::{self, Cover, Item, Key, Keyboard, Neck};

/// A print file of the case in the key frame.
fn local(name: &str) -> Result<M> {
    let q = cad::read(enclosure().join("stl").join(format!("{name}.stl")))?;
    Ok(case(0).frame.local(&q))
}

fn cover(key: &keyboard::keys::Key) -> Result<M> {
    if key.cap.is_empty() {
        return local(&format!("cover-{}", key.id));
    }
    let [x, y, z] = covers::seat(key);
    Ok(cad::read(prints::path(&prints::cover(key)))?.translate(x, y, z))
}

pub fn check() -> Result<()> {
    let items = KEYS.iter().map(|key| {
        let deck = usize::from(key.id.starts_with('R'));
        Ok(if key.cover() {
            Item::Cover(Cover {
                id: key.id.clone(),
                deck,
                solid: cover(key)?,
            })
        } else {
            Item::Key(Key {
                id: key.id.clone(),
                cap: key.cap.clone(),
                turned: key.turned,
                x: key.x,
                y: key.y,
                switch_turn: key.turn.into(),
                deck,
            })
        })
    });
    fit::check(&Keyboard {
        items: items.collect::<Result<_>>()?,
        decks: vec![local("left-deck")?, local("right-deck")?],
        plate: switch::SEAT,
        neck: Neck {
            foot: NECK,
            top: WALL_TOP,
        },
    })
}

/// The columns of the table that describe the cap of a key agree with its shape.
#[test]
fn keys_agree_with_the_shapes() -> Result<()> {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-5;
    let sorted = |s: &str| {
        let mut letters: Vec<_> = s.chars().collect();
        letters.sort();
        letters
    };
    let keys: Vec<_> = KEYS.iter().filter(|k| !k.cover()).collect();
    assert_eq!((KEYS.len(), keys.len()), (70, 62));
    for key in keys {
        let (id, k) = (&key.id, keycaps::shape(&key.cap)?.placed(key.turned));
        assert_eq!(k.units, key.span, "{id} width");
        assert_eq!(sorted(k.edges), sorted(&key.edges), "{id} edges");
        let [x, y] = [key.stem[0] - key.x, key.stem[1] - key.y];
        assert!(near(x, k.dx) && near(y, k.dy), "{id} switch");
        assert_eq!(k.stems.is_some(), key.stabiliser.is_some(), "{id} stems");
        for (own, x) in k
            .stems
            .into_iter()
            .flatten()
            .zip(key.stabiliser.into_iter().flatten())
        {
            assert!(near(own, x - key.x), "{id} stems");
        }
    }
    Ok(())
}
