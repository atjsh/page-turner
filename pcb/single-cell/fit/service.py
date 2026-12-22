"""Assembled motion and replacement. Mechanical hypotheses, dimensions in mm."""

import itertools
import json
import math
import os
import shutil
from functools import cache

import numpy as np
from motion import CASES, HERE, WORK, a, blank, box, cyl, exterior, s, shift, t
from scipy.stats import qmc

# Trial body, max diameter, nominal height and test span for thinner cells.
CELLS = {
    "CR1632": (1, 16, 3.2, 0.30),
    "CR2025": (1, 20, 2.5, 0.30),
    "CR2032": (1, 20, 3.2, 0.30),
    "CR2032R": (1, 20, 3.2, 0.30),
    "CR2050B2": (2, 20, 5, 0.40),
    "CR2430": (3, 24.5, 3, 0.30),
    "CR2450": (3, 24.5, 5, 0.40),
    "CR2450R": (3, 24.5, 5, 0.40),
    "CR2477": (4, 24.5, 7.7, 0.40),
}
# Same board-facing cell surface relative to the spring side of the board.
FACE = -5.025
TOWER = -7.20
CLIP_ANGLE = {16: 144, 20: 30, 24.5: 299}
ANTENNA_EDGE = -10.35
SCREWS = s.L.SCREWS


def seat_floor(c):
    # Keep the study plate continuous and flush. The old circular reinforcement
    # was part of the solid, but shorten the pad recess to remove it completely.
    return a.pad_seat - c.dh + (0.10 if c.body != "rev-c" else 0)


def circle(d, low, high, x=0, y=0):
    return t.M.cylinder(high - low, d / 2, quality=180).translate([x, y, low])


@cache
def source():
    if not shutil.which("kicad-cli") and os.path.isdir("/Applications/KiCad"):
        os.environ["PATH"] = (
            "/Applications/KiCad/KiCad.app/Contents/MacOS:" + os.environ["PATH"]
        )
    return {k: p[0] for k, p in s.build("squircle").items()}


def rounded(item):
    if isinstance(item, dict):
        return {k: rounded(v) for k, v in item.items()}
    if isinstance(item, (list, tuple)):
        return [rounded(v) for v in item]
    return round(float(item), 6) if isinstance(item, (float, np.floating)) else item


@cache
def frame(c):
    orig = source()
    parts = exterior(c)
    body = parts["Body"][0]
    floor = s.split - c.dh
    upper = body ^ s.slab(s.guide, 6)
    collar = body ^ s.slab(floor, s.guide)
    lid = body ^ s.slab(-20, floor)
    nuts, screws, feet, shims = {}, {}, {}, {}
    for i, (x, y) in enumerate(SCREWS):
        upper += cyl(7.35, TOWER, -1.2, x, y)
        # A longer body can leave the nut towers detached. Bridge through
        # the long central portions of the two edge cutouts below the ledge.
        if c.dy:
            length = 15.8 + c.dy - 13.6
            upper += box(
                2.1,
                length,
                s.guide + 0.12,
                -1.35,
                x,
                math.copysign(13.6 + length / 2, y),
            )
        upper -= a.hexagon(4.40, -6.08, 3, x, y) + cyl(2.5, -8, -5, x, y)
        collar -= cyl(7.96, -16, 0, x, y)
        lid += cyl(7.35, floor - 0.025, TOWER, x, y)
        lid -= shift(a.seat_cut(x, y), z=-c.dh) + cyl(2.5, -8.0 - c.dh, -5, x, y)
        screws[f"Screw {i}"] = shift(a.screw(x, y), z=-c.dh) + cyl(
            2, -8.36 - c.dh, -3.56, x, y
        )
        nuts[f"Nut {i}"] = a.nut(x, y)
        feet[f"Foot {i}"] = parts[f"Foot {i}"][0]
    for i, (x, y) in enumerate(s.supports):
        lid += cyl(1.75, floor - 0.25, s.L.BOTTOM - 0.55, x, y)
        shims[f"Shim {i}"] = orig[f"Shim {i}"]
    if c.body == "rev-c":
        lid += t.M.cylinder(0.2, 8.52, 9.30, quality=64).translate(
            [0, 0, s.base - c.dh - 0.15]
        )
    lid -= cyl(15.8, seat_floor(c), floor + 0.1)
    fixed = {"Sleeve": upper, "Collar": collar, "Board": blank(c), **nuts}
    for name, obj in orig.items():
        if name.startswith(
            (
                "BT",
                "M2",
                "Pressure pad",
                "CR2032",
                "Cell insulation",
                "Base",
                "Foot",
                "Shim",
                "Sleeve",
                "Board",
                "Collar",
                "Left plateau",
                "Right plateau",
                "Switch plate",
            )
        ):
            continue
        if name.startswith(("USB", "Switch body", "Slider")):
            obj = shift(obj, y=c.dy)
        if name == "Radio":
            obj = shift(obj, y=-c.dy)
        fixed[name] = obj
    for k in ("Plate", "Cap 0", "Cap 1"):
        fixed[k] = parts[k][0]
    return fixed, {"Base": lid, **feet, **shims}, screws


