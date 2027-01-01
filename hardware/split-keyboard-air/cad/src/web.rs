//! The website model: var/manual/split-keyboard-air-web.glb. See keyboard::web.
use crate::{
    case::{self, *},
    guide,
};
use anyhow::Result;
use cad::{glb::Mesh, *};
use keyboard::{
    U,
    guide::wires,
    web::{STEEL, Scene, Stand, joints, level},
};

/// Between the halves.
const GAP: f64 = 6.;

/// The separate USB board has lands on both sides, including the four soldered ones.
fn outlet(scene: &mut Scene) {
    let one = |name: &str| scene.source(&format!("Outlet/{name}"));
    let [_, _, (_, gold)] = scene.usb(PORT, &M::empty());
    let solder = scene.names(&["Outlet/fine/", "Outlet/Joint/"]);
    let solids = vec![
        ("Connector shield", one("Shell")),
        ("Package", one("Tongue")),
        ("Gold flash", (&gold).into()),
        ("Green resist", one("Wings")),
        (STEEL, one("Anchors")),
        (
            "Solder finish",
            Mesh::joined(solder.iter().map(|k| scene.source(k))),
        ),
    ];
    scene.model.add(
        "USB-C outlet",
        "outlet-R".into(),
        "outlet",
        level([0.; 3], 0.),
        solids,
    );
}

pub fn write() -> Result<()> {
    let wires = wires::read(&enclosure().join("../manual/wires.csv"))?;
    let joints = joints(&wires, |half| half);
    let cases = [0, 1].map(|r| {
        let mut half = case::half(r);
        // Reduce the facets around the ring and the wire clearances for the web viewer.
        half.base = half.base.simplify(0.13);
        (case::case(r), half)
    });
    let units = [0, 1].map(|r| guide::unit(r, &cases[r].0, &cases[r].1));
    let left = -(16. * U - 2.10 + GAP) / 2. - 0.525;
    let stands = [
        Stand {
            from: 0.,
            to: left,
            board: ("Power", false),
            shift: shift(0),
        },
        Stand {
            from: guide::RIGHT,
            to: left + 7.25 * U - 1.05 + GAP,
            board: ("Port", true),
            shift: shift(1),
        },
    ];
    let mut scene = Scene::new("split-keyboard-air", &units[0], stands[0])?;
    for (unit, stand) in units.iter().zip(stands) {
        scene.unit(unit, stand, &joints)?;
    }
    outlet(&mut scene);
    scene.model.write("split-keyboard-air")
}
