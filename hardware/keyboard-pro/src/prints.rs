//! The print files: caps and slider, which all keyboards share, and the case of one board. Each rests on z = 0.
use crate::{
    Design,
    caps::{self, SHAPES, SLOTS},
    case::{self, Unit},
};
use anyhow::{Result, ensure};
use cad::M;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

pub type Prints = Vec<(PathBuf, M)>;

pub fn rest(q: &M) -> M {
    let z = q.bounding_box().expect("a solid").min()[2];
    q.translate(0., 0., -z)
}

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("stl/{name}.stl"))
}

pub fn shared() -> Prints {
    let caps = SHAPES.iter().flat_map(|k| SLOTS.map(|slot| (k, slot)));
    let mut out: Prints = caps
        .collect::<Vec<_>>()
        .par_iter()
        .map(|(k, (suffix, slot))| {
            let q = rest(&caps::build(k, *slot));
            (path(&format!("cap-{}{suffix}", k.name)), q)
        })
        .collect();
    let frame = case::frame();
    let slider = frame.world(&case::slider(&frame, 0.));
    out.push((path("power-slider"), rest(&slider)));
    out
}

/// The prints of one case. A door that another half already has is left out.
pub fn case(design: &Design, unit: &Unit) -> Prints {
    let world = |q: &M| rest(&unit.site.case.frame.world(q));
    let mut out = vec![
        (design.stl("base"), world(&unit.base)),
        (design.stl("deck"), world(&unit.deck)),
    ];
    for (name, bay) in design.doors.iter().zip(&unit.site.bays) {
        if let Some(name) = name {
            out.push((design.stl(name), world(&bay.door)));
        }
    }
    out
}

pub fn write(prints: &Prints) -> Result<()> {
    for (path, q) in prints {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        ensure!(
            q.status().is_ok() && q.decompose().len() == 1,
            "{name} is not one closed solid"
        );
        cad::write(path, q)?;
        println!("{name:24} {:9.1} mm³", q.volume());
    }
    Ok(())
}
