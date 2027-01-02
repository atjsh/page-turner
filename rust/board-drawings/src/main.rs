//! The layers of the printed circuit boards for the website, plotted by KiCad from the files that the board maker's are from.
//! cargo run --release -p board-drawings
mod board;
mod figure;
mod ink;

use anyhow::{Context, Result};
use board::{Hole, Kind};
use ink::{View, bounds, hundredths, join};
use pcb_check::{gerber, kicad};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

/// The boards of each product, as folders below `hardware`.
const PRODUCTS: [(&str, &[&str]); 14] = [
    ("page-turner-pro-se", &["page-turner-pro-se/pcb/board"]),
    ("page-turner-air", &["page-turner-air/pcb/prod2-th"]),
    (
        "split-keyboard-air-se",
        &[
            "split-keyboard-air-se/pcb/left",
            "split-keyboard-air-se/pcb/right",
        ],
    ),
    ("split-keyboard-air", &["keyboard/pcb/board"]),
    (
        "solid-keyboard-air-se",
        &["solid-keyboard-air-se/pcb/solid"],
    ),
    ("solid-keyboard-air", &["keyboard/pcb/board"]),
    (
        "split-keyboard-pro-se",
        &[
            "split-keyboard-pro-se/pcb/left",
            "split-keyboard-pro-se/pcb/right",
        ],
    ),
    (
        "split-keyboard-pro",
        &[
            "split-keyboard-pro/pcb/left",
            "split-keyboard-pro/pcb/right",
        ],
    ),
    (
        "solid-keyboard-pro-se",
        &["solid-keyboard-pro-se/pcb/solid"],
    ),
    ("solid-keyboard-pro", &["solid-keyboard-pro/pcb/solid"]),
    (
        "split-keyboard-120-se",
        &[
            "split-keyboard-120-se/pcb/left",
            "split-keyboard-120-se/pcb/right",
        ],
    ),
    (
        "split-keyboard-120",
        &[
            "split-keyboard-120/pcb/left",
            "split-keyboard-120/pcb/right",
        ],
    ),
    (
        "solid-keyboard-120-se",
        &["solid-keyboard-120-se/pcb/solid"],
    ),
    ("solid-keyboard-120", &["solid-keyboard-120/pcb/solid"]),
];

/// Boards without room for a designator below each small part.
const DENSE: [&str; 4] = [
    "page-turner-pro-se/pcb/board",
    "split-keyboard-pro-se/pcb/left",
    "split-keyboard-pro-se/pcb/right",
    "solid-keyboard-pro-se/pcb/solid",
];

/// The circuits that are wired by hand, round the board of the same product.
const WIRINGS: [(&str, &[&str]); 2] = [
    (
        "split-keyboard-air",
        &[
            "split-keyboard-air/pcb/left",
            "split-keyboard-air/pcb/right",
        ],
    ),
    ("solid-keyboard-air", &["solid-keyboard-air/pcb/solid"]),
];

/// The pictures in their order on the page, with KiCad's names and a colour for each.
const LAYERS: [(&str, &str, &str); 8] = [
    ("front-silkscreen", "F_Silkscreen", "#9a7200"),
    ("front-mask", "F_Mask", "#a63cc0"),
    ("front-copper", "F_Cu", "#d3302f"),
    ("inner-one-copper", "In1_Cu", "#527118"),
    ("inner-two-copper", "In2_Cu", "#aa487d"),
    ("back-copper", "B_Cu", "#2468cf"),
    ("back-mask", "B_Mask", "#0b8f83"),
    ("back-silkscreen", "B_Silkscreen", "#b04a63"),
];

