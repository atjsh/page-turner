"""Search insulated two-cell carrier envelopes. Units mm, +Y toward USB.

Use the assembly reference planes, measured part envelopes and Tapered positions.
A positive result reserves space only. No change to production geometry.
"""

import csv
import json
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
PCB = HERE.parent
CASES = json.loads((HERE / "shape/cases.json").read_text())
LAYOUT = json.loads((PCB / "placements/layouts.json").read_text())
PACKS = {
    "2032 row": (10, 3.2, False),
    "1632 row": (8, 3.2, False),
    "2025 stack": (10, 2.5, True),
    "2032 stack": (10, 3.2, True),
}
SCREWS = [(-13.30, 10.85), (13.30, -10.85)]
POSTS = [(-17.75, -9.60), (-17.75, 4.70), (17.75, -6.95), (17.75, 4.80)]
# A thin, custom, insulated tray with formed contacts is a space claim only.
# Replace the Rev C BT1 and BT2 at both stations. No stock holder is assumed.
RIM = 0.40
TRAVEL = 0.10
TOL = 0.44  # 0.24 thickness increase + 0.20 axial assembly error
STEP = 0.25
BULK = ["C3", "C7", "C8", "C9", "C10", "C11"]


def envelopes():
    parts = {}
    with (PCB / "dimensions.csv").open() as stream:
        for r in csv.DictReader(stream):
            name = r["Part"]
            if name.startswith(("C", "Q", "R", "D", "U")) and name[1:].isdigit():
                x, y = [(float(r["Min " + k]) + float(r["Max " + k])) / 2 for k in "XY"]
                w, d, z = [float(r[k + " mm"]) for k in ("Width", "Depth", "Height")]
                move = LAYOUT["cases"]["Tapered"]["positions"].get(name)
                if move:
                    x, y = move[0] - 100, move[1] - 100
                    if len(move) > 2 and move[2] % 180:
                        w, d = d, w
                if name in BULK:
                    z = 2.1  # cad/single.py envelope
                parts[name] = [x, y, w + 0.20, d + 0.20, z]
    assert len(parts) == 38
    parts["U1"] = [0, -10.35, 8, 8, 1]
    for s in [-1, 1]:
        parts[f"SW{s:+d}"] = [9.95 * s, 0, 5.1, 5.1, 0.9]
        parts[f"lead{s:+d}"] = [6.15 * s, 5 * s, 1.8, 1.8, 0.85]
        parts[f"pin{s:+d}"] = [4.05 * s, 0, 1.8, 1.8, 0.85]
    return parts


def rect(x, y, cx, cy, w, d, r=0):
    """Signed distance to a rounded rectangle. Negative inside."""
    u, v = np.abs(x - cx) - w / 2 + r, np.abs(y - cy) - d / 2 + r
    return (
        np.hypot(np.maximum(u, 0), np.maximum(v, 0))
        + np.minimum(np.maximum(u, v), 0)
        - r
    )


def stations(case):
    # Moving the four posts outboard also requires wider PCB support ears.
    yield "existing", SCREWS, POSTS
    if case["width"] >= 58:
        yield (
            "outboard",
            [(-22.65, 9.0), (22.65, -9.0)],
            [(x, y) for x in (-22.5, 22.5) for y in (-3.6, 3.6)],
        )


def spots(case, pack):
    r, _, stack = PACKS[pack]
    if stack:
        return np.zeros((1, 1)), np.zeros((1, 1))
    # Keep left and right cells across the seam. Stagger in both directions,
    # allow a fore/aft bias and vary separation to trade side clearance for rib.
    stagger, bias, pitch = np.meshgrid(
        np.arange(-10, 10.01, 0.5),
        np.arange(-4, 4.01, STEP),
        np.arange(2 * r - 2, case["width"] - 5 - 2 * r, STEP),
        indexing="ij",
    )
    valid = np.hypot(pitch, stagger) >= 2 * (r + RIM + TRAVEL)
    x, dy, y = pitch[valid] / 2, stagger[valid] / 2, bias[valid]
    return np.column_stack([-x, x]), np.column_stack([y + dy, y - dy])


