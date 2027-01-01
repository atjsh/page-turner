//! Layers of the moving illustrations. Use the very same pieces as the paper cutting drawings.
use super::*;
use crate::{case::HOLE, measured::FOIL, stack::*, web};
use cad::{M, glb::Mesh, prism};
use keyboard::guide::Guide;

pub fn layers(g: &mut Guide, designs: &[Design]) -> Result<()> {
    let boards = designs
        .iter()
        .map(Board::read)
        .collect::<Result<Vec<_>>>()?;
    let domes = domes()?;
    let plan = Plan::new(&boards, &domes)?;
    ensure!(plan.faults.is_empty(), "{}", plan.faults.join("\n"));
    let dome = web::dome();
    for (i, h) in plan.halves.iter().enumerate() {
        let tag = web::tag(h.board.design);
        let circle = |[x, y]: P, r| C::circle(r, 28).translate(x, y);
        let mut holes = C::empty();
        for p in h.screws() {
            holes = &holes + &circle(p, SCREW);
        }
        let mut piece = |name: &str, outline: C, centres: Vec<P>| {
            let outline = &outline - &holes;
            let mut sheet = outline.clone();
            let mut dots = vec![];
            let mut bumps = vec![];
            for [x, y] in centres {
                sheet = &sheet - &circle([x, y], HOLE / 2.);
                let here = |q: &M| Mesh::from(&q.translate(x - h.x, y, SHEET_TOP));
                bumps.push(here(&dome));
                dots.push(here(&M::cylinder(0.02, 1.5, 1.5, 24, false).translate(
                    0.,
                    0.,
                    -measured::SHEET.mm,
                )));
            }
            let layer = |c: &C, a, b| prism(c, a, b).translate(-h.x, 0., 0.);
            let foil = layer(&outline, BOARD_TOP, BOARD_TOP + FOIL.mm);
            let sheet = layer(&sheet, BOARD_TOP + FOIL.mm, SHEET_TOP);
            g.key(format!("{tag}/Foil/{name}"), &foil);
            g.key(format!("{tag}/Sheet/{name}"), &sheet);
            g.key(format!("{tag}/Dots/{name}"), Mesh::joined(dots));
            g.key(format!("{tag}/Domes/{name}"), Mesh::joined(bumps));
        };
        // The deck locates each dome in its seat.
        let keys = h
            .board
            .keys
            .iter()
            .filter(|k| !h.board.design.single.contains(&k.id.as_str()));
        let centres = keys.map(|k| [k.at[0] + h.x, k.at[1]]).collect();
        piece("Main", plan.cells.sheet(i), centres);
        for (n, s) in plan.single.iter().enumerate().filter(|(_, s)| s.half == i) {
            piece(&(n + 1).to_string(), plan.outline(s), vec![s.at]);
        }
    }
    Ok(())
}
