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
    Ok(())
}

/// The whole sheet under the deck of the first design, before it is cut.
pub fn whole(g: &mut Guide, design: &Design) -> Result<()> {
    let x = cut::shift(design);
    let plate = prism(
        &rect(450., 135., 216. - x, 57., 6.),
        BOARD_TOP + FOIL.mm,
        SHEET_TOP,
    );
    let dome = web::dome();
    let domes = cut::domes()?.into_iter();
    let domes = domes.map(|d| Mesh::from(&dome.translate(d.at[0] - x, d.at[1], SHEET_TOP)));
    g.key("Whole/Sheet", &plate);
    g.key("Whole/Domes", Mesh::joined(domes));
    Ok(())
}
