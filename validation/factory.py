"""Offline checks on the exact manufacturing review bundle. See factory.md."""

import json
import os
import re
import sys
import tempfile
import traceback
from copy import copy
from dataclasses import replace
from pathlib import Path

import fab_cam as fab
import fab_review as proof
import fab_usb as usb
import gerbonara as cam
import shapely as sh
from fab_geometry import (
    Defect,
    artwork,
    compare_drills,
    connectivity,
    design,
    drill_file,
    ipc_pads,
    islands,
    one,
    parse,
    require,
    vals,
)


def must_reject(fn, reason, *args):
    try:
        fn(*args)
    except Defect as exc:
        require(reason in str(exc), f"Unexpected failure from {fn.__name__} ({exc})")
        return
    raise Defect(f"{fn.__name__} accepted injected defect {reason}")


def cam_faults(root, cu, holes, probes, paths, pads):
    # Edit copies of the actual input files and repeat CAM extraction. The
    # board, IPC fixture and all files in the archive stay byte-identical.
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp)
        original = (root / fab.DRILLS[0]).read_text()
        edited, n = re.subn(
            r"G00X[^\n]+\nM15\nG01X[^\n]+\nM16\nG05\n", "", original, count=1
        )
        require(n == 1, "No routed slot to exercise")
        path = copy / "no-slot.drl"
        path.write_text(edited)
        missing = drill_file(path, True, len(cu)) + [h for h in holes if not h[0]]
        must_reject(compare_drills, "Drill differences", pads, missing)
        original = (root / "page-turner-F_Cu.gtl").read_text()
        require(
            "%FSLAX46Y46*%" in original and original.strip().endswith("M02*"),
            "Unknown plot precision",
        )
        a, b = (p[1] for p in paths)
        y = (min(a.bounds[3], b.bounds[3]) + max(a.bounds[1], b.bounds[1])) / 2

        def coordinate(x):
            return f"X{round(x * 1e6)}Y{round(y * 1e6)}"

        x1 = coordinate(a.bounds[0])
        x2 = coordinate(b.bounds[0])
        for name, defect, reason in (
            ("bridge", f"%LPD*%\n{x1}D02*\n{x2}D01*", "shorts [["),
            ("cut", f"%LPC*%\n{x1}D03*", "Open nets ['"),
        ):
            path = copy / f"{name}.gtl"
            path.write_text(
                original.replace(
                    "M02*", f"%ADD998C,0.280000*%\nG01*\nD998*\n{defect}\nM02*"
                )
            )
            bad = artwork(parse(cam.GerberFile, path))
            must_reject(connectivity, reason, [bad, *cu[1:]], holes, probes)
    # A plated hit and adjacent unplated hit have identical outer land geometry.
    # The clear middle layer is an antipad. Only the plated barrel may link faces.
    pads = sh.union_all([sh.box(i - 1, -1, i + 1, 1) for i in [0, 3]])
    layers = [pads, sh.box(6, 6, 7, 7), pads]
    _, trees, find = islands(
        layers, [(True, (0, 0), (0, 0), 0.4), (False, (3, 0), (3, 0), 0.4)]
    )
    for x in [0, 3]:
        ids = [find((i, int(trees[i].query(sh.Point(x + 0.4, 0))[0]))) for i in [0, 2]]
        require(
            (ids[0] == ids[1]) == (x == 0),
            "Synthetic plated, unplated or antipad test failed",
        )
    return "Re-read edited routed drill, bridged Gerber and clear-polarity cut Gerber. Plated and nearby unplated fixture stayed distinct."


def assembly_faults(parts, bom, smt):
    rotated = [
        dict(r, Rot=str(float(r["Rot"]) + 180)) if r["Ref"] == "BT1" else r for r in smt
    ]
    must_reject(fab.placements, "BT1 rotation", parts, bom, rotated)
    must_reject(fab.placements, "BOM duplicate", parts, bom + [bom[0]], smt)
    must_reject(fab.placements, "SMT duplicate", parts, bom, smt[1:])
    return "Rejected a 180° BT1 error, duplicated BOM row and missing placement."


def layout_faults(board, parts, pads, cu, layers, profile, layout):
    row = {p.pin: p.net for p in pads if p.ref == "J1" and p.pin in ("A6", "A7")}
    swapped = [
        replace(p, net=row["A6" if p.pin == "A7" else "A7"])
        if p.ref == "J1" and p.pin in row
        else p
        for p in pads
    ]
    must_reject(usb.pair_geometry, "USB pin mismatch", board, swapped)
    # Exercise an internal plane on the four-layer board and B.Cu on baseline.
    x, y = fab.pos(parts["U1"], "at")
    intruder = sh.box(x - 0.1, y + 1, x + 0.1, y + 1.2)
    modified = [cu[0], cu[1].union(intruder), *cu[2:]]
    must_reject(
        fab.antenna, "metal under antenna", parts, pads, modified, profile, layout
    )
    for key in ("F.Mask", "F.Paste"):
        layer = copy(layers[key])
        layer.objects = layer.objects[1:]
        must_reject(
            fab.apertures, key + " aperture inventory", layers | {key: layer}, pads, cu
        )
    return "Rejected swapped USB A6/A7, buried metal under U1 and missing mask and paste apertures."


