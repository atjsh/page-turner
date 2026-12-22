"""Independent geometric test of two MAX40203 package allowances."""

import json
import runpy
import sys
from pathlib import Path

import numpy as np
import shapely as sh

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import packing
import space

MODEL = runpy.run_path(str(HERE / "study.py"))
PADS = MODEL["PADS"]
PASSIVE = (2.75, 1.15)
IC = (3.70, 3.60)
SIZES = {"MAX-A": IC, "MAX-B": IC}
for branch in ("A", "B"):
    for name in ("Cin", "Cout", "R"):
        SIZES[f"{name}-{branch}"] = PASSIVE
SIZES.update({k + "B": v for k, v in space.SIZES.items() if k != "D1"})
GAP = 0.30


def prepare(row, layout, base):
    profile, blocks, traces = base
    deep = row["shell"] == "long-stack"
    if deep:
        profile = sh.Polygon(layout[-1]["profile_xy_mm"])
    removed = {"BT1", "BT2", "D1"}
    keep = {}
    for k, b in blocks.items():
        if k in removed:
            continue
        if k.startswith("trace ") and k.split()[-1] not in ("/USB_P", "/USB_N"):
            continue
        if deep and k in ("J1", "SW3", "connector", "slider"):
            b = np.array(b) + [0, 1, 0, 1]
        keep[k] = b
    keep["antenna"] = (-9, -40, 9, row["module_y_mm"])
    keep["U1"] = space.rectangle(0, row["module_y_mm"], 8.14, 8.14)
    # Preserve the routing corridor through the new end positions.
    keep["USB corridor"] = (-1.6, -7.35, 1.6, 11.30)
    for i, (x, y) in enumerate(PADS):
        keep[f"terminal-{i}"] = space.rectangle(x, y, 1.2, 1.2)
    return profile, keep, traces


def available(pool, b):
    a, b, c, d = b
    x, y, w, h = pool.T
    return pool[
        (x + w / 2 <= a - GAP + 1e-8)
        | (x - w / 2 >= c + GAP - 1e-8)
        | (y + h / 2 <= b - GAP + 1e-8)
        | (y - h / 2 >= d + GAP - 1e-8)
    ]


def sites(profile, blocks, dims):
    result = []
    x0, y0, x1, y1 = profile.bounds
    grid = np.mgrid[x0:x1:0.1, y0:y1:0.1].reshape(2, -1).T.round(5)
    for w, d in sorted({dims, dims[::-1]}):
        pool = np.column_stack((grid, np.tile([w, d], (len(grid), 1))))
        for b in blocks.values():
            pool = available(pool, b)
        x, y, _, _ = pool.T
        valid = sh.covers(
            profile.buffer(-GAP + 1e-8, join_style="mitre"),
            sh.box(x - w / 2, y - d / 2, x + w / 2, y + d / 2),
        )
        result.append(pool[valid])
    return np.vstack(result)


def search(options):
    out = {}
    anchors = {"A": (-15.3, -6.9), "B": (4, -4)}
    for name, dims in SIZES.items():
        pool = options[dims]
        for row in out.values():
            pool = available(pool, space.rectangle(*row))
        if not len(pool):
            return out, name
        branch = name[-1]
        x, y = anchors[branch]
        idx = np.argmin((pool[:, 0] - x) ** 2 + (pool[:, 1] - y) ** 2)
        out[name] = pool[idx].round(4).tolist()
        if name.startswith("MAX"):
            anchors[branch] = out[name][:2]
    return out, None


