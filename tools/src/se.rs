//! Keymaps of the SE keyboards, and a test of their wired link against ZMK's own source.
//!
//! The ZMK container has no Rust, so this runs before firmware/keyboard-se/build.sh and leaves <side>.keymap in its output folder.

use anyhow::{Context, Result, ensure};
use key_table::Key;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The text from `begin` up to `end`, or to the end of the source.
fn section<'a>(text: &'a str, begin: &str, end: Option<&str>) -> Result<&'a str> {
    let from = &text[text.find(begin).with_context(|| format!("no {begin}"))?..];
    Ok(match end {
        Some(end) => &from[..from.find(end).with_context(|| format!("no {end}"))?],
        None => from,
    })
}

/// Only the split keyboard has two B and Space keys.
fn expand(text: &str, split: bool) -> Result<String> {
    let mut parts = text.split("AGAIN(");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (inner, rest) = part.split_once(')').context("AGAIN without an end")?;
        if split {
            out.push_str(inner);
        }
        out.push_str(rest);
    }
    Ok(out)
}

/// The bindings of every layer.
fn layers(source: &str) -> Result<Vec<Vec<String>>> {
    let (_, keymap) = source.split_once("    keymap {").context("no keymap")?;
    let blocks = keymap.split("bindings = <").skip(1);
    blocks
        .map(|block| {
            let (keys, _) = block.split_once(">;").context("bindings without an end")?;
            let words = |key: &str| key.split_whitespace().collect::<Vec<_>>().join(" ");
            Ok(keys.split('&').skip(1).map(words).collect())
        })
        .collect()
}

fn left_keys(keys: &[Key]) -> Vec<&str> {
    let left = keys.iter().filter(|key| key.side == "L");
    left.map(|key| key.position.as_str()).collect()
}

/// The released split keymap without the radio and its hold behavior.
fn keymap(released: &str, keys: &[Key], left: bool) -> Result<String> {
    let text = section(released, "        update:", None)?.replace("&new_pc 0 N", "&trans");
    let note = section(&text, "        // Fn and N", Some("\n"))?.to_owned();
    let split = keys.len() == 62;
    let mut text = expand(&text, split)?.replace(
        &note,
        if split {
            "        // Hold Fn and either B for the USB bootloader."
        } else {
            "        // Hold Fn and B for the USB bootloader."
        },
    );
    if left {
        // This half only transmits matrix state. Studio runs on the computer side.
        let unlock = section(&text, "        unlock:", Some("    };\n    keymap"))?.to_owned();
        text = text.replace(&unlock, "").replace("&unlock 0 M", "&trans");
    }
    ensure!(
        !text.contains("&bt") && !text.contains("AGAIN"),
        "the radio is still in the keymap"
    );
    let mut out = format!(
        "#define ZMK_BEHAVIORS_OMIT_OUT\n#include <behaviors.dtsi>\n#include <dt-bindings/zmk/keys.h>\n/ {{\n    behaviors {{\n{text}\n"
    );
    if left {
        let keys = left_keys(keys).join(" ");
        out += &format!("/ {{ zephyr,user {{ left-keys = <{keys}>; }}; }};\n");
    }
    Ok(out)
}

/// Both keymaps, left first, after a check of the matrix and of every key in both layers.
fn keymaps(root: &Path, keys: &[Key]) -> Result<[String; 2]> {
    let dts = fs::read_to_string(root.join("firmware/keyboard-se/boards/split_se/split_se.dts"))?;
    let pins: Vec<&str> = dts
        .split("<&gpio0 ")
        .skip(1)
        .filter_map(|rest| rest.split(' ').next())
        .collect();
    let want: Vec<String> = (0..16).map(|pin| pin.to_string()).collect();
    ensure!(pins == want, "pins of the matrix: {pins:?}");
    ensure!(
        dts.contains("split_keyboard_air.dtsi") && dts.contains("solid_keyboard_air.dtsi"),
        "another matrix"
    );

    ensure!(keys.len() == 62 && keys[50].name == "M", "key table");
    let mut places = BTreeSet::new();
    for key in keys {
        let (row, col): (u8, u8) = (key.matrix_row.parse()?, key.matrix_col.parse()?);
        let right = key.side == "R";
        ensure!(
            row < if right { 6 } else { 5 } && (col / 6 == 1) == right && places.insert((row, col)),
            "matrix place of {}",
            key.id
        );
    }

    let released = fs::read_to_string(root.join("firmware/common/keyboard.keymap"))?;
    let [base, mut fun] = <[_; 2]>::try_from(layers(&expand(&released, true)?)?)
        .ok()
        .context("two layers")?;
    ensure!(
        base.len() == 62 && fun.len() == 62 && base[55] == "mo 1",
        "released layers"
    );
    ensure!(
        (1..13).all(|i| fun[i] == format!("kp F{i}")),
        "function keys"
    );
    ensure!(
        fun[47..51] == ["update 0 B", "update 0 B", "new_pc 0 N", "unlock 0 M"],
        "held keys"
    );
    fun[49] = "trans".into();
    let right = keymap(&released, keys, false)?;
    ensure!(
        layers(&right)? == [base.clone(), fun.clone()],
        "right keymap"
    );
    fun[50] = "trans".into();
    let left = keymap(&released, keys, true)?;
    ensure!(layers(&left)? == [base, fun], "left keymap");
    Ok([left, right])
}

