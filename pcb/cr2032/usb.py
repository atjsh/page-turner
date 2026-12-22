"""Screen the routed pair from connector pads to the radio on each refilled board.

Each strip is divided into slices <= 0.10 mm. Use the measured spacing to the
opposite signal and to the nearest connected side ground. atlc solves a *local*
symmetric section. It does not include bends, 3D return currents or terminations.
"""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import shapely as sh

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE / "boards"), str(HERE.parent / "placements")]
import cam
import interface
from cam import fab, fab_usb, geo

WORK = ROOT / "var/cr2032/usb"
SOLVER = ROOT / "var/validation/atlc/bin/atlc"
cam.layout = interface
SOLUTIONS = {}


def analyze(path, tmp):
    report = {"warnings": [], "errors": []}
    pcb, _, pads, layers = cam.export(path, tmp, report)
    assert not report["errors"], report
    n = len(layers)
    job, plots = fab.read_layers(tmp, layers, interface.THICKNESS, pcb)
    holes = [
        h
        for f, plated in zip(fab.DRILLS, (True, False), strict=True)
        for h in geo.drill_file(tmp / f, plated, n)
    ]
    probes = geo.ipc_pads(tmp / fab.IPC, pads, n)
    copper = [geo.artwork(plots[name]) for name in layers]
    faces, groups = geo.connectivity(copper, holes, probes)

    def net(layer, name):
        area = sh.union_all(
            [
                p
                for i, p in enumerate(faces[layer])
                if groups[layer, i].lstrip("/") == name
            ]
        )
        assert area.area > 0
        return area

    ground = net(0, "GND")
    plane = net(1, "GND")
    stack = job["MaterialStackup"]
    layer = next(s for s in stack if s["Type"] == "Dielectric")
    h = layer["Thickness"]
    dk = float(layer.get("DielectricConstant", "4.2"))
    cu, mask = [
        next(s["Thickness"] for s in stack if s["Type"] == name)
        for name in ("Copper", "SolderMask")
    ]
    pitch = 0.005 if n == 4 else 0.01

    def solve(width, gap, side, corner=0):
        dw = round(width * 0.1 / pitch) * pitch * corner
        case = (
            width + dw,
            gap - dw,
            h * (1 - 0.1 * corner),
            cu + 0.005 * corner,
            dk + 0.2 * corner,
            mask + 0.005 * corner,
            side - dw,
            pitch,
        )
        if case not in SOLUTIONS:
            key = hashlib.sha256(repr(case).encode()).hexdigest()[:16]
            file = WORK / f"{key}.bmp"
            SOLUTIONS[case] = fab_usb.solve(SOLVER, file, *case)
        return SOLUTIONS[case]

    rows = []
    zones = {}
    for label, pin, j in [("P", "8", "6"), ("N", "10", "7")]:
        opposite = net(0, "USB_N" if label == "P" else "USB_P")
        lines, graph, lengths, trunk, _ = cam.usb_route(
            pcb, pads, "/USB_" + label, pin, j, 0.2 if n == 4 else 0.96
        )
        for line, width in lines:
            steps = math.ceil(line.length / 0.10)
            region = "trunk" if line is trunk else "ends"
            for i in range(steps):
                point = line.interpolate((i + 0.5) / steps, normalized=True)
                # Nearest conductor, including the other signal's pad and branches.
                # Model both halves with the local width at an asymmetric transition.
                gap = point.distance(opposite) - width / 2
                side = point.distance(ground) - width / 2
                assert min(side, gap) > 0.1, (point, gap, side)
                section_gap = min(1.2, max(0.16, round(gap / 0.02) * 0.02))
                section_side = min(0.8, max(0.16, round(side / 0.02) * 0.02))
                z = solve(width, section_gap, section_side)
                zone = zones.setdefault((region, width), [])
                zone.append((gap, side, z, line.length / steps))
                rows.append(
                    (
                        label,
                        region,
                        point.x - 100,
                        point.y + 100,
                        line.length / steps,
                        width,
                        gap,
                        side,
                        section_gap,
                        section_side,
                        z,
                        int(plane.covers(point)),
                    )
                )
        assert abs(sum(r[4] for r in rows if r[0] == label) - graph.length) < 1e-5
        assert min(lengths) > 0
    summary = {}
    for (zone, width), entries in sorted(zones.items()):
        g, side, zs, ds = zip(*entries)
        min_gap, min_side = [round(min(v) / pitch) * pitch for v in (g, side)]
        summary[zone] = {
            "width_mm": width,
            "sum_both_mm": round(sum(ds), 4),
            "sampled_range_ohm": [min(zs), max(zs)],
            "outside_mm": round(
                sum(d for z, d in zip(zs, ds) if not 76.5 <= z <= 103.5), 4
            ),
            "closest_nominal_ohm": solve(width, min_gap, min_side),
            "closest_no_side_ohm": solve(width, min_gap, math.inf),
            "closest_etch_corner_ohm": solve(width, min_gap, min_side, 1),
            "open_etch_corner_ohm": solve(width, min_gap, math.inf, -1),
        }
    return {
        "stack_mm": [cu, h, mask],
        "dk": dk,
        "samples": len(rows),
        "off_reference_samples": sum(1 - r[-1] for r in rows),
        "sections": summary,
    }, rows


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    data = {}
    for case in interface.CASES:
        path = interface.board(case)
        sha = hashlib.sha256(path.read_bytes()).hexdigest()
        assert (
            sha
            == hashlib.sha256(
                (HERE / "boards" / f"{case}.kicad_pcb").read_bytes()
            ).hexdigest()
        )
        with TemporaryDirectory() as tmp:
            result, rows = analyze(path, Path(tmp))
        with (WORK / f"{case}.csv").open("w", newline="") as f:
            w = csv.writer(f)
            w.writerow(
                [
                    "signal",
                    "zone",
                    "x_mm",
                    "y_mm",
                    "length_mm",
                    "width_mm",
                    "gap_mm",
                    "gnd_mm",
                    "bin_gap",
                    "bin_gnd",
                    "ohm",
                    "return",
                ]
            )
            w.writerows(rows)
        data[case] = dict(board_sha256=sha, **result)
        print(case, result, len(SOLUTIONS), flush=True)
    (HERE / "usb.json").write_text(json.dumps(data, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
