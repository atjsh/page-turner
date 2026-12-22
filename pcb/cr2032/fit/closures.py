"""Closure and cutout variants on one populated hybrid board."""

import itertools
import json
from dataclasses import dataclass

import enclosure as e
import numpy as np
from enclosure import SCREWS, a, box, cyl, md, shift, t


@dataclass(frozen=True)
class Variant:
    name: str
    diameter: float
    cut: float
    axes: tuple = SCREWS
    mode: str = "ordinary"


OPTIONS = [
    Variant("control", 7.35, 4.05),
    Variant("slim", 6.90, 3.85),
    Variant("thin", 6.40, 3.60),
    Variant("shift", 6.90, 3.85, ((-13.8, 11.25), (13.8, -11.25))),
    Variant("small", 5.90, 3.35, mode="M1.6"),
    Variant("retained", 6.90, 3.85, mode="captive"),
    Variant("third", 6.90, 3.85, (*SCREWS, (-13.3, -10.85)), mode="captive"),
    Variant("tabs", 6.90, 3.85, (SCREWS[0],), mode="tabs"),
]


def profile(v):
    p = md.CrossSection(
        [
            np.array(
                [
                    (18.8, -12.75),
                    (18.8, 12.75),
                    (16.15, 15.4),
                    (5.5, 15.4),
                    (5.05, 16.52),
                    (-5.05, 16.52),
                    (-5.5, 15.4),
                    (-16.15, 15.4),
                    (-18.8, 12.75),
                    (-18.8, -12.75),
                    (-16.15, -15.4),
                    (16.15, -15.4),
                ]
            )
        ]
    )
    r = v.cut
    m = round((2**0.5 - 1) * r + 0.001, 3)
    for X, Y in v.axes:
        x, y = abs(X), abs(Y)
        outline = [
            (x - r, 18),
            (x - r, y - m),
            (x - m, y - r),
            (x + m, y - r),
            (x + r, y - m),
            (21, y - m),
            (21, 18),
        ]
        pts = np.array(outline) * np.sign([X, Y])
        p -= md.CrossSection([pts if X * Y > 0 else pts[::-1]])
    if v.axes == SCREWS:
        assert (
            abs(p.area() - md.CrossSection([np.array(e.interface.outline(r))]).area())
            < 1e-5
        )
    return p


def small_hardware(parts):
    # A scaled Phillips recess with a distinct catalog head and nut envelope.
    for i, (x, y) in enumerate(SCREWS):
        head = a.screw(0, 0) ^ box(5, 5, -11, -8.36)
        head = shift(shift(head, z=9.56).scale([3 / 3.8, 3 / 3.8, 0.8]), x, y, -9.56)
        parts[f"M2 screw {i}"] = head + cyl(1.6, -8.64, -3.56, x, y)
        parts[f"M2 nut {i}"] = a.hexagon(3.2, -6.08, -4.78, x, y) - cyl(
            1.64, -7, -4, x, y
        )
        parts["Sleeve"] += cyl(5.9, -7.20, -1.2, x, y)
        parts["Sleeve"] -= a.hexagon(3.55, -6.08, 3, x, y) + cyl(2, -8, -5, x, y)
        parts["Base"] += cyl(5.9, -9.70, -7.20, x, y)
        cut = shift(shift(a.seat_cut(0, 0), z=9.56).scale([0.8, 0.8, 0.8]), x, y, -9.56)
        parts["Base"] -= cut + cyl(2, -8.6, -6, x, y)


def tabs(parts):
    for y in (-4, 4):
        stem = box(0.55, 3, -8.56, -7.10, 19.125, y)
        lip = box(1.30, 3, -7.58, -7.10, 19.50, y)
        parts["Base"] += stem + lip
        parts["Collar"] -= box(1.1, 3.5, -8.75, -7, 19.05, y) + box(
            2.3, 3.5, -7.83, -6.85, 19.30, y
        )


def moving_key(name):
    return name.startswith(("Foot ", "Shim ", "M2 screw ", "Retainer ")) or name in (
        "Base",
        "Pressure pad",
    )


def split(parts, captive):
    fixed = {}
    moving = {}
    for key, value in parts.items():
        if moving_key(key):
            if key.startswith("M2 screw"):
                if not captive:
                    continue
                value = shift(value, z=-2.0)
            moving[key] = value
        else:
            fixed[key] = value
    return fixed, moving


def record_hits(moving, fixed, transform):
    collisions = {}
    for key, o in moving.items():
        obj = transform(o)
        for k, v in fixed.items():
            if obj.min_gap(v, 0.001) > 1e-6:
                continue
            overlap = (obj ^ v).volume()
            if overlap > 1e-5:
                collisions[key + " / " + k] = overlap
    return collisions


def tab_motion(moving, fixed):
    # Pivot near the right lip. Tilt away, slide left to withdraw both lips,
    # then move clear of the enclosure. Reverse for reassembly.
    def transform(obj, angle, slide, depth):
        return shift(
            shift(obj, x=-19, z=7.58).rotate([0, -angle, 0]),
            x=19 - slide,
            z=-7.58 - depth,
        )

    poses = [(x, 0, 0) for x in np.linspace(0, 10, 41)]
    poses += [(10, x, 0) for x in np.linspace(0.1, 2, 20)]
    poses += [(10, 2, x) for x in np.linspace(0.2, 16, 80)]
    target = t.united(list(fixed.values()))
    solid = t.united(list(moving.values()))
    blocked = []
    for pose in poses:
        obj = transform(solid, *pose)
        if obj.min_gap(target, 0.001) > 0.000001:
            continue
        intrusion = (target ^ obj).volume()
        if intrusion > 1e-5:
            blocked.append((pose, intrusion))
    peak = max(blocked, key=lambda item: item[1], default=None)
    return {
        "poses": len(poses),
        "blocked": len(blocked),
        "first": blocked[0] if blocked else None,
        "peak": peak,
        "peak_hits": record_hits(moving, fixed, lambda obj: transform(obj, *peak[0]))
        if peak
        else {},
    }


