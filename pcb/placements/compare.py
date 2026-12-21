r"""Draw Page Turner front-side placements from KiCad boards, in argument order.

validation/.venv/bin/python pcb/placements/compare.py --output var/placements.svg \
    pcb/page-turner.kicad_pcb var/variant/page-turner.kicad_pcb
"""

import argparse
import functools
import math
import re
import sys
import textwrap
from pathlib import Path

import matplotlib as mpl
import shapely as sh
from matplotlib.figure import Figure
from matplotlib.lines import Line2D
from matplotlib.patches import Polygon
from shapely.affinity import rotate

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "validation"))
from fab_geometry import children, design, one, pos, stroke, vals

REFERENCE = ROOT / "pcb/page-turner.kicad_pcb"
INK, MUTED, PAPER = "#172F41", "#435E6C", "#FCFBF8"
FIXED, MOVED, LAND = "#284C5C", "#BB410E", "#E1B566"
USB = {"USB_P": "#007566", "USB_N": "#6443BD"}

# Nominal body drawings in local mm. Positions, rotations, pads, drills, outline
# and USB segments come from each board. Contacts and connectors are schematic.
PACKAGES = {
    "C_1206_3216Metric": (3.2, 1.6),
    "C_0603_1608Metric": (1.6, 0.8),
    "R_0603_1608Metric": (1.6, 0.8),
    "C_0402_1005Metric": (1.0, 0.5),
    "R_0402_1005Metric": (1.0, 0.5),
    "DPY_DM": (1.0, 0.5),
    "DPY_DP": (1.0, 0.5),
    "D_SOD-123F": (2.6, 1.6),
    "SOT-23": (1.4, 2.9),
    "SOT-23-5": (1.6, 2.9),
    "SOT-23-6": (1.6, 2.9),
    "WSON-6_DSE": (1.5, 1.5),
    "Keystone_110": (3.5, 3.5),
    "Harwin_S7121": (1.5, 2.7),
    "ISP1807_LR_reduced": (8, 8),
    "USB4215": (8.94, 6.5),
    "SW_SPDT_PCM12": (6.7, 2.7),
}


def location(fp):
    return *pos(fp, "at"), (vals(fp, "at") + [0])[2] % 360


@functools.cache
def load(path):
    pcb, parts, pads = design(path)
    return pcb, parts, pads, profile(pcb)


def profile(pcb):
    lines = [
        sh.LineString([pos(edge, "start"), pos(edge, "end")])
        for edge in children(pcb, "gr_line")
        if one(edge, "layer") == "Edge.Cuts"
    ]
    ring = sh.line_merge(sh.MultiLineString(lines))
    if not sh.is_ring(ring):
        raise ValueError("Expected one closed Edge.Cuts polyline")
    return sh.Polygon(ring)


def paint(ax, shape, color, edge="none", width=0, **kwargs):
    ax.add_patch(
        Polygon(
            shape.simplify(0.002).exterior.coords,
            facecolor=color,
            edgecolor=edge,
            linewidth=width,
            joinstyle="round",
            **kwargs,
        )
    )


def component(ax, ref, fp, changed):
    x, y, angle = location(fp)
    package = fp[1].split(":")[-1]
    color = MOVED if changed else FIXED
    font, label, rotation = 10, ref, 0
    if ref in ("SW1", "SW2") or ref.startswith("TP"):
        # Through-board switches sit on the reverse. Retain the visible holes.
        font = 7.4 if ref.startswith("TP") else 13
        if changed:
            size = 0.76 if ref.startswith("TP") else 2.64
            paint(ax, sh.Point(x, y).buffer(size), "none", MOVED, 2)
        text = color
    else:
        w, h = PACKAGES[package]
        dy = {"USB4215": -3.425, "SW_SPDT_PCM12": -0.33}.get(package, 0)
        cy = y + dy
        rect = sh.box(x - w / 2, cy - h / 2, x + w / 2, cy + h / 2)
        body = rotate(rect, angle, origin=(x, y))
        x, y = body.centroid.coords[0]
        # Let the lands and the routed pair show through the larger bodies.
        paint(
            ax, body, color, color, 1 if changed else 0.45, alpha=0.86 if w >= 6 else 1
        )
        text = "white"
        if w >= 6:
            label = {"U1": "U1   BLE", "J1": "J1   USB-C", "SW3": "SW3"}.get(ref, ref)
            font = 13
            if ref == "U1":
                y += 1.65
        elif h <= 0.8:
            font = 8.4 if len(ref) == 3 else 9
        elif w >= 2.5:
            font = 11
        if angle in (90, 270) and w > h:
            rotation = 90
        if ref == "SW3":
            # Keep the mounting holes visible either side of the legend.
            font = 10
    ax.text(
        x,
        y,
        label,
        fontsize=font,
        weight="bold",
        color=text,
        ha="center",
        va="center",
        rotation=rotation,
        bbox={"facecolor": color, "edgecolor": "none", "pad": 0.5}
        if text == "white"
        else None,
    )


