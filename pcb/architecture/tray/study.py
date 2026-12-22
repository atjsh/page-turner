"""Mechanical envelopes for an independently removable two-cell cassette."""

import json
import sys
from itertools import combinations
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "shape"), str(HERE.parent)]
import long
import packing

t = long.t
M, box, shift, md = t.M, t.box, t.shift, t.md
a = t.a
CASE = long.CASES[1]
FLOOR = round(t.s.split - CASE.dh, 3)
BOTTOM = t.s.L.BOTTOM
TOP = round(FLOOR + 7.75, 3)
UNDER = round(FLOOR + 0.35, 3)
EYE = (-11.30, -6.6)
DOWEL = -7.20
SCREWS = packing.SCREWS
PADS = [(EYE[0] + i, EYE[1] + j) for i in (-0.825, 0.825) for j in (-0.825, 0.825)]


def cyl(d, lo, hi, x=0, y=0):
    return M.cylinder(hi - lo, d / 2, quality=144).translate([x, y, lo])


def union(items):
    return M.batch_boolean(list(items), md.OpType.Add)


def merge(parts):
    return union(parts.values())


def electronics():
    parts = packing.envelopes()
    extra = json.loads((HERE.parent / "space.json").read_text())["placements"]
    for ref, row in extra.items():
        h = 0.1 if ref == "TP1" else parts[ref][-1]
        parts[ref + "B"] = [*row["x_y_w_d"], h]
    parts["U1"][1] = -10.90
    out = {}
    for k, (x, y, w, d, h) in parts.items():
        # Switch center bosses pass through circular 5.1 mm board drills.
        out[k] = (
            cyl(w, BOTTOM - h, BOTTOM, x, y)
            if k.startswith("SW")
            else box(w, d, BOTTOM - h, BOTTOM, x, y)
        )
    return out


def model():
    items = long.extended(t.model(CASE))
    body = items["Body"][0]
    plate = body ^ t.s.slab(-18, FLOOR)
    collar = body ^ t.s.slab(FLOOR, t.s.guide)
    upper = body ^ t.s.slab(t.s.guide, 6)
    pcb, _ = long.board(CASE)
    controls = {k: items[k][0] for k in ("USB", "USB tongue", "USB contacts", "Slider")}
    controls["SW3"] = shift(a.switches, y=t.s.py - a.origin + CASE.dy, z=t.s.dz)
    nuts, screws, pins, shims = {}, {}, {}, {}
    for i, (x, y) in enumerate(SCREWS):
        tower = cyl(7.35, DOWEL, -1.2, x, y) + cyl(
            5.4, DOWEL - 1.25, DOWEL + 0.02, x, y
        )
        upper += tower
        upper -= a.hexagon(4.4, -6.08, 3, x, y) + cyl(2.5, -9, -5, x, y)
        collar -= cyl(7.96, -16, 0, x, y)
        plate += cyl(7.35, FLOOR - 0.02, DOWEL, x, y) - cyl(
            5.6, DOWEL - 1.45, DOWEL + 0.1, x, y
        )
        plate -= shift(a.seat_cut(x, y), z=-CASE.dh) + cyl(2.5, -13.5, 0, x, y)
        nuts[str(i)] = a.nut(x, y)
        screws[str(i)] = shift(a.screw(x, y), z=-CASE.dh) + cyl(2, -10, -3.36, x, y)
    # Posts stay attached to the lid. The upper shims are selected to suit thickness.
    for i, (x, y) in enumerate(packing.POSTS):
        plate += cyl(1.75, FLOOR - 0.04, BOTTOM - 0.55, x, y)
        shims[str(i)] = cyl(1.6, BOTTOM - 0.55, BOTTOM, x, y)
    guides = {}
    for i, (lo, hi) in enumerate([(22, 49), (116, 147), (228, 242), (302, 333)]):
        guides[str(i)] = a.sector(10.60, 11.40, lo, hi, FLOOR - 0.01, 2.55)
    # Index the asymmetric corner by surrounding the outside edges of the lug.
    guides["end"] = box(0.8, 4.8, FLOOR - 0.01, FLOOR + 2.55, -13.4, -6.6)
    for i, sign in enumerate([-1, 1]):
        guides[f"rail{i}"] = box(
            2.9, 0.8, FLOOR - 0.01, FLOOR + 2.55, -11.75, -6.6 + sign * 2.10
        )
    plate += merge(guides)
    for i, (x, y) in enumerate(PADS):
        pins[str(i)] = cyl(0.9, TOP, -4.4, x, y) + cyl(0.5, -4.50, BOTTOM, x, y)
    # Four face laminates, each including insulation and one collector.
    z = UNDER
    stack = {}
    for k, h in [
        ("face A", 0.20),
        ("cell A", 3.20),
        ("inner A", 0.2),
        ("separator", 0.2),
        ("inner B", 0.2),
        ("cell B", 3.20),
        ("face B", 0.20),
    ]:
        end = round(z + h, 3)
        stack[k] = cyl(20 if k.startswith("cell") else 20.2, z, end)
        z = end
    assert z == TOP
    stack["carrier"] = (
        cyl(21, UNDER, TOP) + box(4.5, 3.2, UNDER, TOP, -10.65, -6.60, r=0.16)
    ) - cyl(20.2, UNDER - 0.1, TOP + 0.1)
    stack["preload"] = cyl(16, FLOOR, UNDER)
    # A peg below the lug only enters the blind seat in one orientation.
    plate -= cyl(1.70, FLOOR - 0.65, FLOOR + 0.05, *EYE)
    stack["tab support"] = box(3, 3, FLOOR, UNDER, *EYE)
    stack["key"] = cyl(1.50, FLOOR - 0.45, FLOOR, *EYE)
    feet = {str(i): items[f"Foot {i}"][0] for i in (0, 1)}
    return {
        "upper": upper,
        "collar": collar,
        "plate": plate,
        "board": pcb,
        "stack": stack,
        "feet": feet,
        "nuts": nuts,
        "screws": screws,
        "pins": pins,
        "shims": shims,
        "controls": controls,
        "guides": guides,
        "parts": electronics(),
        "caps": {
            n: v[0] for n, v in items.items() if n.startswith("Cap ") or n == "Plate"
        },
    }