def assess(case, pack, mode, towers, posts, x, y, parts):
    r, thick, stack = PACKS[pack]
    disk = r + RIM + TRAVEL
    delta = (case["depth"] - 36.5) / 2
    pocket = case["width"] - 5.8, case["depth"] - 6.1
    # Preload, two insulated leaf/contact layers per cell, separator for stack.
    height = 0.35 + (thick + 0.40) * (2 if stack else 1) + (0.2 if stack else 0)
    floor = -8.5 - (case["height"] - 20.8)
    head = -3.60 - (floor + height) - TOL
    # Stack can use interrupted guides like Rev C. Keep the full exclusion for
    # the continuous-rim case and screen a separate relieved trial below.
    end = r + TRAVEL if mode == "relieved" else disk
    gaps = {
        "sleeve": -rect(x, y, 0, 0, *pocket, 4.4) - disk,
        "antenna": rect(x, y, 0, parts["U1"][1] - 10, 18, 20) - end,
        "USB": rect(x, y, 0, 13.48 + delta, 8.94, 6.5) - end,
        # The contact block protrudes past the shell toward the center.
        "USB pins": np.maximum(
            rect(x, y, 0, 12.555 + delta, 6.65, 5.15) - end, head - 2.07
        ),
        "slider": rect(x, y, 11.65, 15.34 + delta, 13.05, 9.12) - disk,
        "PCB": np.full_like(x, head),
    }
    for label, points, rad in (("tower", towers, 3.675), ("shim", posts, 0.875)):
        gaps[label] = (
            np.minimum.reduce([np.hypot(x - a, y - b) for a, b in points]) - disk - rad
        )
    if not stack:
        gaps["rib"] = (np.hypot(x[:, 0] - x[:, 1], y[:, 0] - y[:, 1]) - 2 * disk)[
            :, None
        ]
    for name, (a, b, w, d, h) in parts.items():
        # Separating axis in Z or positive radial clearance in plan view.
        gaps[name] = np.maximum(rect(x, y, a, b, w, d) - disk, head - h)
    scores = np.array([g.min(axis=1) for g in gaps.values()])
    worst = scores.min(axis=0)
    # Prefer aligned cells at the same clearance.
    i = np.lexsort((abs(y).sum(axis=1), -worst.round(6)))[0]
    selected = {k: round(float(v), 4) for k, v in zip(gaps, scores[:, i], strict=True)}
    return {
        "shell": case["id"],
        "pack": pack,
        "mount": mode,
        "centers": np.column_stack([x[i], y[i]]).tolist(),
        "screened": len(x),
        "clearance": round(float(worst[i]), 4),
        "limit": min(selected, key=selected.get),
        "conflicts": [k for k, v in selected.items() if v < 0],
        "height": round(height, 3),
        "headroom": round(head, 3),
        "gaps": selected,
    }


def run():
    parts = envelopes()
    trials = []
    for case in CASES:
        for pack in PACKS:
            x, y = spots(case, pack)
            if not x.size:
                continue
            for m, t, p in stations(case):
                trials.append(assess(case, pack, m, t, p, x, y, parts))
            if PACKS[pack][2]:
                trials.append(
                    assess(case, pack, "relieved", SCREWS, POSTS, x, y, parts)
                )
    return trials


if __name__ == "__main__":
    trials = run()
    for a in trials:
        print(
            a["shell"], a["pack"], a["mount"], a["clearance"], a["limit"], a["centers"]
        )
    print(sum(r["screened"] for r in trials), "carrier positions")
    (HERE / "packing.json").write_text(
        json.dumps(trials, indent=1, allow_nan=False) + "\n"
    )