def panel(ax, path, reference, original, slot, bounds):
    pcb, parts, pads, shape = load(path)
    prior = load(reference)[3]
    revised = shape.symmetric_difference(prior).area > 0.001
    changed = {ref for ref, fp in parts.items() if original.get(ref) != location(fp)}
    folder = path.parent.parent if path.parent.name == "pcb" else path.parent
    name = (
        "Revision C"
        if path == REFERENCE
        else folder.name.replace("_", " ").replace("-", " ")
    )
    layers = sum(item[1].endswith(".Cu") for item in vals(pcb, "layers"))
    ax.set(xlim=bounds[:2], ylim=bounds[2:], aspect="equal")
    ax.set_axis_off()
    left, right, base, top = bounds
    title_y = top - 1.35
    ax.text(
        left + 0.7,
        title_y,
        f"{slot:02}",
        weight="bold",
        size=13,
        color=MUTED,
        va="center",
    )
    ax.text(
        left + 2.7,
        title_y,
        name,
        weight="bold",
        size=min(17, 550 / len(name)),
        color=INK,
        va="center",
    )
    ax.text(
        right - 0.7,
        title_y,
        f"{layers} layers    /    "
        + ("Reference" if path == reference else f"{len(changed)} moved"),
        size=11,
        color=MOVED if changed else MUTED,
        va="center",
        ha="right",
        weight="bold",
    )
    paint(ax, shape, "#E1EBE9", "#54747A", 1.35)
    outline = "Reference outline" if path == reference else "Unchanged outline"
    if revised:
        outline = "Revised outline · dashed reference"
        for left_edge, right_edge, color, style in [
            (prior, shape, MUTED, "--"),
            (shape, prior, MOVED, "-"),
        ]:
            # Ignore round-off in KiCad's export of the unchanged board edges.
            difference = left_edge.boundary.difference(
                right_edge.boundary.buffer(0.002)
            )
            for line in sh.get_parts(difference):
                ax.plot(*line.xy, color=color, lw=1.5, linestyle=style)
    xmin, ymin, xmax, ymax = shape.bounds
    ax.text(
        left + 0.7,
        title_y - 1.4,
        outline,
        size=10,
        va="center",
        weight="bold",
        color=MOVED if revised else MUTED,
    )
    ax.text(
        right - 0.7,
        title_y - 1.4,
        f"{xmax - xmin:.2f} × {ymax - ymin:.2f} mm   ·   {shape.length:.2f} mm perimeter",
        size=10,
        va="center",
        ha="right",
        color=MUTED,
    )
    for p in pads:
        if p.ref == "VIA":
            continue
        if p.hole is None or p.hole[0]:
            paint(ax, p.metal, LAND, "#AD843F", 0.45)
        if p.hole:
            paint(ax, stroke(*p.hole[1:]), PAPER, "#65838A", 0.7)
    for ref, fp in parts.items():
        component(ax, ref, fp, ref in changed)
    nets = set()
    for seg in children(pcb, "segment"):
        net = one(seg, "net").lstrip("/")
        if net in USB:
            nets.add(net)
            paint(
                ax,
                stroke(pos(seg, "start"), pos(seg, "end"), one(seg, "width")),
                USB[net],
                zorder=2,
            )
    # Draw the two peg bores and shield slots through the package overlays.
    for p in pads:
        if p.hole and p.ref in ("SW3", "J1"):
            paint(ax, stroke(*p.hole[1:]), PAPER, MUTED, 0.6, zorder=2)
    info = []
    if nets != USB.keys():
        info.append("Missing USB data segments")
    removed = set(original) - parts.keys()
    if removed:
        info.append("Removed " + ", ".join(sorted(removed)))
    if changed:
        ordered = sorted(
            changed,
            key=lambda n: (n.rstrip("0123456789"), int(re.search(r"\d+$", n)[0])),
        )
        source = "Rev C" if reference == REFERENCE else "reference"
        summary = f"Moved vs {source}    " + "  ".join(ordered)
    elif path == reference:
        probes = sum(n.startswith("TP") for n in parts)
        summary = f"{len(parts) - probes} components   ·   {probes} test points"
    else:
        summary = "No placement changes"
    if info:
        summary += "    /    " + "    /    ".join(info)
    ax.text(
        left + 0.7,
        base + 3.35,
        textwrap.fill(summary, 82),
        va="top",
        color=MOVED if changed else MUTED,
        size=10,
        weight="bold",
        linespacing=1.28,
    )