def shape(cell, *, control=False, original=False, angle=None):
    idx, d, h, _ = CELLS[cell]
    c = CASES[0] if control else CASES[idx]
    fixed, base, screws = frame(c)
    fixed, base = fixed.copy(), base.copy()
    r = d / 2
    if angle is None:
        angle = 30 if original else CLIP_ANGLE[d]
    if not original and d == 24.5:
        fixed["U2"] = shift(fixed["U2"], x=-1)
    bottom = FACE - h
    floor = s.split - c.dh
    # Attach the original electronics side film and spring. Shift only the rim clip.
    fixed["BT2"] = source()["BT2"]
    fixed["BT1"] = shift(source()["BT1"].rotate([0, 0, -30]), x=10 - r).rotate(
        [0, 0, angle]
    )
    if h > 3.2:
        # 122 contact bounding height, preserve common 3.5 mm foot and approximate lip.
        contact = shift(source()["BT1"].rotate([0, 0, -30]), x=10 - r)
        contact = (contact ^ box(50, 50, -6, 0)) + box(
            0.15, 3.5, -8.60, -5.8, -r - 1.262
        )
        # Carry the original complete bent tip, not a solid envelope against the cell.
        tip = shift(
            shift(source()["BT1"].rotate([0, 0, -30]), x=10 - r) ^ box(50, 50, -7, -6),
            z=-2.2,
        )
        fixed["BT1"] = (contact + tip).rotate([0, 0, angle])
    film = circle(d + 0.65, FACE, FACE + 0.10) - box(10, 3, -6, -4, 0, r + 1.56)
    film -= box(2.5, 3.6, -6, -4, -2.55, -3.05, r=0.45)
    film -= box(4, 4.3, -6, -4, -r - 1.2).rotate([0, 0, angle])
    fixed["Insulation"] = film
    base["Pad"] = circle(min(15, d - 1), seat_floor(c), bottom)
    if control:
        base["Base"] = source()["Base"]
        base["Pad"] = source()["Pressure pad"]
        fixed["Insulation"] = source()["Cell insulation"]
        return fixed, base, screws, circle(d, bottom, FACE)
    lid = base["Base"]
    arcs = (
        [(25, 58), (122, 146), (224, 249), (291, 347)]
        if d <= 20
        else [(25, 58), (156, 176), (224, 249), (285, 304), (337, 354)]
    )
    for start, stop in arcs:
        lid += a.sector(
            r + 0.43,
            r + 1.55,
            start,
            stop,
            floor - 0.04,
            max(1.24, bottom - floor + 0.95),
        )
    for sign in (-1, 1):
        if cell == "CR2025" and sign == 1 and not original:
            # Split the fore stop into two tangent flats clear of the USB shield.
            for tilt in (-34, 34):
                lid += box(
                    1.4, 1.1, floor - 0.04, bottom + 0.95, 0, r + 0.85, r=0.15
                ).rotate([0, 0, tilt])
            continue
        lid += box(
            5.6,
            1.1,
            floor - 0.04,
            max(
                floor + 1.20, bottom + (0.55 if cell == "CR2025" and original else 0.95)
            ),
            0,
            sign * (r + 0.85),
            r=0.15,
        )
    base["Base"] = lid
    return fixed, base, screws, circle(d, bottom, FACE)


def hits(objs):
    return s.collisions({k: (p, "") for k, p in objs.items()})


def no_intersection(a, b):
    if a.min_gap(b, 0.0001) > 1e-6:
        return
    assert (a ^ b).volume() < 1e-5, (a ^ b).volume()


