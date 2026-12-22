"""Lateral play of a rigid dummy cell inside the full plate's actual stops."""

import json

import numpy as np
from service import ANTENNA_EDGE, CASES, CELLS, CLIP_ANGLE, FACE, HERE, rounded, shape

DIRECTIONS = np.deg2rad(np.arange(0, 360, 5))
RAYS = np.column_stack((np.cos(DIRECTIONS), np.sin(DIRECTIONS)))


def limits(plate, z, r):
    loops = plate.slice(z).to_polygons()
    start = np.concatenate(loops)
    delta = np.concatenate([np.roll(loop, -1, axis=0) - loop for loop in loops])
    length2 = (delta**2).sum(1)
    assert np.all(length2 > 0)

    def clear(distances):
        offsets = RAYS[:, None, :] * distances[:, None, None] - start
        frac = np.clip((offsets * delta).sum(2) / length2, 0, 1)
        error = offsets - frac[:, :, None] * delta
        return (error**2).sum(2).min(1) > r * r

    lower = np.zeros(len(RAYS))
    upper = np.full(len(RAYS), 2.0)
    assert clear(lower).all() and not clear(upper).any()
    for _ in range(18):
        mid = (upper + lower) * 0.5
        safe = clear(mid)
        lower = np.where(safe, mid, lower)
        upper = np.where(safe, upper, mid)
    return upper[:, None] * RAYS


def study(name):
    fixed, b, _, _ = shape(name)
    idx, diameter, h, span = CELLS[name]
    angle = np.deg2rad(CLIP_ANGLE[diameter])
    normal = -np.array([np.cos(angle), np.sin(angle)])
    # Evaluate the two dummy thickness extremes at nominal film registration.
    radio_edge = ANTENNA_EDGE - CASES[idx].dy
    shield = fixed["USB"].bounding_box()[1]
    result = []
    for thinning in (0, span):
        for shrink in (0, 0.30):
            r = (diameter - shrink) / 2
            xy = limits(b["Base"], FACE - h + thinning + 0.10, r)
            # Projected rim at the original spring centerline, in radial coordinates.
            axial = xy @ normal
            across = xy @ np.array([-normal[1], normal[0]])
            demand = diameter / 2 - axial - np.sqrt(r * r - across**2)
            result.append(
                {
                    "diameter_mm": 2 * r,
                    "thickness_mm": h - thinning,
                    "rays": len(xy),
                    "max_travel_mm": np.linalg.norm(xy, axis=1).max(),
                    "spring_follow_mm": demand.max(),
                    "spring_pushback_mm": max(0, -demand.min()),
                    "antenna_y_gap_mm": xy[:, 1].min() - r - radio_edge,
                    "shield_y_gap_mm": shield - xy[:, 1].max() - r,
                }
            )
    return result


def main():
    rows = {k: study(k) for k in CELLS if not k.endswith("R")}
    for k, result in rows.items():
        print(k, rounded(result[-1]), flush=True)
    (HERE / "radial.json").write_text(json.dumps(rounded(rows), indent=2) + "\n")


if __name__ == "__main__":
    main()
