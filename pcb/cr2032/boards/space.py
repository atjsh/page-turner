"""Preliminary fit of the alternate component envelopes. No copper is generated."""

import csv
import json
import math
import sys
from collections import defaultdict
from functools import cache

import interface as m
import numpy as np
import shapely as sh
from shapely.affinity import rotate, translate

sys.path.insert(0, str(m.ROOT / "validation"))
from fab_geometry import children, design, one, vals

BANK = ("C3", "C7", "C8", "C9", "C10", "C11")
POWER = m.HERE.parent / "power"
PITCH = 0.10
X, Y = -19, -16
BARRIER = math.sqrt(0.5) * PITCH
ANCHORS = {
    "D1": "U6 C16 C17",
    "D2": "U7 C18 C19",
    "U2": "U8 L1 R18 R19 C20 C21",
    "U3": "U5 C22 R16 R17 U9",
}


def courtyard(fp):
    x, y, *angle = vals(fp, "at")
    shapes = []
    for tag in ("fp_rect", "fp_poly"):
        for item in children(fp, tag):
            if one(item, "layer") != "F.CrtYd":
                continue
            if tag == "fp_rect":
                shapes.append(sh.box(*vals(item, "start"), *vals(item, "end")))
            else:
                shapes.append(
                    sh.Polygon([p[1:] for p in children(vals(item, "pts"), "xy")])
                )
    if not shapes:
        raise ValueError(fp[1])
    local = rotate(sh.union_all(shapes), -(angle or [0])[0], origin=(0, 0))
    return translate(local, x - 100, y - 100)


def pixels(shape):
    # A blocked square intersects a shape if its centre falls in this expanded region.
    obj = shape.buffer(BARRIER)
    sh.prepare(obj)
    return sh.intersects_xy(
        obj,
        X + (np.arange(380)[None, :] + 0.5) * PITCH,
        Y + (np.arange(330)[:, None] + 0.5) * PITCH,
    )


@cache
def fixture(layout):
    _, parts, _ = design(m.HERE / f"{layout}4.kicad_pcb")
    poses = m.positions(layout + "4")
    cuts = [
        sh.Point(x, y).buffer(w / 2 + 0.25)
        if w == h
        else sh.box(
            x - w / 2 - 0.25, y - h / 2 - 0.25, x + w / 2 + 0.25, y + h / 2 + 0.25
        )
        for x, y, w, h in m.drills()
    ]
    # Keep clear of hand solder, screws, supports, RF and the wider USB routing corridor.
    excluded = [
        sh.box(-20, -17, 20, 18).difference(sh.Polygon(m.outline()).buffer(-0.25)),
        sh.box(-9, -16, 9, -10.85),
        sh.box(-2.1, -10, 2.1, 11),
        sh.MultiPoint(m.SUPPORTS).buffer(0.975),
        *cuts,
        *[sh.Point(x, y).buffer(1.3) for x, y, w, h in m.drills() if w == 1.3],
    ]
    return (
        poses,
        pixels(sh.union_all(excluded)),
        pixels(sh.Point(0, 0).buffer(10.43)),
        {
            k: pixels(courtyard(fp))
            for k, fp in parts.items()
            if k not in ("SW1", "SW2")
        },
    )


