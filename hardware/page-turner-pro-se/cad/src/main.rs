//! cargo run --release -p page-turner-pro-se-cad -- prints | check | guide | web | walls PART | boards | check-boards
mod board;
#[path = "../../../keyboard-se/button.rs"]
#[allow(dead_code)]
mod button;
mod case;
mod check;
#[path = "../../../keyboard-se/fitted.rs"]
mod fitted;
mod parts;
#[allow(dead_code)]
#[path = "../../../keyboard-se/pcb.rs"]
mod pcb;
mod places;
mod plan;
#[path = "../../../keyboard-se/planes.rs"]
mod planes;
#[allow(dead_code)]
mod se;
#[allow(dead_code, clippy::duplicate_mod)]
#[path = "../../../keyboard-se/sheet.rs"]
mod sheet;
mod web;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Walls of at least 0.8 mm, as JLC3DP asks for. The rays lean so that none runs along a face.
/// Spared are corners, 0.3 at their very tips.
const GRID: cad::walls::Grid = cad::walls::Grid {
    tilt: 0.02,
    step: 0.1,
    slope: 20.,
    least: 0.80,
    spare: [20, 20, 0],
};

/// The tunnel for the lanyard has the sharp edges of Page Turner Air at its two openings.
const FRAME: cad::walls::Grid = cad::walls::Grid {
    spare: [140, 140, 45],
    ..GRID
};

/// The post of a cap is that of the Pro keyboards: open where the slots meet its round, with edges there.
/// Only its last 1.5 mm to the root is closed, by walls of 0.60.
const CAP: cad::walls::Grid = cad::walls::Grid {
    spare: [560, 720, 30],
    ..GRID
};

/// The lower edge of the base is round, as on Page Turner Air. There only parallel faces count as a wall.
const BASE: cad::walls::Grid = cad::walls::Grid {
    slope: 3.,
    spare: [0, 0, 2700],
    ..GRID
};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    job: Job,
}
#[derive(Subcommand)]
enum Job {
    /// Write the STL files of the printed parts.
    Prints,
    /// Check fit and movements.
    Check,
    /// Parts for the drawings of both guides and, with --exact, the dimensioned part geometry.
    Guide {
        #[arg(long)]
        exact: bool,
    },
    /// Website parts for keyboard/web_model.py.
    Web,
    /// Walls of a printed part.
    Walls { part: String },
    /// Regenerate the KiCad files, part list and positions. The tracks stay.
    Boards {
        /// Take the tracks from board.ses of this folder.
        #[arg(long)]
        tracks: Option<PathBuf>,
        /// Write board.dsn for the router Freerouting into this folder.
        #[arg(long)]
        router: Option<PathBuf>,
    },
    /// Check that the board files are current, and their rules, parity and net list with KiCad.
    CheckBoards,
    /// A section of the closed case as SVG: at a height z, or upright at x.
    Section {
        across: String,
        #[arg(allow_hyphen_values = true)]
        at: f64,
        file: PathBuf,
    },
    /// Every part as a file, for pictures and studies.
    Parts { folder: PathBuf },
}
fn size(name: &str, q: &cad::M) {
    let b = q.bounding_box().unwrap();
    let [x, y, z] = std::array::from_fn(|i| b.max()[i] - b.min()[i]);
    println!(
        "{name:24} {x:.2} x {y:.2} x {z:.2}  z {:.2}..{:.2}  {:.3} cm3  {} piece(s)",
        b.min()[2],
        b.max()[2],
        q.volume() / 1000.,
        q.decompose().len()
    );
}
fn main() -> Result<()> {
    match Args::parse().job {
        Job::Prints => {
            for (name, q) in case::prints() {
                size(&name, &q);
                cad::write(case::here().join(format!("stl/{name}.stl")), &q)?;
            }
        }
        Job::Check => check::run()?,
        Job::Guide { exact } => {
            if exact {
                cad::keep_exact();
            }
            web::guide()?
        }
        Job::Web => web::write()?,
        Job::Walls { part } => {
            let grid = if part.starts_with("cap") {
                &CAP
            } else if part == "base" {
                &BASE
            } else if part == "frame" {
                &FRAME
            } else {
                &GRID
            };
            println!(
                "{:?}",
                cad::walls::check(case::here().join(format!("stl/{part}.stl")), grid)?.1
            );
        }
        Job::CheckBoards => board::check(places::SOLID)?,
        Job::Boards { tracks, router } => {
            if let Some(folder) = router {
                let b = board::Board::new(places::SOLID)?;
                std::fs::write(folder.join("board.dsn"), b.dsn()?)?;
            } else {
                board::write(places::SOLID, tracks.as_deref())?;
            }
        }
        Job::Section { across, at, file } => {
            let mut s = String::from(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-26 -34 52 60' width='1560' height='1800'><rect x='-60' y='-60' width='140' height='140' fill='white'/>",
            );
            for (name, q) in case::assembly()? {
                let q = match across.as_str() {
                    "x" => q
                        .translate(-at, 0., 0.)
                        .rotate(0., 90., 0.)
                        .rotate(0., 0., 90.)
                        .slice_to_cross_section(0.)
                        .mirror(1., 0.),
                    _ => q.slice_to_cross_section(at),
                };
                let colour = match name.split(' ').next().unwrap() {
                    "frame" => "#bbb",
                    "base" => "#7ad",
                    "Board" => "#4a6",
                    "Jack" => "#e90",
                    "Parts" => "#333",
                    "Screw" | "Nut" => "#a3c",
                    _ if name.contains("keycap") => "#ddd",
                    _ => "#68c",
                };
                let d: String = q
                    .to_polygons()
                    .iter()
                    .map(|p| {
                        format!(
                            "M{}Z",
                            p.iter()
                                .map(|[x, y]| format!("{x:.3} {:.3}", -y))
                                .collect::<Vec<_>>()
                                .join("L")
                        )
                    })
                    .collect();
                s += &format!(
                    "<path d='{d}' fill='{colour}' fill-opacity='.75' fill-rule='evenodd' stroke='#000' stroke-width='.04'/>"
                );
            }
            std::fs::write(file, s + "</svg>")?;
        }
        Job::Parts { folder } => {
            std::fs::create_dir_all(&folder)?;
            for (name, q) in case::assembly()? {
                size(&name, &q);
                cad::write(folder.join(format!("{name}.stl")), &q)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_sockets_are_left_for_the_hands() -> Result<()> {
        let b = board::Board::new(places::SOLID)?;
        let bare = b.parts.iter().filter(|p| p.lcsc.is_empty());
        let hand: Vec<_> = bare.filter(|p| !p.mpn.is_empty()).collect();
        assert!(hand.iter().all(|p| se::front(p)));
        let sockets = hand.iter().filter(|p| p.mpn == board::SOCKET);
        assert_eq!(sockets.map(|p| &p.id).collect::<Vec<_>>(), ["SW2", "SW3"]);
        Ok(())
    }
}