def render(paths, reference, output):
    load.cache_clear()
    _, parts, _, _ = load(reference)
    original = {ref: location(fp) for ref, fp in parts.items()}
    cols = 2 if len(paths) == 4 else min(3, len(paths))
    rows = math.ceil(len(paths) / cols)
    # Lock the origin and scale across all panels, including deeper boards.
    extent = [load(p)[3].bounds for p in [reference, *paths]]
    x = max(max(100 - a, c - 100) for a, _, c, _ in extent) + 1.5
    bottom = min(b for _, b, _, _ in extent) - 5.5
    top = max(d for _, _, _, d in extent) + 4.5
    bounds = (100 - x, 100 + x, bottom, top)
    panel_w = 8.3
    panel_h = panel_w * (top - bottom) / (2 * x)
    width = cols * panel_w + 0.44
    height = rows * panel_h + 1.72
    fig = Figure(figsize=(width, height), facecolor=PAPER)
    left = 0.42 / width
    fig.text(
        left,
        1 - 0.51 / height,
        "Page Turner   /   PCB placement and outline",
        size=21,
        weight="bold",
        color=INK,
    )
    fig.text(
        left,
        1 - 0.87 / height,
        "Component side   ·   USB at bottom   ·   Common scale   ·   Nominal package bodies",
        size=11,
        color=MUTED,
    )
    for offset, label, color in [
        (0.42, "Unchanged", FIXED),
        (1.95, "Moved or rotated", MOVED),
        (4.02, "Pads", "#A27220"),
        (4.92, "USB D+", USB["USB_P"]),
        (6.02, "USB D−", USB["USB_N"]),
    ]:
        fig.text(
            offset / width,
            1 - 1.26 / height,
            "■  " + label,
            color=color,
            weight="bold",
            size=11,
        )
    # Match the physical scale of each board panel.
    end = 1 - 0.42 / width
    start = end - 5 * panel_w / (2 * x * width)
    line_y = 1 - 1.23 / height
    fig.add_artist(
        Line2D(
            [start, end], [line_y, line_y], lw=2, color=INK, marker="|", markersize=8
        )
    )
    fig.text(
        (start + end) / 2,
        line_y + 0.07 / height,
        "5 mm",
        ha="center",
        size=9,
        weight="bold",
        color=INK,
    )
    fig.add_artist(
        Line2D([left, end], [1 - 1.48 / height] * 2, lw=0.8, color="#B5C9C7")
    )
    for i, path in enumerate(paths):
        col, row = i % cols, i // cols
        ax = fig.add_axes(
            [
                (0.22 + col * panel_w) / width,
                (0.12 + (rows - row - 1) * panel_h) / height,
                panel_w / width,
                panel_h / height,
            ]
        )
        panel(ax, path, reference, original, i + 1, bounds)
    output.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(
        output, dpi=180, metadata={"Date": None} if output.suffix == ".svg" else {}
    )


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, required=True, help="SVG or PNG")
    ap.add_argument("--reference", type=Path, default=REFERENCE)
    ap.add_argument("boards", nargs="+", type=Path)
    args = ap.parse_args()
    if args.output.suffix not in (".svg", ".png"):
        ap.error("--output must end in .svg or .png")
    mpl.rcParams.update({"svg.hashsalt": "page-turner", "svg.fonttype": "none"})
    render([p.resolve() for p in args.boards], args.reference.resolve(), args.output)


if __name__ == "__main__":
    main()
