"""Read a clean, closed set of KiCad manufacturing outputs, without using KiCad's plotter."""

import csv
import hashlib
import json
import math
import os
import shutil
import subprocess
from collections import Counter
from datetime import datetime
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

import gerbonara as cam
import manifold3d
import shapely as sh
from fab_geometry import artwork, children, one, parse, pos, require, stroke, vals

NAME = "page-turner"
JOB = NAME + "-job.gbrjob"
DRILLS = (NAME + "-PTH.drl", NAME + "-NPTH.drl")
IPC = NAME + ".d356"


def copper_layers(pcb):
    names = [item[1] for item in vals(pcb, "layers") if item[1].endswith(".Cu")]
    if names not in (["F.Cu", "B.Cu"], ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]):
        raise ValueError(f"Unsupported copper stack {names}")
    return names


def kicad_cli():
    return (
        os.getenv("KICAD_CLI")
        or shutil.which("kicad-cli")
        or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
    )


def archive(out, root):
    review = out / "review"
    listing = json.loads((review / JOB).read_text())["FilesAttributes"]
    files = [entry["Path"] for entry in listing] + [JOB, *DRILLS]
    require(
        all(n.startswith(NAME + "-") and Path(n).name == n for n in files)
        and len(set(files)) == len(files),
        "Unexpected or duplicate archive paths",
    )
    actual = {
        f.name
        for f in review.iterdir()
        if f.name.startswith(NAME + "-")
        or f.suffix.lower().startswith((".g", ".drl", ".xln", ".pho"))
    }
    require(
        actual == set(files),
        f"Missing or stale CAM files {sorted(actual.symmetric_difference(files))}",
    )
    files.extend(["HOLD.txt", "smt.csv", "bom.csv"])
    files.extend(
        n for n in ("purchasing.csv", "assembly.pdf") if (review / n).is_file()
    )
    sources = {name: review / name for name in files}
    cli = kicad_cli()
    sources[IPC] = out / IPC
    (out / IPC).unlink(missing_ok=True)
    subprocess.run(
        [
            cli,
            "pcb",
            "export",
            "ipcd356",
            "-o",
            out / IPC,
            Path("pcb") / (NAME + ".kicad_pcb"),
        ],
        check=True,
        capture_output=True,
        timeout=90,
    )
    target = out / "review-only.zip"
    contents = {n: p.read_bytes() for n, p in sources.items()}
    require(all(contents.values()), "Empty file in review archive")
    with ZipFile(target, "w", compression=ZIP_DEFLATED) as z:
        for n, data in contents.items():
            z.writestr(n, data)
    with ZipFile(target) as z:
        require(
            z.namelist() == list(contents) and z.testzip() is None,
            "Archive directory or CRC mismatch",
        )
        for n, data in contents.items():
            require(z.read(n) == data, f"Archive content mismatch {n}")
        z.extractall(root)
    contents[target.name] = target.read_bytes()
    (out / "factory.sha256").write_text(
        "".join(
            f"{hashlib.sha256(data).hexdigest()}  {n}\n" for n, data in contents.items()
        )
    )
    return f"{len(sources)} files reopened from review-only.zip with CRC and SHA-256 manifest."


