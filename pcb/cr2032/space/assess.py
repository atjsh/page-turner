"""Install the alternate power package envelopes in the actual closed assembly."""

import csv
import itertools
import json
import math
import sys
from collections import defaultdict
from functools import cache
from pathlib import Path

import shapely as sh

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "fit"))
import closures
import enclosure as e
import space as placement

BOARDS = e.interface.HERE
POWER = HERE.parent / "power"
SCHEMES = ("shared", "split", "battery", "common")
STYLES = "VFH"
STORAGE = (2, 4, 6)


def read_parts():
    data = defaultdict(dict)
    with (POWER / "parts.csv").open() as stream:
        for row in csv.DictReader(stream):
            data[row["arch"]][row["ref"]] = row
    return data


def active(parts, arch, count):
    result = parts[arch].copy()
    for k in placement.BANK:
        result.pop(k, None)
    for k in placement.BANK[:count]:
        result[k] = parts["revC"][k]
    # The fixed slider body is already in the enclosure.
    assert result.pop("SW3")["mpn"] == "PCM12SMTR"
    return result


def packages(style, arch, parts, count):
    p = placement.pack(style, arch, parts, count)
    poses = e.interface.positions(style + "4")
    assert poses == e.interface.positions(style + "2")
    rows = {}
    for k, row in active(parts, arch, count).items():
        if k in p["unplaced"]:
            continue
        width, depth, height = [
            float(row[q + "_mm"]) for q in ("width", "depth", "height")
        ]
        if k in p["anchors_mm"]:
            x, y, w, h, offset = p["anchors_mm"][k]
            angle = (
                90
                if abs(w - math.ceil(10 * float(row["keep_w_mm"]) - 1e-7) / 10) > 0.01
                else 0
            )
            assert -0.001 <= w - ((depth if angle else width) + 1.2) < 0.1
            assert -0.001 <= h - ((width if angle else depth) + 1.2) < 0.1
        else:
            x, y, angle = poses[k]
            offset = 0.0
        if angle % 180:
            width, depth = depth, width
        rows[k] = {
            "x": x,
            "y": y,
            "angle": angle,
            "width": width,
            "depth": depth,
            "height": height,
            "anchor_shift": offset,
            "new": k in p["anchors_mm"],
        }
    return rows, p["unplaced"]


@cache
def fixture(style):
    reference = e.build(e.interface.board(style + "4"), captive=True)
    source = read_parts()["revC"]
    fixed = {
        k: item[0] for k, item in reference.items() if k not in source and k != "Board"
    }
    fixed["Antenna zone"] = e.box(18, 20, -10, e.BOTTOM, 0, -20.85)
    return fixed


@cache
def option(variant):
    parts = e.structure(
        variant.axes, variant.diameter, variant.mode in ("tabs", "captive")
    )
    if variant.mode == "M1.6":
        closures.small_hardware(parts)
    if variant.mode == "tabs":
        closures.tabs(parts)
    for i, (x, y) in enumerate(e.SUPPORTS):
        parts[f"Shim {i}"] = e.cyl(1.60, -4.15, e.BOTTOM, x, y)
    outline = closures.profile(variant)
    polygon = sh.Polygon(max(outline.to_polygons(), key=len))
    sh.prepare(polygon)
    return parts, polygon


def solid(row, extra=0):
    return e.box(
        row["width"] + 2 * extra,
        row["depth"] + 2 * extra,
        e.BOTTOM - row["height"] - extra,
        e.BOTTOM,
        row["x"],
        row["y"],
    )


def bbox_gap(a, b):
    return max(0, *[max(a[i] - b[i + 3], b[i] - a[i + 3]) for i in range(3)])


def measure(packages, obstacles, *, mutual=True):
    hits = []
    nearest = (10.0, "", "")
    cell = (10.0, "", "")
    targets = list(obstacles.items())
    if mutual:
        targets += list(packages.items())
    bounds = {k: v.bounding_box() for k, v in targets}
    for name, item in packages.items():
        a = item.bounding_box()
        for other, obj in targets:
            if other in packages and other >= name:
                continue
            relevant = other in ("CR2032", "Cell insulation")
            ceiling = max(0.001, nearest[0], cell[0] if relevant else 0)
            if bbox_gap(a, bounds[other]) > ceiling:
                continue
            gap = item.min_gap(obj, ceiling + 0.001)
            nearest = min(nearest, (gap, name, other))
            if relevant:
                cell = min(cell, (gap, name, other))
            if gap < 1e-6:
                amount = (item ^ obj).volume()
                if amount > 1e-5:
                    hits.append([name, other, round(amount, 6)])
    return hits, nearest, cell