def pack(layout, arch, parts, count):
    poses, fixed, tall, blocks = fixture(layout)
    old = parts["revC"]
    add = {
        k: r
        for k, r in parts[arch].items()
        if k not in old or r["package"] != old[k]["package"]
    }
    remove = (old.keys() - parts[arch].keys()) | add.keys()
    remove = (remove - set(BANK)) | set(BANK[count:])
    busy = np.logical_or.reduce(
        [fixed, *[v for k, v in blocks.items() if k not in remove]]
    )
    accepted = {}
    failures = []
    order = sorted(
        add,
        key=lambda k: (float(add[k]["height_mm"]) > 1.1, float(add[k]["keep_mm2"])),
        reverse=True,
    )
    for k in order:
        r = add[k]
        area = busy | tall if float(r["height_mm"]) > 1.1 else busy
        prefix = np.pad(area.astype(np.int32), ((1, 0), (1, 0))).cumsum(0).cumsum(1)
        width, depth = (
            math.ceil(float(r[n]) / PITCH - 1e-8) for n in ("keep_w_mm", "keep_d_mm")
        )
        anchor = next((a for a, refs in ANCHORS.items() if k in refs.split()), k)
        ax, ay, _ = poses[anchor]
        options = []
        for w, h in ((width, depth), (depth, width)):
            cnt = prefix[h:, w:] - prefix[:-h, w:] - prefix[h:, :-w] + prefix[:-h, :-w]
            ys, xs = np.where(cnt == 0)
            if not len(xs):
                continue
            d = (X + (xs + w / 2) * PITCH - ax) ** 2 + (
                Y + (ys + h / 2) * PITCH - ay
            ) ** 2
            j = np.argmin(d)
            options.append((d[j], int(xs[j]), int(ys[j]), w, h))
        if not options:
            failures.append(k)
            continue
        dist, x, y, w, h = min(options)
        busy[y : y + h, x : x + w] = True
        accepted[k] = [
            round(X + (x + w / 2) * PITCH, 3),
            round(Y + (y + h / 2) * PITCH, 3),
            round(w * PITCH, 2),
            round(h * PITCH, 2),
            round(math.sqrt(dist), 3),
        ]
    return {"anchors_mm": accepted, "unplaced": failures, "required": len(order)}


def write(name, rows):
    with (m.HERE / name).open("w", newline="") as f:
        out = csv.DictWriter(f, fieldnames=rows[0], lineterminator="\n")
        out.writeheader()
        out.writerows(rows)


def costs():
    # Preserve all single-cell assumptions, changing only the board area.
    trial = m.ROOT / "pcb/single-cell"
    dims = json.loads((trial / "fit/motion.json").read_text())
    base = next(r["blank_area_mm2"] for r in dims if r["case"] == "rev-c-original")
    profile = json.loads((m.HERE.parent / "fit/H4.json").read_text())
    area = profile["after_component_holes_mm2"]
    rows = []
    with (trial / "batch.csv").open() as f:
        for r in csv.DictReader(f):
            if (r["cell"], r["option"], r["screws"]) != ("CR2032", "revC", "captive"):
                continue
            qty = int(r["qty"])
            layers = int(r["layers"])
            board = int(r["bare"]) * {2: 1.5, 4: 3.5}[layers]
            cash = float(r["cash"]) + (area - float(r["area_mm2"])) * board / base
            labor = float(r["labor"])
            rows.append(
                {
                    "layers": layers,
                    "qty": qty,
                    "bare": r["bare"],
                    "populated": r["populated"],
                    "placements": r["placements"],
                    "area_mm2": area,
                    "cash_usd": round(cash, 2),
                    "labor_usd": round(labor, 2),
                    "loaded_unit_usd": round((cash + labor) / qty, 2),
                }
            )
    write("batch.csv", rows)


if __name__ == "__main__":
    groups = defaultdict(dict)
    with (POWER / "parts.csv").open() as f:
        for row in csv.DictReader(f):
            groups[row["arch"]][row["ref"]] = row
    trials = []
    for layout in "VFH":
        for arch in ("shared", "split", "battery", "common"):
            for count in (2, 4, 6):
                result = pack(layout, arch, groups, count)
                trials.append(
                    {
                        "layout": layout,
                        "arch": arch,
                        "storage_count": count,
                        "required": result["required"],
                        "placed": len(result["anchors_mm"]),
                        "unplaced": " ".join(result["unplaced"]),
                        "max_shift_mm": max(
                            (v[-1] for v in result["anchors_mm"].values()), default=None
                        ),
                    }
                )
    write("space.csv", trials)
    costs()