def compare(v, base):
    parts = base.copy()
    packet = e.structure(v.axes, v.diameter, v.mode in ("captive", "tabs"))
    parts.update(packet)
    board = profile(v)
    parts["Board"] = e.blank(board)
    if v.mode == "M1.6":
        small_hardware(parts)
    if v.mode == "tabs":
        tabs(parts)
    fixed, moving = split(parts, v.mode in ("captive", "tabs"))
    assert all(
        len(parts[key].decompose()) == 1
        for key in ("Base", "Sleeve", "Collar", "Board")
    )
    overlaps = e.trial.hits(parts)
    driver = min(
        cyl(3.2 if v.mode == "M1.6" else 4, -34, -9.58, x, y).min_gap(parts["Base"], 2)
        for x, y in v.axes
    )
    tower_gap = min(
        cyl(v.diameter, -6, 0, x, y).min_gap(parts["Board"], 2) for x, y in v.axes
    )
    stand = e.trial.stack("CR2032", e.BODY, parts["Base"])
    stats = {
        "axes": v.axes,
        "mode": v.mode,
        "tower_diameter": v.diameter,
        "cutout_radius": v.cut,
        "area_mm2": board.area(),
        "area_after_drills": parts["Board"].volume() / e.THICKNESS,
        "wall_at_hex_corner": v.diameter / 2
        - (3.55 if v.mode == "M1.6" else 4.4) / 3**0.5,
        "engaged_pitches": 1.3 / 0.35 if v.mode == "M1.6" else 1.6 / 0.4,
        "driver_gap": driver,
        "tower_gap": tower_gap,
        "stack": stand,
        "overlaps": overlaps,
    }
    if v.mode == "tabs":
        stats["motion"] = tab_motion(moving, fixed)
    elif not overlaps:
        station = t.united(list(fixed.values()))
        lifted = t.united(list(moving.values()))
        for z in np.linspace(0, 16, 81):
            e.trial.no_intersection(shift(lifted, z=-z), station)
        stats["motion"] = {"poses": 81, "blocked": 0}
    print(
        v.name,
        board.area(),
        driver,
        tower_gap,
        overlaps,
        stats.get("motion"),
        flush=True,
    )
    return stats


def bolts(parts):
    results = {}
    for i, (x, y) in enumerate(SCREWS):
        bolt = parts[f"M2 screw {i}"]
        ret = parts[f"Retainer {i}"]
        nut = parts[f"M2 nut {i}"]
        tool = cyl(4, -34, -9.58, x, y)
        assert tool.min_gap(parts["Base"], 1) > 0.1
        for d in np.linspace(0, 2, 41):
            moving_screw = shift(bolt, z=-d)
            for key in (f"Retainer {i}", f"M2 nut {i}", "Base", "Sleeve"):
                e.trial.no_intersection(moving_screw, parts[key])
        assert (shift(bolt, z=-2.30) ^ ret).volume() > 0.01
        results[f"screw_{i}"] = {
            "release_samples": 41,
            "release_mm": 2,
            "final_tip_gap": moving_screw.min_gap(nut, 2),
            "washer_gap": moving_screw.min_gap(ret, 2),
            "positive_capture_interference_at_2_30": (
                shift(bolt, z=-2.30) ^ ret
            ).volume(),
        }
    # Relative axial errors at the nut seat, washer top, thread length,
    # tip position and split-ring ID / shank OD. All are trial limits.
    dim = []
    for n, w, l, u, b, h in itertools.product((-1, 1), repeat=6):
        nut = -5.28 + 0.10 * n
        washer = -7.98 + 0.05 * w
        thread = 2.2 + 0.10 * l
        end = -3.56 + 0.10 * u
        required = end - nut
        free = end - thread - washer
        engaged = min(nut + 1.6, end) - max(nut, end - thread)
        dim.append(
            [
                required,
                free,
                free - required,
                engaged,
                (1.65 + 0.05 * b - 1.40 - 0.05 * h) / 2,
            ]
        )
    results["corners"] = {
        "samples": len(dim),
        "ranges": {
            k: [min(x), max(x)]
            for k, x in zip(
                ("required", "free", "reserve", "engagement", "neck_radial_gap"),
                zip(*dim),
                strict=True,
            )
        },
    }
    return results


if __name__ == "__main__":
    source = e.build(e.interface.board("H4"), captive=True)
    items = {k: p[0] for k, p in source.items()}
    clean = {k: v for k, v in items.items() if not k.startswith(("M2", "Retainer"))}
    rows = {v.name: compare(v, clean) for v in OPTIONS}
    rows["withdrawal"] = bolts(items)
    (e.HERE / "closures.json").write_text(
        json.dumps(e.trial.rounded(rows), indent=2) + "\n"
    )