def read_layers(root, names, thickness, pcb):
    job = json.loads((root / JOB).read_text())
    general = job["GeneralSpecs"]
    project = general["ProjectId"]
    pid = (NAME, project["GUID"], project["Revision"])
    require(
        project["Name"] == NAME
        and general["LayerNumber"] == len(names)
        and general["BoardThickness"] == thickness,
        "Wrong project, board thickness or copper layer count",
    )
    stack = job["MaterialStackup"]
    plotted = [s for s in stack if "Thickness" in s]
    require(
        math.isclose(sum(s["Thickness"] for s in plotted), thickness, abs_tol=0.00001),
        "Job mask, copper and dielectric thicknesses do not sum to board thickness",
    )
    source = [
        s
        for s in children(vals(vals(pcb, "setup"), "stackup"), "layer")
        if one(s, "thickness")
    ]
    # The original two-layer archive used KiCad's derived default. The
    # manufacturing revision specifies its pressed dielectrics explicitly.
    if source or len(names) == 4:
        require(len(source) == len(plotted), "Job and board stackup counts differ")
        for a, b in zip(source, plotted):
            require(
                one(a, "thickness") == b["Thickness"],
                f"Job thickness mismatch at {a[1]}",
            )
            if a[1].startswith("dielectric"):
                require(
                    b["Type"] == "Dielectric"
                    and one(a, "material") == b["Material"]
                    and one(a, "epsilon_r") == float(b["DielectricConstant"])
                    and one(a, "loss_tangent") == float(b["LossTangent"]),
                    f"Job material or dielectric data mismatch at {a[1]}",
                )
    require(
        [s["Name"] for s in stack if s["Type"] == "Copper"] == names,
        "Stackup order differs from board",
    )
    # Job and X2 names are slightly different, including mask case.
    roles = {
        "Profile": ("Edge.Cuts", "Profile,NP"),
        "SolderPaste,Top": ("F.Paste", "Paste,Top"),
        "SolderMask,Top": ("F.Mask", "Soldermask,Top"),
        "SolderMask,Bot": ("B.Mask", "Soldermask,Bot"),
    }
    for i, name in enumerate(names, 1):
        side = "Top" if i == 1 else "Bot" if i == len(names) else "Inr"
        key = f"Copper,L{i},{side}"
        roles[key] = (name, key)
    require(
        Counter(e["FileFunction"] for e in job["FilesAttributes"])
        == Counter(roles.keys()),
        "Layer set does not match the single-sided assembly and no-legend plotting plan",
    )
    layers = {}
    for e in job["FilesAttributes"]:
        name, func = roles[e["FileFunction"]]
        neg = "Negative" if name.endswith(".Mask") else "Positive"
        layer = parse(cam.GerberFile, root / e["Path"])
        attrs = layer.file_attrs
        age = (
            datetime.fromisoformat(job["Header"]["CreationDate"])
            - datetime.fromisoformat(attrs[".CreationDate"][0])
        ).total_seconds()
        require(
            layer.import_settings.unit == cam.MM
            and attrs[".SameCoordinates"] == ("Original",)
            and attrs[".ProjectId"] == pid
            and abs(age) < 30
            and e["FilePolarity"] == neg
            and attrs.get(".FilePolarity") == (None if name == "Edge.Cuts" else (neg,))
            and ",".join(attrs[".FileFunction"]) == func
            and layer.objects,
            f"{name} units, origin, project, timestamp, polarity, side or file function",
        )
        layers[name] = layer
    return job, layers


def board_profile(layer, pcb, job, layout):
    lines = []
    for obj in layer.objects:
        if type(obj).__name__ != "Line":
            raise ValueError("Only line-segment profiles supported")
        require(
            obj.polarity_dark and abs(obj.aperture.diameter - 0.05) < 1e-8,
            "Unexpected outline stroke or polarity",
        )
        lines.append([(obj.x1, obj.y1), (obj.x2, obj.y2)])
    edge = sh.line_merge(sh.MultiLineString(lines))
    require(edge.is_ring, "Board profile must form one closed nonintersecting ring")
    source = sh.MultiLineString(
        [
            [pos(i, "start"), pos(i, "end")]
            for i in children(pcb, "gr_line")
            if one(i, "layer") == "Edge.Cuts"
        ]
    )
    require(
        edge.hausdorff_distance(source) < 2e-6
        and abs(edge.length - source.length) < 1e-5,
        "Board and plot profile centerlines differ",
    )
    (path,) = layout.outline(manifold3d).to_polygons()
    datum = sh.Polygon([(x + 100, -100 - y) for x, y in path])
    require(
        edge.hausdorff_distance(datum.boundary) < 0.00002,
        "Plot and layout.py outlines differ",
    )
    x, y, X, Y = edge.bounds
    sizes = job["GeneralSpecs"]["Size"]
    require(
        max(abs(sizes["X"] - (X - x + 0.05)), abs(sizes["Y"] - (Y - y + 0.05))) < 0.001,
        "Job size including stroke differs from cut profile",
    )
    return sh.Polygon(edge)


