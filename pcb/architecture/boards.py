"""Regenerate isolated, routed ISP1907-HT compatibility probes from saved routes.

No change to the switch locations or battery circuit. No manufacturing release.
"""

import argparse
import csv
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from collections import Counter
from copy import deepcopy
from dataclasses import replace
from pathlib import Path

import sexpdata

HERE = Path(__file__).resolve().parent
PCB = HERE.parent
ROOT = PCB.parent
SOURCE = PCB / "placements"
sys.path[:0] = [str(SOURCE), str(ROOT / "validation")]
import cam
import electrical
import fab_cam
import fit
import study
from fab_geometry import Defect, children, design, require

OLD = "ISP1807_LR_reduced"
NEW = "ISP1907_HT_reduced"
CLI = fab_cam.kicad_cli()
CASES = ("Gate", "Tapered", "Fallback")
MECH = {str(i) for i in range(49, 63)}
PINS = {
    1: "GND",
    6: "LEFT",
    7: "GND",
    8: "USB_P",
    10: "USB_N",
    12: "VBUS",
    13: "RESET",
    14: "GND",
    16: "GND",
    18: "GND",
    20: "RF",
    21: "GND",
    22: "RF",
    23: "GND",
    24: "GND",
    25: "GND",
    26: "VDD",
    28: "SWDIO",
    30: "SWCLK",
    31: "GND",
    32: "RIGHT",
    36: "VSENSE",
}


def convert(data):
    # Only isolated pads 65..78 on U1 change numbers. Reject any extra substitutions.
    text = data.replace(OLD, NEW).replace("ISP1807-LR", "ISP1907-HT")

    def sub(hit):
        return hit[1] + str(int(hit[2]) - 16)

    return re.sub(
        r'(\((?:number|pin|pad) "|U1-MECH-Pad)(6[5-9]|7[0-8])(?=["\)])', sub, text
    )


def build(dest, name, layouts):
    spec = layouts["cases"][name]
    board = study.build(
        dest,
        spec,
        layouts["profiles"],
        json.loads((SOURCE / "routes.json").read_text()),
    )
    (dest / "HOLD.txt").write_text(
        "ISP1907-HT compatibility experiment. No cell, assembly or fabrication. See pcb/architecture/README.md.\n"
    )
    # Keep a new land pattern as well as matching symbol pins in both libraries.
    for path in [board, board.with_suffix(".kicad_sch"), dest / "PageTurner.kicad_sym"]:
        path.write_text(convert(path.read_text()))
    lib = dest / "PageTurner.pretty"
    (lib / (NEW + ".kicad_mod")).write_text(
        convert((lib / (OLD + ".kicad_mod")).read_text())
    )
    (dest / "parts.csv").write_text(convert((PCB / "parts.csv").read_text()))
    subprocess.run(
        [
            CLI,
            "pcb",
            "drc",
            "--refill-zones",
            "--save-board",
            "--all-track-errors",
            "--schematic-parity",
            "--format",
            "json",
            "--severity-all",
            "-o",
            dest / "drc.json",
            board,
        ],
        check=True,
        capture_output=True,
    )
    (dest / "drc.json").rename(dest / "initial-drc.json")


def drawing(parts, pads):
    fp = parts["U1"]
    props = {p[1]: p[2] for p in children(fp, "property")}
    require(
        fp[1] == "PageTurner:" + NEW and props["Value"] == "ISP1907-HT",
        "Expected HT, never LL",
    )
    u1 = [p for p in pads if p.ref == "U1"]
    require(
        Counter(p.pin for p in u1) == Counter([*MECH, *map(str, PINS)]),
        "Wrong HT pad set",
    )
    for p in u1:
        if p.pin in MECH:
            require(
                p.net == f"unconnected-(U1-MECH-Pad{p.pin})",
                "Unexpected mechanical pad connection",
            )
        else:
            require(p.net == "/" + PINS[int(p.pin)], f"ISP1907-HT pad {p.pin}: {p.net}")
    # DS1907 R12 pp 11–15. Use the corresponding drawing coordinate only
    # for geometry comparisons. The emitted and independently read IPC retain 49–62.
    return [
        replace(p, pin=str(int(p.pin) + 16)) if p.ref == "U1" and p.pin in MECH else p
        for p in pads
    ]


def test_faults(parts, pads):
    def reject(pp, modified):
        try:
            fab_cam.reduced_lga(pp, drawing(pp, modified), cam.REV_C_PATTERN)
        except Defect:
            return
        raise Defect("Accepted deliberately faulty module")

    for pin, params in [
        ("8", {"net": "/USB_N"}),
        ("49", {"net": "/GND"}),
        ("62", {"pin": "78"}),
    ]:
        reject(
            parts,
            [
                replace(p, **params) if p.ref == "U1" and p.pin == pin else p
                for p in pads
            ],
        )
    swapped = deepcopy(parts)
    next(p for p in children(swapped["U1"], "property") if p[1] == "Value")[2] = (
        "ISP1907-LL"
    )
    reject(swapped, pads)
    return [
        "USB polarity",
        "mechanical pad tied to ground",
        "obsolete pad number",
        "LL variant",
    ]


