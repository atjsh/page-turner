"""Reconstitute the six independent KiCad projects and screen actual exports."""

import argparse
import csv
import hashlib
import json
import math
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import interface
import shapely as sh
from shapely.affinity import scale, translate

HERE, ROOT = interface.HERE, interface.ROOT
PCB = ROOT / "pcb"
sys.path[:0] = [
    str(PCB / "placements"),
    str(HERE.parent / "fit"),
    str(ROOT / "validation"),
]
import cam
import electrical
import enclosure
import fit
from fab_cam import kicad_cli
from fab_geometry import children, design, one, require, vals

from pcb.placements.study import TRIAL_RULE

HOLD = "Engineering model using revision C electronics. Do not fabricate, flash, order, or connect power.\n"


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def save(file, data):
    file.write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


def materialize(name):
    """Copy a saved board and shared control files. Protect local edits."""
    board = interface.board(name)
    dest = board.parent
    dest.mkdir(parents=True, exist_ok=True)
    source = HERE / (name + ".kicad_pcb")
    sources = {board.name: source}
    for item in (
        "page-turner.kicad_sch",
        "page-turner.kicad_pro",
        "PageTurner.kicad_sym",
        "sym-lib-table",
        "fp-lib-table",
        "parts.csv",
    ):
        sources[item] = PCB / item
    rules = (PCB / "page-turner.kicad_dru").read_text()
    if name.endswith("2"):
        rules += TRIAL_RULE
    data = {target: file.read_bytes() for target, file in sources.items()}
    data["page-turner.kicad_dru"] = rules.encode()
    for target, content in data.items():
        file = dest / target
        if file.exists() and file.read_bytes() != content:
            raise ValueError(
                f"{file} has changed. Move this project aside to regenerate."
            )
    for target, content in data.items():
        if not (dest / target).exists():
            (dest / target).write_bytes(content)

    def hashes(folder):
        return {
            p.relative_to(folder): digest(p) for p in folder.rglob("*") if p.is_file()
        }

    for lib in ("PageTurner.pretty", "models"):
        if not (dest / lib).exists():
            shutil.copytree(PCB / lib, dest / lib)
        require(hashes(dest / lib) == hashes(PCB / lib), f"{name} {lib} is stale")
    (dest / "HOLD.txt").write_text(HOLD)
    save(
        dest / "manifest.json",
        {
            "id": name,
            "layers": int(name[-1]),
            "control": "C",
            "status": HOLD.strip(),
            "sha256": {f: digest(dest / f) for f in data},
            "shell_mm": interface.SHELL,
            "screw_axes_mm": interface.SCREWS,
            "support_axes_mm": interface.SUPPORTS,
            "boss_diameter_mm": interface.TOWER,
            "notch_radius_mm": interface.RADIUS,
            "thickness_mm": interface.THICKNESS,
            "battery": "one replaceable CR2032",
        },
    )
    return board


def schematic(board, pcb, parts):
    dest = board.parent

    def export(*args):
        subprocess.run(
            [kicad_cli(), *args], cwd=dest, check=True, capture_output=True, timeout=90
        )

    sch = board.with_suffix(".kicad_sch")
    export(
        "sch",
        "erc",
        "--format",
        "json",
        "--severity-all",
        "--exit-code-violations",
        "-o",
        "erc.json",
        sch,
    )
    export("sch", "export", "netlist", "--format", "kicadxml", "-o", "nets.xml", sch)
    export(
        "sch",
        "export",
        "bom",
        "--fields",
        "Reference,Value,Footprint",
        "-o",
        "bom.csv",
        sch,
    )
    export(
        "pcb",
        "export",
        "pos",
        "--format",
        "csv",
        "--units",
        "mm",
        "--smd-only",
        "-o",
        "smt.csv",
        board,
    )
    xml = ET.parse(dest / "nets.xml")
    pins = electrical.nets(pcb, xml)
    courts = electrical.courts(pcb)

    def read(file):
        with (dest / file).open() as f:
            return list(csv.DictReader(f))

    wanted = {
        ref: row["Package"]
        for row in read("parts.csv")
        for ref in row["References"].split()
    }
    smt = read("smt.csv")
    bom = read("bom.csv")
    require(
        len(bom) == len(wanted) == 45
        and {r["Reference"] for r in bom} == wanted.keys(),
        "BOM mismatch",
    )
    require(
        len(smt) == 43 and {r["Ref"] for r in smt} == wanted.keys() - {"SW1", "SW2"},
        "SMT mismatch",
    )
    for ref, package in wanted.items():
        require(parts[ref][1] == "PageTurner:" + package, ref + " footprint mismatch")
    for row in smt:
        x, y, a = fit.pose(parts[row["Ref"]])
        require(
            abs(x + 100 - float(row["PosX"])) < 1e-5
            and abs(y + 100 + float(row["PosY"])) < 1e-5
            and abs(math.remainder(a - float(row["Rot"]), 360)) < 1e-5
            and row["Side"] == "top",
            row["Ref"] + " SMT pose mismatch",
        )
    return {"pins": pins, "courts": courts, "bom": len(bom), "smt": len(smt)}


