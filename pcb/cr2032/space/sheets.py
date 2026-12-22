"""Four-storage-capacitor layouts at one scale. Projection from the underside."""

import json
import subprocess

import assess as a
from reportlab.lib.colors import HexColor
from reportlab.pdfgen.canvas import Canvas

BG = "#F7F9F9"
INK = "#143748"
GRAY = "#546D76"
MOSS = "#146B5E"
AMBER = "#AB4310"
POWER = "#006D71"
STORE = "#A76523"
REGULATE = "#5B59A4"
SENSE = "#4981AC"
FIXED = "#BDCBCF"
W, H = 1360, 1510


def color(k):
    if k in ("U8", "L1", "R18", "R19", "C20", "C21"):
        return REGULATE
    if k in a.placement.BANK:
        return STORE
    if k in (
        "U3",
        "U4",
        "U9",
        "U5",
        "C4",
        "C6",
        "R4",
        "R7",
        "R16",
        "R17",
        "C22",
        "R10",
        "R11",
        "R12",
        "R13",
        "R14",
        "R15",
        "C13",
        "C14",
        "C15",
    ):
        return SENSE
    return POWER


def page(cv, rows, move):
    def label(x, y, text, size=15, c=INK, bold=False, center=False):
        cv.setFont("Helvetica-Bold" if bold else "Helvetica", size)
        cv.setFillColor(HexColor(c))
        (cv.drawCentredString if center else cv.drawString)(x, H - y, text)

    def line(x, y, u, v, c=FIXED, w=1):
        cv.setLineWidth(w)
        cv.setStrokeColor(HexColor(c))
        cv.line(x, H - y, u, H - v)

    def square(x, y, w, h, c, outline=None):
        cv.setLineWidth(1.4)
        cv.setFillColor(HexColor(c))
        cv.setStrokeColor(HexColor(outline or c))
        cv.rect(x - w / 2, H - y - h / 2, w, h, fill=True, stroke=bool(outline))

    def dot(x, y, r, c, fill=False):
        cv.setLineWidth(1)
        cv.setStrokeColor(HexColor(c))
        cv.setFillColor(HexColor(c))
        cv.circle(x, H - y, r, stroke=True, fill=fill)

    square(W / 2, H / 2, W, H, BG)
    label(
        40,
        38,
        "PAGE TURNER     /     FOUR STORAGE CAPACITORS     /     STATIC PACKAGE CHECK",
        15,
        MOSS,
        True,
    )
    label(1270, 38, "02 / 02" if move else "01 / 02", 14, GRAY)
    label(
        40,
        88,
        "Move Q2 away from the cell film"
        if move
        else "Power packages beneath the CR2032",
        35,
        INK,
        True,
    )
    label(
        40,
        121,
        "Allow the same transistor body to move. The search reruns for every added part."
        if move
        else "Keep the routed Q2 position. Every trial leaves 0.125 mm between the transistor body and the film.",
        18,
        GRAY,
    )
    for x, k, c in [
        (47, "Input and selection", POWER),
        (262, "Storage", STORE),
        (399, "Conversion", REGULATE),
        (563, "Control and sensing", SENSE),
        (804, "Fixed hardware", FIXED),
    ]:
        square(x, 162, 15, 15, c)
        label(x + 16, 167, k, 15)
    cv.setDash(4, 3)
    dot(1033, 162, 9, GRAY)
    cv.setDash()
    label(1051, 167, "Cell perimeter", 15)
    line(40, 189, 1320, 189)
    xs = [354, 741, 1128]
    for x, text in zip(
        xs,
        ["V    /    Visual", "F    /    Functional", "H    /    Hybrid"],
        strict=True,
    ):
        label(x, 219, text, 18, INK, True, True)
    labels = [
        "Shared storage",
        "Separate rails",
        "Battery converter",
        "Common converter",
    ]
    for i, arch in enumerate(a.SCHEMES):
        cy = 357 + 284 * i
        label(34, cy - 22, labels[i], 17, INK, True)
        label(34, cy + 4, ["shared", "split", "battery", "common"][i], 15, GRAY)
        line(35, cy + 152, 1322, cy + 152)
        for cx, style in zip(xs, a.STYLES, strict=True):
            row = next(
                r
                for r in rows
                if r["style"] == style and r["arch"] == arch and r["bank"] == 4
            )
            scale = 7

            def xy(x, y, cx=cx, cy=cy, scale=scale):
                return cx - x * scale, cy - y * scale

            p = cv.beginPath()
            for j, pt in enumerate(a.e.interface.outline()):
                x, y = xy(*pt)
                (p.lineTo if j else p.moveTo)(x, H - y)
            p.close()
            cv.setFillColor(HexColor("#E6EEE9"))
            cv.setStrokeColor(HexColor(MOSS))
            cv.setLineWidth(1.3)
            cv.drawPath(p, fill=True, stroke=True)
            for x, y in a.e.SCREWS:
                dot(*xy(x, y), 3.45 * scale, FIXED, True)
                dot(*xy(x, y), 1.3 * scale, BG, True)
            for x, y in a.e.SUPPORTS:
                dot(*xy(x, y), 0.88 * scale, GRAY, True)
            for x, y, w, h in a.e.drills():
                if w == h:
                    dot(*xy(x, y), w / 2 * scale, FIXED, True)
            for x, y, w, h in [
                (0, -10.85, 8, 8),
                (11.65, 13.4, 7.7, 4.8),
                (0, 13.7, 8.9, 6.9),
                (-11.2, -6.46, 3.5, 3.5),
                (-2.55, -3.05, 1.5, 2.7),
            ]:
                square(*xy(x, y), w * scale, h * scale, FIXED)
            cv.setDash(5, 3)
            dot(cx, cy, scale * 10, GRAY)
            cv.setDash()
            boxes = row["bodies"]
            for k, b in boxes.items():
                x, y = xy(b["x"], b["y"])
                square(x, y, b["width"] * scale, b["depth"] * scale, color(k))
                if k in ("Q2", "U6", "U7", "U8", "L1"):
                    label(x, y + 2.7, k, 7 if k == "U7" else 8, "#FFFFFF", True, True)
            if row["missing"]:
                text = "Missing " + ", ".join(row["missing"])
            elif row["overlap_mm3"]:
                text = "Body overlap"
            elif row["converter_inductor_mm"]:
                text = f"U8 to L1   {row['converter_inductor_mm']:.2f} mm"
            else:
                text = f"{len(boxes)} bodies plus fixed hardware"
            label(cx, cy + 139, text, 15, AMBER if row["missing"] else INK, True, True)
    label(
        40,
        1402,
        "Viewed from below with the base and cell removed. The gray outlines show fixed interfaces schematically.",
        16,
    )
    label(
        40,
        1431,
        "Gaps come from the closed 3D model with the cell installed. U8 to L1 is the center distance, before routing.",
        16,
    )
    label(
        40,
        1469,
        "All trials omit the unresolved X1 control function. Do not use these placements for fabrication.",
        16,
        AMBER,
        True,
    )
    cv.showPage()


def main():
    filename = a.HERE / "layouts.pdf"
    cv = Canvas(str(filename), pagesize=(W, H), invariant=1, pageCompression=1)
    cv.setTitle("Page Turner | Candidate power package placement")
    for move, name in enumerate(("positions", "relocated")):
        page(cv, json.loads((a.HERE / (name + ".json")).read_text()), move)
    cv.save()
    subprocess.run(
        [
            "pdftoppm",
            "-f",
            "1",
            "-singlefile",
            "-png",
            "-scale-to",
            "1480",
            str(filename),
            str(a.HERE / "layouts"),
        ],
        check=True,
    )


if __name__ == "__main__":
    main()
