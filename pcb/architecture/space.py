"""Conservative placement-only check on an unchanged Tapered outline."""

import hashlib
import json
import sys
from pathlib import Path

import numpy as np
import packing as pkg
import shapely as sh

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "validation"))
import fab_geometry as g

WORK = ROOT / "var/architecture/boards"
BOARD = WORK / "Tapered/page-turner.kicad_pcb"
SIZES = {
    "D1": (3.5, 3.35),
    "R3": (2.75, 1.15),
    "R12": (1.75, 0.85),
    "R13": (1.75, 0.85),
    "R14": (1.75, 0.85),
    "R15": (1.75, 0.85),
    "C13": (1.75, 0.85),
    "TP1": (1.3, 1.3),
}
STEP = 0.1
GAP = 0.30


def rectangle(x, y, w, d):
    return (x - w / 2, y - d / 2, x + w / 2, y + d / 2)


def floorplan():
    digest = hashlib.sha256(BOARD.read_bytes()).hexdigest()
    assert (
        digest == json.loads((WORK / "checked.json").read_text())["Tapered"]["sha256"]
    )
    board, fps, pads = g.design(BOARD)

    def xy(v):
        return tuple(np.array(v) - 100)

    ring = sh.line_merge(
        sh.MultiLineString(
            [
                [xy(g.vals(i, t)) for t in ("start", "end")]
                for i in g.children(board, "gr_line")
                if g.one(i, "layer") == "Edge.Cuts"
            ]
        )
    )
    assert sh.is_ring(ring)
    profile = sh.Polygon(ring)
    blocks = {
        "antenna": (-9, -40, 9, -10.35),
        "USB corridor": (-1.6, -6.4, 1.6, 10.3),
        "connector": (-5, 9.8, 5, 17),
        "slider": (5.12, 10.72, 18.18, 20),
    }
    for i, (x, y) in enumerate([(-15.1, 5), (15.1, -5)]):
        blocks[f"possible stake {i}"] = rectangle(x, y, 2, 1.5)
    for i, (x, y) in enumerate(pkg.POSTS):
        blocks[f"shim{i}"] = rectangle(x, y, 1.75, 1.75)
    for i, (x, y) in enumerate(pkg.SCREWS):
        blocks[f"tower{i}"] = rectangle(x, y, 7.35, 7.35)
    for ref, (x, y, w, d, _) in pkg.envelopes().items():
        if ref in fps:
            assert np.allclose(xy(g.vals(fps[ref], "at")[:2]), (x, y))
        blocks[ref] = rectangle(x, y, w, d)
    blocks["BT1"] = (-13.57, -8.84, -7.78, -3.48)
    blocks["BT2"] = (-3.30, -4.40, -1.80, -1.70)
    for ref, fp in fps.items():
        for court in g.children(fp, "fp_rect"):
            if g.one(court, "layer") != "F.CrtYd":
                continue
            x, y = xy(g.vals(fp, "at")[:2])
            theta = (g.vals(fp, "at") + [0])[2]
            assert theta % 90 == 0
            lo, hi = np.array([g.vals(court, "start"), g.vals(court, "end")])
            offset = (lo + hi) / 2
            for _ in range(int(theta % 360) // 90):
                offset = np.array([offset[1], -offset[0]])
            w, d = abs(hi - lo)
            if theta % 180:
                w, d = d, w
            b = rectangle(x + offset[0], y + offset[1], w, d)
            blocks[ref] = sh.total_bounds([sh.box(*blocks.get(ref, b)), sh.box(*b)])
    for i, p in enumerate(pads):
        x, y, X, Y = p.metal.bounds
        ref = p.ref
        # Per-hole boxes for underside switches and vias, combined bounds for SMT.
        if ref in ("SW1", "SW2", "VIA"):
            ref += f"/{i}"
        b = (x - 100, -Y - 100, X - 100, -y - 100)
        if ref in blocks:
            b = sh.total_bounds([sh.box(*blocks[ref]), sh.box(*b)])
        blocks[ref] = b
    for ref, (w, d) in SIZES.items():
        x, y = xy(g.vals(fps[ref], "at")[:2])
        assert sh.box(*rectangle(x, y, w, d)).covers(sh.box(*blocks[ref]))
    assert set(fps) - set(blocks) == {"SW1", "SW2"}
    assert not g.children(board, "arc")
    traces = []
    for seg in g.children(board, "segment"):
        if g.one(seg, "layer") == "F.Cu":
            geom = g.stroke(
                xy(g.vals(seg, "start")), xy(g.vals(seg, "end")), g.one(seg, "width")
            )
            traces.append((g.one(seg, "net"), geom))
            blocks[f"trace {len(traces)} {g.one(seg, 'net')}"] = geom.bounds
    return profile, blocks, traces


def sites(profile, blocks, w, d):
    X, Y = np.meshgrid(np.arange(-188, 189) * STEP, np.arange(-149, 161) * STEP)
    x, y = X.ravel(), Y.ravel()
    for a, b, c, e in blocks.values():
        valid = (
            (x + w / 2 <= a - GAP + 1e-8)
            | (x - w / 2 >= c + GAP - 1e-8)
            | (y + d / 2 <= b - GAP + 1e-8)
            | (y - d / 2 >= e + GAP - 1e-8)
        )
        x, y = x[valid], y[valid]
    boxes = sh.box(x - w / 2, y - d / 2, x + w / 2, y + d / 2)
    valid = sh.covers(profile.buffer(-GAP + 1e-8, join_style="mitre"), boxes)
    return np.column_stack(
        (x[valid], y[valid], np.full(valid.sum(), w), np.full(valid.sum(), d))
    )


def trial(profile, keep, traces):
    options = {}
    for dims in set(SIZES.values()):
        options[dims] = np.vstack(
            [sites(profile, keep, *s) for s in sorted({dims, dims[::-1]})]
        )
    out = {"sites_before_new_parts": {r: len(options[s]) for r, s in SIZES.items()}}
    if not len(options[SIZES["D1"]]):
        return out
    rows = []
    for ref, dims in SIZES.items():
        pool = options[dims]
        for row in rows:
            a, b, c, e = rectangle(*row)
            x, y, w, d = pool.T
            pool = pool[
                (x + w / 2 <= a - GAP + 1e-8)
                | (x - w / 2 >= c + GAP - 1e-8)
                | (y + d / 2 <= b - GAP + 1e-8)
                | (y - d / 2 >= e + GAP - 1e-8)
            ]
        if not len(pool):
            return out
        cx, cy = (4, -4) if ref in ("D1", "R3") else (3.6, 2.7)
        ix = np.argmin((pool[:, 0] - cx) ** 2 + (pool[:, 1] - cy) ** 2)
        rows.append(pool[ix].round(4).tolist())
    placed = {k: sh.box(*rectangle(*v)) for k, v in zip(SIZES, rows, strict=True)}
    objects = {k: sh.box(*v) for k, v in keep.items()} | {"edge": profile.boundary}
    for k, v in placed.items():
        assert profile.covers(v)
        assert min(v.distance(p) for p in objects.values()) >= GAP - 1e-7
        objects["added " + k] = v
    out["placements"] = {}
    for (k, v), row in zip(placed.items(), rows, strict=True):
        gap, where = min(
            (v.distance(p), q) for q, p in objects.items() if q != "added " + k
        )
        out["placements"][k] = {
            "x_y_w_d": row,
            "gap": round(gap, 5),
            "nearest": where,
            "overlapping_F_Cu_segments": sorted(
                net for net, p in traces if p.intersects(v)
            ),
        }

    def clearance(geometry):
        return round(min(v.distance(geometry) for v in placed.values()), 4)

    out["antenna_mm"] = clearance(objects["antenna"])
    out["edge_mm"] = clearance(profile.boundary)
    out["nearest_front_trace_box_mm"] = min(
        clearance(v) for k, v in objects.items() if k.startswith("trace ")
    )
    out["front_segments"] = len(traces)
    out["vias"] = sum(k.startswith("VIA/") for k in keep)
    # 0.8 mm iron tip at a radius of 0.77 around a 1.3 mm hole.
    out["switch_iron_mm"] = min(
        round(clearance(sh.Point(x, y)) - 1.17, 4)
        for x, y in ((4.05, 0), (-4.05, 0), (6.15, 5), (-6.15, -5))
    )
    center = placed["TP1"].centroid
    out["probe_mm"] = round(
        min(v.distance(center) for k, v in objects.items() if k != "added TP1") - 0.325,
        4,
    )
    assert min(out["switch_iron_mm"], out["probe_mm"]) > 0
    return out


if __name__ == "__main__":
    shape, obstacles, routes = floorplan()
    output = trial(shape, obstacles, routes)
    (HERE / "space.json").write_text(json.dumps(output, indent=2) + "\n")
    if "placements" not in output:
        raise SystemExit("No complete placement with this search order")
    print("Minimum box gap (mm)", min(r["gap"] for r in output["placements"].values()))