def mechanical_drills(layout, pads):
    actual = []
    for p in pads:
        if p.hole and p.ref != "VIA":
            _, a, b, d = p.hole
            actual.append(
                (
                    p.center[0] - 100,
                    -p.center[1] - 100,
                    d + abs(a[0] - b[0]),
                    d + abs(a[1] - b[1]),
                )
            )

    def normalize(seq):
        return Counter(tuple(round(x, 3) for x in row) for row in seq)

    require(
        normalize(actual) == normalize(layout.drills()),
        "PCB post, terminal, stake or alignment holes differ from layout.py",
    )
    return f"{len(actual)} component cutouts match CAD positions, dimensions and orientation."


def land_set(lands, name):
    all_layers = "*." + name.split(".")[-1]
    return [p.metal for p in lands if name in p.layers or all_layers in p.layers]


def copper_match(name, shape, pcb, lands):
    if children(pcb, "arc"):
        raise ValueError("Unimplemented routed arc comparison")
    tracks = [
        stroke(pos(t, "start"), pos(t, "end"), one(t, "width"))
        for t in children(pcb, "segment")
        if one(t, "layer") == name
    ]
    zones = [
        sh.Polygon([(p[1], -p[2]) for p in children(vals(f, "pts"), "xy")]).buffer(0)
        for z in children(pcb, "zone")
        for f in children(z, "filled_polygon")
        if one(f, "layer") == name
    ]
    metal = land_set([p for p in lands if not p.hole or p.hole[0]], name)
    expected = sh.union_all(metal + tracks + zones)
    diff = shape.symmetric_difference(expected).area
    require(diff < 1e-5, f"{name} copper differs from source by {diff:.7g} mm²")
    return f"{len(metal)} lands, {len(tracks)} segments, {len(zones)} filled contours. Residual {diff:.2g} mm²."


def apertures(layers, lands, cu):
    for p in lands:
        if p.hole:
            require(
                ("*.Mask" in p.layers) == (p.ref != "VIA")
                and "F.Paste" not in p.layers,
                f"{p.ref}.{p.pin} unexpected drilled land aperture",
            )
        else:
            require(
                "F.Mask" in p.layers
                and ("F.Paste" in p.layers) == (not p.ref.startswith("TP")),
                f"{p.ref}.{p.pin} unexpected SMT or probe aperture",
            )
    widths = []
    counts = []
    margin = []
    vias = sh.union_all([stroke(*p.hole[1:]) for p in lands if p.ref == "VIA"])
    for name, side in [("F.Mask", 0), ("B.Mask", -1), ("F.Paste", 0)]:
        layer = layers[name]
        image = artwork(layer)
        pads = land_set(lands, name)
        require(
            image.symmetric_difference(sh.union_all(pads)).area < 1e-5
            and len(layer.objects) == len(pads),
            f"{name} aperture inventory or geometry differs from source",
        )
        parts = sh.get_parts(image)
        require(len(parts) == len(pads), f"{name} merged or missing apertures")
        counts.append(f"{name} {len(parts)}")
        if name.endswith("Mask"):
            widths.append(
                min(a.distance(b) for i, a in enumerate(parts) for b in parts[:i])
            )
            margin.append(vias.distance(image))
        else:
            require(image.difference(cu[side]).area < 1e-5, "Paste over bare substrate")
            require(
                image.difference(artwork(layers["F.Mask"])).area < 1e-5,
                "Paste under mask",
            )
    detail = f"{', '.join(counts)}. Minimum mask web {min(widths):.4f} mm and via drill to opening {min(margin):.4f} mm."
    require(
        min(widths) >= 0.1016 - 1e-6 and min(margin) > 0,
        detail + " Need 4 mil green webs and tented vias or process review.",
    )
    return detail


