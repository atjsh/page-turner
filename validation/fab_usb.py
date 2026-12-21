"""Check the Page Turner data pair and a uniform cross section using atlc."""

import csv
import json
import math
import re
import shutil
import subprocess
import tempfile
from collections import defaultdict
from copy import deepcopy
from pathlib import Path

import numpy as np
import sexpdata
import shapely as sh
from fab_geometry import children, one, pos, require
from PIL import Image


def solve(executable, path, width, gap, h, cu, dk, mask, side, pitch):
    """Odd half-circuit with a virtual ground at the pair symmetry plane."""
    xmax = max(1.0, h)
    xs = np.arange(0, 4 * int(xmax / (4 * pitch)) + 4) * pitch
    ys = np.arange(round(h / pitch), -int(1.0 / pitch), -1) * pitch
    y, x = np.meshgrid(ys, xs, indexing="ij")
    rgb = np.full(x.shape + (3,), 255, dtype="uint8")
    # Uniform mask over the dielectric and conformal cover over etched copper.
    left = gap / 2
    right = left + width
    rails = ((x >= left - 1e-7) & (x <= right + 1e-7)) | (x >= side + right - 1e-7)
    base = (y <= 1e-7) & (y >= -cu - 1e-7) & rails
    rgb[y > 1e-7] = [18, 52, 86]
    rgb[y <= 1e-7] = [255, 255, 255]
    if mask:
        rgb[(y <= 1e-7) & (y >= -mask - 1e-7)] = [101, 67, 33]
        rgb[rails & (y <= 1e-7) & (y >= -cu - mask - 1e-7)] = [101, 67, 33]
    rgb[base] = [255, 0, 0]
    rgb[base & (x > right + 1e-7)] = [0, 255, 0]
    rgb[:, -1] = rgb[-1, :] = rgb[:, 0] = rgb[0, :] = [0, 255, 0]
    Image.fromarray(rgb).save(path)
    args = [executable, "-s", "-S", "-c", "0.00005", "-d", f"123456={dk}"]
    if mask:
        args += ["-d", "654321=3.7"]
    r = subprocess.run(
        args + [path], capture_output=True, text=True, check=True, timeout=60
    )
    match = re.search(r"Zo=\s*([0-9.]+) Ohms", r.stdout)
    if not match or r.stderr.strip():
        raise ValueError(f"Unexpected atlc result {r.stdout} {r.stderr}")
    return 2 * float(match.group(1))


def pair_geometry(pcb, lands):
    pads = {(p.ref, p.pin): p for p in lands}
    paths = []
    pair = [pads["U1", p].net for p in ("8", "10")]
    for net, keys in zip(pair, (("8", "6"), ("10", "7"))):
        module, row = keys
        drivers = [pads["U1", module], pads["J1", "A" + row], pads["J1", "B" + row]]
        require(
            net and all(p.net == net for p in drivers),
            f"USB pin mismatch U1.{module} and J1 A/B{row}",
        )
        tracks = [t for t in children(pcb, "segment") if one(t, "net") == net]
        require(
            tracks and all(one(t, "layer") == "F.Cu" for t in tracks),
            f"{net} missing or routed off top",
        )
        widths = {one(t, "width") for t in tracks}
        require(
            len(widths) == 1 and not any(p.net == net and p.hole for p in lands),
            f"{net} nonuniform width or via",
        )
        lines = sh.union_all(
            [sh.LineString([pos(t, "start"), pos(t, "end")]) for t in tracks]
        )
        trunk = max(sh.get_parts(lines), key=lambda l: l.length)
        for p in lands:
            if p.net == net:
                require(
                    sh.Point(p.center).distance(lines) < 0.00001,
                    f"{p.ref}.{p.pin} not centered on routed pair",
                )
        paths.append((lines, trunk, widths.pop(), drivers))
    return paths


def trunk_geometry(paths):
    (_a, ta, w, _), (_b, tb, other, _) = paths
    require(abs(other - w) < 1e-7, "Mismatched pair widths")
    require(
        abs(ta.bounds[0] - ta.bounds[2]) + abs(tb.bounds[0] - tb.bounds[2]) < 1e-6
        and min(ta.bounds[3], tb.bounds[3]) - max(ta.bounds[1], tb.bounds[1]) >= 10,
        "Expected parallel vertical trunk, ≥10 mm",
    )
    return w, round(ta.distance(tb) - w, 6)