def inspect(dest):
    board = dest / study.SOURCE.name
    sch = board.with_suffix(".kicad_sch")
    with tempfile.TemporaryDirectory() as temp:
        tmp = Path(temp)
        erc = tmp / "erc.json"
        netlist = tmp / "netlist.xml"
        for cmd in (
            ["erc", "--severity-all", "--format", "json", "-o", erc],
            ["export", "netlist", "--format", "kicadxml", "-o", netlist],
        ):
            subprocess.run([CLI, "sch", *cmd, sch], check=True, capture_output=True)
        issues = [
            i for s in json.loads(erc.read_text())["sheets"] for i in s["violations"]
        ]
        require(not issues, f"ERC {issues[:2]}")
        xml = ET.parse(netlist)
        pcb, parts, pads = design(board)
        drawing(parts, pads)
        require(
            (dest / "parts.csv").read_text()
            == convert((PCB / "parts.csv").read_text()),
            "Unexpected BOM change",
        )
        with (dest / "parts.csv").open() as f:
            equipment = {
                r: row for row in csv.DictReader(f) for r in row["References"].split()
            }
        values = {
            item.get("ref"): item.findtext("value")
            for item in xml.findall("./components/comp")
        }
        require(
            {k for k in parts if not k.startswith("TP")} == equipment.keys(),
            "BOM population differs",
        )
        for key, spec in equipment.items():
            props = {p[1]: p[2] for p in children(parts[key], "property")}
            require(
                props["Value"] == spec["Value"] == values[key],
                f"Value mismatch on {key}",
            )
            require(
                parts[key][1] == "PageTurner:" + spec["Package"],
                f"Footprint mismatch on {key}",
            )
        require(
            xml.findtext("./components/comp[@ref='U1']/value") == "ISP1907-HT",
            "module mismatch",
        )
        foot = sexpdata.loads(
            (dest / "PageTurner.pretty" / (NEW + ".kicad_mod")).read_text()
        )
        # A library footprint has no placement. Its land pattern is at zero rotation.
        foot.append(sexpdata.loads("(at 0 0)"))
        require(
            fit.pattern(foot) == fit.pattern(parts["U1"]),
            "Module footprint library differs",
        )
        # Check actual nets against the original 22 signal assignments plus
        # 14 isolated pins. Normalize only those mechanical IDs for legacy checks.
        u = parts["U1"]
        u[1] = "PageTurner:" + OLD
        for pin in children(u, "pad"):
            if pin[1] in MECH:
                pin[1] = str(int(pin[1]) + 16)
        for node in xml.findall("./nets/net/node[@ref='U1']"):
            if node.get("pin") in MECH:
                node.set("pin", str(int(node.get("pin")) + 16))
        nets = electrical.nets(pcb, xml)
        # The 8 x 8 x 1 body and the physical pad shapes are shared.
        # A geometry-only copy lets the placement checker compare that envelope.
        equiv = tmp / board.name
        equiv.write_text(sexpdata.dumps(pcb))
        fit_result = fit.screen(equiv)
        require(fit_result["ok"], str(fit_result["errors"]))
    _, parts, pads = design(board)
    faults = test_faults(parts, pads)
    copper = cam.screen(board, radio_projection=drawing)
    require(copper["ok"], str(copper["errors"]))
    return {
        "ERC": "clear",
        "BOM": len(equipment),
        "pins": nets,
        "faults_rejected": faults,
        "fit": fit_result,
        "artwork": copper,
        "vias": len(children(pcb, "via")),
        "sha256": hashlib.sha256(board.read_bytes()).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "var/architecture/boards")
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()
    out = args.out.resolve()
    require(out != PCB and PCB not in out.parents, "Keep experiments outside pcb/")
    layouts = json.loads((SOURCE / "layouts.json").read_text())
    require(
        hashlib.sha256(study.SOURCE.read_bytes()).hexdigest()
        == layouts["reference_sha256"],
        "Rebase source first",
    )
    if not args.check_only:
        require(
            not any((out / n).exists() for n in CASES),
            "Choose a fresh output path or --check-only",
        )
        for name in CASES:
            build(out / name, name, layouts)
    results = {}
    for name in CASES:
        results[name] = inspect(out / name)
        print(
            name,
            results[name]["pins"],
            results[name]["artwork"]["metrics"]["layers"],
            flush=True,
        )
    (out / "checked.json").write_text(
        json.dumps(results, indent=2, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    main()