def access(board, parts, pads):
    items = enclosure.build(board, captive=True)
    fixed = {
        n: solid for n, (solid, _) in items.items() if not n.startswith("Retainer ")
    }
    report = {"errors": [], "clearances_mm": {}, "nearest": {}}
    # The only drilled locations used by this gauge are the four unchanged key terminals.
    fit.check_access(fixed, parts, report)
    posts = sh.MultiPoint(interface.SUPPORTS)
    # The related Whale -01 drawing shows an extra stake. The -03 pattern remains unverified.
    stakes = sh.union_all(
        [sh.box(x - 1, y - 0.75, x + 1, y + 0.75) for x, y in [(-15.1, 5), (15.1, -5)]]
    )
    advisory = []
    for pad in pads:
        if pad.ref == "VIA":
            continue
        xy = scale(translate(pad.metal, -100, 100), 1, -1, origin=(0, 0))
        name = f"{pad.ref}.{pad.pin}"
        gap = xy.distance(posts) - 0.8
        fit.record(report, "shim to land", gap, name)
        if gap <= 0:
            report["errors"].append(f"{name} under a support shim")
        if xy.distance(stakes) < 0.25:
            advisory.append(name)
    report["possible_stake_conflicts"] = sorted(advisory)
    return report


def screen(name):
    board = interface.board(name)
    pcb, parts, _ = design(board)
    check = schematic(board, pcb, parts)
    report = cam.screen(board)
    save(board.parent / "cam.json", report)
    lengths = defaultdict(float)
    for item in children(pcb, "segment"):
        lengths[one(item, "net")] += math.dist(vals(item, "start"), vals(item, "end"))
    layers = report["metrics"].get("layers")
    require(
        layers == int(name[-1]),
        f"{name} stack mismatch or CAM export failure {report['errors']}",
    )
    power = ("/CELL", "/LIMIT", "/SOURCE", "/USB5", "/VBUS", "/REG", "/SOFT", "/VDD")
    return {
        "board_sha256": digest(board),
        "schematic": check,
        "vias": len(children(pcb, "via")),
        "length_mm": round(sum(lengths.values()), 4),
        "supply_mm": round(sum(lengths[k] for k in power), 4),
        "nets_mm": {k: round(v, 4) for k, v in sorted(lengths.items())},
        "cam": report,
    }


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("names", nargs="*")
    p.add_argument("--materialize-only", action="store_true")
    p.add_argument(
        "--record",
        action="store_true",
        help="Update the checked-in comparison after all six pass geometry checks",
    )
    args = p.parse_args()
    names = args.names or interface.CASES
    if args.record and (args.names or args.materialize_only):
        p.error("--record requires a complete run")
    for name in names:
        materialize(name)
    if args.materialize_only:
        return
    require(Path.cwd() == ROOT, "Run from repository root for component library checks")
    cam.layout = interface
    with ThreadPoolExecutor(3) as pool:
        checks = dict(zip(names, pool.map(screen, names), strict=True))
    pair = {}
    usb = {}
    failures = []
    for name, report in checks.items():
        board = interface.board(name)
        poses = interface.positions(name)
        require(
            pair.setdefault(name[0], poses) == poses,
            name + " moved between layer counts",
        )
        pcb, parts, pads = design(board)
        paths = sorted(
            (
                one(t, "net"),
                one(t, "layer"),
                one(t, "width"),
                vals(t, "start"),
                vals(t, "end"),
            )
            for t in children(pcb, "segment")
            if one(t, "net").startswith("/USB_")
        )
        require(usb.setdefault(name[-1], paths) == paths, name + " USB route differs")
        report["access"] = access(board, parts, pads)
        save(board.parent / "checks.json", report)
        errors = report["cam"]["errors"] + report["access"]["errors"]
        print(
            name,
            report["length_mm"],
            "mm",
            report["vias"],
            "vias",
            report["access"]["clearances_mm"],
            errors,
            flush=True,
        )
        failures.extend(errors)
    require(not failures, str(failures))
    if args.record:
        save(HERE / "checks.json", checks)


if __name__ == "__main__":
    main()