def placements(parts, bom, smt):
    attrs = {r: set(map(str, vals(fp, "attr"))) for r, fp in parts.items()}
    factory = {
        r for r, a in attrs.items() if "smd" in a and "exclude_from_pos_files" not in a
    }
    included = {r for r, a in attrs.items() if "exclude_from_bom" not in a}
    require(
        included - factory == {"SW1", "SW2"} and factory <= included,
        "Only two hand-fitted switches expected",
    )
    require(
        Counter(r["Reference"] for r in bom) == Counter(included),
        "BOM duplicate, missing, excluded or unknown references",
    )
    require(
        Counter(r["Ref"] for r in smt) == Counter(factory),
        "SMT duplicate, missing, excluded or unknown references",
    )
    for row in bom + smt:
        mounted = "Ref" in row
        ref = row["Ref" if mounted else "Reference"]
        fp = parts[ref]
        value = next(p[2] for p in children(fp, "property") if p[1] == "Value")
        require(
            row["Val" if mounted else "Value"] == value
            and row["Package" if mounted else "Footprint"]
            == (fp[1].split(":")[-1] if mounted else fp[1]),
            f"{ref} package/value",
        )
        if mounted:
            x, y = pos(fp, "at")
            angle = (vals(fp, "at") + [0])[2]
            require(
                one(fp, "layer") == "F.Cu"
                and row["Side"] == "top"
                and math.dist((x, y), (float(row["PosX"]), float(row["PosY"])))
                < 0.000002,
                f"{ref} centroid or board side",
            )
            require(
                abs(math.remainder(float(row["Rot"]) - angle, 360)) < 0.00001
                and (ref != "BT1" or angle == -30),
                f"{ref} rotation",
            )
    return f"{len(included)} BOM, {len(factory)} top placements including BT1 at −30°, SW1/SW2 hand-fitted."


def tables(root):
    def read(name, header):
        with (root / name).open(newline="") as f:
            reader = csv.DictReader(f)
            require(reader.fieldnames == header.split(","), f"{name} columns")
            rows = list(reader)
            require(
                all(None not in row and all(row.values()) for row in rows),
                f"{name} malformed rows",
            )
            return rows

    return read("bom.csv", "Reference,Value,Footprint"), read(
        "smt.csv", "Ref,Val,Package,PosX,PosY,Rot,Side"
    )


def copper_rules(pcb, cu, faces, groups, profile, job):
    widths = [one(t, "width") for t in children(pcb, "segment")]
    thickness = [
        s["Thickness"] for s in job["MaterialStackup"] if s["Type"] == "Copper"
    ]
    if any(abs(t - 0.035) > 0.00001 for t in thickness):
        raise ValueError(
            f"Process profile covers only 35 µm finished copper, received {thickness}"
        )
    require(all(profile.covers(layer) for layer in cu), "Copper beyond board profile")
    edge = min(layer.distance(profile.boundary) for layer in cu)
    spaces = []
    residual = []
    for side, polys in enumerate(faces):
        outer = side in (0, len(faces) - 1)
        # Skip air gaps within the same net and compare the actual different-net islands.
        nearest = min(
            (
                a.distance(b)
                for j, a in enumerate(polys)
                for k, b in enumerate(polys[:j])
                if groups[side, j] != groups[side, k]
            ),
            default=math.inf,
        )
        if not outer:
            residual.append(f"{cu[side].area / profile.area:.1%}")
        require(
            nearest >= (0.1524 if outer else 0.127) - 1e-5,
            f"Layer {side + 1} spacing {nearest:.4f} mm outside 1 oz profile",
        )
        spaces.append(f"{nearest:.4f}")
    require(
        edge >= 0.25 - 1e-5 and min(widths) >= 0.127,
        f"Edge clearance {edge:.4f} mm or conductor {min(widths):.3f} mm below 1 oz profile",
    )
    return (
        f"Minimum trace {min(widths):.3f} mm, spacing {', '.join(spaces)} mm, edge {edge:.4f} mm."
        + (f" Inner copper retained {', '.join(residual)}." if residual else "")
    )


def drill_rules(holes, cu, profile, thickness):
    rings = {True: [], False: []}
    voids = []
    gaps = []
    npth = []
    inner = []
    for plated, a, b, dia in holes:
        hole = stroke(a, b, dia)
        via = dia <= 0.45
        require(
            0.2 <= dia <= 6 and thickness / dia <= 8,
            f"Drill diameter or aspect ratio at {a}",
        )
        require(profile.covers(hole), f"Drill breaks board edge at {a}")
        if a != b:
            require(
                dia >= (0.5 if plated else 0.8) and math.dist(a, b) + 1e-6 >= dia,
                f"Slot width or length at {a}",
            )
        for other, other_via in voids:
            gaps.append(hole.distance(other))
            require(
                gaps[-1] >= (0.2794 if via and other_via else 0.4064) - 0.0001,
                f"Hole spacing at {a} is {gaps[-1]:.4f} mm",
            )
        voids.append((hole, via))
        for i, layer in enumerate(cu):
            if not plated:
                npth.append(hole.distance(layer))
            elif 0 < i < len(cu) - 1 and not layer.intersects(hole):
                inner.append(hole.distance(layer))
            else:
                require(
                    layer.covers(hole), f"Incomplete annulus on layer {i + 1} at {a}"
                )
                rings[via].append(hole.distance(layer.boundary))
    detail = (
        f"Nominal minimum rings via {min(rings[True]):.3f}, component {min(rings[False]):.3f} mm. "
        f"Drill gap {min(gaps):.3f}, NPTH to metal {min(npth):.3f} mm, maximum aspect {thickness / min(h[-1] for h in holes):.2f}."
    )
    require(
        min(rings[True] + rings[False]) >= 0.15 - 0.0001
        and min(npth) >= 0.25 - 0.0001
        and min(inner, default=1) >= 0.1778 - 0.0001,
        detail,
    )
    return detail


