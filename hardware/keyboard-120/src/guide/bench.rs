//! The loose layers and pieces on the bench. Only the dome positions and the cuts matter on the donor.
use super::*;
use cad::{glb::Mesh, prism, rect};

pub fn pieces(g: &mut Guide, site: &Site) -> Result<()> {
    let dome = web::dome();
    let mut keys = vec![];
    let mut dots = vec![];
    let mut bumps = vec![];
    let plate = rect(450., 135., 216., 57., 6.);
    let mut spacer = plate.clone();
    for cut::Dome {
        name, at: [x, y], ..
    } in cut::domes()?
    {
        let units = match name.as_str() {
            "LShift" | "Enter" => 2.25,
            "Back" | "N0" => 2.,
            "RShift" => 2.75,
            "Space" => 4.,
            "Tab" | "Caps" | "LCtrl" => 1.5,
            _ => 1.,
        };
        let tall = matches!(name.as_str(), "N+" | "NEnter");
        let shape = rect(
            keyboard::U * units - 3.,
            if tall { 34. } else { 15.5 },
            x,
            y,
            2.,
        );
        let key = prism(&shape, 13., 21.);
        if matches!(name.as_str(), "LShift" | "Enter" | "Space" | "Esc") {
            g.floor(format!("Donor/Key/{name}"), &key);
        } else {
            keys.push(Mesh::from(&key));
        }
        dots.push(Mesh::from(&rod(x, y, 3., 4.09, 4.10)));
        spacer = &spacer - &cad::C::circle(2.55, 20).translate(x, y);
        bumps.push(Mesh::from(&dome.translate(x, y, 4.5)));
    }
    g.floor("Donor/Keys", Mesh::joined(keys));
    g.floor("Donor/Top", &prism(&plate, 9., 13.));
    g.floor("Donor/Bottom", &prism(&plate, 0., 4.));
    g.floor("Donor/Spacer", &prism(&spacer, 4., 4.10));
    g.floor("Donor/Foil", &prism(&plate, 4.10, 4.20));
    g.floor("Donor/Dots", Mesh::joined(dots));
    g.floor("Donor/Sheet", &prism(&plate, 4.20, 4.5));
    g.floor("Donor/Domes", Mesh::joined(bumps));

    let [x, y] = site.board.keys.iter().find(|k| k.id == "L20").unwrap().at;
    let h = SQUARE;
    let z = BOARD_TOP + FOIL.mm / 2.;
    for (i, [a, b]) in [[-h, -3.25], [-2.75, 2.75], [3.25, h]]
        .into_iter()
        .enumerate()
    {
        g.key(
            format!("Trace/{i}"),
            &block(x + a, x + b, y - 0.18, y + 0.18, z - 0.01, z),
        );
    }
    g.key("Trial/Dome", &dome.translate(x, y, SHEET_TOP + 0.04));
    let sheet = block(x - h, x + h, y - h, y + h, BOARD_TOP + FOIL.mm, SHEET_TOP);
    g.key(
        "Trial/Sheet",
        &(&sheet - &rod(x, y, case::HOLE, BOARD_LOW, 9.)).translate(0., 0., 0.04),
    );
    g.key(
        "Trial/Card",
        &block(
            x - 23.,
            x + 23.,
            y - 14.,
            y + 14.,
            BOARD_TOP - 1.,
            BOARD_TOP - 0.05,
        ),
    );
    let single = block(
        x - h - 1.4,
        x + h + 1.4,
        y - h - 1.4,
        y + h + 1.4,
        BOARD_TOP + FOIL.mm + 0.05,
        BOARD_TOP + FOIL.mm + 0.09,
    );
    let centre = block(
        x - h + 1.5,
        x + h - 1.5,
        y - h + 1.5,
        y + h - 1.5,
        BOARD_LOW,
        9.,
    );
    let gap = block(x - 1., x + 1., y - 15., y, BOARD_LOW, 9.);
    g.key("Tape", &(&single - &(&centre + &gap)));
    for (i, a) in [-1., 1.].into_iter().enumerate() {
        let near = x + a * 0.25;
        let far = x + a * 23.;
        let strip = block(
            near.min(far),
            near.max(far),
            y - 4.,
            y + 4.,
            BOARD_TOP - 0.05,
            BOARD_TOP - 0.04,
        );
        g.key(format!("Trial/Copper/{i}"), &strip);
    }
    Ok(())
}
