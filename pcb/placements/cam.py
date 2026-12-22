"""Independent local CAM checks for Page Turner placement trials.

    validation/.venv/bin/python -B pcb/placements/cam.py path/to/page-turner.kicad_pcb

Only temporary project copies are refilled and plotted. The board perimeter is
compared to its own plot so that outline trials do not depend on Rev C's shell.
U1, the two keys, the connector and the centered cell retain the Rev C datums.
This checks artwork and placement rules. Electrical behavior at transitions,
RF performance and mechanical fit require separate checks.
"""

import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Lock

import shapely as sh

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "validation"), str(ROOT / "pcb")]
import fab_cam as fab
import fab_geometry as geo
import fab_usb
import layout
from fab_geometry import children, one, pos, require, stroke, vals

# fab.reduced_lga selects the ISP1807 drawing generation using stack length.
# All new trials use the Rev C footprint with pad 36 on either copper stack.
REV_C_PATTERN = ("F.Cu", "In1.Cu", "In2.Cu", "B.Cu")
# geo.parse captures process-wide warnings under Python 3.12. Concurrent
# exports are fine but Gerber, drill and IPC warning contexts cannot overlap.
PARSE_LOCK = Lock()


def export(path, scratch, report):
    board = scratch / "page-turner.kicad_pcb"
    for ext in (".kicad_pcb", ".kicad_sch", ".kicad_pro", ".kicad_dru"):
        shutil.copyfile(path.with_suffix(ext), board.with_suffix(ext))
    for name in ("PageTurner.pretty", "fp-lib-table", "models"):
        src = path.parent / name
        if not src.exists():
            src = ROOT / "pcb" / name
        (scratch / name).symlink_to(src.resolve())

    def cli(*args):
        result = subprocess.run(
            [fab.kicad_cli(), "pcb", *args, board],
            check=False,
            cwd=scratch,
            text=True,
            capture_output=True,
            timeout=90,
        )
        if result.returncode:
            raise RuntimeError(f"KiCad {args[0]}: {result.stdout} {result.stderr}")

    cli(
        "drc",
        "--schematic-parity",
        "--all-track-errors",
        "--refill-zones",
        "--save-board",
        "--severity-all",
        "--format",
        "json",
        "-o",
        "drc.json",
    )
    drc = json.loads((scratch / "drc.json").read_text())
    for key in ("violations", "unconnected_items", "schematic_parity"):
        for item in drc[key]:
            severity = "warnings" if item["severity"] == "warning" else "errors"
            report[severity].append(f"KiCad {key}: {item['description']}")
    pcb, parts, pads = geo.design(board)
    names = fab.copper_layers(pcb)
    layers = ",".join([*names, "F.Mask", "B.Mask", "F.Paste", "Edge.Cuts"])
    cli("export", "gerbers", "--check-zones", "--layers", layers, "-o", scratch)
    cli(
        "export",
        "drill",
        "--excellon-separate-th",
        "--excellon-oval-format",
        "route",
        "-o",
        scratch,
    )
    cli("export", "ipcd356", "-o", scratch / fab.IPC)
    return pcb, parts, pads, names


def perimeter(board, layer, job):
    """Match a single polygonal cut contour in Gerber coordinates."""
    lines = []
    for obj in layer.objects:
        require(
            type(obj).__name__ == "Line"
            and obj.polarity_dark
            and abs(obj.aperture.diameter - 0.05) < 1e-8,
            "Expected positive 0.05 mm linear profile strokes",
        )
        lines.append([(obj.x1, obj.y1), (obj.x2, obj.y2)])
    edge = sh.line_merge(sh.MultiLineString(lines))
    source = sh.line_merge(
        sh.MultiLineString(
            [
                [pos(item, "start"), pos(item, "end")]
                for item in children(board, "gr_line")
                if one(item, "layer") == "Edge.Cuts"
            ]
        )
    )
    require(edge.is_ring and source.is_ring, "Profile must be one closed, simple ring")
    require(
        edge.hausdorff_distance(source) < 2e-6
        and abs(edge.length - source.length) < 1e-5
        and sh.Polygon(edge).symmetric_difference(sh.Polygon(source)).area < 1e-5,
        "Gerber and source cut outlines differ",
    )
    x, y, right, top = edge.bounds
    sizes = job["GeneralSpecs"]["Size"]
    require(
        max(abs(sizes["X"] - (right - x + 0.05)), abs(sizes["Y"] - (top - y + 0.05)))
        < 0.001,
        "Job dimensions differ from the plotted cut outline",
    )
    return sh.Polygon(edge)


