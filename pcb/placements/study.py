"""Build isolated, editable layout trials from Rev C and check the saved boards."""

import argparse
import hashlib
import json
import math
import shutil
import subprocess
import sys
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import sexpdata

HERE = Path(__file__).resolve().parent
PCB = HERE.parent
ROOT = PCB.parent
sys.path.insert(0, str(ROOT / "validation"))

import cam
import fit
from fab_cam import kicad_cli
from fab_geometry import children, design, one, vals

SOURCE = PCB / "page-turner.kicad_pcb"
TRIAL_RULE = """
(rule "USB wide parallel section"
  (condition "A.Type == 'Track' && (A.NetName == '/USB_P' || A.NetName == '/USB_N') && A.Width > 0.50mm")
  (constraint track_width (min 0.96mm) (max 0.96mm)))
"""
HOLD = "Placement study only. Do not fabricate. See pcb/placements/README.md.\n"


def entry(node, tag):
    return children(node, tag)[0]


def discard(node, predicate):
    node[:] = [e for e in node if not isinstance(e, list) or not predicate(e)]


def add(board, text):
    item = sexpdata.loads(text)
    # New tracks, zones and edges have stable IDs across repeated exports.
    uid = str(uuid.uuid5(uuid.NAMESPACE_URL, "page-turner/trials/" + text))
    item.append([sexpdata.Symbol("uuid"), uid])
    board.append(item)


def two_layers(board):
    inner = {"In1.Cu", "In2.Cu"}
    discard(entry(board, "layers"), lambda e: e[1] in inner)
    discard(board, lambda e: str(e[0]) == "zone" and one(e, "layer") in inner)
    stack = entry(entry(board, "setup"), "stackup")
    discard(stack, lambda e: e[1] in inner | {"dielectric 1", "dielectric 3"})
    core = next(e for e in children(stack, "layer") if e[1] == "dielectric 2")
    core[1] = "dielectric 1"
    entry(core, "thickness")[1] = 2.31
    entry(core, "epsilon_r")[1] = 4.2
    # Restrict the front pour only. Leave the back unbroken below the pair.
    add(
        board,
        """(zone (net "") (layer "F.Cu") (hatch edge 0.5)
        (connect_pads (clearance 0)) (min_thickness 0.15)
        (keepout (tracks allowed) (vias allowed) (pads allowed)
          (copperpour not_allowed) (footprints allowed))
        (fill (thermal_gap 0.3) (thermal_bridge_width 0.3))
        (polygon (pts (xy 98.64 93.61) (xy 101.56 93.61)
          (xy 101.56 106.19) (xy 98.64 106.19))))""",
    )


def compose(case, outlines, routes):
    board, parts, _ = design(SOURCE)
    for ref, target in case["positions"].items():
        fp = parts[ref]
        at = entry(fp, "at")
        delta = (target[2:] or [0])[0] - (at[3:] or [0])[0]
        at[1:] = target
        if delta:
            for pad in children(fp, "pad"):
                p = entry(pad, "at")
                p[3:] = [(p[3:] or [0])[0] + delta]
    if case["profile"] != "original":
        points = outlines[case["profile"]]
        discard(
            board, lambda e: str(e[0]) == "gr_line" and one(e, "layer") == "Edge.Cuts"
        )
        for (x, y), (u, v) in zip(points, points[1:] + points[:1], strict=True):
            add(
                board,
                f'(gr_line (start {x} {y}) (end {u} {v}) (stroke (width 0.05) (type default)) (layer "Edge.Cuts"))',
            )
    if case["layers"] == 2:
        two_layers(board)
    for zone in children(board, "zone"):
        discard(zone, lambda e: str(e[0]) == "filled_polygon")
    discard(
        board,
        lambda e: str(e[0]) in {"segment", "via"} and one(e, "net") in case["replace"],
    )
    for net, version in case["replace"].items():
        for layer, records in routes[net][version].items():
            if layer == "vias":
                for x, y, size, drill in records:
                    add(
                        board,
                        f'(via (at {x} {y}) (size {size}) (drill {drill}) (layers "F.Cu" "B.Cu") (net "{net}"))',
                    )
            else:
                for w, x, y, u, v in records:
                    add(
                        board,
                        f'(segment (start {x} {y}) (end {u} {v}) (width {w}) (layer "{layer}") (net "{net}"))',
                    )
    return board


