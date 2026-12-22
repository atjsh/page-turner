"""Single-cell variants using the existing plate, skirt and motion checks."""

import json
import sys
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/single-cell/fit"
SHAPE = ROOT / "pcb/architecture/shape"
sys.path.insert(0, str(SHAPE))
import study as t
from angles import ANGLES, extended
from visibility import visibility

t.WORK = WORK
s, a, box, cyl, shift = t.s, t.a, t.box, t.cyl, t.shift
# 44 mm width. Keep all switch, screw and foot XY datums. Only displace the ends.
CASES = [
    t.Case("rev-c", "Reference", 44, 36.5, 20.8, 0),
    t.Case("standard", "CR2032", 44, 37.5, 20.8, 0),
    t.Case("thick", "CR2050B2", 44, 37.5, 22.8, 0),
    t.Case("large", "CR2450", 44, 42.5, 22.8, 0),
    t.Case("deep", "CR2477", 44, 42.5, 25.8, 0),
]


def blank(c, *, wide_cut=False):
    # Extend both ends away from the switch line. Copy the exact nut notches
    # from the mechanical reference, extending their mouths by the same amount.
    def rect(w, h, r, y=0):
        return (
            t.md.CrossSection.square([w - 2 * r, h - 2 * r], True)
            .offset(r, quality=32)
            .translate([0, y])
        )

    profile = rect(37.6, 29.8 + 2 * c.dy, 3.15) + rect(10.8, 3.1, 0.42, 14.47 + c.dy)
    for x, y in s.L.SCREWS:
        profile -= t.md.CrossSection.circle(4.05, quality=64).translate([x, y])
        sign = 1 if y > 0 else -1
        # Recover laminate beyond the screw arc for the large cell clip.
        extra = 1.15 if y > 0 and c.dy == 3 and not wide_cut else 0
        profile -= t.md.CrossSection.square(
            [8.1 - extra, 8 + 2 * c.dy], True
        ).translate([x - extra / 2, y + sign * (4 + c.dy)])
        profile -= t.md.CrossSection.square([8, 6 + 2 * c.dy], True).translate(
            [x - sign * 5, y + sign * (4 + c.dy)]
        )
    solid = shift(profile.extrude(s.L.THICKNESS), z=s.L.BOTTOM)
    for x, y, w, h in s.L.drills():
        solid -= box(w, h, -5, 0, x, y + (c.dy if y > 9 else 0), r=w / 2 - 0.0001)
    if not c.dy:
        assert (s.blank() - solid).volume() < 1e-6 and (
            solid - s.blank()
        ).volume() < 1e-6
    return solid


def exterior(c):
    parts = t.model(c)
    return parts if c.body == "rev-c" else extended(parts)


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    rows = []
    for c in CASES:
        model = exterior(c)
        t.meshes(c, model)
        pcb = blank(c)
        t.controls.cache_clear()
        with patch.object(s, "blank", return_value=pcb):
            record = t.screen(c, model)
        t.controls.cache_clear()
        body = model["Body"][0]
        clip = box(100, 100, s.guide + 0.0001, s.L.TOP - 0.0001)
        walls = shift((body ^ clip).project().extrude(5), z=-5)
        record["insertion_mm"] = round(pcb.min_gap(walls, 3), 6)
        record["tower_mm"] = round(
            min(pcb.min_gap(cyl(7.35, -5, 0, x, y), 3) for x, y in s.L.SCREWS), 6
        )
        record["supported_posts"] = sum(
            (cyl(1.6, -3, -2, x, y) - pcb).volume() < 1e-6 for x, y in s.supports
        )
        record["extra_view_switch_mm2"] = max(visibility(model, ANGLES)) / 400
        record["blank_area_mm2"] = round(pcb.volume() / s.L.THICKNESS, 3)
        assert (body ^ pcb).volume() < 1e-5
        print(c.id, record, flush=True)
        rows.append(record)
    (HERE / "motion.json").write_text(json.dumps(rows, indent=2) + "\n")
    assert all(
        r["fixed_mm"] > 0
        and r["insertion_mm"] > 0
        and r["tower_mm"] > 0
        and r["supported_posts"] == 4
        for r in rows
    )
    assert all(
        r["extra_view_switch_mm2"] == 0 and r["status"] == "clear" for r in rows[1:]
    )


if __name__ == "__main__":
    main()