def usb_route(board, pads, net, module, row, width):
    """Rebuild the centerline graph and width-specific strokes, including stubs."""
    by_pin = {(pad.ref, pad.pin): pad for pad in pads}
    drivers = [by_pin["U1", module], by_pin["J1", "A" + row], by_pin["J1", "B" + row]]
    require(all(pad.net == net for pad in drivers), f"{net} pin mismatch")
    segments = [t for t in children(board, "segment") if one(t, "net") == net]
    require(
        segments and all(one(t, "layer") == "F.Cu" for t in segments),
        f"{net} missing or routed off top",
    )
    lines = [
        (sh.LineString([pos(t, "start"), pos(t, "end")]), one(t, "width"))
        for t in segments
    ]
    graph = sh.union_all([line for line, _ in lines])
    require(
        abs(sum(line.length for line, _ in lines) - graph.length) < 1e-6,
        f"{net} overlapping tracks",
    )
    for pad in pads:
        if pad.net == net:
            require(
                not pad.hole and sh.Point(pad.center).distance(graph) < 1e-5,
                f"{net} via or off-center pad {pad.ref}.{pad.pin}",
            )
    lengths = fab_usb.routed_lengths(graph, drivers)
    trunk = max(lines, key=lambda item: item[0].length)[0]
    require(
        abs(trunk.bounds[0] - trunk.bounds[2]) < 1e-6 and trunk.length >= 10,
        f"{net} needs a vertical trunk at least 10 mm long",
    )
    for line, actual in lines:
        expected = width if line is trunk else 0.20
        require(
            abs(actual - expected) < 1e-6,
            f"{net} width {actual} instead of {expected} mm at {line.bounds}",
        )
    area = sh.union_all([stroke(*line.coords, w) for line, w in lines])
    return lines, graph, lengths, trunk, area


def lateral_ground(trunk, width, side, ground, lo, hi, label):
    """Measure side ground only across the parallel run, excluding round ends.

    Project the actual adjacent ground within 50 µm of the assumed clearance
    onto the trunk. A single close point does not imply a continuous side pour.
    """
    edge = trunk.bounds[0] + side * width / 2
    bound = ground.bounds[0 if side < 0 else 2]
    roi = sh.box(edge, lo, bound, hi)
    near = ground.intersection(roi)
    require(not near.is_empty, f"No side ground for USB_{label}")
    clearance = near.distance(sh.LineString([(edge, lo), (edge, hi)]))
    strip = sh.box(edge, lo, edge + side * (clearance + 0.05), hi)
    intervals = [
        sh.LineString([(0, p.bounds[1]), (0, p.bounds[3])])
        for p in sh.get_parts(near.intersection(strip))
        if not p.is_empty and p.bounds[3] > p.bounds[1]
    ]
    return round(clearance, 6), round(sh.union_all(intervals).length, 6)


