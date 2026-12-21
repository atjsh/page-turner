"""Validate CAD and the board in the working directory, including archived revisions.

Run from a project root with validation/.venv/bin/python validation/mechanical.py.
All dimensions and CSV coordinates are in mm. In assembly coordinates, USB is +Y.
"""

import csv
import itertools
import json
import math
import os
import runpy
import shutil
import subprocess
import sys
import tempfile
import traceback
from collections import Counter
from contextlib import redirect_stdout
from pathlib import Path

import numpy as np
import sexpdata
from scipy.stats import qmc
from shapely.geometry import Polygon

root = Path.cwd()
out = Path(os.getenv("VALIDATION_OUT", root / "var/validation")).resolve()
fit = out / "fit"
board = root / "pcb/page-turner.kicad_pcb"
results = []
caps = ("Left plateau", "Right plateau")


class Defect(Exception):
    pass


def require(test, detail):
    if not test:
        raise Defect(detail)


def report(name, status, detail):
    results.append({"name": name, "status": status, "detail": str(detail)})
    print(status, name, detail, flush=True)


def check(name, function, *args):
    try:
        detail = function(*args)
    except (Defect, AssertionError, ValueError) as err:
        report(name, "fail", str(err) or traceback.format_exc().splitlines()[-2])
    except Exception as err:  # noqa: BLE001 - record a diagnostic even if an external CAD library fails
        report(name, "incomplete", f"{type(err).__name__} {err}")
        traceback.print_exc()
    else:
        report(name, "pass", detail)


def save(name, header, rows):
    with (fit / name).open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(header.split())
        writer.writerows(rows)


def kicad(*args):
    subprocess.run(["kicad-cli", "pcb", "export", *args, board], check=True)


def step_geometry(s):
    import cadquery as cq

    path = fit / "board.step"
    path.touch()
    kicad("step", "--force", "--board-only", "--user-origin", "100x100mm", "-o", path)
    solid = cq.importers.importStep(str(path)).val()
    require(
        solid.isValid() and len(solid.Solids()) == 1, "Expected one valid board solid"
    )
    # KiCad's board-only STEP omits outer copper and mask. Derive the skin
    # thickness from this revision's job file rather than scaling the model.
    with tempfile.TemporaryDirectory() as temp:
        kicad("gerbers", "--layers", "F.Cu,B.Cu,Edge.Cuts", "-o", temp)
        (job,) = Path(temp).glob("*.gbrjob")
        stack = json.loads(job.read_text())["MaterialStackup"]
    skin = sum(
        m["Thickness"]
        for m in stack
        if m["Name"] in ("F.Cu", "B.Cu") or m["Type"] == "SolderMask"
    )
    thickness = solid.BoundingBox().zlen + skin
    require(
        abs(thickness - s.L.THICKNESS) < 0.001,
        f"STEP plus skins {thickness:g} vs CAD {s.L.THICKNESS:g}",
    )
    face = max(solid.Faces(), key=lambda f: f.Area())
    profile = Polygon([(v.X, -v.Y) for v in face.outerWire().Vertices()])
    sketch = Polygon(s.L.outline(s.md).to_polygons()[0])
    delta = profile.hausdorff_distance(sketch)
    require(
        profile.is_valid and delta < 0.001, f"STEP edge/notch mismatch {delta:g} mm"
    )
    holes = []
    for wire in face.innerWires():
        b = wire.BoundingBox()
        w, h = b.xlen, b.ylen
        # Both the bounds and perimeter must match a round hit or routed capsule.
        expected = math.pi * min(w, h) + 2 * abs(h - w)
        require(
            abs(wire.Length() - expected) < 0.001, "Unexpected hole shape or slot angle"
        )
        holes.append((b.center.x, -b.center.y, w, h))

    def pattern(rows):
        return Counter(tuple(round(v, 3) for v in row) for row in rows)

    require(pattern(holes) == pattern(s.L.drills()), f"STEP hole/slot mismatch {holes}")
    return f"{thickness:.3f} mm incl. {skin:.3f} mm skins. {len(holes)} holes/slots. Maximum profile difference {delta:.6f} mm."