def routed_lengths(lines, drivers):
    def key(pt):
        return tuple(round(v, 6) for v in pt)

    graph = defaultdict(dict)
    for line in sh.get_parts(lines):
        for a, b in zip(line.coords, list(line.coords)[1:]):
            graph[key(a)][key(b)] = graph[key(b)][key(a)] = math.dist(a, b)
    start, *ends = [key(p.center) for p in drivers]
    require(
        all(node in [start, *ends] for node, edges in graph.items() if len(edges) == 1),
        "Additional USB branch",
    )
    # Once noded at crossings and T-junctions, the two connector paths form a tree.
    dist = {start: 0.0}
    queue = [start]
    while queue:
        a = queue.pop()
        for b, length in graph[a].items():
            if b not in dist:
                dist[b] = dist[a] + length
                queue.append(b)
    require(
        len(dist) == len(graph)
        and sum(map(len, graph.values())) == 2 * (len(dist) - 1)
        and all(p in dist for p in ends),
        "Disjoint or cyclic USB routing",
    )
    return [dist[p] for p in ends]


def routing(paths):
    lengths = [routed_lengths(line, drivers) for line, _, _, drivers in paths]
    width, gap = trunk_geometry(paths)
    dp, dm = [t[0] for t in paths]
    clear = dp.distance(dm) - width
    skew = max(abs(a - b) for a, b in zip(*lengths))
    stub = max(t[0].length - min(ls) for t, ls in zip(paths, lengths))
    # A proximity screen, not an EM estimate of coupling around bends.
    isolated = [
        line.difference(other.buffer(width + gap + 0.05)).length
        for line, other in ((dp, dm), (dm, dp))
    ]
    desc = " ".join(
        f"{row} D+/D− {a:.2f}/{b:.2f}" for row, (a, b) in zip("AB", zip(*lengths))
    )
    desc += (
        f" mm. Width/gap {width:.3f}/{gap:.3f} mm, minimum gap {clear:.3f}, max skew {skew:.2f},"
        f" longest unused branch {stub:.2f}, outside nominal spacing +50 µm {isolated[0]:.2f}/{isolated[1]:.2f} mm."
    )
    require(
        skew <= 3.81 and stub < 5.08 and clear >= 0.28 - 1e-6 and max(isolated) < 5,
        desc,
    )
    return desc


def exercise_pair_rule(pcb, paths, cli):
    require(
        [p[-1][0].net for p in paths] == ["/USB_P", "/USB_N"],
        "Expected /USB_P and /USB_N for differential routing",
    )
    require(
        trunk_geometry(paths) == (0.2, 0.3),
        "Designed pair should have 0.20 mm width and 0.30 mm edge gap",
    )
    copy = deepcopy(pcb)
    widened = set()
    for t in children(copy, "segment"):
        net = one(t, "net")
        if (
            net in ("/USB_P", "/USB_N")
            and math.dist(pos(t, "start"), pos(t, "end")) > 10
        ):
            children(t, "width")[0][1] = 0.24
            widened.add(net)
    require(len(widened) == 2, "No parallel trunk for rule exercise")
    with tempfile.TemporaryDirectory() as work:
        board = Path(work) / "page-turner.kicad_pcb"
        for ext in (".kicad_pro", ".kicad_dru"):
            source = Path("pcb") / board.with_suffix(ext).name
            require(source.is_file(), f"Missing {source}")
            shutil.copy(source, board.with_suffix(ext))
        board.write_text(sexpdata.dumps(copy))
        report = Path(work) / "drc.json"
        subprocess.run(
            [
                cli,
                "pcb",
                "drc",
                "--format",
                "json",
                "--all-track-errors",
                "-o",
                report,
                board,
            ],
            check=True,
            capture_output=True,
            timeout=90,
        )
        faults = json.loads(report.read_text())["violations"]
        for rule in ("track_width", "diff_pair_gap_out_of_range"):
            hits = [f for f in faults if f["type"] == rule and f["severity"] == "error"]
            require(
                all(n in str(hits) for n in widened),
                f"KiCad did not detect injected {rule} on both data nets",
            )
    return "Disposable 0.24 mm trunks and 0.26 mm gap triggered KiCad width and differential-gap errors for both USB nets."


def return_path(paths, faces, groups):
    names = {
        name
        for (layer, i), name in groups.items()
        if layer == 1 and name.lstrip("/") == "GND"
    }
    require(len(names) == 1, "No unique GND plane on layer 2")
    ground = sh.union_all([p for i, p in enumerate(faces[1]) if groups[1, i] in names])
    issues = []
    margins = []
    for lines, _, w, drivers in paths:
        track = lines.buffer(w / 2)
        margins.append(track.distance(ground.boundary))
        void = track.difference(ground)
        if void.area > 1e-7:
            crossings = []
            for i, p in enumerate(faces[1]):
                if groups[1, i] not in names and track.intersects(p):
                    for overlap in sh.get_parts(lines.intersection(p)):
                        crossings.append(f"{groups[1, i]} Y={-overlap.centroid.y:.2f}")
            issues.append(
                f"{drivers[0].net} missing {void.area:.4f} mm², {', '.join(sorted(set(crossings)))}"
            )
    require(not issues, "Ground gaps under traces on layer 2. " + " | ".join(issues))
    return f"Layer 2 ground covers both trace widths. Minimum D+/D− edge margins {margins[0]:.4f}/{margins[1]:.4f} mm before registration error."


