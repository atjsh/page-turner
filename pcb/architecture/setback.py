"""Recheck tray envelopes with the extra divider and radio-dependent setback."""

import json

import numpy as np
from packing import CASES, HERE, POSTS, SCREWS, assess, envelopes, spots, stations

LONG = {"id": "long-stack", "width": 44, "depth": 38.5, "height": 26.6}
PROBES = {
    "tall": ("1632 row", "existing"),
    "wide-tall": ("2032 row", "outboard"),
    "high": ("2025 stack", "relieved"),
    "stacked": ("2032 stack", "relieved"),
    "long-stack": ("2032 stack", "existing"),
}


def run():
    parts = envelopes()
    extra = json.loads((HERE / "space.json").read_text())["placements"]
    for ref, result in extra.items():
        # Reserve the entire added box up to the source component height.
        h = 0.10 if ref == "TP1" else parts[ref][-1]
        parts[ref + "B"] = [*result["x_y_w_d"], h]
    for case in [*CASES, LONG]:
        if case["id"] not in PROBES:
            continue
        pack, mode = PROBES[case["id"]]
        t, p = next(
            ((t, p) for m, t, p in stations(case) if m == mode), (SCREWS, POSTS)
        )
        x, y = spots(case, pack)
        # Keep the switch and tower datums. Extend the PCB at both ends for LONG.
        rear = -14.9 - (case["depth"] - 36.5) / 2
        for setback in [0.55, 1.0]:
            parts["U1"][1] = rear + setback + 4
            for shift in [False, True] if mode == "relieved" else [False]:
                yy = np.arange(-100, 101)[:, None] / 100 if shift else y
                xx = np.zeros_like(yy) if shift else x
                result = assess(case, pack, mode, t, p, xx, yy, parts)
                yield {
                    "setback_mm": setback,
                    "board_rear_mm": rear,
                    "module_y_mm": round(parts["U1"][1], 3),
                    "shift": shift,
                    **result,
                }


if __name__ == "__main__":
    rows = list(run())
    for t in rows:
        print(
            t["shell"],
            t["setback_mm"],
            t["shift"],
            t["centers"],
            t["clearance"],
            t["limit"],
            t["conflicts"],
        )
    (HERE / "setback.json").write_text(
        json.dumps(rows, indent=1, allow_nan=False) + "\n"
    )
