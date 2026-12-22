"""Local USB section sensitivity using actual route geometry. No compliance claim."""

import csv
import hashlib
import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "validation"))
from fab_geometry import children, design, one, require, vals
from fab_usb import solve

ATLC = Path(os.getenv("VALIDATION_TOOLS", ROOT / "var/validation")) / "atlc/bin/atlc"


def sample(board, y):
    lines = []
    for net in ("/USB_P", "/USB_N"):
        hits = []
        for t in children(board, "segment"):
            if one(t, "net") != net:
                continue
            x0, y0 = vals(t, "start")
            x1, y1 = vals(t, "end")
            if min(y0, y1) < y < max(y0, y1):
                require(x0 == x1, "Not a straight section")
                hits.append((x0, one(t, "width")))
        require(len(hits) == 1, "Branch in USB section")
        lines.extend(hits)
    (x, w), (x2, w2) = lines
    require(w == w2, "Asymmetric traces")
    return w, round(abs(x - x2) - w, 5)


def run(folder):
    checks = json.loads((folder / "checked.json").read_text())
    probes = []
    for name, row in checks.items():
        usb = row["artwork"]["metrics"]["usb"]
        path = folder / name / "page-turner.kicad_pcb"
        require(
            hashlib.sha256(path.read_bytes()).hexdigest() == row["sha256"],
            "Rerun boards.py first",
        )
        board, _, _ = design(path)
        layers = children(vals(vals(board, "setup"), "stackup"), "layer")
        core = next(l for l in layers if l[1] == "dielectric 1")
        h, dk = one(core, "thickness"), one(core, "epsilon_r")
        sections = [("U1 end", 90.94), ("middle", 99.0), ("USB end", 107.51)]
        for label, y in sections:
            w, g = sample(board, y)
            # Effective transverse edge, before/after each width step.
            # The real junctions flare, bend and branch. A 2D solver cannot
            # establish their transient response. The two side-fill hypotheses
            # avoid extrapolating the middle section's pour to either end.
            mid = label == "middle"
            side = round(usb["side_ground_mm"] / 0.005) * 0.005 if mid else 0.18
            for tag, dist in (("with pour", side), ("without pour", float("inf"))):
                probes.append(
                    (name, label, y, tag, (w, g, h, 0.035, dk, 0.01, dist, 0.005))
                )
            # Repeat the original broad stress screen. Then test what a
            # tighter etch + dielectric process alone would buy at both ends.
            for fraction in (0.10, 0.05):
                for sign in (-1, 1):
                    dw = sign * round(w * fraction / 0.005) * 0.005
                    dh = sign * round(h * fraction / 0.005) * 0.005
                    args = (
                        w + dw,
                        g - dw,
                        h - dh,
                        0.035 + sign * 0.005,
                        dk + sign * 0.2,
                        0.01 + sign * 0.005,
                        side - dw if sign > 0 else float("inf"),
                        0.005,
                    )
                    probes.append(
                        (name, label, y, f"combined {sign * fraction:+.0%}", args)
                    )
    with TemporaryDirectory() as tmp:

        def impedance(item):
            index, args = item
            return args, solve(ATLC, str(Path(tmp) / f"{index}.bmp"), *args)

        with ThreadPoolExecutor(max_workers=3) as pool:
            results = dict(
                pool.map(impedance, enumerate(dict.fromkeys(p[-1] for p in probes)))
            )
    with (HERE / "usb.csv").open("w", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(
            [
                "layout",
                "section",
                "y_mm",
                "case",
                "width_mm",
                "gap_mm",
                "core_mm",
                "copper_mm",
                "Dk",
                "mask_mm",
                "side_mm",
                "grid_mm",
                "ohm",
                "in_section_range",
            ]
        )
        for name, label, y, tag, args in probes:
            z = results[args]
            out.writerow(
                [
                    name,
                    label,
                    y,
                    tag,
                    *[round(v, 5) for v in args],
                    z,
                    76.5 <= z <= 103.5,
                ]
            )
    print(len(probes), "local cross sections,", len(results), "unique solves")


if __name__ == "__main__":
    run(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "var/architecture/boards")
