"""Screen Rev C placement variants in the existing squircle assembly.

    validation/.venv/bin/python pcb/placements/fit.py BOARD [--json REPORT]

Accept a single closed polyline on Edge.Cuts. The board may move and rotate
the Rev C SMT electronics and test points. Keep the fixed datums and holes.
Coordinates in the report use millimetres, +Y toward USB. Clearances are
between the movable electronics and named obstacles, with CAD package
envelopes at nominal board thickness. This does not qualify the assembly
or check routing. The hypothetical Whale -01 slot is advisory only.
"""

import argparse
import json
import math
import os
import shutil
import sys
from collections import Counter
from functools import cache
from pathlib import Path

import shapely as sh
from shapely.affinity import scale, translate
from shapely.geometry.polygon import orient

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "cad"), str(ROOT)]
import single as cad

from validation import fab_geometry as geom

REFERENCE = ROOT / "pcb/page-turner.kicad_pcb"
FIXED = {"BT1", "BT2", "SW1", "SW2", "SW3", "U1", "J1"}


def pose(footprint):
    x, y, *angle = geom.vals(footprint, "at")
    return (x - 100, y - 100, (angle or [0])[0] % 360)


def pattern(footprint):
    """Footprint-relative pad geometry. KiCad stores pad angles in board axes."""
    theta = pose(footprint)[2]
    result = Counter()
    for p in geom.children(footprint, "pad"):
        x, y, *angle = geom.vals(p, "at")
        orientation = 0 if str(p[3]) == "circle" else ((angle or [0])[0] - theta) % 180
        result[
            tuple(p[1:4]),
            x,
            y,
            round(orientation, 5),
            tuple(geom.vals(p, "size")),
            str(geom.vals(p, "drill")),
        ] += 1
    return result


def profile(pcb):
    """Parse the actual Edge.Cuts in assembly coordinates, in any segment order."""
    lines = []
    for item in pcb:
        if not isinstance(item, list) or geom.one(item, "layer") != "Edge.Cuts":
            continue
        if str(item[0]) != "gr_line":
            raise ValueError("Expected straight segments on Edge.Cuts")
        lines.append(
            [
                (x - 100, y - 100)
                for x, y in (geom.vals(item, "start"), geom.vals(item, "end"))
            ]
        )
    ring = sh.line_merge(sh.MultiLineString(lines))
    if not sh.is_ring(ring):
        raise ValueError("Expected one simple closed polyline on Edge.Cuts")
    return orient(sh.Polygon(ring))


def section(cs):
    """Convert a Manifold cross section including openings and nested islands."""
    return sh.build_area(
        sh.MultiLineString([cad.np.vstack((xy, xy[0])) for xy in cs.to_polygons()])
    )


@cache
def reference():
    if not shutil.which("kicad-cli"):
        os.environ["PATH"] += (
            os.pathsep + "/Applications/KiCad/KiCad.app/Contents/MacOS"
        )
    pcb, fps, _ = geom.design(REFERENCE)
    parts = {n: obj for n, (obj, _) in cad.build("squircle").items()}
    return profile(pcb), fps, parts


@cache
def sleeve():
    # Install the populated PCB from underneath with the lid, collar and
    # slider absent. The sleeve ledge touches the board at TOP, so project
    # only the material strictly below it for the vertical insertion path.
    solid = reference()[2]["Sleeve"]
    trim = cad.box(64, 64, -24, cad.L.TOP - 0.0001)
    walls = section((solid ^ trim).project())
    below_board = cad.box(64, 64, -24, cad.L.BOTTOM)
    component_walls = section((solid ^ below_board).project())
    ledge = section(solid.slice(cad.L.TOP + 0.0001))
    holes = sh.union_all(
        [geom.stroke(*geom.capsule((x, y), w, h)) for x, y, w, h in cad.L.drills()]
    )
    return walls, ledge, holes, component_walls


