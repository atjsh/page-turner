//! The website model: var/manual/solid-keyboard-air-web.glb. See keyboard::web.
use crate::{case::*, enclosure, guide};
use anyhow::Result;
use keyboard::{
    covers,
    guide::wires,
    web::{Scene, Stand, joints},
};

pub fn write() -> Result<()> {
    let wires = wires::read(&enclosure().join("../manual/wires.csv"))?;
    let (case, all) = (case(), build(0.2, covers::BEAMS[0].1)?);
    let unit = guide::unit(&case, &all);
    let stand = Stand {
        from: 0.,
        to: -PORT,
        board: ("Power", false),
        shift: BOARD,
    };
    let mut scene = Scene::new("solid-keyboard-air", &unit, stand)?;
    scene.unit(&unit, stand, &joints(&wires, |_| "S"))?;
    scene.model.write("solid-keyboard-air")
}
