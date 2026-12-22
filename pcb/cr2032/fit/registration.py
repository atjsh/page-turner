"""Compare assembly coordinates against the actual board outline and exported drills."""

import hashlib
import json
import re
import subprocess
import sys
from unittest.mock import patch

import enclosure as e
import numpy as np
from motion import ANGLES, visibility


def exported_holes(path):
    e.trial.source()
    folder = e.WORK / path.parent.name
    folder.mkdir(exist_ok=True, parents=True)
    subprocess.run(
        [
            "kicad-cli",
            "pcb",
            "export",
            "drill",
            "--excellon-separate-th",
            "--excellon-oval-format",
            "route",
            "-o",
            folder,
            path,
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )
    holes = []
    vias = []
    for ext in ("PTH", "NPTH"):
        lines = (folder / (path.stem + "-" + ext + ".drl")).read_text().splitlines()
        assert "METRIC" in lines
        sizes = {}
        start = None
        for line in lines:
            if match := re.fullmatch(r"(T\d+)C([\d.]+)", line):
                sizes[match[1]] = float(match[2])
            elif line in sizes:
                d = sizes[line]
            elif match := re.fullmatch(r"(G0[01])?X([-\d.]+)Y([-\d.]+)", line):
                x, y = float(match[2]) - 100, -float(match[3]) - 100
                if match[1] == "G00":
                    assert start is None
                    start = (x, y)
                    continue
                if match[1] == "G01":
                    x0, y0 = start
                    assert abs(x - x0) < 1e-5
                    h, y = d + abs(y - y0), (y + y0) / 2
                    start = None
                else:
                    h = d
                target = vias if d < 0.50 else holes
                target.append(tuple(round(n, 4) for n in (x, y, d, h)))
        assert start is None
    expected = [tuple(round(n, 4) for n in row) for row in e.drills()]
    assert sorted(holes) == sorted(expected), (holes, expected)
    return vias


def assembly(path):
    assert (
        path.read_bytes()
        == (e.interface.HERE / (path.parent.name + ".kicad_pcb")).read_bytes()
    )
    vias = exported_holes(path)
    pos = e.read_board(path)
    parts = e.build(path, captive=True)
    collisions = e.s.collisions(parts)
    assert not collisions, (path, collisions)
    pcb = parts["Board"][0]
    shell = parts["Sleeve"][0]
    walls = e.shift(
        (shell ^ e.s.slab(-10, e.TOP - 0.0001)).project().extrude(10), z=-10
    )
    clearance = pcb.min_gap(walls, 1)
    assert clearance > 0.14
    for k in ("Sleeve", "Base", "Collar", "Board"):
        assert len(parts[k][0].decompose()) == 1, k
    for i, (x, y) in enumerate(e.SUPPORTS):
        assert (e.cyl(1.6, -3, -2, x, y) - pcb).volume() < 1e-6
    supports = min(
        np.hypot(x - vx, y - vy) - 0.8 - d / 2
        for vx, vy, d, h in vias
        for x, y in e.SUPPORTS
    )
    holes = e.md.CrossSection()
    for x, y, w, h in vias:
        holes += e.md.CrossSection.circle(w / 2, quality=48).translate([x, y])
    coverage = []
    for x, y in e.SUPPORTS:
        pad = e.md.CrossSection.circle(0.8, quality=96).translate([x, y])
        coverage.append(100 * (pad - holes).area() / pad.area())
    towers = min(
        e.cyl(e.interface.TOWER, -6, -1, x, y).min_gap(pcb, 1) for x, y in e.SCREWS
    )
    for k, (x, y, rot) in pos.items():
        if k.startswith(("BT", "TP", "SW", "J")):
            continue
        obj = parts["Radio" if k == "U1" else k][0]
        x0, y0, _, x1, y1, _ = obj.bounding_box()
        assert abs((x1 + x0) / 2 - x) < 1e-4 and abs((y1 + y0) / 2 - y) < 1e-4
    fixed = e.t.united(
        [
            obj
            for k, (obj, _) in parts.items()
            if k not in ("CR2032", "Base", "Pressure pad", "Slider", "Switch body")
            and not k.startswith(("Shim", "Foot", "M2 screw", "Retainer"))
        ]
    )
    plug = e.t.plug(0.5)
    slider = parts["Slider"][0]
    track = fixed + plug
    slider_gap = min(
        e.shift(slider, x=e.s.shaft + x - e.a.home).min_gap(track, 1)
        for x in np.linspace(-e.a.slider_travel, e.a.slider_travel, 55)
    )
    assert slider_gap > 0.01, slider_gap
    cell = parts["CR2032"][0]
    usb = parts["USB"][0]
    radio = e.box(18, 20, -25, 0, 0, e.RADIO[1] - 10)
    clip = parts["BT1"][0]
    return {
        "board_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "outline_segments": len(e.interface.outline()),
        "component_holes": len(list(e.drills())),
        "vias": len(vias),
        "bearing_area_pct": coverage,
        "nearest_via_to_support_mm": supports,
        "reference_count": len(pos),
        "solid_count": len(parts),
        "pairs": len(parts) * (len(parts) - 1) // 2,
        "interferences": collisions,
        "profile_mm2": e.outline().area(),
        "after_component_holes_mm2": pcb.volume() / e.THICKNESS,
        "insertion_mm": clearance,
        "tower_mm": towers,
        "slider_fixed_mm": slider_gap,
        "cell_usb_mm": cell.min_gap(usb, 1),
        "cell_to_antenna_zone_mm": cell.min_gap(radio, 2),
        "clip_to_antenna_zone_mm": clip.min_gap(radio, 5),
    }


def keys():
    e.WORK.mkdir(exist_ok=True, parents=True)
    model = e.exterior(e.BODY)
    shell = e.structure(captive=True)
    model["Body"] = (
        e.t.united([shell[k] for k in ("Sleeve", "Collar", "Base")]),
        "ivory",
    )
    e.t.controls.cache_clear()
    with (
        patch.object(e.s, "blank", return_value=e.blank()),
        patch.object(e.t, "WORK", e.WORK),
    ):
        result = e.t.screen(e.BODY, model)
    e.t.controls.cache_clear()
    result["extra_views_mm2"] = max(visibility(model, ANGLES)) / 400
    assert result["extra_views_mm2"] == 0 and result["status"] == "clear"
    return result


if __name__ == "__main__":
    names = sys.argv[1:] or (*e.interface.CASES, "keys")
    for name in names:
        result = keys() if name == "keys" else assembly(e.interface.board(name))
        result = e.trial.rounded(result)
        print(name, result, flush=True)
        (e.HERE / (name + ".json")).write_text(json.dumps(result, indent=2) + "\n")