def antenna(parts, lands, cu, profile, layout):
    u1 = parts["U1"]
    x, y = pos(u1, "at")
    require(
        (vals(u1, "at") + [0])[2] == 0
        and math.dist((x - 100, -y - 100), layout.RADIO) < 1e-5,
        "Unexpected radio orientation or datum",
    )
    keep = sh.box(x - 9, y, x + 9, profile.bounds[3] + 1)
    allowed = [
        p for p in lands if p.ref == "U1" and p.pin in {str(n) for n in range(65, 79)}
    ]
    require(
        len(allowed) == 14 and all("MECH" in p.net for p in allowed),
        "Antenna exception must consist only of U1 mechanical pads 65–78",
    )
    pads = sh.union_all([p.metal for p in allowed])
    for index, layer in enumerate(cu):
        violation = (layer.difference(pads) if index == 0 else layer).intersection(keep)
        require(
            violation.area < 1e-6,
            f"Layer {index + 1} metal under antenna {violation.area:.6f} mm² at {violation.bounds}",
        )
    require(
        all(not keep.intersects(stroke(*p.hole[1:])) for p in lands if p.hole),
        "Drill in radio exclusion",
    )
    cell = keep.distance(sh.Point(100, -100)) - 10
    require(cell > 0, "Nominal cell overlaps antenna exclusion")
    return (
        f"18 mm copper exclusion checked through edge on {len(cu)} layers, 14 U1 mechanical exceptions. "
        f"Centered 20 mm cell clears by {cell:.3f} mm before tolerances."
    )


def purchase_table(root, bom, smt):
    source = Path("pcb/parts.csv")
    path = root / "purchasing.csv"
    if not source.exists() and not path.exists():
        raise ValueError("Archived design has no purchasing list or part drawing")
    require(
        path.is_file() and source.is_file(),
        "Both pcb/parts.csv and purchasing.csv required",
    )
    with source.open(newline="") as f:
        parts = {}
        for item in csv.DictReader(f):
            for ref in item["References"].split():
                require(ref not in parts, f"Duplicate {ref} in parts.csv")
                parts[ref] = item
    with path.open(newline="") as f:
        items = list(csv.DictReader(f))
    assembly = {item["Reference"]: item for item in bom}
    mounted = {item["Ref"] for item in smt}
    require(set(parts) == set(assembly), "Parts register and BOM designators differ")
    fitted = [item for item in items if item["Process"] != "separate"]
    with Path("cad/materials.csv").open(newline="") as f:
        materials = list(csv.DictReader(f))
    separate = [i for i in items if i["Process"] == "separate"]
    cells = [i for i in separate if i["Reference"] == "Cell"]
    require(
        len(cells) == 1 and cells[0]["Qty"] == "2" and cells[0]["MPN"] == "CR2032",
        "Expected two separately purchased CR2032 cells",
    )
    observed = Counter(
        (i["Reference"], int(i["Qty"]), i["Note"]) for i in separate if i not in cells
    )
    planned = Counter(
        (i["item"], 2 * int(i["qty"]), i["description"]) for i in materials
    )
    require(
        observed == planned,
        "Separate hardware differs from two copies of cad/materials.csv",
    )
    require(
        Counter(item["Reference"] for item in fitted) == Counter(assembly.keys()),
        "Duplicate, extra or missing electronic order lines",
    )
    require(
        all(
            item["Reference"] not in assembly
            for item in items
            if item["Process"] == "separate"
        ),
        "PCB component listed as separate item",
    )
    for item in fitted:
        ref = item["Reference"]
        spec = parts[ref]
        process, count = ("factory", 3) if ref in mounted else ("manual", 2)
        require(
            item["Process"] == process and int(item["Qty"]) == count,
            f"{ref} process or quantity",
        )
        for k in ("Value", "Manufacturer", "MPN", "Rating", "Height_mm", "Note"):
            require(
                item[k].strip() and item[k] == spec[k],
                f"{ref} purchasing {k} differs from part register",
            )
        require(
            item["Value"] == assembly[ref]["Value"]
            and item["Footprint"] == assembly[ref]["Footprint"]
            and item["Footprint"].split(":")[-1] == spec["Package"]
            and 0 < float(item["Height_mm"]) < 100,
            f"{ref} purchasing value, package or height",
        )
    return f"{len(fitted)} designators match the purchasing register, BOM and order quantities. {len(items) - len(fitted)} separate lines."


