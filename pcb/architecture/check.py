"""Reproduce the joined results from local evidence and optionally bundle a review copy."""

import argparse
import csv
import hashlib
import io
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile

import compare
import cost
import cutaway
import packing
import setback

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WORK = ROOT / "var/architecture"
PROJECTS = {"Gate": (2, 57), "Tapered": (2, 59), "Fallback": (4, 54)}


def load(path):
    return json.loads((HERE / path).read_text())


def verify_table(path, rows):
    raw = io.StringIO()
    out = csv.DictWriter(raw, fieldnames=list(rows[0]), lineterminator="\n")
    out.writeheader()
    out.writerows(rows)
    assert raw.getvalue() == (HERE / path).read_text(), f"Regenerate {path}"


def mechanical():
    base = packing.run()
    assert len(base) == 74 and sum(t["screened"] for t in base) == 1306551
    assert base == load("packing.json")
    screen = list(setback.run())
    assert screen == load("setback.json")
    assert cutaway.render(base) == (HERE / "cutaway.svg").read_text()
    assert cutaway.extended() == (HERE / "long.svg").read_text()
    fitted = {(t["shell"], t["setback_mm"], t["shift"]): t for t in screen}
    assert fitted["high", 0.55, False]["limit"] == "USB pins"
    assert fitted["high", 0.55, False]["clearance"] == 0.04
    assert fitted["stacked", 1, True]["clearance"] < 0
    assert fitted["wide-tall", 1, False]["clearance"] < 0
    assert fitted["long-stack", 1, False]["clearance"] == 0.4
    assert len(load("space.json")["placements"]) == 8
    deeper = compare.profile("long-stack-original")
    assert deeper["covered_shims"] == 4 and deeper["bare_insertion_mm"] > 0
    assert deeper["poses"] == 434 and deeper["blank_body_intersection_mm3"] == 0
    assert len(compare.read("shape/results.csv")) == 23
    assert all(int(v["poses"]) == 434 for v in compare.read("shape/results.csv"))
    # A shallow view must catch a switch with the shorter ribs.
    angles = compare.read("shape/angles.csv")
    assert max(float(v["left_mm2"]) for v in angles if v["shield"] == "first") > 1
    passing = {v["case"] for v in angles if v["shield"] == "extended"}
    assert len(passing) == 7
    for cap in passing:
        compare.profile(cap)
    # The shorter base and stock posts fail even before adding the second branch.
    assert all(t["clearance"] < 0 for t in base if t["shell"] == "compact")
    assert all(
        t["clearance"] < 0
        for t in base
        if t["pack"] == "2032 row" and t["mount"] == "existing"
    )
    print(
        "Fit and motion data match. Detected the short-rib exposure and tray conflicts."
    )


def policy():
    with TemporaryDirectory() as temp:
        executable = Path(temp) / "policy"
        subprocess.run(
            [
                "cc",
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Werror",
                HERE / "power/policy.c",
                "-o",
                executable,
            ],
            check=True,
        )
        data = subprocess.run(
            [executable], capture_output=True, check=True, text=True
        ).stdout
        assert data == (HERE / "power/policy.csv").read_text()
        assert len(data.splitlines()) == 223
    print(
        "Three dual-cell policies checked across 300 voltage pairs and startup, USB and removal transitions."
    )


