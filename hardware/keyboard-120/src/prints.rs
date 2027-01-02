//! The print files: doors, slider and the caps that lie at no cell, which all keyboards share in stl/, and the rest of
//! one case. Each rests on z = 0.
use crate::{
    Design,
    caps::Cap,
    case::{self, Unit},
    frame,
};
use anyhow::{Result, ensure};
use cad::M;
use std::path::{Path, PathBuf};

pub struct Print {
    pub path: PathBuf,
    pub solid: M,
}
impl Print {
    /// Its file name.
    pub fn name(&self) -> &str {
        let name = self.path.file_stem().and_then(|n| n.to_str());
        name.unwrap_or_default()
    }
}

fn print(path: PathBuf, q: &M) -> Print {
    let z = q.bounding_box().expect("a solid").min()[2];
    Print {
        path,
        solid: q.translate(0., 0., -z),
    }
}
/// In the wireless keyboards a cell changes this cap, so it is no shared one.
const LEFT_SHIFT: &str = "cap-2.25u-left";

/// Name of a cap that the keyboards share; `own` is one that a cell changes.
pub fn shared_cap(c: &Cap, own: bool) -> Option<String> {
    cap(c).filter(|name| !own && name != LEFT_SHIFT)
}

fn shared(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("stl/{name}.stl"))
}

/// Name of the print of a cap that all keyboards share. The usual one has its lip in front.
pub fn cap(c: &Cap) -> Option<String> {
    let place = match &c.edges[..] {
        "f" => "",
        "b" => "-rear",
        "l" => "-left",
        "r" => "-right",
        "bl" => "-corner-left",
        "br" => "-corner-right",
        _ => return None,
    };
    let bar = if c.bar { "-bar" } else { "" };
    (!c.space).then(|| format!("cap-{}u{bar}{place}", c.units))
}

/// All prints of one keyboard or half, each file once.
pub fn all(design: &Design, unit: &Unit) -> Vec<Print> {
    let world = |q: &M| frame().world(q);
    let mut out = vec![
        print(
            design.stl("base"),
            &world(&unit.base)
                .translate(0., -crate::PIVOT, 0.)
                .rotate(design.taper().atan().to_degrees(), 0., 0.)
                .translate(0., crate::PIVOT, 0.),
        ),
        print(design.stl("deck"), &unit.deck),
    ];
    if design.wireless().is_some() {
        let slider = world(&case::slider(0.));
        out.push(print(shared("power-slider"), &slider));
    }
    for (name, side) in [("door-left", -1.), ("door-right", 1.)] {
        if design.cells().iter().any(|c| c.side == side) {
            out.push(print(shared(name), &world(&case::door(side))));
        }
    }
    for (k, (id, q, own)) in unit.site.real().zip(&unit.caps) {
        let path = match shared_cap(&unit.site.cap(k), *own) {
            Some(name) => shared(&name),
            None => design.stl(&format!("cap-{id}")),
        };
        if out.iter().all(|p| p.path != path) {
            out.push(print(path, &q.translate(-k.x, -k.y, 0.)));
        }
    }
    out
}

pub fn write(prints: &[Print]) -> Result<()> {
    for p in prints {
        let (name, q) = (p.name(), &p.solid);
        ensure!(
            q.status().is_ok() && q.decompose().len() == 1,
            "{name} is not one closed solid"
        );
        cad::write(&p.path, q)?;
        println!("{name:24} {:9.1} mm³", q.volume());
    }
    Ok(())
}
