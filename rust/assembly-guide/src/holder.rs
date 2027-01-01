//! A cell in its holder. `hardware/common/cell.json` has its way out and what both contacts do meanwhile, for a holder
//! that opens down with its + contact at +x. Where each holder of a book stands follows from its parts.
use super::motion::{Track, Tracks};
use super::*;
use rstar::{AABB, Envelope};

#[derive(Deserialize)]
pub(super) struct Way {
    cell: Track,
    spring: Track,
    leaf: Track,
    /// Of the leaf over the solder side.
    height: f64,
}

/// The name that `play` has for the way of a cell, 0 in the holder and 1 out of it.
const WAY: &str = "cell";

fn bounds(parts: &[Part], pattern: &str) -> Result<AABB<V3>> {
    (parts.iter().filter(|p| matches(pattern, &p.name)))
        .map(|p| AABB::from_points(&p.points))
        .reduce(|a, b| a.merged(&b))
        .with_context(|| format!("holder: no part is called {pattern}"))
}

/// Turned about z, then moved.
fn placed(track: &Track, [x, y]: P2, turn: f64, z: f64) -> Track {
    let way = |p| turned(p, ([0.; 3], [0., 0., 1.], turn));
    let key = |&[t, angle, x, y, z]: &motion::Key| {
        let [x, y, z] = way([x, y, z]);
        [t, angle, x, y, z]
    };
    Track {
        pivot: add(way(track.pivot), [x, y, z]),
        axis: way(track.axis),
        keys: track.keys.iter().map(key).collect(),
    }
}

/// Adds the tracks of every holder, and to each figure what its contacts do: they move with a cell that `play`s its
/// way, and a cell at rest holds them down.
pub(super) fn fill(book: &mut Book, parts: &[Part], own: &Way, tracks: &mut Tracks) -> Result<()> {
    for holder in &book.holder {
        let [cell, _, leaf] = holder;
        let (at, side) = (bounds(parts, cell)?.center(), bounds(parts, leaf)?);
        let way = sub(side.center(), at);
        let turn = way[1].atan2(way[0]).to_degrees();
        let z = side.lower()[2] + own.height;
        for (part, track) in holder.iter().zip([&own.cell, &own.spring, &own.leaf]) {
            let track = placed(track, [at[0], at[1]], turn, z);
            tracks.insert(part.clone(), track);
        }
    }
    for f in &mut book.figure {
        for holder in &book.holder {
            let [cell, contacts @ ..] = holder;
            let shown = [cell, &contacts[0], &contacts[1]].map(|pattern| {
                (parts.iter()).any(|p| f.shows(&p.name) && matches(pattern, &p.name))
            });
            if !shown[0] {
                continue;
            }
            let own = |m: &Move| m.parts.iter().any(|p| p == cell);
            let (from, to, during) = match f.moves.iter_mut().find(|m| own(m)) {
                Some(m) => match &mut m.play {
                    Some((name, from, to)) if name == WAY => {
                        ensure!(m.parts.len() == 1, "{}: a cell moves alone", f.name);
                        name.clone_from(cell);
                        let times = (*from, *to, m.during);
                        let start = &tracks[cell];
                        let [_, angle, x, y, z] = start.at(times.0);
                        m.turn = Some((start.pivot, start.axis, angle));
                        m.by = [x, y, z];
                        // It can also stand somewhere on its way.
                        m.play.take_if(|p| p.1 == p.2);
                        times
                    }
                    // Somewhere else, the contacts are free.
                    _ => continue,
                },
                None => (0., 0., None),
            };
            for (contact, _) in contacts.iter().zip(&shown[1..]).filter(|c| *c.1) {
                let with = |m: &Move| listed(&m.parts, contact);
                ensure!(
                    !f.moves.iter().any(with),
                    "{}: {contact} moves with others",
                    f.name
                );
                let track = &tracks[contact];
                f.moves.push(Move {
                    play: (from != to).then(|| (contact.clone(), from, to)),
                    during,
                    parts: vec![contact.clone()],
                    by: [0.; 3],
                    turn: Some((track.pivot, track.axis, track.at(from)[1])),
                });
            }
        }
        for m in &f.moves {
            let open = m.play.as_ref().is_some_and(|(name, ..)| name == WAY);
            ensure!(!open, "{}: {:?} is no cell of a holder", f.name, m.parts);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box round a point.
    fn part(name: &str, [x, y, z]: V3) -> Part {
        let points = [-1., 1.].map(|d| [x + d, y + d, z + d]).to_vec();
        Part {
            name: name.into(),
            points,
            faces: vec![],
        }
    }

    /// The + contact is on the left here, so the cell tips the other way, and its contacts go with it.
    #[test]
    fn contacts_follow_the_cell_of_a_turned_holder() {
        let parts = [
            part("coin", [50., 20., 7.]),
            part("spring", [50., 20., 8.]),
            part("leaf", [40., 20., 6.]),
        ];
        let way = serde_json::json!({
            "cell": {"pivot": [-7, 0, -4], "axis": [0, 1, 0], "keys": [[0, 0, 0, 0, 0], [1, 15, 2, 0, -9]]},
            "spring": {"pivot": [1, 0, -1], "axis": [0, 1, 0], "keys": [[0, -20, 0, 0, 0], [1, 0, 0, 0, 0]]},
            "leaf": {"pivot": [10, 0, 0], "axis": [0, 1, 0], "keys": [[0, 0, 0, 0, 0], [1, 0, 0, 0, 0]]},
            "height": 5,
        });
        let figure = "view=[0,0,0]\nsize=[9,9]\nshow=['*']";
        let text = format!(
            "holder=[['coin','spring','leaf']]\n[[figure]]\nname='in'\n{figure}\nmove=[{{parts=['coin'],play=['cell',1,0]}}]\n[[figure]]\nname='rest'\n{figure}"
        );
        let mut book: Book = toml::from_str(&text).unwrap();
        let mut tracks = Tracks::new();
        fill(
            &mut book,
            &parts,
            &serde_json::from_value(way).unwrap(),
            &mut tracks,
        )
        .unwrap();
        let near = |a: V3, b: V3| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
        // The leaf ends at 5, so the solder side is at 10.
        assert!(near(tracks["coin"].pivot, [57., 20., 6.]));
        let [moving, rest] = [0, 1].map(|i| &book.figure[i].moves);
        assert_eq!((moving.len(), rest.len()), (3, 2));
        assert!(near(moving[0].by, [-2., 0., -9.]));
        assert!(moving.iter().all(|m| m.play.is_some()));
        // At rest the cell holds the spring down.
        assert!(rest[0].play.is_none());
        assert_eq!(rest[0].turn.unwrap().2, -20.);
    }
}