def section_sweep(out, tools, paths, job, faces, groups):
    width, gap = trunk_geometry(paths)
    stack = job["MaterialStackup"]
    dielectric = next(s for s in stack if s["Type"] == "Dielectric")
    h = dielectric["Thickness"]
    dk = float(dielectric.get("DielectricConstant", "4.2"))
    copper = next(s["Thickness"] for s in stack if s["Type"] == "Copper")
    mask = next(s["Thickness"] for s in stack if s["Type"] == "SolderMask")
    ground = sh.union_all(
        [p for i, p in enumerate(faces[0]) if groups[0, i].lstrip("/") == "GND"]
    )
    side = min(t[1].distance(ground) for t in paths) - width / 2
    require(side >= 0.15 - 1e-6, f"Ground beside USB trunk at {side:.4f} mm")
    # Keep pitch constant during the etch sensitivity cases. Side gap shrinks
    # when both the traces and side pours grow. Round to the 5 µm drawing grid.
    clearance = round(side / 0.005) * 0.005
    nominal = (width, gap, h, copper, dk)
    cases = [
        ("bare", *nominal, 0, math.inf),
        ("masked", *nominal, mask, math.inf),
        ("nominal", *nominal, mask, clearance),
    ]
    for sign in (-1, 1):
        dw = sign * round(width * 0.1 / 0.005) * 0.005
        dh = sign * round(h * 0.1 / 0.005) * 0.005
        cases.append(
            (
                f"etch {sign:+d}",
                width + dw,
                gap - dw,
                h,
                copper,
                dk,
                mask,
                clearance - dw,
            )
        )
        cases.append(
            (
                f"combined {sign:+d}",
                width + dw,
                gap - dw,
                h - dh,
                copper + sign * 0.005,
                dk + sign * 0.2,
                mask + sign * 0.005,
                clearance - dw if sign > 0 else math.inf,
            )
        )
    # KiCad's coupled-microstrip solver does not include the mask or side fills.
    text = "".join(" ".join(map(str, case[1:6])) + "\n" for case in cases)
    bare = subprocess.run(
        [tools / "kicad-z/calc"],
        input=text,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    analytic = [float(r) for r in bare.stdout.splitlines()]
    folder = out / "impedance"
    folder.mkdir(exist_ok=True)
    pitch = 0.005 if h < 0.5 else 0.02
    rows = []
    for index, (case, z) in enumerate(zip(cases, analytic, strict=True)):
        result = solve(
            tools / "atlc/bin/atlc", folder / f"{index}.bmp", *case[1:], pitch
        )
        rows.append((*case, pitch, z, result))
    # Refine the mesh on the nominal geometry. At the thick two-layer
    # baseline the calculation is only a coarse illustration of a broken return.
    case = cases[2]
    refined = solve(tools / "atlc/bin/atlc", folder / "fine.bmp", *case[1:], pitch / 2)
    rows.append(("refined", *case[1:], pitch / 2, analytic[2], refined))
    with (folder / "sections.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(
            [
                "case",
                "width_mm",
                "gap_mm",
                "dielectric_mm",
                "copper_mm",
                "dk",
                "mask_mm",
                "side_mm",
                "grid_mm",
                "KiCad_bare_ohm",
                "atlc_ohm",
            ]
        )
        writer.writerows(rows)
    results = [r[-1] for r in rows]
    desc = (
        f"{width:.3f}/{gap:.3f} mm, dielectric {h:.3f} mm Dk {dk:g}. "
        f"KiCad/atlc bare {analytic[0]:.1f}/{results[0]:.1f} Ω. "
        f"atlc masked near {side:.3f} mm side ground {results[2]:.1f} Ω, finer grid {refined:.1f} Ω. "
        f"Masked sensitivity {min(results[1:]):.1f}–{max(results[1:]):.1f} Ω. Uniform sections only."
    )
    require(
        76.5 <= refined <= 103.5
        and 76.5 <= analytic[0] <= 103.5
        and abs(refined - results[2]) < 4,
        desc,
    )
    return desc