def nodes(record, name):
    return [x for x in record if isinstance(x, list) and str(x[0]) == name]


def locations():
    targets = {}
    for item in nodes(sexpdata.loads(board.read_text()), "footprint"):
        ref = next(x[2] for x in nodes(item, "property") if x[1] == "Reference")
        _, x, y, *angle = nodes(item, "at")[0]
        require(ref not in targets, f"Duplicate {ref}")
        targets[ref] = (x - 100, y - 100, angle[0] if angle else 0)
    return targets


def placement(s, parts, targets):
    refs = list(s.placements())
    require(
        Counter(x[0] for x in refs)
        == Counter(n for n in targets if not n.startswith("TP")),
        "Position file coverage",
    )
    aliases = {
        "SW1": "Whale base 1",
        "SW2": "Whale base 0",
        "SW3": "Switch body",
        "U1": "Radio",
        "J1": "USB",
    }
    for ref, x, y in refs:
        require(
            ref in targets and aliases.get(ref, ref) in parts, f"Missing envelope {ref}"
        )
        require(
            np.allclose(
                (x, y, -30 if ref == "BT1" else 0), targets[ref], atol=1e-4, rtol=0
            ),
            f"{ref} placement/rotation mismatch",
        )
        if ref not in aliases and ref not in ("BT1", "BT2"):
            b = parts[ref].bounding_box()
            require(
                math.dist(((b[0] + b[3]) / 2, (b[1] + b[4]) / 2), (x, y)) < 0.001,
                f"{ref} body offset",
            )
    return f"{len(refs)} placements matched, including hand-fitted keys. Body and spring shapes are estimates."


def switch_model(s):
    """Check SW3's installed KiCad model independently of the study envelope."""
    import cadquery as cq

    paths = [
        Path(path) / "Button_Switch_SMD.3dshapes/SW_SPDT_PCM12.step"
        for path in (
            os.getenv("KICAD10_3DMODEL_DIR"),
            "/Applications/KiCad/KiCad.app/Contents/SharedSupport/3dmodels",
            "/usr/share/kicad/3dmodels",
        )
        if path
    ]
    model = next((path for path in paths if path.is_file()), None)
    if not model:
        raise FileNotFoundError("Set KICAD10_3DMODEL_DIR for SW_SPDT_PCM12.step")
    part = cq.importers.importStep(str(model)).val()
    require(part.isValid(), "Invalid PCM12 model")
    pins = part.intersect(cq.Workplane().box(12, 12, 2).translate((0, 0, -1.1)).val())
    holes = [(x, y, w) for x, y, w, _ in s.L.drills() if w == 0.9]
    margins = []
    for pin in pins.Solids():
        b = pin.BoundingBox()
        x, y = s.px + b.center.x, s.py - b.center.y
        margin = max(
            (w - max(b.xlen, b.ylen)) / 2 - math.dist((x, y), (u, v))
            for u, v, w in holes
        )
        margins.append(margin)
    require(
        len(margins) == len(holes) == 2 and min(margins) > 0,
        "SW3 pin/hole registration",
    )
    lever = part.intersect(
        cq.Workplane().box(12, 2, 5).translate((0, -2.85, 1)).val()
    ).BoundingBox()
    require(
        1.299 <= lever.xlen <= 1.321
        and abs(lever.center.x + 0.75) <= 0.1701
        and lever.zmin >= 0.32
        and lever.zmax <= 1.36
        and abs(lever.ymin + 3.14) < 0.02,
        "KiCad PCM12 lever outside study bounds",
    )
    return f"SW3 STEP peg radial margin {min(margins):.3f} mm, lever width {lever.xlen:.2f} mm and centre {lever.center.x:.2f} mm in the swept range."


