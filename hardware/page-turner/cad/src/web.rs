//! The board of the website model for enclosure/web_model.py, lighter than the one of the guide.
use crate::{case::*, guide};
use anyhow::Result;
use cad::{glb::Mesh, *};

/// Fewer sides on the small fillets of pads, holes and solder. The seating planes stay exact,
/// especially the cut ends inside the holes.
fn lighten(mesh: &Mesh) -> Mesh {
    let mut planes: Vec<_> = mesh.points.iter().map(|p| p[2]).collect();
    planes.sort_by(f64::total_cmp);
    planes.dedup();
    let mut light = Mesh::from(&solid(&mesh.points, &mesh.faces).simplify(0.018));
    for [_, _, z] in &mut light.points {
        let off = |p: &&f64| (**p - *z).abs();
        *z = *planes
            .iter()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap();
    }
    light
}

pub fn write() -> Result<()> {
    let mut parts = guide::assembly()?;
    parts.retain(|name, _| {
        name.starts_with("Board/") || name.starts_with("Key joint ") || name.contains(" switch ")
    });
    let copper = artwork(&BOARDS["prod2-th"], board(), "tracks")?;
    parts.extend(["Top", "Bottom"].map(String::from).into_iter().zip(copper));
    let round = ["Board/PCB", "Board/fine/Pad ", "Board/Joint ", "Key joint "];
    for (name, mesh) in &mut parts {
        if name == "Top" || name == "Bottom" || name.ends_with("Letters") {
            *mesh = mesh.weld();
        } else if round.iter().any(|k| name.starts_with(k)) {
            *mesh = lighten(mesh);
        }
    }
    glb::write(&guide::folder().join("page-turner-web.glb"), &parts)
}