def separation(boxes, a, b):
    if a not in boxes or b not in boxes:
        return None
    return round(
        math.dist([boxes[a]["x"], boxes[a]["y"]], [boxes[b]["x"], boxes[b]["y"]]), 3
    )


def check(style, arch, parts, count):
    boxes, missing = packages(style, arch, parts, count)
    bodies = {k: solid(b) for k, b in boxes.items()}
    fixed = fixture(style)
    hits, near, cell = measure(bodies, fixed)
    larger = {k: solid(b, 0.10) for k, b in boxes.items()}
    stress, _, _ = measure(larger, fixed)
    taller = {
        k: e.box(
            b["width"],
            b["depth"],
            e.BOTTOM - b["height"] - 0.20,
            e.BOTTOM,
            b["x"],
            b["y"],
        )
        for k, b in boxes.items()
    }
    height_stress, _, _ = measure(taller, fixed, mutual=False)
    record = {
        "plus_020_height_hits": height_stress,
        "style": style,
        "arch": arch,
        "bank": count,
        "missing": missing,
        "bodies": boxes,
        "overlap_mm3": hits,
        "closest_mm": near,
        "cell_or_film_mm": cell,
        "expanded_overlap_mm3": stress,
        "converter_inductor_mm": separation(boxes, "U8", "L1"),
        "closure": {},
    }
    if count == 4:
        for v in closures.OPTIONS:
            fasteners, outline = option(v)
            edges = []
            for k, item in bodies.items():
                x, y, _, u, w, _ = item.bounding_box()
                if not sh.covers(outline, sh.box(x, y, u, w)):
                    edges.append(k)
            clash, _, _ = measure(bodies, fasteners, mutual=False)
            record["closure"][v.name] = {"outside": edges, "overlap_mm3": clash}
    return record


def save(data):
    table = []
    for r in data:
        table.append(
            {
                "style": r["style"],
                "arch": r["arch"],
                "bank": r["bank"],
                "bodies": len(r["bodies"]),
                "unplaced": " ".join(r["missing"]),
                "nominal_overlaps": len(r["overlap_mm3"]),
                "nearest_mm": round(r["closest_mm"][0], 4),
                "nearest_pair": " / ".join(r["closest_mm"][1:]),
                "cell_or_film_mm": round(r["cell_or_film_mm"][0], 4),
                "cell_or_film_pair": " / ".join(r["cell_or_film_mm"][1:]),
                "expanded_overlaps": len(r["expanded_overlap_mm3"]),
                "plus_020_height_hits": len(r["plus_020_height_hits"]),
                "U8_to_L1_mm": r["converter_inductor_mm"],
            }
        )
    with (HERE / "results.csv").open("w", newline="") as f:
        out = csv.DictWriter(f, fieldnames=list(table[0]), lineterminator="\n")
        out.writeheader()
        out.writerows(table)
    (HERE / "positions.json").write_text(
        json.dumps(e.trial.rounded(data), indent=2, allow_nan=False) + "\n"
    )


def main():
    parts = read_parts()
    results = []
    for style, arch, count in itertools.product(STYLES, SCHEMES, STORAGE):
        row = check(style, arch, parts, count)
        print(
            style,
            arch,
            count,
            row["missing"],
            row["overlap_mm3"],
            row["closest_mm"],
            row["cell_or_film_mm"],
            len(row["expanded_overlap_mm3"]),
            flush=True,
        )
        results.append(row)
    save(results)
    # Mark the old location as vacated for the second search. The candidate
    # package, dimensions and keep area stay identical to the parts table.
    moved = read_parts()
    moved["revC"]["Q2"]["package"] = "vacate original Q2"
    new = []
    for style, arch in itertools.product(STYLES, SCHEMES):
        row = check(style, arch, moved, 4)
        print(
            "move",
            style,
            arch,
            row["missing"],
            row["closest_mm"],
            row["plus_020_height_hits"],
            flush=True,
        )
        new.append(row)
    (HERE / "relocated.json").write_text(
        json.dumps(e.trial.rounded(new), indent=2, allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    main()
