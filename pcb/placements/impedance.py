"""Screen straight two-layer USB trunks before routing, from the repository root.

    validation/.venv/bin/python -B pcb/placements/impedance.py

Use the same local solvers as validation/factory.md. This is not a validator.
Dimensions in mm. Assume the archived two-layer stack's Dk 4.2, 35 um copper
and 10 um mask on each face. KiCad's 100 MHz bare model has no side copper.
atlc uses the project's finite grounded box, odd symmetry, mask Dk 3.7 and
symmetric side pours. For the 0.96/0.28 trunk also move the outer walls
farther from the pair at 10 um resolution. Negative wall margin in a stress
case means the side pour starts outside the original computational box.
No launches, necks, registration, ground gaps, electrical length or measured
stack data. A nominal section cannot establish compliance of an actual route.
"""

import csv
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "validation"))
from fab_usb import solve

OUT = ROOT / "var/placement-usb"
TOOLS = Path(os.getenv("VALIDATION_TOOLS", ROOT / "var/validation"))
THICKNESSES = (2.4, 1.6)
PAIRS = (
    (0.18, 0.32),  # Archived two-layer control
    (0.20, 0.30),  # Revision C geometry on two layers
    (0.52, 0.16),
    (0.60, 0.18),
    (0.68, 0.20),
    (0.94, 0.28),
    (0.96, 0.28),
    (1.00, 0.30),
)
SIDES = (0.18, 0.24, 0.36)
CU, DK, MASK = 0.035, 4.2, 0.01
LOW, HIGH = 76.5, 103.5


def dielectric(board):
    return round(board - 2 * (CU + MASK), 3)


def kicad(cases):
    data = "".join(" ".join(map(str, case)) + "\n" for case in cases)
    result = subprocess.run(
        [TOOLS / "kicad-z/calc"],
        input=data,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    return list(map(float, result.stdout.splitlines()))


def save(name, rows):
    with (OUT / name).open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], lineterminator="\n")
        writer.writeheader()
        for row in rows:
            writer.writerow(
                {k: round(v, 6) if isinstance(v, float) else v for k, v in row.items()}
            )


def width_bounds():
    """First passing bare width on a 5 um grid. Not a complete design rule."""
    rows = []
    widths = [i / 1000 for i in range(150, 1201, 5)]
    for board in THICKNESSES:
        for gap in sorted({g for _, g in PAIRS}):
            z = kicad((w, gap, dielectric(board), CU, DK) for w in widths)
            w, bare = next(
                (w, b) for w, b in zip(widths, z, strict=True) if LOW <= b <= HIGH
            )
            rows.append(
                {
                    "board_mm": board,
                    "gap_mm": gap,
                    "first_width_mm": w,
                    "bare_ohm": bare,
                }
            )
    save("widths.csv", rows)


def samples(board, w, g, side):
    h = dielectric(board)
    for pitch in (0.02, 0.01):
        yield "nominal", w, g, h, CU, DK, MASK, side, pitch
    if (w, g) != (0.96, 0.28) or side == 0.24:
        return
    # Repeat the project's sensitivity cases at 5 um, without changing its
    # nominal 20/10 um screen. These are stress cases, not supplier tolerances.
    yield "fine", w, g, h, CU, DK, MASK, side, 0.005
    for sign in (-1, 1):
        dw = sign * round(w * 0.1 / 0.005) * 0.005
        dh = sign * round(h * 0.1 / 0.005) * 0.005
        yield f"etch {sign:+d}", w + dw, g - dw, h, CU, DK, MASK, side - dw, 0.005
        yield (
            f"combined {sign:+d}",
            w + dw,
            g - dw,
            h - dh,
            CU + sign * 0.005,
            DK + sign * 0.2,
            MASK + sign * 0.005,
            side - dw if sign > 0 else float("inf"),
            0.005,
        )


