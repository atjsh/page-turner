"""Full-base release and centered cell gauges with and without a PET lift strip."""

import json
import sys
from itertools import product

import enclosure as e
import numpy as np
from closures import OPTIONS, profile, split, tab_motion, tabs
from enclosure import FACE, FLOOR, box, lift, shift, t, trial


def gauge(parts, height, diameter, pull):
    # The foam recovers 2/3 of a thickness reduction. The negative spring
    # follows the remaining 1/3. Keep the film anchored in the original plane.
    delta = 3.2 - height
    top = FACE - delta / 3 - (0.05 if pull else 0.0)
    z = top - height
    disk = trial.circle(diameter, z, top)
    bt2 = shift(
        shift(parts["BT2"], z=-e.BOTTOM).scale(
            [1, 1, (e.BOTTOM - top) / (e.BOTTOM - FACE)]
        ),
        z=e.BOTTOM,
    )
    pad = trial.circle(15, FLOOR, z)
    items = {**parts, "BT2": bt2, "CR2032": disk}
    if pull:
        # Keep the first bend and bond fixed. The upright leg changes length
        # by 0.2 mm over the gauges. No simulation of changing bend radius.
        x = 10.15
        r = lift.BEND
        h = lift.THICK
        y = lift.TRACK
        strip = box(15.15, 4, FACE - h, FACE, 2.575, y) + lift.elbow(
            x, FACE - h - r, False
        )
        strip += box(h, 4, z + r, FACE - h - r, x + r + h / 2, y)
        strip += lift.elbow(x, z + r, True)
        tip = box(8, 4, -h, 0, -4, y)
        ends = [shift(tip.rotate([0, -angle, 0]), x, 0, z) for angle in range(0, 91, 5)]
        items["Lift strip"] = strip + ends[0]
        assert len(items["Lift strip"].decompose()) == 1
        pad -= box(9, 4.8, z - 0.10, z + 0.10, 6.15, y)
    else:
        ends = []
    items["Pressure pad"] = pad
    return items, ends


def sweep(items, ends, *, tilt):
    issues = trial.hits(items)
    assert not issues, issues
    fixed, moving = split(items, True)
    disk = fixed["CR2032"]
    metal_gap = disk.min_gap(fixed["BT1"], 1)
    data = {
        "clip_gap_before_flex_mm": metal_gap,
        "foil_to_cell_gap_mm": disk.min_gap(fixed["Cell insulation"], 1),
        "unfold_steps": len(ends),
    }
    if tilt:
        data["tilt"] = tab_motion(moving, fixed)
        return data
    # Swept volume of a cylinder under pure axial withdrawal is one cylinder.
    # Check the rigid guides and metal along the complete extraction path.
    lifted = t.united(list(moving.values()))
    target = t.united(list(fixed.values()))
    for z in np.linspace(0, 16, 81):
        trial.no_intersection(shift(lifted, z=-z), target)
    data["base_poses"] = 81
    assert shift(lifted, z=-16).bounding_box()[5] < target.bounding_box()[2]
    fixed.pop("CR2032")
    strip = fixed.pop("Lift strip", None)
    interior = t.united(list(fixed.values()))
    if strip is not None:
        for end in ends:
            trial.no_intersection(end, interior + disk)
        data["strap_contact_gap"] = strip.min_gap(fixed["BT1"] + fixed["BT2"], 5)
        data["strap_guide_gap"] = strip.min_gap(moving["Base"], 1)
        # The strip has to flex. Check only the free tail while upright.
        interior += ends[-1]
    z0, z1 = disk.bounding_box()[2::3]
    axial = trial.circle(disk.bounding_box()[3] * 2, z0 - 16, z1)
    trial.no_intersection(axial, interior)
    data["axial_clear_mm"] = 16
    return data


def run(name, tilt=False):
    parts = {k: v[0] for k, v in e.build(e.interface.board(name), captive=True).items()}
    if tilt:
        v = next(x for x in OPTIONS if x.mode == "tabs")
        parts = {
            k: item for k, item in parts.items() if not k.startswith(("M2", "Retainer"))
        }
        parts.update(e.structure(v.axes, v.diameter, True))
        parts["Board"] = e.blank(profile(v))
        tabs(parts)
    rows = []
    for h, d, pull in product((3.2, 2.9), (20, 19.7), (False, True)):
        fit, ends = gauge(parts, h, d, pull)
        summary = sweep(fit, ends, tilt=tilt)
        record = {"height": h, "diameter": d, "strip": pull, **summary}
        rows.append(record)
        print(name, h, d, pull, summary, flush=True)
    result = {"gauges": rows}
    for label, offset in (("plain", 0), ("groove", 0.05)):
        st = trial.stack("CR2032", e.BODY, parts["Base"], under=offset)
        assert st["rejects"] == 0
        result[label] = st
    if not tilt:
        fixed, _ = split(parts, True)
        disk = fixed.pop("CR2032")
        shell = t.united(list(fixed.values()))
        result["grip"] = [trial.access(disk, shell, w) for w in (4, 6, 9, 12)]
    return result


if __name__ == "__main__":
    for key in sys.argv[1:] or (*e.interface.CASES, "tabs"):
        result = run("H4", True) if key == "tabs" else run(key)
        (e.HERE / (key + "-access.json")).write_text(
            json.dumps(trial.rounded(result), indent=2) + "\n"
        )
