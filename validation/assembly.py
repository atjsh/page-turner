"""Combine the purchasing register with the exact populated and manual locations."""

import csv
import sys
from pathlib import Path

from fab_geometry import children, design, pos, vals
from reportlab.lib.colors import HexColor
from reportlab.pdfgen.canvas import Canvas


def rows(path):
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def generate(out, *, revision="C", per_unit=False):
    pcb, parts, pads = design(Path("pcb/page-turner.kicad_pcb"))
    specs = {}
    for item in rows(Path("pcb/parts.csv")):
        for ref in item["References"].split():
            if ref in specs:
                raise ValueError(f"duplicate {ref}")
            specs[ref] = item
    manual = {"SW1", "SW2"}
    if set(specs) != {p["Reference"] for p in rows(out / "bom.csv")}:
        raise ValueError("Purchasing references and BOM differ")
    header = [
        "Reference",
        "Value",
        "Footprint",
        "Manufacturer",
        "MPN",
        "Rating",
        "Height_mm",
        "Process",
        "Qty",
        "Note",
    ]
    with (out / "purchasing.csv").open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=header, extrasaction="ignore")
        w.writeheader()
        for ref, item in specs.items():
            w.writerow(
                dict(
                    item,
                    Reference=ref,
                    Footprint="PageTurner:" + item["Package"],
                    Process="manual" if ref in manual else "factory",
                    Qty=1 if per_unit else 2 if ref in manual else 3,
                )
            )
        w.writerow(
            {
                "Reference": "Cell",
                "Value": "CR2032",
                "MPN": "CR2032",
                "Manufacturer": "Panasonic",
                "Rating": "3V nominal primary",
                "Process": "separate",
                "Qty": 1 if per_unit else 2,
                "Note": (
                    "User replaceable. No charging. Use inert gauges only during review."
                    if per_unit
                    else "User replaceable. No charging. Fit last after isolation test."
                ),
            }
        )
        for row in rows(Path("cad/materials.csv")):
            w.writerow(
                {
                    "Reference": row["item"],
                    "Process": "separate",
                    "Qty": (1 if per_unit else 2) * int(row["qty"]),
                    "Note": row["description"],
                }
            )
    drawing = Canvas(str(out / "assembly.pdf"), pagesize=(720, 840), invariant=1)
    drawing.setTitle(f"Page Turner {revision} | Placement review")
    ink = "#183047"
    teal = "#046C68"
    orange = "#BC4021"

    def label(x, y, s, size=10, color=ink, bold=False, center=False):
        drawing.setFont("Helvetica-Bold" if bold else "Helvetica", size)
        drawing.setFillColor(HexColor(color))
        (drawing.drawCentredString if center else drawing.drawString)(x, y, s)

    def banner(heading, sub):
        label(
            38,
            794,
            f"PAGE TURNER    /    {revision}                                      HOLD    /    ENGINEERING REVIEW ONLY",
            13,
            orange,
            True,
        )
        label(38, 751, heading, 27, ink, True)
        label(38, 726, sub, 11)

    banner(
        "Assembly map",
        "Component face toward you, USB-C at the bottom. Orange marks pin 1 or A1. Scale enlarged.",
    )

    def xy(p):
        return (360 + (p[0] - 100) * 16, 428 + (p[1] + 100) * 16)

    drawing.setStrokeColor(HexColor(ink))
    drawing.setLineWidth(1)
    for edge in children(pcb, "gr_line"):
        drawing.line(*xy(pos(edge, "start")), *xy(pos(edge, "end")))
    for pad in pads:
        drawing.setFillColor(
            HexColor(
                orange
                if pad.pin in ("1", "A1")
                else "#ADC8CA"
                if pad.ref != "VIA"
                else "#DCE5E8"
            )
        )
        path = drawing.beginPath()
        for i, p in enumerate(pad.metal.exterior.coords):
            (path.moveTo if not i else path.lineTo)(*xy(p))
        path.close()
        drawing.drawPath(path, stroke=0, fill=1)
        if pad.hole:
            plated, a, b, d = pad.hole
            drawing.setStrokeColor(HexColor("#FFFFFF" if plated else "#EBEFF3"))
            drawing.setLineCap(1)
            drawing.setLineWidth(d * 16)
            drawing.line(*xy(a), *xy(b))
    for ref, fp in parts.items():
        x, y = xy(pos(fp, "at"))
        width = len(ref) * 4.5 + 4
        drawing.setFillColor(HexColor("#ffffff"))
        drawing.roundRect(x - width / 2, y - 5, width, 10, 2, fill=1, stroke=0)
        label(x, y - 2.6, ref, 7.4, teal if ref in manual else ink, True, True)
    for i, line in enumerate(
        [
            "SW1 and SW2 fit from the opposite face. Verify the exact stem and stake layout before ordering.",
            "BT1 contacts the positive rim. BT2 contacts the negative face. Confirm seams and insulation under compression.",
            "Reflow J1 contacts. Selectively solder all four shield slots and inspect both faces. Do not install a cell.",
            "Confirm tape orientation with the assembler. TP1-TP7 are bare test pads. No additional placements.",
        ]
    ):
        label(38, 122 - 18 * i, line, 10)
    drawing.showPage()
    banner(
        "Component positions",
        "KiCad centroid convention in mm, rotation in degrees. Hand-fit rows use the same component-side view.",
    )
    xx = (45, 116, 343, 430, 522, 612)
    for x, s in zip(
        xx, ("Ref", "Manufacturer part number", "X", "Y", "Rotation", "Process")
    ):
        label(x, 691, s, 10, teal, True)
    for i, (ref, spec) in enumerate(specs.items()):
        x, y, *a = vals(parts[ref], "at")
        line = (
            ref,
            spec["MPN"],
            f"{x:.3f}",
            f"{-y:.3f}",
            f"{(a or [0])[0]:.3f}",
            "manual" if ref in manual else "top",
        )
        yy = 674 - i * 13.9
        if i % 2 == 0:
            drawing.setFillColor(HexColor("#EBF3F4"))
            drawing.rect(38, yy - 3, 644, 13.9, fill=1, stroke=0)
        for xx0, s in zip(xx, line):
            label(xx0, yy, s, 9, ink)
    drawing.save()


if __name__ == "__main__":
    generate(Path(sys.argv[1]))