def stack(name, c, plate, original=False, *, under=0, tail=0):
    _, diameter, height, span = CELLS[name]
    ranges = np.array(
        [
            [2.16, 2.64],
            [height - span, height],
            [-0.20, 0.20],
            [0, 0.08],
            [0, 0.05],
            [-0.10, 0.1],
        ]
    )
    grid = np.asarray(list(itertools.product(*ranges)))
    samples = qmc.scale(qmc.LatinHypercube(6, seed=4215).random(512), *ranges.T)
    board, gauge, seat, solder, finish, posterr = np.vstack([grid, samples]).T
    bottom = s.L.TOP - board
    floor = seat_floor(c)
    post = source()["Whale base 0"].bounding_box()[2]
    stand = s.support_gap + s.L.THICKNESS - board + seat - finish
    stock = bottom - floor + seat - finish - height - 1.425 - 0.25 - under - tail
    shim = np.maximum(0, np.round(stock / 0.025) * 0.025)
    foam = 0.25 + (height - gauge) * 2 / 3
    cell_top = floor - seat + finish + shim + foam + tail + gauge
    spring = bottom - cell_top - solder
    film = post - posterr - cell_top - 0.1 - under
    r = diameter / 2 + 0.55
    rays = [(0, -r)]
    for tilt in (-34, 34) if name == "CR2025" and not original else (0,):
        rays.append(
            (r * math.sin(math.radians(tilt)), r * math.cos(math.radians(tilt)))
        )
    stop = min(plate.ray_cast((x, y, 0), (x, y, -20))[0].position[2] for x, y in rays)
    overlap = stop - floor - (shim + foam + tail)
    bad = (stand < 0) | (spring < 1.2) | (spring >= 1.7) | (film <= 0) | (overlap <= 0)

    def spread(arr):
        return [arr.min(), arr.max()]

    return {
        "samples": len(board),
        "rejects": int(bad.sum()),
        "support_shim": spread(stand),
        "backing": spread(shim),
        "spring": spread(spring),
        "film_min": film.min(),
        "stop_engagement_min": overlap.min(),
    }


def access(disk, fixed, tool):
    # Sweep an axial cylinder tangent to the rim, extending 0.65 mm into the
    # battery edge. Require two diametrically opposed approaches at once.
    top = disk.bounding_box()[2] + 0.65
    center = disk.bounding_box()[3] + tool / 2
    test = circle(tool, -30, top)

    def gap(phi):
        q = math.radians(phi)
        return shift(test, center * math.cos(q), center * math.sin(q)).min_gap(
            fixed, 1.0
        )

    samples = [(min(gap(i), gap(i + 180)), i) for i in range(0, 180, 5)]
    best = max(samples)
    return {
        "diameter": tool,
        "valid_pairs": sum(v > 0.05 for v, _ in samples),
        "best_mm_capped_1": best[0],
        "best_deg": best[1] if best[0] > 0 else None,
    }


def captive(c, base, screws):
    # Pocket for a hypothetical bonded split retaining washer. The unthreaded
    # neck and tip lengths are test assumptions, not Accu dimension claims.
    newplate = base["Base"]
    retainers = []
    bolted = []
    for i, (x, y) in enumerate(SCREWS):
        newplate -= circle(4.40, -7.53, -7, x, y)
        ret = circle(4.20, -7.53, -7.28, x, y) - circle(1.65, -7.6, -7.10, x, y)
        end = -3.56
        bolt = screws[f"Screw {i}"]
        neck = -8.36 - c.dh
        # Nominal 3 mm threaded tip. Keep the existing Phillips head.
        cap = (
            (bolt ^ box(60, 60, -24, neck))
            + circle(1.40, neck - 0.02, end - 3, x, y)
            + circle(2, end - 3, end, x, y)
        )
        assert len(cap.decompose()) == 1
        no_intersection(ret, newplate)
        no_intersection(cap, newplate)
        assert (ret ^ bolt).volume() > 0.1
        no_intersection(ret, shift(cap, z=-0.40))
        assert (ret ^ shift(cap, z=-0.80)).volume() > 0.01
        retainers.append(ret)
        bolted.append(cap)
    base2 = {**base, "Base": newplate}
    held = t.united([*base2.values(), *retainers, *bolted])
    return held


