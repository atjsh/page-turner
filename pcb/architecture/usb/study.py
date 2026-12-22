"""Compare unchanged pitch options with exact-width finite-volume and raster atlc solves."""

import argparse
import csv
import hashlib
import json
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from math import inf

from field import impedance
from probe import HERE, ROOT, TOOLS, WORK, probe

sys.path.insert(0, str(HERE.parent))
from link import design, require, sample


def verify():
    folder = ROOT / "var/architecture/boards"
    file = folder / "Fallback/page-turner.kicad_pcb"
    checked = json.loads((folder / "checked.json").read_text())["Fallback"]
    require(
        hashlib.sha256(file.read_bytes()).hexdigest() == checked["sha256"],
        "Run boards.py first",
    )
    board, _, _ = design(file)
    require(
        [sample(board, y) for y in (90.94, 99, 107.51)]
        == [(0.2, 0.45), (0.2, 0.3), (0.2, 0.3)],
        "Fallback geometry changed",
    )


def scenarios():
    # comb=+1 is low Z, comb=-1 is high Z. Model the weakest and strongest lateral fill.
    for pitch, original, etch, candidate in [
        (500, 200, 205, 200),
        (650, 200, 216, 211),
    ]:
        for label, width, m in [
            ("control", original, 10),
            ("width-only", etch, 10),
            ("trial", candidate, 25),
        ]:
            settings = [(1, 280), (-1, inf)]
            if label == "trial":
                settings.extend([(0, 280), (0, inf), (1, 160)])
            for comb, side in settings:
                w = round(width * (1 + 0.1 * comb), 3)
                yield (
                    "close-ground" if side == 160 else label,
                    pitch,
                    width,
                    comb,
                    (
                        w,
                        round(pitch - w, 3),
                        120 - 12 * comb,
                        35 + 5 * comb,
                        round(4.45 + 0.2 * comb, 2),
                        m + 5 * comb,
                        side,
                    ),
                )
    for pitch, width in [(500, 198), (650, 212)]:
        for comb, side in [(1, 280), (-1, inf)]:
            w = round(width * (1 + 0.1 * comb), 3)
            yield (
                "adjacent",
                pitch,
                width,
                comb,
                (
                    w,
                    round(pitch - w, 3),
                    120 - 12 * comb,
                    35 + 5 * comb,
                    round(4.45 + 0.2 * comb, 2),
                    25 + 5 * comb,
                    side,
                ),
            )


def solve(args, reuse):
    w, g, h, t, dk, m, s = args
    width = round(w / 2) * 2
    key = (width, g + w - width, h, t, dk, m, s, 1)
    file = WORK / ("_".join(f"{v:g}" for v in key) + ".result")
    z = float(file.read_text()) if reuse and file.exists() else probe(*args)
    return key, z


def rows(reuse):
    entries = list(scenarios())
    # Equal 1 µm raster cases share the same solve.
    tests = {}
    for *_, args in entries:
        w, g, *rest = args
        tests[(round(w / 2) * 2, round(g + w), *rest)] = args
    with ThreadPoolExecutor(max_workers=5) as pool:
        answers = dict(pool.map(lambda a: solve(a, reuse), tests.values()))
    for label, pitch, width, comb, args in entries:
        w, g, h, t, dk, m, s = args
        raster = round(w / 2) * 2
        z = answers[(raster, pitch - raster, h, t, dk, m, s, 1)]
        exact = [
            impedance(*args, n, extent)
            for n, extent in [(18, 1000), (30, 1000), (32, 2000), (42, 2000)]
        ]
        bare = ""
        if comb == 0:
            inp = f"{w / 1000} {g / 1000} {h / 1000} {t / 1000} {dk}\n"
            bare = float(
                subprocess.check_output([TOOLS / "kicad-z/calc"], input=inp, text=True)
            )
        yield {
            "design": label,
            "pitch_um": pitch,
            "drawn_um": width,
            "combined_pct": 10 * comb,
            "width_um": w,
            "gap_um": g,
            "core_um": h,
            "Cu_um": t,
            "Dk": dk,
            "mask_um": m,
            "side_um": s,
            "raster_width_um": raster,
            "atlc_1um_ohm": z,
            "bare_nominal_ohm": bare,
            "FV18_1mm": round(exact[0], 4),
            "FV30_1mm": round(exact[1], 4),
            "FV32_2mm": round(exact[2], 4),
            "FV42_2mm": round(exact[3], 4),
            "screen": all(76.5 <= v <= 103.5 for v in [z, exact[-1], bare or z]),
        }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--reuse",
        action="store_true",
        help="Use current study's already solved bitmaps",
    )
    arguments = parser.parse_args()
    verify()
    data = list(rows(arguments.reuse))
    with (HERE / "sections.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(data[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(data)
    print(len(data), "sections")