def usb_geometry(board, pads, faces, groups, report):
    """Compare source trace envelopes with the connected, drilled CAM islands."""
    m = report["metrics"]["usb"] = {}
    two = len(faces) == 2
    width, gap = (0.96, 0.28) if two else (0.20, 0.30)
    routes = {
        "P": usb_route(board, pads, "/USB_P", "8", "6", width),
        "N": usb_route(board, pads, "/USB_N", "10", "7", width),
    }
    a, b = [v[3] for v in routes.values()]
    lo = max(a.bounds[1], b.bounds[1])
    hi = min(a.bounds[3], b.bounds[3])
    actual_gap = a.distance(b) - width
    require(
        hi - lo >= 10 and abs(actual_gap - gap) < 1e-6,
        f"Parallel overlap {hi - lo:.4f} mm, gap {actual_gap:.4f} mm. Need ≥10 mm and {gap} mm.",
    )
    clear = routes["P"][4].distance(routes["N"][4])
    m.update(
        trunk_width_mm=width,
        trunk_gap_mm=round(actual_gap, 6),
        trunk_length_mm=round(hi - lo, 6),
        minimum_gap_mm=round(clear, 6),
    )
    lengths, stubs, skew = {}, {}, {}
    for j, label in enumerate(("A", "B")):
        lengths[label] = {n: round(r[2][j], 6) for n, r in routes.items()}
        stubs[label] = {n: round(r[1].length - r[2][j], 6) for n, r in routes.items()}
        skew[label] = round(abs(routes["P"][2][j] - routes["N"][2][j]), 6)
    m.update(lengths_mm=lengths, stubs_mm=stubs, skew_mm=skew)

    def copper(layer, name):
        found = sh.union_all(
            [
                face
                for i, face in enumerate(faces[layer])
                if groups[layer, i].lstrip("/") == name
            ]
        )
        require(not found.is_empty, f"Missing {name} on layer {layer + 1}")
        return found

    top = copper(0, "GND")
    ground = copper(1, "GND")
    holes, margins, sides, isolated = {}, {}, {}, {}
    lateral, alongside = {}, {}
    for n, (lines, _, _, trunk, area) in routes.items():
        require(
            area.difference(copper(0, "USB_" + n)).area < 1e-6,
            f"Missing USB_{n} copper in CAM",
        )
        holes[n] = round(area.difference(ground).area, 9)
        margins[n] = round(area.distance(ground.boundary), 6)
        sides[n] = round(trunk.distance(top) - width / 2, 6)
        side = 1 if trunk.bounds[0] > (a.bounds[0] + b.bounds[0]) / 2 else -1
        lateral[n], alongside[n] = lateral_ground(trunk, width, side, top, lo, hi, n)
        other = routes["N" if n == "P" else "P"][4]
        # The nominal neck spacing is Rev C's 0.30 mm. The wider two-layer
        # trunk uses 0.28 mm. Measure from the actual opposing copper edge.
        isolated[n] = round(
            sum(
                line.difference(
                    other.buffer(
                        w / 2 + (gap if line is trunk else 0.30) + 0.05, quad_segs=48
                    )
                ).length
                for line, w in lines
            ),
            6,
        )
    m.update(
        return_gap_mm2=holes,
        return_margin_mm=margins,
        side_ground_mm=min(sides.values()),
        nearest_ground_mm=sides,
        parallel_side_mm=lateral,
        parallel_ground_within_50um_mm=alongside,
        outside_spacing_mm=isolated,
    )
    errors = report["errors"]
    if max(holes.values()) > 1e-7:
        errors.append(f"USB ground missing on layer 2 in mm²: {holes}")
    if min(sides.values()) < 0.15 - 1e-6:
        errors.append(f"USB ground beside trunk closer than 0.15 mm: {sides}")
    if clear < 0.28 - 1e-6:
        errors.append(f"USB copper gap {clear:.4f} mm below 0.28 mm")
    if (
        max(skew.values()) > 3.81
        or max(max(row.values()) for row in stubs.values()) >= 5.08
    ):
        errors.append(f"USB skew or stub too long: {skew}, {stubs}")
    if max(isolated.values()) >= 5:
        errors.append(
            f"USB length outside nominal spacing + 50 µm reaches 5 mm: {isolated}"
        )
    if two:
        report["warnings"].append(
            "Check the narrow ends and transitions independently of the uniform trunk impedance estimate."
        )
    if min(alongside.values()) < hi - lo - 1e-5:
        report["warnings"].append(
            "Side ground is not uniform along the full parallel length. "
            "Nearest clearance alone is insufficient for a physical impedance estimate."
        )
    return f"Checked both orientations, {width:.2f} mm trunk and 0.20 mm ends."