def check_profile(board, original, parts, report):
    walls, ledge, holes, _ = sleeve()
    finished = board.difference(holes)
    seat = finished.intersection(ledge)
    # A circular router cannot cut to a sharp re-entrant corner. Close the
    # polygon by each tool radius and measure the remaining insertion gap.
    # These are sensitivity cases, independent of the selected fab or bit.
    fillet_gaps = {}
    for radius in (0.8, 1.0):
        routed = board.buffer(radius, quad_segs=64).buffer(-radius, quad_segs=64)
        fillet_gaps[str(radius)] = round(routed.distance(walls), 5)
    report["outline"] = {
        "changed": not board.equals(original),
        "segments": len(board.exterior.coords) - 1,
        "width_mm": round(board.bounds[2] - board.bounds[0], 4),
        "depth_mm": round(board.bounds[3] - board.bounds[1], 4),
        "perimeter_mm": round(board.length, 4),
        "gross_area_mm2": round(board.area, 4),
        "ledge_contact_mm2": round(seat.area, 4),
        "fillet_insertion_mm": fillet_gaps,
    }
    if not board.contains(holes):
        report["errors"].append("Board clips a fixed drill or slot")
    if not seat.area:
        report["errors"].append("No PCB contact with the sleeve ledge")
    gap = board.distance(walls)
    record(report, "insertion", gap, "PCB / sleeve below seating ledge")
    if gap < 0.00001:
        report["errors"].append("PCB touches or crosses the sleeve on insertion")
    elif gap < 0.14999:
        report["warnings"].append(
            f"PCB insertion gap {gap:.3f} mm is below the Rev C 0.15 mm"
        )
    for i, xy in enumerate(cad.supports):
        # The shim must be fully supported by PCB material and retain an
        # opposing ledge bearing surface, even at a trimmed corner.
        shim = sh.Point(xy)
        gap = shim.distance(finished.boundary) - 0.8
        record(report, "shim to edge", gap, f"Shim {i} / board")
        if not finished.contains(shim) or gap < 0:
            report["errors"].append(f"Board does not cover shim {i}")
        if not seat.intersects(shim.buffer(0.8)):
            report["errors"].append(f"No opposing seating ledge at shim {i}")
    for i, xy in enumerate(cad.L.SCREWS):
        # The 7.35 mm sleeve towers enclose the captive nuts.
        gap = sh.Point(xy).distance(board) - 7.35 / 2
        record(report, "M2 tower", gap, f"PCB / tower {i}")
        if gap < 0:
            report["errors"].append(f"Board interferes with M2 tower {i}")

    # The fixed pin/slot pattern was checked against Rev C. Extruding the
    # candidate exterior gives conservative distances to the lid and screws,
    # which lie outside all drills. The slider is fitted after board insertion.
    cs = cad.md.CrossSection([cad.np.asarray(board.exterior.coords[:-1])])
    solid = cad.shift(cs.extrude(cad.L.THICKNESS), z=cad.L.BOTTOM)
    for name in ("Base", "Collar", "M2 screw 0", "M2 screw 1", "M2 nut 0", "M2 nut 1"):
        gap = solid.min_gap(parts[name], 10)
        record(report, "lid and hardware", gap, f"PCB / {name}")
        if gap < 1e-6:
            report["errors"].append(f"PCB touches {name}")
    return solid


def check_lands(pcb, pads, board, report):
    # fab_geometry works in Gerber coordinates, +Y away from USB.
    _, _, holes, _ = sleeve()
    antenna = sh.box(-9, -40, 9, cad.L.RADIO[1])
    supports = sh.MultiPoint(cad.supports)
    # Related Whale -01 drawing only. The -03 stake pattern is unconfirmed.
    slots = sh.union_all(
        [sh.box(x - 1, y - 0.75, x + 1, y + 0.75) for x, y in [(-15.1, 5), (15.1, -5)]]
    )
    # Check fixed copper features as well. Filled planes must be regenerated
    # if real holes are added, even when nearby routes leave enough room.
    for track in geom.children(pcb, "segment"):
        ends = [
            (x - 100, y - 100)
            for x, y in (geom.vals(track, "start"), geom.vals(track, "end"))
        ]
        copper = geom.stroke(*ends, geom.one(track, "width"))
        record(
            report,
            "possible slot",
            copper.distance(slots),
            geom.one(track, "net") + " trace",
        )
    for pad in pads:
        name = pad.net + " via" if pad.ref == "VIA" else f"{pad.ref}.{pad.pin}"
        land = scale(translate(pad.metal, -100, 100), yfact=-1, origin=(0, 0))
        record(report, "possible slot", land.distance(slots), name)
        if pad.ref == "VIA":
            continue
        if not board.covers(land):
            report["errors"].append(f"{name} extends outside the board")
        else:
            gap = land.distance(board.boundary)
            if gap < 0.25 - 1e-5:
                report["errors"].append(
                    f"{name} is inside the 0.25 mm board edge clearance"
                )
            record(report, "land to edge", gap, name)
        if pad.ref in FIXED:
            continue
        if land.intersects(holes):
            report["errors"].append(f"{name} overlaps a drill or shield slot")
        if land.intersects(antenna):
            report["errors"].append(f"{name} in antenna exclusion")
        gap = land.distance(supports) - 0.8  # Ø1.6 fitted shims in cad/single.py
        if gap <= 0:
            report["errors"].append(f"{name} under a support shim")
        record(report, "shim to land", gap, name)
    if report["clearances_mm"]["possible slot"] < 0.25:
        report["warnings"].append(
            f"{report['nearest']['possible slot']} has less than 0.25 mm clearance to the hypothetical Whale -01 slot"
        )