def preview(p):
    """Generate the same four views for archived and working snapshots."""
    lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="790" viewBox="0 0 1120 790">',
        '<rect width="100%" height="100%" fill="#faf9f5"/>',
        '<g font-family="Arial, sans-serif" fill="#253535">',
        '<text x="48" y="49" font-size="27" font-weight="bold">Page Turner · Mechanical study</text>',
        '<text x="48" y="77" font-size="16">Assembly coordinates in mm · Nominal fit · Simplified hardware</text>',
        '<path d="M965 58h100m-100 -5v10m100 -10v10" stroke="#253535" stroke-width="2"/>',
        '<text x="1015" y="45" font-size="15" text-anchor="middle">10 mm</text>',
    ]
    colors = {
        "Sleeve": "#e8d6b9",
        "Collar": "#c1b79c",
        "Base": "#a99878",
        "Slider": "#e58b46",
        "Board": "#267762",
        "Switch plate": "#95ae9c",
        "Pressure pad": "#83b8bc",
        "CR2032": "#9db8cf",
    }
    for title, cx, cy, cut in [
        ("Controls · USB edge at top", 290, 330, None),
        ("Cell and stops · Z = −7.95", 830, 330, -7.95),
        ("USB and cell · X = 0", 290, 655, 0.0),
        ("Slider · X = 11.65", 830, 655, 11.65),
    ]:
        lines.append(
            f'<text x="{cx - 224}" y="{118 if cy == 330 else 539}" font-size="17" font-weight="bold">{title}</text>'
        )
        names = ("Collar", "Sleeve", "Slider", *caps) if cut is None else p
        for n in names:
            body = p[n]
            if cut is None:
                section = body.project()
            elif cut == -7.95:
                section = body.slice(cut)
            else:
                section = body.rotate([0, -90, 0]).slice(cut)
            paths = []
            for points in section.simplify(0.002).to_polygons():
                xy = [
                    (cx + 10 * x, cy - 10 * y)
                    if cy == 330
                    else (cx + 10 * y, cy + 10 * x)
                    for x, y in points
                ]
                paths.append("M" + " ".join(f"{x:.2f},{y:.2f}" for x, y in xy) + "Z")
            if paths:
                color = colors.get(n, "#f3eee2" if n in caps else "#86908c")
                path = "".join(paths)
                lines.append(
                    f'<path fill="{color}" fill-rule="evenodd" stroke="#263630" stroke-width="0.75" d="{path}"><title>{n}</title></path>'
                )
    (fit / "sections.svg").write_text("\n".join(lines + ["</g></svg>"]))
    return "Matched exterior and three sections in fit/sections.svg."


def check_fit(s, parts):
    for mode in ("bevel", "round", "squircle"):
        items = (
            {n: (p, None) for n, p in parts.items()}
            if mode == "squircle"
            else s.build(mode)
        )
        collisions = s.collisions(items)
        require(not collisions, f"{mode} collisions {collisions}")
    for label, names, dims in (
        ("body", set(parts) - {"Slider"}, (44, 36.5, 20.8)),
        ("with slider", parts, (44, 38.15, 20.8)),
    ):
        boxes = np.array([parts[n].bounding_box() for n in names])
        size = boxes[:, 3:].max(axis=0) - boxes[:, :3].min(axis=0)
        require(np.allclose(size, dims, atol=0.001), f"{label} envelope {size}")
    return f"{len(parts)} solids. All three profiles clear. Body 44 × 36.5 × 20.8 mm, 38.15 mm with slider."


def assembly(s, parts):
    import insertion

    s.hardware.sweep()
    insertion.check(parts)
    # Reverse the insertion path after removing the base, its screws and attached pads.
    cell = parts["CR2032"]
    for dz in np.linspace(0, -10, 101):
        for name in ("Sleeve", "Collar", "BT1", "BT2", "Cell insulation", "USB"):
            require(
                (s.shift(cell, z=dz) ^ parts[name]).volume() < 0.0001,
                f"Cell extraction blocked at {dz} by {name}",
            )
    return "Switch internals, complete axial insertion in 0.1 mm steps and cell service path checked."


