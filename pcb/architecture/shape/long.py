"""Independent long-stack appendix. Keep the original shape tables unchanged."""

import argparse
import json
import os
import subprocess
import sys
from unittest.mock import patch

import study as t
from angles import ANGLES, extended
from visibility import visibility

CASES = [
    t.Case("stacked-shield", "Stacked", 44.0, 36.5, 26.6, 0),
    t.Case("long-stack", "Long stack", 44.0, 38.5, 26.6, 0),
]
REPORT = t.HERE / "long.json"


def prepare():
    t.WORK.mkdir(parents=True, exist_ok=True)
    models = []
    for c in CASES:
        pieces = extended(t.model(c))
        models.append(pieces)
        t.meshes(c, pieces)
    return models


def check(models):
    rows = []
    for c, parts in zip(CASES, models, strict=True):
        slab, ring = board(c)
        # Use the trial blank for both controls and motion, leaving Rev C alone.
        t.controls.cache_clear()
        with patch.object(t.s, "blank", return_value=slab):
            row = t.screen(c, parts)
        t.controls.cache_clear()
        row["profile_xy_mm"] = ring.round(5).tolist()
        row["blank_body_intersection_mm3"] = round(
            (slab ^ parts["Body"][0]).volume(), 7
        )
        assert row["blank_body_intersection_mm3"] == 0
        counts = visibility(parts, ANGLES)
        # Remove the lower collar and lid for upward insertion. Take the
        # projection strictly between the sleeve split and seating ledge.
        clip = t.box(100, 100, t.s.guide + 0.0001, t.s.L.TOP - 0.0001)
        walls = (parts["Body"][0] ^ clip).project().extrude(5)
        row["bare_insertion_mm"] = round(slab.min_gap(t.shift(walls, z=-5), 2), 6)
        row["tower_mm"] = round(
            min(slab.min_gap(t.cyl(7.35, -5, 0, x, y), 2) for x, y in t.s.L.SCREWS), 6
        )
        for x, y in t.s.supports:
            assert (t.cyl(1.6, -3, -2, x, y) - slab).volume() < 1e-6
        row["covered_shims"] = len(t.s.supports)
        assert min(row["tower_mm"], row["bare_insertion_mm"]) > 0
        row["shield"] = "extended"
        row["front_and_rear_shoulder_mm"] = round(1.9 + c.dy, 3)
        row["extra_corner_sweep"] = [
            {
                "direction": list(direction),
                "switch_pixels_rest_left_right": counts[3 * i : 3 * i + 3],
            }
            for i, (direction, _) in enumerate(ANGLES)
        ]
        if max(counts):
            row["status"] = "review"
        print(c.id, row["status"], row["fixed_mm"], max(counts), flush=True)
        rows.append(row)
    REPORT.write_text(json.dumps(rows, indent=2, allow_nan=False) + "\n")
    assert all(r["status"] == "clear" and r["fixed_mm"] > 0.09 for r in rows)


def render():
    exe = os.environ.get(
        "BLENDER",
        "/Applications/Blender.app/Contents/MacOS/Blender"
        if sys.platform == "darwin"
        else "blender",
    )
    subprocess.run(
        [
            exe,
            "-b",
            "--factory-startup",
            "--python-exit-code",
            "1",
            "-P",
            str(t.HERE / "render.py"),
            "--",
            *[c.id for c in CASES],
        ],
        check=True,
    )


def board(case):
    # Keep both screw notch coordinates. Shift the outer corners with the
    # straight edges, including the USB tab and control mounting holes.
    layout = json.loads((t.ROOT / "pcb/placements/layouts.json").read_text())
    poly = layout["profiles"][layout["cases"]["Tapered"]["profile"]]
    ring = t.np.array(poly, float) - 100
    ends = t.np.abs(ring[:, 1]) >= 12.25
    ring[ends, 1] += case.dy * t.np.sign(ring[ends, 1])
    slab = t.shift(t.md.CrossSection([ring]).extrude(t.s.L.THICKNESS), z=t.s.L.BOTTOM)
    for x, y, w, h in t.s.L.drills():
        slab -= t.box(w, h, -5, 0, x, y + (case.dy if y > 9 else 0), r=w / 2 - 0.0001)
    assert slab.status() == t.md.Error.NoError and not slab.is_empty()
    return slab, ring


def compose():
    import plates as p

    report = json.loads(REPORT.read_text())
    path = t.WORK / "long.pdf"
    p.pdf = p.canvas.Canvas(str(path), invariant=1, pageCompression=1)
    p.page(
        "Two more millimetres of depth",
        "Stepped shields and original pads on both bodies. Width 44 mm, height 26.6 mm with feet. Key travel 3.05 mm.",
        1346,
        "long",
    )
    p.header()
    for pose, state in enumerate(("At rest", "Left down", "Right down")):
        for i, (c, row) in enumerate(zip(CASES, report, strict=True)):
            cy = 234 + (2 * pose + i) * 184
            color = p.TEAL if i else p.MUTED
            assert row["case"] == c.id
            p.label(30, cy - 31, state, 10.6, True, color)
            p.label(30, cy - 9, c.title, 13, True)
            p.label(30, cy + 11, f"{c.d} mm deep", 10.4, False, p.MUTED)
            p.label(
                30, cy + 28, f"{row['over_slider_mm']} with slider", 9.4, False, p.MUTED
            )
            for view, x in enumerate(p.XS):
                p.show(c.id, pose, view, x, cy - c.dh * 0.7)
            p.rule(cy + 91, width=1.1 if i else 0.4)
    p.label(
        30,
        1275,
        "The skirts and base extend 1 mm at each end. The port and slider move forward together. The switch pitch remains 19.9 mm.",
        11.3,
        False,
        p.INK,
    )
    p.label(30, 1300, "Minimum clearance to fixed parts", 10.6, True, p.MUTED)
    p.label(
        258,
        1300,
        "     /     ".join(
            f"{c.title}  {r['fixed_mm']:.4f} mm"
            for c, r in zip(CASES, report, strict=True)
        ),
        11.5,
        True,
        p.TEAL,
    )
    p.label(
        30,
        1324,
        "Nominal geometry with 434 motion samples per body. The blank has no components or tray. Verify the complete assembly separately.",
        10.5,
        False,
        p.MUTED,
    )
    p.pdf.showPage()
    p.pdf.save()
    subprocess.run(
        [
            "pdftoppm",
            "-scale-to-x",
            "1680",
            "-scale-to-y",
            "-1",
            "-singlefile",
            "-png",
            str(path),
            str(t.HERE / "long"),
        ],
        check=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check-only", action="store_true")
    mode.add_argument("--compose-only", action="store_true")
    args = parser.parse_args()
    if not args.compose_only:
        check(prepare())
        if not args.check_only:
            render()
    if not args.check_only:
        compose()