def record(report, category, value, pair):
    value = round(value, 5)
    if value < report["clearances_mm"].get(category, math.inf):
        report["clearances_mm"][category] = value
        report["nearest"][category] = pair


def check_bodies(parts, electronics, board_solid, report):
    # Every movable package in single.build is a vertical extrusion with its
    # top on BOTTOM. Its projected silhouette sweeps continuously from below
    # during insertion. Fixed connectors retain the Rev C insertion paths.
    _, _, _, walls = sleeve()
    for ref in sorted(electronics):
        gap = section(parts[ref].project()).distance(walls)
        record(report, "parts insertion", gap, f"{ref} / sleeve")
        if gap < 1e-6:
            report["errors"].append(f"{ref} touches the sleeve during insertion")

    # In addition to nominal installation check the cell at both fore/aft
    # stops. Every moved component shares the same PCB face as the radio.
    fixtures = {
        "insulation": ["Cell insulation"],
        "cell": ["CR2032"],
        "contacts": ["BT1", "BT2"],
        "keys": ["Whale base 0", "Whale base 1", "Switch pins 0", "Switch pins 1"],
        "controls": ["USB", "USB tongue", "USB contacts", "Switch body"],
        "radio": ["Radio"],
        "shell": ["Sleeve", "Base", "Collar", "Shim 0", "Shim 1", "Shim 2", "Shim 3"],
    }
    for dy in (-0.10, 0.10):
        key = f"CR2032 Y{dy:+g}"
        fixtures["cell"].append(key)
        parts[key] = cad.shift(parts["CR2032"], y=dy)
    # Use the same 55 slider poses as cad/single.py. Keep the solid for
    # each pose so the opening in the moving fork is respected.
    for x in cad.np.linspace(-cad.a.slider_travel, cad.a.slider_travel, 55):
        key = f"slider {x:+.2f}"
        fixtures["controls"].append(key)
        parts[key] = cad.shift(parts["Slider"], x=cad.shaft + x - cad.a.home)

        gap = board_solid.min_gap(parts[key], 2)
        record(report, "board to slider", gap, key)
        if gap < 1e-6:
            report["errors"].append(f"PCB touches {key}")

    fixtures["electronics"] = sorted(electronics)
    for category, names in fixtures.items():
        for ref in sorted(electronics):
            for name in names:
                if category == "electronics" and ref >= name:
                    continue
                a, b = parts[ref], parts[name]
                # Manifold returns the search radius for larger distances.
                limit = report["clearances_mm"].get(category, 10.0)
                gap = a.min_gap(b, max(limit + 0.00001, 0.001))
                record(report, category, gap, f"{ref} / {name}")
                if gap < 1e-6 and (a ^ b).volume() > 0.0001:
                    report["errors"].append(f"{ref} intersects {name}")

    for category in ("insulation", "cell", "shell", "keys", "controls", "electronics"):
        if report["clearances_mm"][category] < 0.10:
            report["warnings"].append(
                "Below 0.10 mm modeled gap for " + report["nearest"][category]
            )