fn solid(root: &Path) -> Result<String> {
    let keys = key_table::read(&root.join("hardware/solid-keyboard-air/enclosure/keys.csv"))?;
    ensure!(
        keys.len() == 60 && keys[49].name == "M" && keys[54].name == "Fn",
        "solid matrix"
    );
    let source = fs::read_to_string(root.join("firmware/common/keyboard.keymap"))?;
    let map = keymap(&source, &keys, false)?;
    let mut expected = layers(&expand(&source, false)?)?;
    ensure!(
        expected.len() == 2
            && expected.iter().all(|l| l.len() == 60)
            && expected[1][47..50] == ["update 0 B", "new_pc 0 N", "unlock 0 M"],
        "solid layers"
    );
    expected[1][48] = "trans".into();
    ensure!(layers(&map)? == expected, "solid bindings");
    Ok(map)
}

/// Compiles the sender, parser and dispatcher of an app for this computer, without a Zephyr kernel, and runs test.c on them.
fn link(here: &Path, app: &Path, patched: bool, left: &[&str], temp: &Path) -> Result<()> {
    let part = |path: PathBuf, begin: &str, end: Option<&str>| -> Result<String> {
        let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        Ok(section(&text, begin, end)
            .with_context(|| path.display().to_string())?
            .to_owned())
    };
    let wired = app.join("src/split/wired");
    let central = if patched {
        "extern bool se_link_active"
    } else {
        "static void publish_events_work(struct k_work *work) {"
    };
    let mut body = vec![
        format!("#define PATCHED {}", u8::from(patched)),
        format!("#define DT_PROP(node, property) {{{}}}", left.join(",")),
        part(
            app.join("include/zmk/split/transport/types.h"),
            "enum zmk_split_transport_connections_status",
            None,
        )?,
        part(
            wired.join("wired.h"),
            "#define ZMK_SPLIT_WIRED_ENVELOPE_MAGIC_PREFIX",
            Some("typedef void"),
        )?,
        part(wired.join("wired.c"), "int zmk_split_wired_get_item", None)?,
        part(
            wired.join("peripheral.c"),
            "static ssize_t get_payload_data_size",
            Some("static bool is_enabled;"),
        )?,
        part(wired.join("central.c"), central, None)?,
    ];
    if patched {
        let matrix = part(
            app.join("module/drivers/kscan/kscan_gpio_matrix.c"),
            "static bool first = true, suppress;",
            Some("#endif"),
        )?;
        body.extend([
            part(here.join("port.c"), "static bool recover", Some("#endif"))?,
            part(
                app.join("module/include/zmk/debounce.h"),
                "#define DEBOUNCE_COUNTER_BITS",
                None,
            )?,
            "#define BIT_MASK(n) ((1U << (n)) - 1)".into(),
            part(
                app.join("module/lib/zmk_debounce/debounce.c"),
                "static uint32_t get_threshold",
                None,
            )?,
            "static void startup_m(struct zmk_debounce_state *matrix_state) {".into(),
            "#define state_index_rc(...) 0".into(),
            matrix.replace("data->matrix_state", "matrix_state"),
            "}".into(),
        ]);
    }
    fs::write(temp.join("wired.inc"), body.join("\n"))?;
    for enums in ["-fshort-enums", "-fno-short-enums"] {
        let binary = temp.join("transport");
        run(Command::new("cc")
            .args(["-std=c11", enums, "-I"])
            .arg(temp)
            .arg(here.join("test.c"))
            .args(["-lz", "-o"])
            .arg(&binary))?;
        run(&mut Command::new(&binary))?;
    }
    Ok(())
}

fn run(command: &mut Command) -> Result<()> {
    let status = command.status().with_context(|| format!("{command:?}"))?;
    ensure!(status.success(), "{command:?}: {status}");
    Ok(())
}

/// `zmk` is the pinned checkout without changes.
pub fn prepare(root: &Path, zmk: &Path, out: &Path) -> Result<()> {
    let here = root.join("firmware/keyboard-se");
    let keys = key_table::read(&root.join("hardware/split-keyboard-air/enclosure/keys.csv"))?;
    let [left, right] = keymaps(root, &keys)?;
    let positions = left_keys(&keys);
    ensure!(positions.len() == 28, "keys on the left");

    let temp = tempfile::tempdir()?;
    let app = zmk.join("app");
    link(&here, &app, false, &positions, temp.path())?;
    run(Command::new("cp").arg("-R").args([&app, temp.path()]))?;
    run(Command::new("git")
        .current_dir(temp.path())
        .arg("apply")
        .arg(here.join("zmk.patch")))?;
    link(
        &here,
        &temp.path().join("app"),
        true,
        &positions,
        temp.path(),
    )?;

    fs::create_dir_all(out)?;
    fs::write(out.join("solid.keymap"), solid(root)?)?;
    fs::write(out.join("left.keymap"), left)?;
    fs::write(out.join("right.keymap"), right)?;
    println!("SE keymaps and wired link agree with the released keyboard.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_keyboard_se_keymaps() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let keys = key_table::read(&root.join("hardware/split-keyboard-air/enclosure/keys.csv"))?;
        solid(&root)?;
        keymaps(&root, &keys).map(drop)
    }
}