def printed(s, parts):
    (fit / "detents.csv").unlink(missing_ok=True)
    with (fit / "exports.log").open("w") as log, redirect_stdout(log):
        runpy.run_path(str(root / "cad/export_parts.py"))
        runpy.run_path(str(root / "cad/fit_check.py"))
    with (fit / "index.csv").open() as f:
        entries = list(csv.DictReader(f))
    names = (*caps, "Switch plate", "Sleeve", "Collar", "Base", "Slider")
    require(len(entries) == 14, "Expected seven parts and seven coupons")
    for i, item in enumerate(entries):
        path = fit / (item["part"] + ".stl")
        count = int(item["triangles"])
        require(path.stat().st_size == 84 + 50 * count, f"{path.name} STL length")
        with path.open("rb") as f:
            require(
                b"mm" in f.read(80) and int.from_bytes(f.read(4), "little") == count,
                f"{path.name} units or triangle count",
            )
            data = np.fromfile(
                f, dtype=[("n", "<f4", 3), ("xyz", "<f4", (3, 3)), ("flags", "<u2")]
            )
        v, indices = np.unique(data["xyz"].reshape(-1, 3), axis=0, return_inverse=True)
        mesh = s.md.Manifold(s.md.Mesh(v, indices.reshape(-1, 3).astype("u4")))
        require(
            mesh.status() == s.md.Error.NoError
            and len(mesh.decompose()) == 1
            and mesh.volume() > 0,
            f"Invalid {path.name}",
        )
        if i < len(names):
            source = parts[names[i]]
            require(
                np.allclose(mesh.bounding_box(), source.bounding_box(), atol=0.0001)
                and abs(mesh.volume() - source.volume()) < 0.005,
                f"{path.name} dimensions/volume",
            )
    minima = {}
    with (fit / "wall-rays.csv").open() as f:
        for row in csv.DictReader(f):
            name = row["part"]
            minima[name] = min(
                minima.get(name, math.inf), float(row["opposite surface mm"])
            )
    require(
        set(minima) == set(names) and min(minima.values()) >= 0.8,
        f"Wall screen {minima}",
    )
    with (fit / "sections.csv").open() as f:
        sections = list(csv.DictReader(f))
    require(
        sum(r["feature"] == "socket quadrant" for r in sections) == 4,
        "Missing stem checks",
    )
    return f"14 watertight mm STLs. Sampled minima {minima['Sleeve']:.3f} mm sleeve, {min(minima[n] for n in caps):.4f} mm skirts. See fit/wall-rays.csv."


def detents(s):
    with (fit / "detents.csv").open() as f:
        rows = list(csv.DictReader(f))
    combinations = set(
        itertools.product((1.30, 1.32), (-1, 1), (0.75, 0.85), (0, -0.17, 0.17))
    )
    require(len(rows) == 24, "Missing slider scenarios")
    for row in rows:
        w, d, h, e = map(float, list(row.values())[:4])
        case = (w, d, h, e)
        require(case in combinations, "Duplicate or unknown slider case")
        combinations.remove(case)
        stop = e + d * (h + (s.a.fork_width - w) / 2)
        require(
            abs(float(row["pad stop"]) - stop) < 0.0001, "Inconsistent detent position"
        )
    return rows


def sweep_check(rows, limit):
    missed = sum(abs(float(r["pad stop"])) > limit for r in rows)
    worst = max(abs(float(r["pad stop"])) for r in rows)
    detail = f"{missed}/24 stops outside ±{limit:.2f} mm. Largest required stroke ±{worst:.2f} mm."
    require(not missed, detail)
    return detail


def injection(rows):
    # Change the travel limit in memory only. The same comparison must fail.
    try:
        sweep_check(rows, 1.10)
    except Defect as err:
        require(str(err).startswith("8/24 "), f"Unexpected negative control: {err}")
        return "Reduced travel to ±1.10 mm on a copy. Detected 8/24 missed stops."
    raise Defect("Truncated slider sweep passed")


def cable(s, z):
    # External plug only. USB4215 mating drawing gives a 2.05 minimum
    # shoulder setback and 6.5 maximum height. 12 mm width is a test gauge.
    neck = s.a.capsule(8.30, 2.48, 2.05, 0, s.L.PORT + 1.025, z)
    return neck + s.a.capsule(12, 6.5, 18, 0, s.L.PORT + 2.05 + 9, z)


