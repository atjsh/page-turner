"""Fallback 2 µm atlc sensitivity and extra 1 µm checks on low-Z corners.
Both resolve 108, 114, 120, 126 and 132 µm dielectric heights exactly.
On a 2 µm grid some half-gaps, copper and mask boundaries round by 1 µm.
Use the same 2D fixture and nominal side-fill hypotheses as link.py."""

import csv
import hashlib
import json
import shlex
from concurrent.futures import ThreadPoolExecutor
from math import inf

from link import ATLC, HERE, ROOT, children, design, one, require, sample, solve, vals

WORK = ROOT / "var/architecture/fine"


def cases():
    folder = ROOT / "var/architecture/boards"
    board = folder / "Fallback/page-turner.kicad_pcb"
    checked = json.loads((folder / "checked.json").read_text())["Fallback"]
    require(
        hashlib.sha256(board.read_bytes()).hexdigest() == checked["sha256"],
        "Rerun boards.py first",
    )
    pcb, _, _ = design(board)
    layers = children(vals(vals(pcb, "setup"), "stackup"), "layer")
    core = next(layer for layer in layers if layer[1] == "dielectric 1")
    require(
        one(core, "thickness") == 0.12 and one(core, "epsilon_r") == 4.45,
        "Stack changed",
    )
    require(
        [sample(pcb, y) for y in (90.94, 99, 107.51)]
        == [(0.2, 0.45), (0.2, 0.3), (0.2, 0.3)],
        "Route changed",
    )
    # Etch width and dielectric thickness are exact multiples of 2 µm for these probes.
    for pct in (5, -5, 10, -10, 0):
        sign = (pct > 0) - (pct < 0)
        dw = 2 * pct
        dh = round(1.2 * pct)
        for gap in (300, 450):
            for side in [180, inf] if not pct else [180 - dw if pct > 0 else inf]:
                args = (
                    (200 + dw) / 1000,
                    (gap - dw) / 1000,
                    (120 - dh) / 1000,
                    (35 + 5 * sign) / 1000,
                    round(4.45 + sign * 0.2, 2),
                    (10 + 5 * sign) / 1000,
                    side / 1000,
                    0.001,
                )
                yield gap / 1000, pct, (*args[:-1], 0.002)
                if pct > 0:
                    yield gap / 1000, pct, args


def probe(item):
    index, (gap, pct, args) = item
    program = WORK / "accelerated" if args[-1] == 0.001 else ATLC
    z = solve(program, str(WORK / f"section-{index}.bmp"), *args)
    print(gap, pct, args, z, flush=True)
    return [gap, pct, *args, z, 76.5 <= z <= 103.5]


if __name__ == "__main__":
    WORK.mkdir(exist_ok=True, parents=True)
    # atlc's default relaxation timed out on this grid. Keep the same
    # 0.00005 cutoff while increasing the SOR rate within the accepted range.
    wrapper = WORK / "accelerated"
    wrapper.write_text(
        f'#!/bin/sh\nexec {shlex.quote(str(ATLC.resolve()))} -r 1.97 "$@"\n'
    )
    wrapper.chmod(0o700)
    with ThreadPoolExecutor(max_workers=4) as pool:
        rows = list(pool.map(probe, enumerate(cases())))
    with (HERE / "fine.csv").open("w", newline="") as stream:
        out = csv.writer(stream, lineterminator="\n")
        out.writerow(
            (
                "nominal_gap_mm",
                "combined_pct",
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
            )
        )
        out.writerows(rows)