def under_module(parts, lands, layers):
    origin = pos(parts["U1"], "at")
    footprint = sh.box(origin[0] - 4, origin[1] - 4, origin[0] + 4, origin[1] + 4)
    drills = sh.union_all(
        [
            stroke(*p.hole[1:])
            for p in lands
            if p.ref == "VIA" and p.metal.intersects(footprint)
        ]
    )
    require(not drills.is_empty, "Unexpected absence of vias at U1")
    margins = [artwork(layers[name]).distance(drills) for name in ("F.Mask", "B.Mask")]
    require(min(margins) > 0.1, "Via drill too close to mask opening at U1")
    return (
        f"{len(sh.get_parts(drills))} vias at U1. Minimum drill to top/bottom mask aperture "
        f"{margins[0]:.4f}/{margins[1]:.4f} mm. Physical coverage needs process confirmation."
    )


def reduced_lga(parts, lands, names):
    """Independent reduced-pad geometry from ISP1807 R19 §§4.1–4.3.

    Coordinates are the top-view drawing turned 180° for this assembly.
    Compare the detailed figure, retaining 0.375/0.775 dimensions rather
    than rounding them to the generic 0.4/0.8 values from the prose.
    """
    x, y = pos(parts["U1"], "at")
    expected = {}

    def expect(pin, dx, dy, w, h):
        expected[str(pin)] = sh.box(
            x + dx - w / 2, y - dy - h / 2, x + dx + w / 2, y - dy + h / 2
        )

    for number, sx, sy in ((1, 1, 1), (31, -1, 1), (68, 1, -1), (75, -1, -1)):
        expect(number, sx * 3.4875, sy * 3.4875, 0.775, 0.775)
    for n, sx in ((7, 1), (25, -1)):
        expect(n, sx * 3.4875, 0.4, 0.775, 0.8)
    for n, dx in zip(range(8, 25, 2), range(4, -5, -1)):
        expect(n, dx * 0.65, 0.2, 0.4, 0.375)
    for n, dx in ((13, 0.975), (21, -1.625), (23, -2.275)):
        expect(n, dx, 0.85, 0.4, 0.4)
    for n, xside, row in ((6, 1, 2), (26, -1, 2), (28, -1, 3), (30, -1, 4)):
        expect(n, xside * 3.7, row * 0.65, 0.375, 0.4)
    expect(32, -2.6, 3.7, 0.4, 0.375)
    if len(names) == 4:
        expect(36, -1.3, 3.7, 0.4, 0.375)
    for i in range(3):
        expect(65 + i, 3.7, -0.55 - i, 0.375, 0.4)
        expect(78 - i, -3.7, -0.55 - i, 0.375, 0.4)
    for i in range(6):
        expect(69 + i, 2.5 - i, -3.7, 0.4, 0.375)
    mounted = [p for p in lands if p.ref == "U1"]
    require(
        Counter(p.pin for p in mounted) == Counter(expected.keys()),
        "Unexpected reduced ISP1807 land selection",
    )
    for p in mounted:
        require(
            expected[p.pin].symmetric_difference(p.metal).area < 1e-6,
            f"U1.{p.pin} location or dimensions",
        )
    return f"{len(mounted)} U1 pads match the detailed drawing, including all 14 antenna-side mechanical lands."