def motion(s, parts, rows):
    a = s.a
    shell = parts["Sleeve"] + parts["Collar"] + parts["Base"]
    plug = cable(s, s.z)
    stationary = shell + parts["Board"] + plug

    # Cover the entire range in both directions. Reuse the geometry at
    # shared coordinates but evaluate each lever's backlash independently.
    def slider_gap(x):
        paddle = s.shift(parts["Slider"], x=s.shaft + x - a.home)
        return paddle.min_gap(stationary, 0.35)

    travel = getattr(a, "slider_travel", 1.10)
    samples = {
        round(float(x), 7): slider_gap(x) for x in np.linspace(-travel, travel, 55)
    }
    stops = []
    for row in rows:
        width, sign, half, error, stop = map(float, list(row.values())[:5])
        slack = (a.fork_width - width) / 2
        start = error - sign * (half + slack)
        distances = []
        # Explicit endpoints, contact transition and 0.01 mm around each stop.
        at = (
            np.arange(
                math.ceil(min(start, stop) * 40), math.floor(max(start, stop) * 40) + 1
            )
            / 40
        )
        for x in np.r_[
            start,
            at,
            stop,
            start + 2 * sign * slack,
            start + 0.01 * sign,
            stop - 0.01 * sign,
        ]:
            key = round(float(x), 7)
            if key not in samples:
                samples[key] = slider_gap(key)
            # The lever follows only after the opposite fork wall takes up play.
            lever = min(error + half, max(error - half, x - sign * slack))
            require(abs(lever - x) <= slack + 1e-7, f"Lever jams at {x:g}")
            distances.append((samples[key], key))
        for dz in (-0.24, 0, 0.24):
            lever = s.shift(
                a.lever_at(s.shaft + error + sign * half, width),
                y=s.py - a.origin,
                z=s.dz + dz,
            )
            pad = s.shift(parts["Slider"], x=s.shaft + stop - a.home)
            overlap = (pad ^ lever).volume()
            # At a stop, further lever displacement must make contact.
            engaged = (pad ^ s.shift(lever, x=-sign * 0.01)).volume() > 1e-5
            stops.append(
                (width, sign, half, error, dz, *min(distances), overlap, engaged)
            )
    save(
        "slider-paths.csv",
        "width direction half offset board_dz clearance position interference_mm3 engaged",
        stops,
    )
    bad = [r for r in stops if r[5] <= 1e-6 or r[-2] > 0.0001 or not r[-1]]
    gap, x = min((g, x) for x, g in samples.items())
    detail = f"24 paths, {len(samples)} slider positions with cable. Minimum gap {gap:.4f} mm at {x:.3f} mm. {len(bad)}/{len(stops)} detent fits blocked or missed at board thickness extremes and nominal."
    require(not bad and gap > 1e-6, detail)
    return detail


def key_motion(s, p):
    fixtures = (
        "Sleeve",
        "Base",
        "Collar",
        "Board",
        "Switch plate",
        "Switch cover 0",
        "Switch cover 1",
    )
    fixed = s.md.Manifold.batch_boolean(
        [p[n] for n in fixtures] + [cable(s, s.z)], s.md.OpType.Add
    )

    def pose(i, depth, angle):
        center = (-1 if i == 0 else 1) * s.a.P
        if angle is None:
            return s.shift(p[caps[i]], z=-depth)
        pivot = 8.6 - s.a.D
        tilted = (
            s.shift(p[caps[i]], -center, z=-pivot)
            .rotate([0, 0, -angle])
            .rotate([3, 0, 0])
            .rotate([0, 0, angle])
        )
        return s.shift(tilted, center, z=pivot - depth)

    records = []

    def pair(depth, angle):
        left = pose(0, depth, angle)
        right = pose(1, depth, None if angle is None else angle + 180)
        records.append(
            (
                depth,
                angle,
                left.min_gap(fixed, 0.35),
                right.min_gap(fixed, 0.35),
                right.bounding_box()[0] - left.bounding_box()[3],
                p[caps[1]].bounding_box()[0] - left.bounding_box()[3],
                right.bounding_box()[0] - p[caps[0]].bounding_box()[3],
            )
        )

    for d in np.linspace(0, 3.05, 62):
        pair(d, None)
    for d in (0, 1.4, 2.8, 3.05):
        for angle in range(0, 360, 5):
            pair(d, angle)
    worst = min((r for r in records if r[1] is not None), key=lambda r: min(r[2:]))
    for angle in np.linspace(worst[1] - 5, worst[1] + 5, 21):
        for d in np.linspace(max(worst[0] - 0.05, 0), min(worst[0] + 0.05, 3.05), 4):
            pair(d, angle)
    save(
        "key-paths.csv",
        "depth tilt_direction left_to_fixed right_to_fixed opposing left_only right_only",
        records,
    )
    gap, depth, angle = min((min(r[2:]), r[0], str(r[1])) for r in records)
    detail = f"{len(records)} paired poses including simultaneous, single and opposing 3° tilt. Minimum {gap:.4f} mm at depth {depth:.3f} mm, angle {angle}°. Minimum projected opposing gap {min(r[4] for r in records):.3f} mm."
    require(gap > 1e-6, detail)
    return detail


