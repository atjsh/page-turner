//! Turn a time interval of a product track into one movement, shared by the checker and player.
use super::*;
pub type Key = [f64; 5];
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Track {
    #[serde(default)]
    pub pivot: V3,
    #[serde(default = "vertical")]
    pub axis: V3,
    pub keys: Vec<Key>,
}
fn vertical() -> V3 {
    [0., 0., 1.]
}
pub type Tracks = BTreeMap<String, Track>;

impl Track {
    pub fn at(&self, t: f64) -> Key {
        let i = self.keys.partition_point(|k| k[0] < t);
        if i == 0 {
            return self.keys[0];
        }
        if i == self.keys.len() {
            return self.keys[i - 1];
        }
        let a = self.keys[i - 1];
        let b = self.keys[i];
        let f = (t - a[0]) / (b[0] - a[0]);
        std::array::from_fn(|i| a[i] + f * (b[i] - a[i]))
    }
    pub fn point(&self, p: V3, t: f64) -> V3 {
        let [_, angle, x, y, z] = self.at(t);
        add(turned(p, (self.pivot, self.axis, angle)), [x, y, z])
    }
}
pub fn path(m: &Move, tracks: &Tracks) -> Result<Track> {
    let [a, b] = m.during.unwrap_or([0., 1.]);
    ensure!(0. <= a && a < b && b <= 1., "invalid movement interval");
    let [x, y, z] = m.by;
    let (pivot, axis, turn) = m.turn.unwrap_or(([0.; 3], vertical(), 0.));
    let Some((name, from, to)) = &m.play else {
        return Ok(Track {
            pivot,
            axis,
            keys: vec![[0., turn, x, y, z]],
        });
    };
    let src = tracks
        .get(name)
        .with_context(|| format!("unknown track {name}"))?;
    ensure!(
        from != to
            && !src.keys.is_empty()
            && src.keys.windows(2).all(|p| p[0][0] < p[1][0])
            && from.min(*to) >= src.keys[0][0]
            && from.max(*to) <= src.keys.last().unwrap()[0],
        "{name}: invalid track or interval"
    );
    let mut keys = vec![src.at(*from)];
    keys.extend(
        src.keys
            .iter()
            .filter(|k| k[0] > from.min(*to) && k[0] < from.max(*to)),
    );
    keys.push(src.at(*to));
    // The drawing can be farther along the approach than the exploded model.
    let extra = keys[0][2..]
        .iter()
        .zip(m.by)
        .any(|(u, v)| (u - v).abs() >= 0.001);
    let lead = if extra { 0.2 } else { 0. };
    for key in &mut keys {
        key[0] = lead + (1. - lead) * (key[0] - from) / (to - from);
    }
    if extra {
        // Keep the same starting orientation as the drawing, also for a threaded part.
        let angle = if m.turn.is_some() {
            keys[0][1]
        } else {
            (keys[0][1] / 360.).round() * 360.
        };
        keys.push([0., angle, x, y, z]);
    }
    for key in &mut keys {
        key[0] = a + (b - a) * key[0];
    }
    keys.sort_by(|a, b| a[0].total_cmp(&b[0]));
    Ok(Track {
        pivot: src.pivot,
        axis: src.axis,
        keys,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversed_track_keeps_the_intermediate_turn() {
        let mut m: Move =
            toml::from_str("parts=['pin']\nplay=['rail',2,0]\nby=[4,0,0]\nduring=[0.5,1]").unwrap();
        let src = Track {
            pivot: [0.; 3],
            axis: vertical(),
            keys: vec![[0.; 5], [1., 90., 2., 0., 0.], [2., 0., 4., 0., 0.]],
        };
        let tracks = Tracks::from([("rail".into(), src)]);
        let track = path(&m, &tracks).unwrap();
        assert_eq!(track.point([0.; 3], 0.), [4., 0., 0.]);
        assert_eq!(track.point([1., 0., 0.], 0.75), [2., 1., 0.]);
        assert_eq!(track.point([0.; 3], 1.), [0.; 3]);

        // Passing the same location later must not erase the approach.
        m.by = [2., 0., 0.];
        let track = path(&m, &tracks).unwrap();
        assert_eq!(track.point([0.; 3], 0.), m.by);
    }
}