def inspect(out, tools, root, report):
    sys.path.insert(0, str(Path("pcb").resolve()))
    import layout

    board, parts, pads = design(Path("pcb/page-turner.kicad_pcb"))
    require(
        layout.THICKNESS == one(vals(board, "general"), "thickness"),
        "CAD thickness differs from PCB",
    )
    names = fab.copper_layers(board)
    report("Factory archive", "pass", fab.archive(out, root))
    job, layers = fab.read_layers(root, names, layout.THICKNESS, board)
    report(
        "CAM layer registration",
        "pass",
        f"{len(layers)} Gerbers, {len(names)} copper layers with X2 attributes, mm and original origin.",
    )

    def check(name, fn, *args):
        try:
            result = fn(*args)
        except Defect as exc:
            report(name, "fail", str(exc))
        except Exception as exc:  # noqa: BLE001 - unimplemented CAM features must stop release
            report(name, "incomplete", f"{type(exc).__name__} {exc}")
            traceback.print_exc()
        else:
            report(name, "pass", result)

    bom, smt = fab.tables(root)
    check("Placement reconciliation", fab.placements, parts, bom, smt)
    check("Placement fault injections", assembly_faults, parts, bom, smt)
    if (
        len(names) == 4
        or Path("pcb/parts.csv").exists()
        or (root / "purchasing.csv").exists()
    ):
        check("Purchasing reconciliation", fab.purchase_table, root, bom, smt)
        check("Assembly drawing", proof.assembly_table, root, bom, smt, parts)
    profile = fab.board_profile(layers["Edge.Cuts"], board, job, layout)
    x, y, X, Y = profile.bounds
    report(
        "CAM profile",
        "pass",
        f"One {X - x:.2f} × {Y - y:.2f} mm closed path. Source, CAD and job including 0.05 mm stroke agree.",
    )
    holes = [
        h
        for path, plated in zip(fab.DRILLS, [True, False])
        for h in drill_file(root / path, plated, len(names))
    ]
    check("Drill registration", compare_drills, pads, holes)
    check("CAD cutout alignment", fab.mechanical_drills, layout, pads)
    probes = ipc_pads(root / fab.IPC, pads, len(names))
    report(
        "IPC-D-356 probe registration",
        "pass",
        f"{len(pads)} mapped records, {len(probes)} electrical probes.",
    )
    cu = [artwork(layers[name]) for name in names]
    for name, image in zip(names, cu):
        check(f"{name} artwork", fab.copper_match, name, image, board, pads)
    check("Mask and stencil apertures", fab.apertures, layers, pads, cu)
    check("Reduced ISP1807 pattern", fab.reduced_lga, parts, pads, names)
    check("U1 via openings", fab.under_module, parts, pads, layers)
    check("Drills and rings", fab.drill_rules, holes, cu, profile, layout.THICKNESS)
    check("Antenna exclusion", fab.antenna, parts, pads, cu, profile, layout)
    check(
        "Layout fault injections",
        layout_faults,
        board,
        parts,
        pads,
        cu,
        layers,
        profile,
        layout,
    )
    faces, groups = connectivity(cu, holes, probes)
    report(
        "Independent CAM connectivity",
        "pass",
        f"{sum(map(len, faces))} copper islands, {len(set(groups.values()))} IPC net groups after plated-barrel joins. No shorts, opens or orphan islands.",
    )
    check("Copper geometry", fab.copper_rules, board, cu, faces, groups, profile, job)
    paths = usb.pair_geometry(board, pads)
    check("Factory fault injections", cam_faults, root, cu, holes, probes, paths, pads)
    check(
        "USB rule fault injections",
        usb.exercise_pair_rule,
        board,
        paths,
        fab.kicad_cli(),
    )
    check("USB plug orientations", usb.routing, paths)
    check("USB return plane", usb.return_path, paths, faces, groups)
    check(
        "Registered CAM overlay",
        proof.overlay,
        out,
        profile,
        names,
        faces,
        groups,
        layers,
        holes,
        paths,
        parts,
    )
    check(
        "USB impedance estimate",
        usb.section_sweep,
        out,
        tools,
        paths,
        job,
        faces,
        groups,
    )
    report(
        "Production process and prototype",
        "needs hardware",
        "Confirm stack, etch tolerances and impedance coupon, mask coverage, component rings, soldered USB stakes, drawing in lieu of legend and feeder rotations with supplier. Test assembled USB and radio.",
    )


def main():
    out = Path(os.getenv("VALIDATION_OUT", "pcb/out")).resolve()
    tools = Path(os.getenv("VALIDATION_TOOLS", "var/validation")).resolve()
    out.mkdir(parents=True, exist_ok=True)
    results = []

    def report(name, status, detail):
        results.append({"name": name, "status": status, "detail": detail})
        print(status, name, detail, flush=True)

    for name in ("review-only.zip", "factory.sha256", "factory.json"):
        (out / name).unlink(missing_ok=True)
    try:
        with tempfile.TemporaryDirectory() as tmp:
            inspect(out, tools, Path(tmp), report)
    except Defect as exc:
        report("Factory prerequisite", "fail", str(exc))
    except Exception as exc:  # noqa: BLE001 - persist incomplete status for any missing prerequisite
        report("Factory prerequisite", "incomplete", f"{type(exc).__name__} {exc}")
        traceback.print_exc()
    (out / "factory.json").write_text(
        json.dumps(results, indent=2, ensure_ascii=False) + "\n"
    )
    return int(any(r["status"] in ("fail", "incomplete") for r in results))


if __name__ == "__main__":
    sys.exit(main())