def solid_groups(data):
    return {
        k: merge(v) if isinstance(v, dict) else v
        for k, v in data.items()
        if k != "guides"
    }


def clearance(solid, parts):
    return min((solid.min_gap(v, 10), k) for k, v in parts.items())


def no_clash(solid, fixed, label):
    if solid.min_gap(fixed, 0.002) < 0.00001:
        v = (solid ^ fixed).volume()
        if v > 0.00001:
            raise ValueError(f"{label} intersection {v:.5g} mm³")


def verify(m):
    g = solid_groups(m)
    pairs = 0
    for objs in (g, m["parts"], m["stack"], m["controls"]):
        for k, p in objs.items():
            assert p.status() == md.Error.NoError and not p.is_empty(), k
        for (k, p), (q, v) in combinations(objs.items(), 2):
            pairs += 1
            no_clash(p, v, k + "/" + q)
    for name in ("upper", "collar", "plate"):
        assert len(g[name].decompose()) == 1
    # Public section through the proposed service parts. Test with true
    # cylindrical seats, keeping the real PCB planes and control openings.
    moving = union([g[k] for k in ("stack", "plate", "feet", "shims", "pins")])
    fixed = union(
        [g[k] for k in ("upper", "collar", "board", "controls", "parts", "nuts")]
    )
    lift = g["stack"] + g["pins"]
    for i in range(121):
        z = i / 10
        no_clash(shift(moving, z=-z), fixed, f"withdraw -{z}")
        # After removing the base, lift the closed cartridge from its guides.
        no_clash(shift(lift, z=z), g["plate"] + g["shims"], f"lift +{z}")
        no_clash(
            shift(g["screws"], z=-z),
            g["plate"] + g["upper"] + g["nuts"],
            f"fasteners -{z}",
        )
    assert shift(moving, z=-12).bounding_box()[5] < fixed.bounding_box()[2]
    assert shift(lift, z=12).bounding_box()[2] > g["plate"].bounding_box()[5]
    # Tool enters axially from underside and stops before each recess.
    tool = union(cyl(4, -32, -15.38, x, y) for x, y in SCREWS)
    tool_gap = tool.min_gap(g["plate"] + g["feet"], 2)
    assert tool_gap > 0
    # Moving the cells independently out through each face after removing
    # its insulating cover. End closure and spring design are not solids.
    cell_gap = min(
        m["stack"][k].min_gap(m["stack"]["carrier"], 2) for k in ("cell A", "cell B")
    )
    for k, direction in (("cell A", -1), ("cell B", 1)):
        for z in np.linspace(0, 5, 21):
            no_clash(shift(m["stack"][k], z=z * direction), m["stack"]["carrier"], k)
    tray = merge({k: v for k, v in m["stack"].items() if k != "preload"})
    # Reproduce setback.py with its rectangular pin and antenna exclusions.
    reference = next(
        r
        for r in json.loads((HERE.parent / "setback.json").read_text())
        if r["shell"] == "long-stack" and r["setback_mm"] == 1.0
    )
    rf = box(18, 20, -30, 0, 0, -20.90)
    usb = box(6.65, 5.15, -30, 0, 0, 13.555)

    def margins(side, dz):
        # Radial errors are bounded by a disk. Cover the tab with a larger
        # rectangle. The tip/body contact stack is checked independently.
        body = cyl(21 + 2 * side, FLOOR, TOP + dz) + box(
            4.50 + 2 * side, 3.2 + 2 * side, FLOOR, TOP + dz, -10.65, -6.60
        )
        distance, name = clearance(body, m["parts"])
        return {
            "radial_budget_mm": side,
            "axial_budget_mm": dz,
            "rf_mm": body.min_gap(rf, 3),
            "usb_pin_projection_mm": body.min_gap(usb, 3),
            "usb_metal_mm": body.min_gap(m["controls"]["USB"], 3),
            "pcb_mm": body.min_gap(g["board"], 5),
            "electronics_mm": distance,
            "nearest": name,
        }

    stress = [margins(0, 0.44), margins(0.25, 0.44), margins(0.40, 0.44)]
    for key, source in [
        ("rf_mm", "antenna"),
        ("usb_pin_projection_mm", "USB pins"),
        ("pcb_mm", "PCB"),
    ]:
        assert abs(stress[0][key] - reference["gaps"][source]) < 0.001
    assert stress[1]["rf_mm"] > 0.14 and stress[2]["rf_mm"] < 0.001
    guide = merge(m["guides"])
    guide_gap = guide.min_gap(tray, 1)
    # Reseating after radial translation, one direction per 5 degrees.
    shifted = []
    for a1 in np.deg2rad(np.arange(0, 360, 5)):
        shifted.append(
            shift(tray, 0.08 * np.cos(a1), 0.08 * np.sin(a1)).min_gap(guide, 1)
        )
    assert min(shifted) > 0.018
    # A 180-degree error must run the tab into a guide.
    reverse = (tray.rotate([0, 0, 180]) ^ guide).volume()
    rejected = [
        angle
        for angle in range(1, 360)
        if (m["stack"]["key"].rotate([0, 0, angle]) ^ g["plate"]).volume() > 0.0001
    ]
    assert len(rejected) == 359
    # Counterexample checks, including guide conflict from the first iteration.
    old = a.sector(10.60, 11.4, 222, 242, FLOOR - 0.01, 2.55)
    old_overlap = (tray ^ old).volume()
    assert old_overlap > 0.001 and reverse > 0.001
    head = round(BOTTOM - TOP, 5)
    stroke = [head - 0.44, head + 0.44]
    return {
        "wrong_index_degrees_rejected": len(rejected),
        "body_mm": [44, 38.5, 26.6],
        "nominal_pair_checks": pairs,
        "electronics_count": len(m["parts"]),
        "bare_switch_to_C9_mm": m["parts"]["SW+1"].min_gap(m["parts"]["C9"], 2),
        "service": {
            "steps_each": 121,
            "step_mm": 0.1,
            "total_mm": 12,
            "lift_exit_mm": shift(lift, z=12).bounding_box()[2]
            - g["plate"].bounding_box()[5],
            "withdraw_exit_mm": fixed.bounding_box()[2]
            - shift(moving, z=-12).bounding_box()[5],
            "case_to_contacts_mm": clearance(g["pins"], m["parts"]),
            "cover_to_parts_mm": clearance(g["plate"], m["parts"]),
            "tool_gap_mm": tool_gap,
            "cassette_to_guide_mm": guide_gap,
            "guide_after_0.08_shift_mm": min(shifted),
            "cell_to_rim_mm": cell_gap,
            "cell_samples_each": 21,
            "first_guide_clash_mm3": old_overlap,
            "reversed_cassette_clash_mm3": reverse,
        },
        "interface": {
            "provisional_centers_mm": PADS,
            "proposed_land_diameter_mm": 1.2,
            "tip_diameter_mm": 0.5,
            "tip_center_budget_mm": 0.35,
            "compressed_heights_mm": stroke,
            "required_deflection_mm": [3.65 - stroke[1], 3.65 - stroke[0]],
            "selected_shims_mm": [0.55 - 0.24, 0.55 + 0.24],
        },
        "spatial_stress": stress,
    }


def rounded(v):
    if isinstance(v, dict):
        return {k: rounded(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [rounded(x) for x in v]
    return round(float(v), 6) if isinstance(v, float) else v


def land_check():
    # Tapered has the old radio and cell pad. Preserve legacy track and via
    # bounds to identify redesign work even after deleting the old contacts.
    import space

    _, blocks, _ = space.floorplan()
    rows = []
    for x, y in PADS:
        center = space.sh.Point(x, y)
        errors = []
        for name, bounds in blocks.items():
            if name in ("BT1", "BT2"):
                continue
            gap = center.distance(space.sh.box(*bounds)) - 0.60
            if gap < 0.30:
                errors.append([name, round(gap, 4)])
        rows.append({"center_mm": [x, y], "below_0.30_mm": errors})
    return rows


if __name__ == "__main__":
    data = model()
    results = rounded(verify(data))
    (HERE / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    if "--board" in sys.argv:
        (HERE / "lands.json").write_text(
            json.dumps(rounded(land_check()), indent=2) + "\n"
        )
    print(results)
    from diagram import render

    render(data, HERE / "service.svg")