def tool_clearance(s, p, targets):
    # Lid, cell and insulation removed for test access. Keep the collar fitted
    # for probes but install it only after soldering.
    groups = {}

    def clearance(gauge, ignore=()):
        return min(
            (gauge.min_gap(obj, 2), n)
            for n, obj in p.items()
            if not n.startswith(ignore)
        )

    service = (
        "Foot ",
        "Pressure pad",
        "Cell insulation",
        "CR2032",
        "Base",
        "Shim ",
        "M2 screw ",
    )
    for n, (x, y, _) in targets.items():
        if n.startswith("TP"):
            groups[n] = clearance(
                s.cyl(0.65, -20, s.L.BOTTOM - 0.01, x, y), service + ("Board",)
            )
    require(len(groups) == 7, "Expected seven probe locations")
    for i, (x, y) in enumerate(s.L.SCREWS):
        screw, nut = p[f"M2 screw {i}"], p[f"M2 nut {i}"]
        require(
            screw.bounding_box()[2] > p["Base"].bounding_box()[2]
            and screw.bounding_box()[5] > nut.bounding_box()[5]
            and max(screw.min_gap(p["Base"], 1), nut.min_gap(p["Sleeve"], 1)) < 1e-4,
            f"M2 engagement or recess {i}",
        )
        groups[f"PH0-{i}"] = clearance(s.cyl(3, -20, -9.56, x, y), ("M2 screw ",))
    for x, y, w, h in s.L.drills():
        if w != 1.3:
            continue
        groups[f"Iron-{x},{y}"] = max(
            clearance(
                s.cyl(
                    0.8,
                    -16,
                    s.L.BOTTOM - 0.01,
                    x + 0.77 * math.cos(theta),
                    y + 0.77 * math.sin(theta),
                ),
                service + ("Board", "Collar", "Slider"),
            )
            for theta in np.arange(8) * math.pi / 4
        )
    require(len(groups) == 13, "Incomplete solder access check")
    save("tools.csv", "tool clearance nearest", ((n, *v) for n, v in groups.items()))
    blocked = [n for n, (g, _) in groups.items() if g <= 1e-6]
    require(not blocked, f"Blocked straight tool gauges: {blocked}")
    return "Clear paths for 7 Ø0.65 probes, 2 Ø3 driver shafts and 4 Ø0.8 iron tips. See fit/tools.csv."


def usb(s, p):
    fixture = p["Sleeve"] + p["Collar"] + p["Base"] + p["Slider"]
    rows = []
    for dz in (-0.24, 0, 0.24):
        plug = cable(s, s.z + dz)
        for d in np.linspace(0, 2, 41):
            rows.append((dz, d, s.shift(plug, y=d).min_gap(fixture, 0.6)))
        rows.append((dz, "shield", s.shift(p["USB"], z=dz).min_gap(fixture, 0.6)))
    save("cable.csv", "board_dz insertion clearance", rows)
    worst = min(rows, key=lambda row: row[-1])
    detail = f"12 × 6.5 mm cable gauge and J1 shell. Minimum clearance {worst[-1]:.4f} mm at board shift {worst[0]:g} mm, position {worst[1]}."
    require(worst[-1] > 1e-6, detail)
    return detail