def electrical():
    transient = compare.read("power/transient.csv")
    caps = compare.read("power/caps.csv")
    assert len(transient) == 135 and len(caps) == 66
    (recorded,) = [r for r in transient if r["test"] == "control"]
    assert abs(float(recorded["min_V"]) - 2.063904) < 0.00001
    pair = {
        r["R_ohm"]: float(r["min_V"])
        for r in transient
        if r["test"] == "ISP2053-AX"
        and r["cells"] == "matched"
        and r["corner"] == "lossy"
    }
    assert pair["750"] < 2.3 < pair["390"]
    assert {
        r["caps"]: r["cuts"]
        for r in caps
        if r["test"] == "keyburst"
        and r["cells"] == "matched"
        and r["corner"] == "lossy"
    } == {"6": "0", "4": "1", "3": "1"}
    for name, count in {
        "direct": 5040,
        "series": 720,
        "faults": 60,
        "runtime": 960,
        "budgets": 360,
    }.items():
        assert len(compare.read(f"power/{name}.csv")) == count
    broad = compare.read("usb.csv")
    fine = compare.read("fine.csv")
    assert len(broad) == 54 and len(fine) == 16
    for r in broad + fine:
        assert (76.5 <= float(r["ohm"]) <= 103.5) == (r["in_section_range"] == "True")
    assert all(
        float(r["ohm"]) > 103.5
        for r in broad
        if r["layout"] != "Fallback" and "end" in r["section"]
    )
    assert sorted(
        float(r["ohm"]) for r in fine if r["in_section_range"] == "False"
    ) == [104.292, 107.854]
    builds = load("radio/results.json")
    for key in ("nrf52833", "nrf5340", "network", "stm32wb"):
        app = builds[key]
        assert (
            app["flash_used_B"] < app["flash_slot_B"]
            and app["RAM_used_B"] < app["RAM_region_B"]
        )
    boot = builds["boot_nrf52833"]
    assert len(boot["rejected"]) == 2
    assert boot["settings_first"] == builds["nrf52833"]["NVS_offset"]
    assert int(boot["last_address"], 16) < int(boot["settings_first"], 16)
    print("Power, USB and firmware evidence checked, including expected failures.")


def boards(results):
    assert results.keys() == PROJECTS.keys()
    for name, (layers, vias) in PROJECTS.items():
        item = results[name]
        assert item["ERC"] == "clear" and item["BOM"] == 45 and item["vias"] == vias
        assert (
            item["fit"]["ok"]
            and item["artwork"]["ok"]
            and len(item["faults_rejected"]) == 4
        )
        assert item["artwork"]["metrics"]["layers"] == layers
        assert item["artwork"]["metrics"]["nets"] == 51 and item["pins"].startswith(
            "154 "
        )
        assert {"antenna", "usb", "radio_lands", "drill_rules", "apertures"} <= item[
            "artwork"
        ]["checks"].keys()


def comparison():
    rows = list(compare.matrix())
    assert len(rows) == 55 and all(
        r["release"] == "HOLD" and r["cpu_V"] < r["warning_V"] for r in rows
    )
    assert all(r["nominal_V"] < r["warning_V"] for r in rows if r["shell"] == "compact")
    assert {r["radio"] for r in rows} == cost.RADIOS.keys()
    assert {
        r["carrier_clearance_mm"]
        for r in rows
        if r["shell"] == "compact" and r["chip"] == "nRF5340"
    } == {-0.1}
    verify_table("comparison.csv", rows)
    prices = [
        {k: round(v, 4) if isinstance(v, float) else v for k, v in r.items()}
        for r in cost.run()
    ]
    assert len(prices) == 1680
    verify_table("costs.csv", prices)
    result = compare.report(rows)
    assert "@@" not in result and result.count("data:image/") == 8
    print("55 comparisons and 1,680 budgets reproduced. All candidates remain on hold.")
    return result


