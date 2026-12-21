"""Freeze selected review evidence from two full local runs after verifying their inputs."""

import csv
import hashlib
import json
import shutil
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
runs = root / "var/validation"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def snapshot(label):
    folder = (runs / ("latest-" + label)).resolve(strict=True)
    data = json.loads((folder / "results.json").read_text())
    if data["label"] != label or any(
        row["area"] == "workflow" or row["name"] == "Execution"
        for row in data["checks"]
    ):
        raise ValueError(f"Run incomplete for {label}")
    for base, files in [(here.parent, data["validators"]), (folder, data["artifacts"])]:
        for file, checksum in files.items():
            if digest(base / file) != checksum:
                raise ValueError(f"Stale {file}")
    if label == "revision":
        for file, checksum in data["sources"].items():
            if digest(root / file) != checksum:
                raise ValueError(f"Source changed since test at {file}")
    return folder


def voltage_chart():
    with (here / "sustained-baseline.csv").open() as f:
        old = {
            float(r["interval_ms"]): float(r["minimum_V"])
            for r in csv.DictReader(f)
            if float(r["cell_V"]) == 3
        }
    with (here / "radio-check.csv").open() as f:
        new = {
            float(r["interval_ms"]): float(r["spice_min_V"])
            for r in csv.DictReader(f)
            if not r["corner"] and not r["case"].endswith("-fine")
        }
    times = sorted(old)
    if times != sorted(new) or len(times) != 6:
        raise ValueError("Missing radio cases")
    ink, green, gray, red = "#192f39", "#007565", "#62798d", "#ac4326"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="980" height="435" viewBox="0 0 980 435">',
        "<title>Minimum simulated supply at 3 V and 20 ohms for each connection interval</title>",
        '<rect width="980" height="435" fill="#fafaf7"/>',
        '<g font-family="Arial, sans-serif">',
    ]

    def label(x, y, s, size=16, fill=ink, anchor="start", weight=400):
        svg.append(
            f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{fill}" font-size="{size}" font-weight="{weight}">{s}</text>'
        )

    label(32, 39, "Minimum supply at the radio module", 25, weight=700)
    label(
        32,
        68,
        "3.0 V cell · 20 Ω · six 100 µF effective capacitors · 7 mA for 1.5 ms every interval · 2 s",
        16,
    )
    label(940, 31, "●  Revision C", 16, green, "end", 700)
    label(940, 55, "○  Baseline", 16, gray, "end", 700)

    def x(t):
        return 133 + times.index(t) * 146

    def y(v):
        return round(334 - 190 * (v - 1.6), 2)

    svg.append('<rect x="503" y="95" width="282" height="253" fill="#e4f1ea"/>')
    for limit in (1.7, 2, 2.3, 2.6):
        col = red if limit == 2.3 else "#c9d3d5"
        svg.append(
            f'<path d="M95 {y(limit)}H938" stroke="{col}" stroke-dasharray="5 5"/>'
        )
        label(
            83, y(limit) + 5, f"{limit:.1f} V", 15, red if limit == 2.3 else gray, "end"
        )
    for t in times:
        a, b = x(t), y(new[t])
        c = y(old[t])
        svg.append(
            f'<line x1="{a}" x2="{a}" y1="{b}" y2="{c}" stroke="#a4bbb9" stroke-width="2"/>'
        )
        for v, top, col, fill, shift in [
            (old[t], c, gray, "#fafaf7", 26),
            (new[t], b, green, green, -14),
        ]:
            svg.append(
                f'<circle cx="{a}" cy="{top}" r="5.5" stroke="{col}" fill="{fill}" stroke-width="2.5"/>'
            )
            label(
                a + 10 if abs(top + shift - y(2.3)) < 12 else a,
                top + shift,
                f"{v:.3f}",
                16,
                col,
                "middle",
                700,
            )
        label(a, 375, f"{t:g} ms", 17, ink, "middle", 700)
    label(32, 413, "Dashed red line indicates the power warning at 2.3 V.", 16, red)
    label(943, 413, "Shading marks the requested 45–60 ms.", 16, green, "end")
    (here / "radio.svg").write_text("\n".join([*svg, "</g></svg>"]) + "\n")


def plot_delta(baseline, revision):
    """Measure film differences before drilling, in Gerber coordinates."""
    import sys

    import gerbonara as cam

    sys.path.insert(0, str(here.parent))
    from fab_geometry import artwork, drill_file, parse

    panels = [
        "Edge_Cuts.gm1",
        "F_Cu.gtl",
        "B_Cu.gbl",
        "F_Mask.gts",
        "B_Mask.gbs",
        "F_Paste.gtp",
    ]
    films = []
    for suffix in panels:
        first, second = (
            artwork(
                parse(cam.GerberFile, folder / "review" / ("page-turner-" + suffix))
            )
            for folder in [baseline, revision]
        )
        if suffix == panels[0] and not first.equals(second):
            raise ValueError("Board outline changed")
        films.append(
            [
                suffix,
                *(
                    f"{area:.6f}"
                    for area in [
                        first.area,
                        second.area,
                        first.difference(second).area,
                        second.difference(first).area,
                        first.symmetric_difference(second).area,
                    ]
                ),
            ]
        )
    for suffix in ["In1_Cu.g1", "In2_Cu.g2"]:
        area = artwork(
            parse(cam.GerberFile, revision / "review" / ("page-turner-" + suffix))
        ).area
        films.append([suffix, "0", f"{area:.6f}", "0", f"{area:.6f}", f"{area:.6f}"])
    with (here / "film-delta.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "film",
                "baseline_mm2",
                "revision_mm2",
                "removed_mm2",
                "added_mm2",
                "difference_mm2",
            ]
        )
        w.writerows(films)

    def holes(folder, count):
        return {
            (p, min(a, b), max(a, b), d)
            for plated in [True, False]
            for p, a, b, d in drill_file(
                folder
                / "review"
                / ("page-turner-" + ("PTH" if plated else "NPTH") + ".drl"),
                plated,
                count,
            )
        }

    a, b = holes(baseline, 2), holes(revision, 4)
    with (here / "drill-delta.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            ["change", "plated", "x1_mm", "y1_mm", "x2_mm", "y2_mm", "diameter_mm"]
        )
        for change, drills in [("removed", a - b), ("added", b - a)]:
            for plated, start, end, d in sorted(drills):
                w.writerow([change, plated, *start, *end, d])


def save():
    baseline, revision = snapshot("baseline"), snapshot("revision")
    for source, label in [(baseline, "baseline"), (revision, "revision")]:
        shutil.copyfile(source / "results.json", here / (label + ".json"))
        body = (source / "report.md").read_text().split("## Review files")[0].rstrip()
        (here / (label + ".md")).write_text(
            body
            + f"\n\n[Manifest and results]({label}.json) · [Comparison and reproduction](../README.md)\n"
        )
    for src, dest in [
        (baseline / "review/sustained.csv", "sustained-baseline.csv"),
        (baseline / "fit/sections.svg", "sections-baseline.svg"),
        (revision / "fit/sections.svg", "sections.svg"),
    ]:
        shutil.copyfile(src, here / dest)
    for name in [
        "power.csv",
        "radio-check.csv",
        "radio-guard.csv",
        "purchasing.csv",
        "schematic.pdf",
        "assembly.pdf",
    ]:
        shutil.copyfile(revision / "review" / name, here / name)
    voltage_chart()
    plot_delta(baseline, revision)
    shutil.copyfile(revision / "factory-overlay.svg", here / "factory-overlay.svg")


if __name__ == "__main__":
    save()