def check_access(parts, fps, report):
    # Match validation/mechanical.py tool_clearance. The lid, battery,
    # insulation and shims are off. The collar and slider go on after soldering.
    removed = (
        "Board",
        "Base",
        "Foot ",
        "M2 screw ",
        "Cell insulation",
        "Shim ",
        "Pressure pad",
        "CR2032",
    )

    def gauge(diameter, x, y, ignore=()):
        tool = cad.cyl(diameter, -20, cad.L.BOTTOM - 0.01, x, y)
        return min(
            (tool.min_gap(obj, 2), n)
            for n, obj in parts.items()
            if not n.startswith(removed + ignore)
        )

    for ref in sorted(fps):
        if ref.startswith("TP"):
            x, y, _ = pose(fps[ref])
            gap, obstacle = gauge(0.65, x, y)
            record(report, "probe", gap, f"{ref} / {obstacle}")
            if gap < 1e-6:
                report["errors"].append(f"{ref} probe blocked by {obstacle}")
    for x, y, w, _ in cad.L.drills():
        if w != 1.3:
            continue
        gap, obstacle = max(
            gauge(
                0.8,
                x + 0.77 * math.cos(t),
                y + 0.77 * math.sin(t),
                ("Collar", "Slider"),
            )
            for t in cad.np.arange(8) * math.pi / 4
        )
        record(report, "iron", gap, f"({x:g},{y:g}) / {obstacle}")
        if gap < 1e-6:
            report["errors"].append(f"No clear iron tip path at ({x:g},{y:g})")


def screen(board_path):
    """Return JSON-serializable results. Never edit the candidate or reference."""
    report = {
        "ok": False,
        "errors": [],
        "warnings": [],
        "moved": [],
        "clearances_mm": {},
        "nearest": {},
    }
    old_outline, original, solids = reference()
    try:
        pcb, fps, pads = geom.design(Path(board_path))
        outline = profile(pcb)
    except (ValueError, geom.Defect) as err:
        report["errors"].append(str(err))
        return report
    if geom.one(geom.vals(pcb, "general"), "thickness") != cad.L.THICKNESS:
        report["errors"].append("Not the Rev C board thickness")
    if set(fps) != set(original):
        report["errors"].append(
            "Unexpected reference set differences: "
            + ", ".join(sorted(set(fps) ^ set(original)))
        )
    for ref in sorted(set(fps) & set(original)):
        fp = fps[ref]
        if fp[1] != original[ref][1] or geom.one(fp, "layer") != "F.Cu":
            report["errors"].append(f"Unsupported package or side for {ref}")
        if pattern(fp) != pattern(original[ref]):
            report["errors"].append(f"Changed pad or drill pattern for {ref}")
        if pose(fp) != pose(original[ref]):
            report["moved"].append(ref)
            if ref in FIXED:
                report["errors"].append(f"Fixed interface moved: {ref}")
    if report["errors"]:
        return report

    parts = solids.copy()
    electronics = {ref for ref in fps if ref not in FIXED and not ref.startswith("TP")}
    for ref in electronics.intersection(report["moved"]):
        ox, oy, initial = pose(original[ref])
        x, y, theta = pose(fps[ref])
        # KiCad's positive angle is counterclockwise with Y up, opposite
        # the assembly coordinate system because +Y here points down-page.
        local = cad.shift(parts[ref], -ox, -oy)
        parts[ref] = cad.shift(local.rotate([0, 0, initial - theta]), x, y)
    board_solid = check_profile(outline, old_outline, parts, report)
    check_lands(pcb, pads, outline, report)
    check_access(parts, fps, report)
    check_bodies(parts, electronics, board_solid, report)
    report["ok"] = not report["errors"]
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("board", type=Path)
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    result = screen(args.board)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(result, indent=2) + "\n")
    print("CLEAR" if result["ok"] else "BLOCKED", "· placement screen only")
    if "outline" in result:
        outline = result["outline"]
        print(
            f"{outline['segments']} segments, {outline['perimeter_mm']:.3f} mm perimeter, "
            f"{outline['gross_area_mm2']:.3f} mm² gross area"
        )
        for radius, gap in outline["fillet_insertion_mm"].items():
            print(
                f"R{radius} inside fillet, {gap:.4f} mm insertion gap (sensitivity only)"
            )
    for kind in ("errors", "warnings"):
        for message in result[kind]:
            print(kind, message)
    for kind, gap in result["clearances_mm"].items():
        print(f"{kind:<16} {gap:7.4f} mm  {result['nearest'][kind]}")
    sys.exit(0 if result["ok"] else 1)