def followup():
    subprocess.run([sys.executable, "-B", HERE / "supply/verify.py"], check=True)
    trial = load("dual/results.json")
    assert trial["nrf5340"]["flash_used_B"] < trial["nrf5340"]["flash_slot_B"]
    assert trial["monitor"]["target_delay_ms"] == 250 and "27000" in trial["policy"]
    assert "release" in trial["preflight"] and "unchanged flash" in trial["storage"]
    tray = load("tray/results.json")
    assert (
        tray["wrong_index_degrees_rejected"] == 359
        and tray["service"]["steps_each"] == 121
    )
    assert [t["rf_mm"] for t in tray["spatial_stress"]] == [0.4, 0.15, 0]
    active = load("tray/active.json")
    assert active["terminal_conflicts"] == load("tray/lands.json")
    assert {t["shell"] for t in active["trials"]} == {"long-stack", "tall"}
    for t in active["trials"]:
        assert not t["retained_vias"]["package_and_terminal_fit"]
        assert t["fresh_copper"]["package_and_terminal_fit"]
        assert t["fresh_copper"]["inventory_count"] == 59
    usb = compare.read("usb/sections.csv")
    assert len(usb) == 22
    assert [r["screen"] for r in usb if r["design"] == "trial"] == ["True"] * 8
    assert [r["screen"] for r in usb if r["design"] == "close-ground"] == ["False"] * 2
    wire = compare.read("wired/wired.csv")
    staged = compare.read("wired/staged.csv")
    assert len(wire) == 81 and len(staged) == 25
    assert max(float(r["excess_uC"]) for r in staged if r["mode"] == "VDD") < 50
    assert max(float(r["excess_uC"]) for r in staged if r["mode"] == "stuck") > 50
    assert (
        min(
            float(r["min_window_V"])
            for r in staged
            if r["mode"] == "VDD" and r["load_mA"] == "16"
        )
        > 2.3
    )
    print(
        "Verified trial firmware, carrier, four-layer sections and USB power evidence."
    )


def bundle(report):
    src = WORK / "boards"
    actual = json.loads((src / "checked.json").read_text())
    boards(actual)
    assert (WORK / "comparison.html").read_text() == report, (
        "Regenerate comparison.html"
    )
    files = {
        WORK / "comparison.html": "comparison.html",
        src / "checked.json": "boards/checked.json",
        HERE.parent / "architecture-plan.md": "pcb/architecture-plan.md",
    }
    # Include only the local study, library files and the three inspected design projects.
    for path in HERE.rglob("*"):
        if path.is_file() and path.suffix in {
            ".md",
            ".c",
            ".cjs",
            ".h",
            ".inc",
            ".overlay",
            ".conf",
            ".txt",
            ".py",
            ".sh",
            ".json",
            ".csv",
            ".svg",
            ".pdf",
            ".png",
            ".html",
        }:
            files[path] = str(path.relative_to(ROOT))
    for name in PROJECTS:
        folder = src / name
        board = folder / "page-turner.kicad_pcb"
        assert hashlib.sha256(board.read_bytes()).hexdigest() == actual[name]["sha256"]
        includes = [
            "HOLD.txt",
            "fp-lib-table",
            "sym-lib-table",
            "parts.csv",
            "initial-drc.json",
            "PageTurner.kicad_sym",
        ]
        includes += [
            f"page-turner.kicad_{suffix}" for suffix in ["pro", "sch", "pcb", "dru"]
        ]
        selection = (
            [folder / k for k in includes]
            + list(folder.glob("PageTurner.pretty/*.kicad_mod"))
            + list(folder.glob("models/*.wrl"))
        )
        for path in selection:
            files[path] = str(path.relative_to(WORK))
    target = WORK / "Page-Turner-review-only.zip"
    with ZipFile(target, "w", compression=ZIP_DEFLATED) as archive:
        archive.writestr(
            "START-HERE.txt",
            "Page Turner engineering study. Fabrication, charging and flashing are on hold.\n"
            "Open comparison.html offline, then pcb/architecture/README.md.\n"
            "boards/ contains single-cell nRF52833 compatibility projects only.\n"
            "The deeper dual-cell study has no routed board. Use the full checkout for\n"
            "reruns and for references outside pcb/architecture/. KiCad 10 libraries\n"
            "are needed for standard 3D parts. Do not order or fabricate these projects.\n",
        )
        for p, dest in files.items():
            archive.write(p, dest)
    with ZipFile(target) as archive:
        assert archive.testzip() is None
        print(len(archive.namelist()), "review files in", target)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O to enable evidence checks")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--package",
        action="store_true",
        help="Include locally inspected KiCad sources in a review ZIP",
    )
    args = parser.parse_args()
    mechanical()
    policy()
    electrical()
    boards(load("boards.json"))
    followup()
    html = comparison()
    if args.package:
        bundle(html)