def inspect(path, scratch, report, *, radio_projection=None):
    checks, metrics = report["checks"], report["metrics"]

    def check(name, fn, *args):
        try:
            checks[name] = fn(*args)
        except Exception as exc:  # noqa: BLE001 - report a failed check and continue independent checks
            report["errors"].append(f"{name}: {type(exc).__name__}: {exc}")

    pcb, parts, pads, names = export(path, scratch, report)
    thickness = one(vals(pcb, "general"), "thickness")
    with PARSE_LOCK:
        job, layers = fab.read_layers(scratch, names, thickness, pcb)
        holes = [
            h
            for file, plated in zip(fab.DRILLS, (True, False), strict=True)
            for h in geo.drill_file(scratch / file, plated, len(names))
        ]
        probes = geo.ipc_pads(scratch / fab.IPC, pads, len(names))
    profile = perimeter(pcb, layers["Edge.Cuts"], job)
    x, y, right, top = profile.bounds
    metrics.update(
        layers=len(names),
        thickness_mm=thickness,
        width_mm=round(right - x, 6),
        depth_mm=round(top - y, 6),
        area_mm2=round(profile.area, 6),
    )
    check("drills", geo.compare_drills, pads, holes)
    check("component_holes", fab.mechanical_drills, layout, pads)
    copper = [geo.artwork(layers[name]) for name in names]
    for name, layer in zip(names, copper, strict=True):
        check(name, fab.copper_match, name, layer, pcb, pads)
    check("apertures", fab.apertures, layers, pads, copper)
    # An alternate module can have the same physical lands with different
    # isolated pad numbers. Keep the real IDs for artwork, IPC and USB checks.
    drawing = radio_projection(parts, pads) if radio_projection else pads
    check("radio_lands", fab.reduced_lga, parts, drawing, REV_C_PATTERN)
    check("radio_mask", fab.under_module, parts, pads, layers)
    check("drill_rules", fab.drill_rules, holes, copper, profile, thickness)
    check("antenna", fab.antenna, parts, drawing, copper, profile, layout)
    faces, groups = geo.connectivity(copper, holes, probes)
    metrics.update(
        drills=len(holes),
        ipc_records=len(pads),
        probes=len(probes),
        islands=sum(len(side) for side in faces),
        nets=len(set(groups.values())),
    )
    check("copper_rules", fab.copper_rules, pcb, copper, faces, groups, profile, job)
    check("usb", usb_geometry, pcb, pads, faces, groups, report)


def screen(path, *, radio_projection=None):
    """Run on a copied project. Missing tools and unsupported geometry fail closed."""
    report = {"ok": False, "errors": [], "warnings": [], "metrics": {}, "checks": {}}
    try:
        with TemporaryDirectory(prefix="turner-cam-") as work:
            inspect(
                Path(path).absolute(),
                Path(work),
                report,
                radio_projection=radio_projection,
            )
    except Exception as exc:  # noqa: BLE001 - a failed tool or unsupported input must block a pass
        report["errors"].append(f"{type(exc).__name__}: {exc}")
    report["ok"] = not report["errors"]
    return report


if __name__ == "__main__":
    results = {arg: screen(arg) for arg in sys.argv[1:]}
    print(json.dumps(results, indent=2, allow_nan=False))
    sys.exit(0 if results and all(x["ok"] for x in results.values()) else 1)