def battery_alignment(s, p, targets):
    # Keystone K75 p.38 gives a 9.4 mm gap from the 110 pad to the
    # 3.6 mm negative pad for a CR2032. Only the former part is fitted.
    x, y, angle = targets["BT1"]
    radius = math.hypot(x, y)
    require(
        abs(radius - (1.75 + 9.4 + 1.80)) < 0.05
        and abs(math.degrees(math.atan2(y, -x)) - angle) < 0.05,
        f"BT1 pad offset/angle {x}, {y}, {angle}",
    )
    footprints = nodes(sexpdata.loads(board.read_text()), "footprint")
    for ref, size in (("BT1", [3.5, 3.5]), ("BT2", [1.9, 3.1])):
        foot = next(
            item
            for item in footprints
            if ["Reference", ref] in [prop[1:3] for prop in nodes(item, "property")]
        )
        (pad,) = nodes(foot, "pad")
        require(
            nodes(pad, "size")[0][1:] == size and nodes(pad, "at")[0][1:3] == [0, 0],
            f"{ref} land geometry",
        )
    keepout = s.box(18, 30, -20, 20, s.L.RADIO[0], s.L.RADIO[1] - 15)
    metal = min(
        (obj.min_gap(keepout, 5), name)
        for name, obj in p.items()
        if name.startswith(("BT", "M2 ", "Switch pins", "Return spring"))
    )
    require(metal[0] > 0, f"Metal in antenna exclusion {metal[1]}")
    # Contact under preload is assumed. Find how far the cell can move in
    # the seat before the plastic stops it. Check adjacent metal separately.
    distances = []
    for sign in (-1, 1):
        lo, hi = 0, 0.8
        for _ in range(15):
            mid = (lo + hi) / 2
            if (s.shift(p["CR2032"], y=sign * mid) ^ p["Base"]).volume() > 1e-7:
                hi = mid
            else:
                lo = mid
        distances.append(hi)
    cell = p["CR2032"].bounding_box()
    radio = cell[1] - distances[0] - s.L.RADIO[1]
    port = p["USB"].bounding_box()[1] - cell[4] - distances[1]
    detail = (
        f"BT1 radius {radius:.3f} mm, BT2 land 1.90 × 3.10 mm. "
        f"Nominal fore/aft stops leave {radio:.3f} mm to antenna keepout and {port:.3f} mm to USB at x = 0. "
        f"Contacts and fasteners clear antenna by ≥{metal[0]:.3f} mm ({metal[1]})."
    )
    require(min(radio, port) > 0, detail)
    return detail


def stack(s, p):
    # Keys hold the board against the sleeve ledge. Variations therefore move
    # the component face, while through-post ends stay fixed relative to keys.
    board_top = p["Board"].bounding_box()[5]
    floor = p["Pressure pad"].bounding_box()[2]
    post = p["Whale base 0"].bounding_box()[2]
    support = float(getattr(s, "support_gap", 0))
    if support:
        stop = min(
            p["Base"].ray_cast((0, y, 0), (0, y, -10))[0].position[2]
            for y in (-10.5, 10.5)
        )
    # +/-0.2 mm is one assembled seat deviation used for screening, not an
    # independent wall distribution. Pad and solder allowances are hypotheses.
    ranges = np.array(
        [[2.16, 2.64], [2.9, 3.2], [-0.2, 0.2], [0, 0.08], [0, 0.05], [-0.1, 0.1]]
    )
    cases = np.array(list(itertools.product(*ranges)))
    seed = 4215
    samples = qmc.scale(
        qmc.LatinHypercube(d=len(ranges), seed=seed).random(512), *ranges.T
    )
    data = []
    for t, battery, seat, solder, finish, post_error in np.vstack([cases, samples]):
        bottom = board_top - t
        standoff = support + s.L.THICKNESS - t + seat - finish
        available = bottom - floor + seat - finish
        if support:
            # Shim selection by the measured seat, fixed across cell changes.
            # Pad model recovers 0.20 mm between 3.20 and 2.90 mm gauges.
            shim = max(0, round((available - 3.2 - 1.425 - 0.25) / 0.025) * 0.025)
            pad = shim + 0.25 + (3.2 - battery) * 2 / 3
        else:
            shim = 0
            pad = p["Pressure pad"].bounding_box()[5] - floor
        cell_top = floor - seat + finish + pad + battery
        spring = bottom - cell_top - solder
        film = post - post_error - cell_top - 0.1
        data.append(
            (
                t,
                battery,
                seat,
                solder,
                finish,
                post_error,
                standoff,
                shim,
                pad,
                spring,
                film,
            )
        )
    save(
        "stack.csv",
        "pcb cell seat solder finish post_error support_gap shim pad_with_shim spring_height post_to_film",
        data,
    )
    x = np.array(data)
    if support:
        engagement = stop - floor - x[:, 8].max()
        require(engagement > 0, f"Cell above front/rear stops by {-engagement:.3f} mm")
    hits = (x[:, 6] < 0) | (x[:, 9] < 1.2) | (x[:, 9] >= 1.7) | (x[:, 10] <= 0)
    detail = f"{len(cases)} corners + 512 Latin hypercube samples (seed {seed}). {hits.sum()} outside limits. Support gap {min(x[:, 6]):.3f} to {max(x[:, 6]):.3f} mm, BT2 {min(x[:, 9]):.3f} to {max(x[:, 9]):.3f} mm, post to film ≥{min(x[:, 10]):.3f} mm. Screen only, see fit/stack.csv."
    require(not np.any(hits), detail)
    return detail