#[derive(Serialize)]
struct Board {
    /// Of the KiCad files that the pictures are from, and of the files for the board maker that belong to them.
    sources: BTreeMap<String, String>,
    size: [f64; 2],
    /// Width and height of its pictures, in mm.
    frames: BTreeMap<&'static str, [f64; 2]>,
    #[serde(flatten)]
    facts: board::Facts,
    holes: Vec<Drill>,
}
#[derive(Serialize)]
struct Drill {
    /// The letter in the drawing with the measures.
    mark: Option<char>,
    kind: Kind,
    /// Width, and length if it is not round.
    size: Vec<f64>,
    count: usize,
}
#[derive(Serialize)]
struct Wiring {
    sources: BTreeMap<String, String>,
    frames: BTreeMap<&'static str, [f64; 2]>,
}
#[derive(Serialize)]
struct Plan {
    /// Their colours, for the page.
    layers: BTreeMap<&'static str, &'static str>,
    products: BTreeMap<&'static str, &'static [&'static str]>,
    boards: BTreeMap<&'static str, Board>,
    wired: BTreeMap<&'static str, &'static [&'static str]>,
    wirings: BTreeMap<&'static str, Wiring>,
}

/// The pictures of one board and their sizes.
struct Folder<'a>(&'a Path, BTreeMap<&'static str, [f64; 2]>);
impl Folder<'_> {
    fn write(&mut self, name: &'static str, text: &str, view: &View) -> Result<()> {
        fs::create_dir_all(self.0)?;
        fs::write(self.0.join(format!("{name}.svg")), text)?;
        self.1
            .insert(name, view.size().map(|mm| hundredths(mm) as f64 / 100.));
        Ok(())
    }
}

fn circuit(sch: &Path, pictures: &mut Folder) -> Result<()> {
    let temp = tempfile::tempdir()?;
    kicad(
        &[
            "sch",
            "export",
            "svg",
            "--black-and-white",
            "--no-background-color",
            "--exclude-drawing-sheet",
        ],
        sch,
        temp.path(),
    )?;
    let name = sch.file_stem().unwrap().to_string_lossy();
    let inks = ink::read(&temp.path().join(format!("{name}.svg")), true)?;
    let view = around(bounds(&inks).context("Empty schematic")?, false);
    pictures.write("circuit", &view.file(&view.draw(&inks, "#000")), &view)
}

/// A view with a little room round these corners.
fn around([a, b]: [ink::Point; 2], below: bool) -> View {
    View {
        frame: [a.map(|n| n - 0.5), b.map(|n| n + 0.5)],
        below,
    }
}

fn fingerprint(data: &[u8]) -> String {
    Sha256::digest(data)[..8]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn source(folder: &str, file: &Path) -> String {
    format!("{folder}/{}", file.file_name().unwrap().to_string_lossy())
}

fn drills(holes: &[Hole]) -> Vec<Drill> {
    let mut all = BTreeMap::<_, usize>::new();
    for hole in holes {
        *all.entry(hole.size()).or_default() += 1;
    }
    let mm = |n: i64| n as f64 / 100.;
    all.into_iter()
        .enumerate()
        .map(|(n, ((kind, wide, long), count))| Drill {
            mark: (kind != Kind::Via).then(|| figure::mark(n)),
            kind,
            size: if long == wide {
                vec![mm(wide)]
            } else {
                vec![mm(wide), mm(long)]
            },
            count,
        })
        .collect()
}

fn make(root: &Path, folder: &'static str, out: &Path) -> Result<Board> {
    let name = folder.rsplit('/').next().unwrap();
    let path = root.join("hardware").join(folder).join(name);
    let [pcb, sch] = ["kicad_pcb", "kicad_sch"].map(|end| path.with_extension(end));
    let temp = tempfile::tempdir()?;
    let [plots, order] = ["plots", "order"].map(|name| temp.path().join(name));
    let board = board::parse(&pcb)?;
    let facts = board::facts(&board, &board::parse(&sch)?)?;
    let inner = if facts.layers == 4 {
        ",In1.Cu,In2.Cu"
    } else {
        ""
    };
    let layers = format!("{}{inner},F.Fab,B.Fab", gerber::LAYERS);
    let plot = [
        "pcb",
        "export",
        "svg",
        "--mode-multi",
        "--black-and-white",
        "--exclude-drawing-sheet",
        "--page-size-mode",
        "1",
        "--drill-shape-opt",
        "0",
        "--subtract-soldermask",
        "--layers",
        &layers,
    ];
    kicad(&plot, &pcb, &plots)?;
    // The factory puts parts on some boards, so there is a stencil too.
    let stencil = root
        .join("hardware")
        .join(folder)
        .join(format!("{name}-positions.csv"))
        .exists();
    let layers = format!(
        "{}{inner}{}",
        gerber::LAYERS,
        if stencil { ",B.Paste" } else { "" }
    );
    kicad(
        &[
            "pcb",
            "export",
            "gerbers",
            "--no-x2",
            "--subtract-soldermask",
            "--layers",
            &layers,
        ],
        &pcb,
        &order,
    )?;
    let order = gerber::order_files(&pcb, &order)?;

    let layer = |layer: &str| {
        ink::read(
            &plots.join(format!("{name}-{layer}.svg")),
            !layer.ends_with("Fab"),
        )
    };
    let edge = layer("Edge_Cuts")?;
    let [a, b] = bounds(&edge).context("No outline")?;
    let silk = [layer("F_Silkscreen")?, layer("B_Silkscreen")?];
    // Some lettering and the contacts of a socket end a little outside.
    let printed = silk.iter().filter_map(bounds).fold([a, b], join);
    let view = around(printed, false);
    let holes = board::holes(&order)?;
    let circles = figure::circles(&view, &holes);
    let mut pictures = Folder(out, BTreeMap::new());
    for (file, kicad, colour) in LAYERS {
        if file.starts_with("inner-") && inner.is_empty() {
            continue;
        }
        let mut picture = view.draw(&layer(kicad)?, colour);
        if file.ends_with("silkscreen") && picture.is_empty() {
            continue;
        }
        if !file.ends_with("silkscreen") {
            picture += &format!(r##"<path fill="#fff" d="{}"/>"##, circles);
        }
        pictures.write(file, &view.file(&picture), &view)?;
    }
    let rings = format!(
        r##"<path fill="none" stroke="#000" stroke-width="8" d="{}"/>"##,
        circles
    );
    let outline = view.file(&(view.draw(&edge, "#000") + &rings));
    pictures.write("outline", &outline, &view)?;

    let fab = [layer("F_Fab")?, layer("B_Fab")?];
    let placed = fab.iter().filter_map(bounds).fold(printed, join);
    for (i, side) in ['F', 'B'].into_iter().enumerate() {
        let view = around(placed, i == 1);
        let (copper, mask) = (
            layer(&format!("{side}_Cu"))?,
            layer(&format!("{side}_Mask"))?,
        );
        let inks = [&copper, &mask, &silk[i], &fab[i], &edge].map(|inks| &inks[..]);
        let drawing = figure::parts(
            &view,
            inks,
            &holes,
            &board::labels(&board, side, DENSE.contains(&folder))?,
        );
        pictures.write(
            ["front-parts", "back-parts"][i],
            &view.file(&drawing),
            &view,
        )?;
    }
    let mut sizes: Vec<_> = holes.iter().map(Hole::size).collect();
    sizes.sort();
    sizes.dedup();
    let mut points = board::corners(&board);
    points.extend(board::screws(&board)?);
    // On a small board also where the keys are.
    let pegs: Vec<_> = holes
        .iter()
        .filter(|hole| hole.kind == Kind::Bare)
        .collect();
    if pegs.len() <= 10 {
        points.extend(
            pegs.iter()
                .map(|hole| [0, 1].map(|i| (hole.ends[0][i] + hole.ends[1][i]) / 2.)),
        );
    }
    let (drawing, view) = figure::measures([a, b], &edge, &holes, &sizes, &points);
    pictures.write("measures", &drawing, &view)?;
    circuit(&sch, &mut pictures)?;

    let mut sources = BTreeMap::new();
    for file in [&pcb, &sch] {
        sources.insert(source(folder, file), fingerprint(&fs::read(file)?));
    }
    for (name, text) in &order {
        sources.insert(
            format!("{folder}/gerber/{}", name.to_string_lossy()),
            fingerprint(text.as_bytes()),
        );
    }
    let size = [0, 1].map(|i| hundredths(b[i] - a[i]) as f64 / 100.);
    Ok(Board {
        sources,
        size,
        frames: pictures.1,
        facts,
        holes: drills(&holes),
    })
}

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = root.join("apps/website/src/boards");
    if out.exists() {
        fs::remove_dir_all(&out)?;
    }
    let mut boards = BTreeMap::new();
    for &folder in PRODUCTS.iter().flat_map(|(_, boards)| *boards) {
        if !boards.contains_key(folder) {
            let board =
                make(&root, folder, &out.join(folder.replace("/pcb/", "-"))).context(folder)?;
            println!("{folder}: {:?} mm", board.size);
            boards.insert(folder, board);
        }
    }
    let mut wirings = BTreeMap::new();
    for &folder in WIRINGS.iter().flat_map(|(_, folders)| *folders) {
        let sch = root
            .join("hardware")
            .join(folder)
            .join(folder.rsplit('/').next().unwrap())
            .with_extension("kicad_sch");
        let place = out.join(folder.replace("/pcb/", "-"));
        let mut pictures = Folder(&place, BTreeMap::new());
        circuit(&sch, &mut pictures)?;
        let sources = BTreeMap::from([(source(folder, &sch), fingerprint(&fs::read(&sch)?))]);
        wirings.insert(
            folder,
            Wiring {
                sources,
                frames: pictures.1,
            },
        );
    }
    let layers = LAYERS.map(|(name, _, colour)| (name, colour)).into();
    let plan = Plan {
        layers,
        products: PRODUCTS.into(),
        boards,
        wired: WIRINGS.into(),
        wirings,
    };
    fs::write(
        out.join("plan.json"),
        serde_json::to_string_pretty(&plan)? + "\n",
    )?;
    Ok(())
}