def measure(row, profile, keep, traces, retain_vias):
    blocks = {k: v for k, v in keep.items() if retain_vias or not k.startswith("VIA/")}
    options = {dims: sites(profile, blocks, dims) for dims in set(SIZES.values())}
    placed, failed = search(options)
    out = {
        "legacy_vias_reserved": retain_vias,
        "ic_sites": len(options[IC]),
        "box_count": len(placed),
        "blocked": failed,
    }
    if failed:
        return out
    objects = {k: sh.box(*v) for k, v in blocks.items()}
    geometry = {k: sh.box(*space.rectangle(*p)) for k, p in placed.items()}
    distances = []
    for name, obj in geometry.items():
        assert profile.covers(obj)
        distances.append(obj.distance(profile.boundary))
        distances.extend(obj.distance(other) for other in objects.values())
        objects[name] = obj
    assert min(distances) >= GAP - 1e-6
    out["minimum_new_box_gap_mm"] = min(distances)
    out["minimum_new_box_to_antenna_mm"] = min(
        o.distance(objects["antenna"]) for o in geometry.values()
    )
    out["local_cap_centers_mm"] = {
        f"{n}-{b}": float(
            np.linalg.norm(np.array(placed[f"{n}-{b}"][:2]) - placed[f"MAX-{b}"][:2])
        )
        for b in ("A", "B")
        for n in ("Cin", "Cout")
    }
    # Verify the four fixed bearing areas against each other, the board,
    # existing parts and all new boxes independently of the placement search.
    gaps = []
    for k, terminal in objects.items():
        if not k.startswith("terminal-"):
            continue
        assert profile.covers(terminal)
        gaps.append((terminal.distance(profile.boundary), "edge"))
        gaps.extend((terminal.distance(o), n) for n, o in objects.items() if n != k)
    out["terminal_box_min_mm"], out["terminal_limit"] = min(gaps)
    out["package_and_terminal_fit"] = min(gaps)[0] >= GAP - 1e-6
    if retain_vias:
        return out
    assert out["package_and_terminal_fit"]
    out["positions_x_y_w_d_mm"] = placed
    parts = packing.envelopes()
    del parts["D1"]
    parts["U1"][1] = row["module_y_mm"]
    for k, v in placed.items():
        if k.startswith("MAX"):
            h = 1.45
        elif k == "TP1B":
            h = 0.10
        elif k.startswith(("Cin", "Cout")):
            h = 0.95
        elif k.startswith("R-"):
            h = 0.55
        else:
            h = parts[k[:-1]][-1]
        parts[k] = v + [h]
    assert len(parts) == 59
    out["inventory_count"] = len(parts)
    out["height_mm"] = {k: parts[k][-1] for k in placed}
    c = next(
        (case for case in packing.CASES if case["id"] == row["shell"]),
        {"id": "long-stack", "width": 44, "height": 26.6, "depth": 38.5},
    )
    x, y = np.array(row["centers"]).T
    assessment = packing.assess(
        c,
        row["pack"],
        "existing",
        packing.SCREWS,
        packing.POSTS,
        x[None, :],
        y[None, :],
        parts,
    )
    assert assessment["headroom"] == row["headroom"] and not assessment["conflicts"]
    out["tray_gap_mm"] = assessment["clearance"]
    out["limiting_feature"] = assessment["limit"]
    out["headroom_mm"] = row["headroom"]
    out["active_vertical_mm"] = row["headroom"] - 1.45
    out["minimum_vertical_mm"] = row["headroom"] - max(v[-1] for v in parts.values())
    out["active_separation_mm"] = {k: assessment["gaps"][k] for k in ("MAX-A", "MAX-B")}
    out["active_to_old_front_segments"] = sum(
        any(v.distance(t) < GAP for v in geometry.values()) for _, t in traces
    )
    out["old_vias_within_margin"] = [
        k
        for k, b in keep.items()
        if k.startswith("VIA/")
        and any(v.distance(sh.box(*b)) < GAP - 1e-6 for v in geometry.values())
    ]
    if row["shell"] == "long-stack":
        # Reuse the service solids with the new parts and pin reservations.
        m = MODEL["model"]()
        for k in ("D1", "D1B"):
            del m["parts"][k]
        for k in placed:
            x, y, w, d, h = parts[k]
            m["parts"][k] = MODEL["box"](w, d, -3.6 - h, -3.6, x, y)
        check = MODEL["verify"](m)
        out["service"] = check["service"]
        out["stress"] = check["spatial_stress"]
    return out


def run(row, layout, base):
    profile, keep, traces = prepare(row, layout, base)
    return {
        "shell": row["shell"],
        "pack": row["pack"],
        "centers": row["centers"],
        "module_y_mm": row["module_y_mm"],
        "retained_vias": measure(row, profile, keep, traces, True),
        "fresh_copper": measure(row, profile, keep, traces, False),
    }


if __name__ == "__main__":
    base = space.floorplan()
    layout = json.loads((HERE.parent / "shape/long.json").read_text())
    rows = json.loads((HERE.parent / "setback.json").read_text())
    results = [
        run(row, layout, base)
        for row in rows
        if row["shell"] in ("long-stack", "tall") and row["setback_mm"] == 1
    ]
    report = {"terminal_conflicts": MODEL["land_check"](), "trials": results}
    (HERE / "active.json").write_text(
        json.dumps(MODEL["rounded"](report), indent=2, allow_nan=False) + "\n"
    )
    print("Wrote active.json")
