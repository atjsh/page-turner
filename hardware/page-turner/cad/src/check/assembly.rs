//! The soldered board with screw and nut, as large as their datasheets allow.
//! In the frame of the finished keyboard, parts toward the floor.

use anyhow::{Context, Result, ensure};

use crate::case::*;
use crate::check::LONGEST;
use cad::{sweep::starts, *};
use keyboard::fasteners::HEAD;

/// The soldered board with its screw and nut; `thick` is the board of the XIAO.
pub fn assemble(thick: f64) -> Result<Parts> {
    let pcb = &*BOARD;
    let z = board();
    let mut out = Parts::new();
    out.insert("PCB".into(), pcb.solid(z));
    for (id, part) in &pcb.parts {
        let (x, y) = (part.x, part.y);
        let mut add = |name: String, q: M| out.insert(name, q);
        match id.as_str() {
            "A1" => {
                for (name, q) in bought::xiao(part, z, thick) {
                    add(name, q);
                }
                add("XIAO.solder".into(), bought::xiao_solder(part, z));
            }
            "BT1" => {
                add("Holder".into(), part.place(bought::cell_holder(z)));
                add("Cell".into(), rod(x, y, 20., z - 4.35, z - 1.15));
            }
            "SW1" => {
                for (name, q) in ["body", "lever"].into_iter().zip(bought::slide_switch(z)) {
                    add(format!("SW1.{name}"), part.place(q));
                }
            }
            "SW2" | "SW3" => {
                let key = if id == "SW2" { "Left" } else { "Right" };
                let mut fitted = switch::on_board(part, BOARD_TOP + DECK)?;
                let stem = fitted
                    .shift_remove("Stem")
                    .context("switch without a stem")?;
                add(format!("{key}.stem"), stem);
                let rest: Vec<_> = fitted.into_values().collect();
                add(format!("{key}.switch"), union(&rest));
                // The pins end inside the board. Allow 1 mm of solder over each round pad.
                for p in part.pads.iter().filter(|p| p.kind == "thru_hole") {
                    ensure!(p.w == p.d, "{id}: pad {} is not round", p.number);
                    add(format!("{id}.{}", p.number), rod(p.x, p.y, p.w, z - 1.0, z));
                }
            }
            _ if starts(&part.kind, &["TestPoint"]) => {}
            _ => {
                ensure!(part.side == "B.Cu", "{id} is on the wrong side");
                let small = bought::soldered(part, z).with_context(|| id.clone())?;
                for (name, q) in ["body", "joints"].into_iter().zip(small) {
                    add(format!("{id}.{name}"), q);
                }
            }
        }
    }
    let screw = &bar(1.6, SEAT - LONGEST, SEAT + 0.1) + &bar(3.2, SEAT, SEAT + HEAD);
    out.insert("Screw".into(), real(screw));
    let nut = &nut(NUT_FACE - 1.30, NUT_FACE, 3.20) - &bar(1.63, 15., HALF);
    out.insert("Nut".into(), real(nut));
    Ok(out)
}