def validate():
    if not __debug__:
        raise RuntimeError("The legacy CAD scripts require Python assertions enabled")
    if not shutil.which("kicad-cli"):
        os.environ["PATH"] = (
            "/Applications/KiCad/KiCad.app/Contents/MacOS:" + os.environ["PATH"]
        )
    # Legacy scripts write to pcb/out/fit. Stage them so a baseline cannot
    # overwrite the working design, even if it predates FIT_OUT.
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp)
        (stage / "cad").mkdir()
        (stage / "pcb").mkdir()
        for source in (root / "cad").glob("*.py"):
            shutil.copy(source, stage / "cad")
        for source in (board, root / "pcb/layout.py"):
            shutil.copy(source, stage / "pcb")
        (stage / "pcb/out").mkdir()
        (stage / "pcb/out/fit").symlink_to(fit, target_is_directory=True)
        os.environ["FIT_OUT"] = str(fit)
        sys.path.insert(0, str(stage / "cad"))
        import single as s

        check("Board STEP and CAD", step_geometry, s)
        targets = locations()
        parts = {n: body for n, (body, _) in s.build("squircle").items()}
        check("Component coverage", placement, s, parts, targets)
        check("Enclosure envelope", check_fit, s, parts)
        check("PCM12 reference model", switch_model, s)
        check("CAD previews", preview, parts)
        check("Fit samples and STL integrity", printed, s, parts)
        rows = detents(s)
        check(
            "Slider sweep coverage",
            sweep_check,
            rows,
            getattr(s.a, "slider_travel", 1.10),
        )
        check("Slider regression control", injection, rows)
        check("Full slider travel", motion, s, parts, rows)
        check("Key travel", key_motion, s, parts)
        check("Cable insertion", usb, s, parts)
        check("Tool access", tool_clearance, s, parts, targets)
        check(
            "Battery contact lands and lateral restraint",
            battery_alignment,
            s,
            parts,
            targets,
        )
        check("Cell and support tolerance stack", stack, s, parts)
        check("Assembly and battery access", assembly, s, parts)
        report(
            "Mechanical qualification",
            "incomplete",
            "Confirm Whale -03 third stake and slot need, package heights, board registration, finished case and shim tolerances, both contact preloads and pressure-pad compression curves.",
        )
        report(
            "Fit samples",
            "needs hardware",
            "Check both detents, socket grip, key return/noise, cable insertion, solder heat, screw retention and inert-cell continuity through servicing.",
        )


if __name__ == "__main__":
    fit.mkdir(parents=True, exist_ok=True)
    try:
        validate()
    except Exception as err:  # noqa: BLE001 - record a diagnostic even if an external CAD library fails
        traceback.print_exc()
        report("Mechanical validation", "incomplete", f"{type(err).__name__} {err}")
    (out / "mechanical.json").write_text(
        json.dumps(results, indent=2, ensure_ascii=False) + "\n"
    )
    sys.exit(int(any(r["status"] in ("fail", "incomplete") for r in results)))