def check(name, control=False):
    idx, d, h, _ = CELLS[name]
    c = CASES[0] if control else CASES[idx]
    fixed, b, v, disk = shape(name, control=control)
    all_parts = {**fixed, **b, **v, "cell": disk}
    issues = hits(all_parts)
    assert not issues, (name, issues)
    assert all(
        obj.status() == t.md.Error.NoError and not obj.is_empty()
        for obj in all_parts.values()
    )
    for item in ("Base", "Collar", "Sleeve", "BT1"):
        assert len(all_parts[item].decompose()) == 1, (name, item)
    walls = shift(
        (fixed["Sleeve"] ^ s.slab(-10, s.L.TOP - 0.0001)).project().extrude(10), z=-10
    )
    insertion = fixed["Board"].min_gap(walls, 3)
    assert insertion > 0.14
    fixed_solid = t.united(list(fixed.values()))
    plate = t.united(list(b.values()))
    bolts = t.united(list(v.values()))
    driver = t.united([cyl(4, -34, -9.58 - c.dh, x, y) for x, y in SCREWS])
    driver_gap = driver.min_gap(plate, 3)
    assert driver_gap > 0.1
    held = captive(c, b, v)
    station = plate + fixed_solid
    static = fixed_solid + disk
    for i in range(81):
        z = -i * 0.2
        no_intersection(shift(bolts, z=z), station)
        no_intersection(shift(plate, z=z), static)
        no_intersection(shift(disk, z=z), fixed_solid)
        # Ideal synchronized thread motion backs both screws and plate out
        # together. Expanded nut bore represents the threaded mating pair.
        no_intersection(shift(held, z=z), static)
    assert shift(held, z=-16).bounding_box()[5] < fixed_solid.bounding_box()[2]
    angle = CLIP_ANGLE[d]
    rf = box(18, 20, -25, 0, 0, ANTENNA_EDGE - 10 - c.dy)
    pad = box(3.5, 3.5, -4, -3.6, -(d / 2 + 2.932)).rotate([0, 0, angle])
    projected = shift(fixed["Board"], z=-0.45)
    clip_inside = (pad - projected).volume()
    assert clip_inside < 1e-5, (name, clip_inside)
    if d == 24.5:
        # Negative controls. The first placement barely fits the old cutout.
        original = shift(blank(c, wide_cut=True), z=-0.45)
        test = box(3.60, 3.60, -4, -3.6, -(d / 2 + 2.932)).rotate([0, 0, 297])
        assert (test - original).volume() > 1e-4
        assert (pad - original).volume() > 1e-4
    # Estimate copper-edge margin for the clip footprint, before routing.
    margin = 0
    for amount in np.arange(0.05, 1.55, 0.05):
        keep = box(
            3.5 + 2 * amount, 3.5 + 2 * amount, -4, -3.6, -(d / 2 + 2.932)
        ).rotate([0, 0, angle])
        if (keep - projected).volume() > 1e-5:
            break
        margin = amount
    assert margin >= 0.30
    gaps = {}
    for budget in (0, 0.30, 0.50):
        body = circle(d + 2 * budget, FACE - h, FACE)
        gaps[str(budget)] = {
            "antenna": body.min_gap(rf, 5),
            "usb_shield": body.min_gap(fixed["USB"], 5),
            "usb_pins": body.min_gap(fixed["USB contacts"], 5),
        }
    result = {
        "case": c.id,
        "insertion_with_bridges": insertion,
        "nominal_checks": math.comb(len(all_parts), 2),
        "cell_diameter": d,
        "cell_height": h,
        "contact": 122 if h > 3.2 else 110,
        "clip_rotation": angle,
        "clip_edge_square_extra_capped_1_5": margin,
        "clip_rf": fixed["BT1"].min_gap(rf, 10),
        "cell_shift": gaps,
        "driver_gap": driver_gap,
        "screw_length": 6 + c.dh,
        "pad_height": FACE - h - seat_floor(c),
        "grip": [access(disk, fixed_solid, D) for D in (4, 6, 9, 12)],
        "stack": stack(name, c, b["Base"]),
    }
    print(
        name,
        result["stack"]["rejects"],
        result["stack"]["stop_engagement_min"],
        [a["valid_pairs"] for a in result["grip"]],
        result["clip_rf"],
        flush=True,
    )
    return result


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    bad = {}
    for name in ("CR2430", "CR2450", "CR2477"):
        f, b, v, d = shape(name, original=True)
        bad[name] = hits({**f, **b, **v, "cell": d})
        assert any("BT1" in pair for pair in bad[name])
    original_plate = shape("CR2025", original=True)[1]["Base"]
    short_stop = stack("CR2025", CASES[1], original_plate, original=True)
    assert short_stop["rejects"] > 0
    results = {
        "before_move": bad,
        "2025_short_stop": short_stop,
        "cases": {"Reference": check("CR2032", True)},
    }
    for name in CELLS:
        if name.endswith("R"):
            results["cases"][name] = results["cases"][name[:-1]]
            continue
        results["cases"][name] = check(name)
    (HERE / "service.json").write_text(json.dumps(rounded(results), indent=2) + "\n")


if __name__ == "__main__":
    main()
