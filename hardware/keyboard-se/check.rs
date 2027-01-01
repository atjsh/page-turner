//! rustc --edition 2024 check.rs && ./check <scratch directory>
mod foot;
#[path = "core.rs"]
mod se;
mod sheet;
use se::{P, Part};
use std::{collections::BTreeSet, fs, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(std::env::args_os().nth(1).unwrap());
    fs::create_dir_all(&out).unwrap();
    let library = sheet::library();
    assert_eq!(library, include_str!("SE.kicad_sym"));
    fs::write(out.join("SE.kicad_sym"), library).unwrap();
    fs::write(
        out.join("sym-lib-table"),
        sheet::TABLE.replace("../../../keyboard-se/", ""),
    )
    .unwrap();
    let dir = out.join("SE.pretty");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        out.join("fp-lib-table"),
        foot::TABLE.replace("../../../library/", ""),
    )
    .unwrap();
    fs::write(
        dir.join("Dome_front.kicad_mod"),
        include_str!("../library/120.pretty/Dome_front.kicad_mod"),
    )
    .unwrap();
    fs::write(
        dir.join("SOD-123.kicad_mod"),
        include_str!("../library/120.pretty/SOD-123.kicad_mod"),
    )
    .unwrap();
    for p in se::compact([0., 0.], [90., 80.], Some([20., 80.]))
        .iter()
        .take_while(|p| p.id != "R22" && p.id != "J1")
    {
        let [w, h, z] = p.body;
        assert!(
            p.at[0].abs() + w / 2. <= 11.5 && p.at[1].abs() + h / 2. <= 8.5 && z <= 1.8,
            "{}",
            p.id
        );
    }
    let table = include_str!("../split-keyboard-air/enclosure/keys.csv");
    for (side, cpu, input, output) in [
        ("AirL", 63., 114.3, None),
        ("AirR", 105., 147.64, Some([10.85, 94.55])),
        ("L", 63., 114.3, None),
        ("R", 105., 147.64, Some([10.85, 94.55])),
    ] {
        let generate = if side.starts_with("Air") {
            se::compact
        } else {
            se::parts
        };
        let parts = generate([cpu, 76.2], [input, 94.55], output);
        let keys = table
            .lines()
            .skip(1)
            .filter_map(|line| {
                let c: Vec<_> = line.split(',').collect();
                if !side.ends_with(c[0]) || c[17].is_empty() {
                    return None;
                }
                Some(sheet::Key {
                    id: c[16],
                    number: 1 + c[17].parse::<usize>().unwrap(),
                    row: c[18].parse().unwrap(),
                    col: c[19].parse::<usize>().unwrap() % 6,
                    switch: "Contact",
                    foot: "Dome_front",
                    mpn: "",
                    lcsc: "",
                    diode: "SOD-123",
                })
            })
            .collect::<Vec<_>>();
        let mut expected = BTreeSet::new();
        for k in &keys {
            for (part, pin, net) in [
                ("D", 1, format!("S{}", k.row)),
                ("D", 2, format!("K_{}", k.id)),
                ("SW", 1, format!("C{}", k.col)),
                ("SW", 2, format!("K_{}", k.id)),
            ] {
                expected.insert(format!("{part}{} {pin} {net}", k.number));
            }
        }
        let mut pads = vec![];
        for p in &parts {
            for pad in &p.pads {
                if !pad.net.is_empty() {
                    expected.insert(format!("{} {} {}", p.id, pad.n, pad.net));
                }
                let centre = [p.at[0] + pad.at[0], p.at[1] + pad.at[1]];
                for &(id, q, size) in &pads {
                    let gap = |i: usize| {
                        let q: se::P = q;
                        let size: se::P = size;
                        (centre[i] - q[i]).abs() - (pad.size[i] + size[i]) / 2.
                    };
                    assert!(
                        gap(0).max(gap(1)) >= 0.1299,
                        "{} {} near {} at {q:?}",
                        p.id,
                        pad.n,
                        id
                    );
                }
                pads.push((&p.id, centre, pad.size));
            }
        }
        for p in &parts {
            fs::write(
                dir.join(format!("{}.kicad_mod", p.foot)),
                foot::footprint(p),
            )
            .unwrap();
        }
        let drawing = sheet::schematic(side, side, foot::LIB, &parts, &keys);
        fs::write(out.join(format!("{side}.kicad_pro")), "{}").unwrap();
        let file = out.join(format!("{side}.kicad_sch"));
        fs::write(&file, drawing).unwrap();
        let xml = out.join(format!("{side}.xml"));
        let cli = |args: &[&str], dest: &std::path::Path| {
            Command::new("kicad-cli")
                .arg("sch")
                .args(args)
                .arg("-o")
                .arg(dest)
                .arg(&file)
                .status()
                .unwrap()
                .success()
        };
        assert!(cli(&["export", "netlist", "--format", "kicadxml"], &xml));
        let data = fs::read_to_string(xml).unwrap();
        let board: String = parts.iter().map(|p| foot::write(p, Some(side))).collect();
        let mut got = BTreeSet::new();
        for net in data.split("<net code=").skip(1) {
            let field = |k: &str| net.split_once(k).unwrap().1.split('"').next().unwrap();
            let full = field("name=\"");
            let Some(name) = full.strip_prefix('/') else {
                assert!(
                    full.starts_with("unconnected-")
                        && board.contains(&format!("(net \"{full}\")"))
                );
                continue;
            };
            for node in net.split("<node ref=\"").skip(1) {
                let id = node.split('"').next().unwrap();
                let pin = node
                    .split_once("pin=\"")
                    .unwrap()
                    .1
                    .split('"')
                    .next()
                    .unwrap();
                got.insert(format!("{id} {pin} {name}"));
            }
        }
        for diff in got.symmetric_difference(&expected) {
            eprintln!("Net mismatch: {diff}");
        }
        assert!(got == expected);
        println!(
            "{side}: {} parts, {} fitted, {} pad connections and {} keys",
            parts.len(),
            parts.iter().filter(|p| !p.lcsc.is_empty()).count(),
            got.len(),
            keys.len()
        );
        assert!(cli(
            &["erc", "--exit-code-violations"],
            &out.join(format!("{side}.rpt"))
        ));
    }
}