def build(dest, case, profiles, routes):
    # Refuse to overwrite a trial that might have been edited in KiCad.
    dest.mkdir(parents=True, exist_ok=False)
    (dest / "HOLD.txt").write_text(HOLD)
    for name in ("PageTurner.pretty", "models"):
        shutil.copytree(PCB / name, dest / name)
    for name in (
        "PageTurner.kicad_sym",
        "fp-lib-table",
        "sym-lib-table",
        "page-turner.kicad_pro",
        "page-turner.kicad_sch",
        "page-turner.kicad_dru",
    ):
        shutil.copyfile(PCB / name, dest / name)
    if case["layers"] == 2:
        with (dest / "page-turner.kicad_dru").open("a") as f:
            f.write(TRIAL_RULE)
    path = dest / SOURCE.name
    path.write_text(sexpdata.dumps(compose(case, profiles, routes)))
    r = subprocess.run(
        [
            kicad_cli(),
            "pcb",
            "drc",
            "--refill-zones",
            "--save-board",
            "--schematic-parity",
            "--all-track-errors",
            "--severity-all",
            "--format",
            "json",
            "-o",
            dest / "drc.json",
            path,
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=90,
    )
    if r.returncode:
        raise RuntimeError(r.stdout + r.stderr)
    return path


def evaluate(path):
    b, _, _ = design(path)
    lengths = {}
    for t in children(b, "segment"):
        key = one(t, "net")
        lengths[key] = lengths.get(key, 0.0) + math.dist(
            vals(t, "start"), vals(t, "end")
        )
    mechanical = fit.screen(path)
    electrical = cam.screen(path)
    return {
        "placement_checks_passed": mechanical["ok"] and electrical["ok"],
        "vias": len(children(b, "via")),
        "tracks_mm": round(sum(lengths.values()), 4),
        "net_lengths_mm": {key: round(v, 4) for key, v in sorted(lengths.items())},
        "mechanical": mechanical,
        "cam": electrical,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "var/placements")
    parser.add_argument(
        "--check-only",
        action="store_true",
        help="Inspect existing trial projects without regenerating.",
    )
    parser.add_argument("variants", nargs="*")
    args = parser.parse_args()
    specs = json.loads((HERE / "layouts.json").read_text())
    routes = json.loads((HERE / "routes.json").read_text())
    if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != specs["reference_sha256"]:
        parser.error(
            "The source layout changed. Rebase routes and placements before reusing this study."
        )
    out = args.out.resolve()
    if PCB in out.parents or out == PCB:
        parser.error("Use a separate output tree outside pcb/")
    cases = specs["cases"]
    names = args.variants or list(cases)
    if set(names) - cases.keys() or len(set(names)) != len(names):
        parser.error(f"Choose unique trial names from {list(cases)}")
    if not args.check_only and any((out / n).exists() for n in names):
        parser.error("Trial exists. Use --check-only or choose a new --out directory.")
    out.mkdir(parents=True, exist_ok=True)

    def generate(name):
        return build(out / name, cases[name], specs["profiles"], routes)

    paths = {n: out / n / SOURCE.name for n in names}
    if not args.check_only:
        with ThreadPoolExecutor(max_workers=2) as pool:
            list(pool.map(generate, names))
    results = {}
    for key, path in {"Revision C": SOURCE, **paths}.items():
        info = evaluate(path)
        results[key] = info
        ok = info["placement_checks_passed"]
        print(
            key,
            "clear" if ok else "failed",
            info["vias"],
            "vias",
            info["tracks_mm"],
            "mm",
            flush=True,
        )
        for error in info["mechanical"]["errors"] + info["cam"]["errors"]:
            print("  ", error)
    (out / "checks.json").write_text(
        json.dumps(results, indent=2, allow_nan=False) + "\n"
    )
    if not all(info["placement_checks_passed"] for info in results.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