def larger_box(path):
    """Extend the 10 um field grid to 4 mm wide with 2 mm of air above.

    Preserve the symmetry plane at x=0 and the return plane at the bottom.
    The last interior column must already include a grounded side pour.
    """
    with Image.open(path) as bmp:
        grid = np.asarray(bmp)
    ground = [0, 255, 0]
    if np.all(grid[1:-1, -2] == ground, axis=1).sum() < 4:
        raise ValueError("No ground pour to extend")
    # In the bitmap, dielectric is above the traces and air is below.
    extended = np.pad(
        grid[:-1, :-1], ((0, 101), (0, 401 - grid.shape[1]), (0, 0)), mode="edge"
    )
    extended[-1, :] = extended[:, -1] = ground
    Image.fromarray(extended).save(path)
    result = subprocess.run(
        [
            TOOLS / "atlc/bin/atlc",
            "-s",
            "-S",
            "-c",
            "0.00005",
            "-d",
            f"123456={DK}",
            "-d",
            "654321=3.7",
            path,
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    match = re.search(r"Zo=\s*([0-9.]+) Ohms", result.stdout)
    if not match or result.stderr.strip():
        raise ValueError(f"Unexpected atlc result {result.stdout} {result.stderr}")
    return 2 * float(match.group(1))


def main():
    OUT.mkdir(exist_ok=True, parents=True)
    width_bounds()
    runs = {
        (b, w, g, s): list(samples(b, w, g, s))
        for b in THICKNESSES
        for w, g in PAIRS
        for s in SIDES
    }
    geometries = list(dict.fromkeys(case[1:] for run in runs.values() for case in run))
    bare = kicad(case[:5] for case in geometries)
    with TemporaryDirectory(dir=OUT) as folder:

        def simulate(item):
            i, geometry = item
            path = Path(folder) / f"{i}.bmp"
            standard = solve(TOOLS / "atlc/bin/atlc", path, *geometry)
            repeat = geometry[:2] == (0.96, 0.28) and geometry[-1] == 0.01
            return standard, larger_box(path) if repeat else None

        with ThreadPoolExecutor(max_workers=4) as pool:
            covered = list(pool.map(simulate, enumerate(geometries)))
    values = dict(zip(geometries, zip(bare, covered, strict=True), strict=True))
    nominal, fine = [], []
    for (b, w, g, s), run in runs.items():
        bare_z, (coarse_z, _) = values[run[0][1:]]
        z, extended_z = values[run[1][1:]][1]
        ok = LOW <= bare_z <= HIGH and LOW <= z <= HIGH and abs(z - coarse_z) < 4
        row = {
            "board_mm": b,
            "width_mm": w,
            "gap_mm": g,
            "side_mm": s,
            "span_mm": 2 * w + g,
            "reserved_mm": 2 * w + g + 2 * s,
            "kicad_bare_ohm": bare_z,
            "atlc_20um_ohm": coarse_z,
            "atlc_10um_ohm": z,
            "larger_box_10um_ohm": extended_z,
            "nominal_section_ok": ok,
        }
        nominal.append(row)
        for name, *args in run[2:]:
            width, gap, h, copper, dk, mask, side, pitch = args
            kb, (at, _) = values[tuple(args)]
            wall = (4 * int(h / (4 * pitch)) + 3) * pitch
            fine.append(
                {
                    "board_mm": b,
                    "nominal_side_mm": s,
                    "case": name,
                    "width_mm": width,
                    "gap_mm": gap,
                    "h_mm": h,
                    "copper_mm": copper,
                    "dk": dk,
                    "mask_mm": mask,
                    "side_mm": side,
                    "side_to_wall_mm": wall - gap / 2 - width - side
                    if np.isfinite(side)
                    else None,
                    "kicad_bare_ohm": kb,
                    "atlc_5um_ohm": at,
                }
            )
        if run[2:]:
            print(row)
    save("sections.csv", nominal)
    save("sensitivity.csv", fine)
    print(f"{len(nominal)} nominal sections and {len(fine)} fine cases in {OUT}")


if __name__ == "__main__":
    main()
