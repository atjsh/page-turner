"""Optional lift strip bonded to the fixed film. Nominal geometry only."""

import json

from service import (
    CASES,
    CELLS,
    FACE,
    HERE,
    box,
    circle,
    hits,
    no_intersection,
    rounded,
    s,
    shape,
    shift,
    stack,
    t,
)

THICK = 0.05
WIDTH = 4
TRACK = 1.20
TAIL = 8
BEND = 0.30


def elbow(x, z, lower):
    ring = circle(2 * (BEND + THICK), -WIDTH / 2, WIDTH / 2) - circle(
        2 * BEND, -WIDTH, WIDTH
    )
    ring = ring.rotate([90, 0, 0])
    quarter = ring ^ box(1, WIDTH, -1 if lower else 0, 0 if lower else 1, 0.5)
    return shift(quarter, x, TRACK, z)


def model(name, *, render=False):
    idx, d, h, _ = CELLS[name]
    c = CASES[idx]
    f, b, v, disk = shape(name)
    # No extra adhesive thickness in this welded-area hypothesis.
    anchor = box(4, WIDTH, FACE, FACE + 0.10, -3, TRACK)
    film = f["Insulation"]
    assert (anchor - film).volume() < 1e-7
    # Under-cell strap runs from x = -5 to the two folded corners.
    x = d / 2 + 0.15
    z = FACE - THICK - h
    strap = box(x + 5, WIDTH, FACE - THICK, FACE, (x - 5) / 2, TRACK)
    strap += elbow(x, FACE - THICK - BEND, False)
    strap += box(
        THICK, WIDTH, z + BEND, FACE - THICK - BEND, x + BEND + THICK / 2, TRACK
    )
    strap += elbow(x, z + BEND, True)
    tip = box(TAIL, WIDTH, -THICK, 0, -TAIL / 2, TRACK)

    def unfold(angle):
        return shift(tip.rotate([0, -angle, 0]), x, 0, z)

    strip = strap + unfold(0)
    assert len(strip.decompose()) == 1
    # Extend the spring envelope by the film thickness at the cell face.
    top = s.L.BOTTOM
    factor = (top - FACE + THICK) / (top - FACE)
    f["BT2"] = shift(shift(f["BT2"], z=-top).scale([1, 1, factor]), z=top)
    disk = shift(disk, z=-THICK)
    b["Pad"] = b["Pad"] ^ box(20, 20, -20, z)
    b["Pad"] -= box(TAIL + 1, WIDTH + 0.8, z - 0.1, z + 0.1, x - TAIL / 2, TRACK)
    assert len(b["Pad"].decompose()) == 1
    issues = hits({**f, **b, **v, "cell": disk, "strip": strip})
    assert not issues, (name, issues)
    if render:
        return f, disk, strap, [unfold(a) for a in (0, 55, 90)]
    # Straight base withdrawal and a rigid free-end sweep in the open sleeve.
    moving = t.united(list(b.values()))
    fixed = t.united(list(f.values())) + disk
    for i in range(81):
        no_intersection(shift(moving, z=-i * 0.2), fixed + strip)
    for angle in range(0, 91, 5):
        no_intersection(unfold(angle), fixed)
    contacts = f["BT1"] + f["BT2"]
    return {
        "under_cell_mm": THICK,
        "width_mm": WIDTH,
        "tail_mm": TAIL,
        "weld_area_mm2": anchor.volume() / 0.10,
        "contact_clearance_mm": strip.min_gap(contacts, 10),
        "plastic_guide_clearance_mm": strip.min_gap(b["Base"], 5),
        "end_past_collar_mm": f["Collar"].bounding_box()[2]
        - unfold(90).bounding_box()[2],
        "unrelieved_pad": stack(name, c, b["Base"], under=THICK, tail=THICK),
        "grooved_pad": stack(name, c, b["Base"], under=THICK),
    }


def main():
    result = {k: model(k) for k in ("CR2032", "CR2450")}
    assert result["CR2032"]["unrelieved_pad"]["rejects"] > 0
    assert all(item["grooved_pad"]["rejects"] == 0 for item in result.values())
    (HERE / "lift.json").write_text(json.dumps(rounded(result), indent=2) + "\n")


if __name__ == "__main__":
    main()
