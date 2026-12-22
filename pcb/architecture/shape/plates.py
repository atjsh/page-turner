"""Compose orthographic sheets and the multi-page PDF from local Cycles renders."""

import csv
import io
import subprocess
from functools import lru_cache

from matplotlib import get_data_path
from PIL import Image
from reportlab.lib.colors import HexColor
from reportlab.lib.utils import ImageReader
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen import canvas
from study import HERE, LABELS, WORK, Path, variants

INK = "#163346"
MUTED = "#436173"
TEAL = "#006D68"
COPPER = "#A04620"
LINE = "#D2DDDF"
PAPER = "#F4F7F8"
PAGE_W = 1040
SCALE = 3
XS = [234, 446, 635, 870]
HEADERS = ["Top", "USB edge", "Left side", "Corner"]
CASES = {c.id: c for c in variants()}
for short, font in (("Book", "DejaVuSans.ttf"), ("Strong", "DejaVuSans-Bold.ttf")):
    pdfmetrics.registerFont(TTFont(short, Path(get_data_path()) / "fonts/ttf" / font))


def label(x, y, txt, size=11, bold=False, color=INK, align="left"):
    pdf.setFont("Strong" if bold else "Book", size)
    pdf.setFillColor(HexColor(color))
    {
        "left": pdf.drawString,
        "mid": pdf.drawCentredString,
        "right": pdf.drawRightString,
    }[align](x, height - y, str(txt))


def rule(y, x0=30, x1=PAGE_W - 30, color=LINE, width=0.7):
    pdf.setStrokeColor(HexColor(color))
    pdf.setLineWidth(width)
    pdf.line(x0, height - y, x1, height - y)


def page(title, note, h, name, scale=SCALE):
    global height
    height = h
    pdf.setPageSize((PAGE_W, height))
    pdf.bookmarkPage(name)
    pdf.addOutlineEntry(title, name)
    pdf.setFillColor(HexColor(PAPER))
    pdf.rect(0, 0, PAGE_W, height, stroke=0, fill=1)
    label(30, 28, "PAGE TURNER    /    ENCLOSURE STUDY", 10, True, TEAL)
    label(PAGE_W - 30, 28, f"{pdf.getPageNumber():02d}", 10, True, TEAL, "right")
    rule(41)
    label(30, 76, title, 23, True)
    label(30, 98, note, 11, False, MUTED)
    rule(89, PAGE_W - 30 - 10 * scale, PAGE_W - 30, INK, 2.6)
    label(PAGE_W - 30 - 5 * scale, 80, "10 mm", 9, True, INK, "mid")


def header(labels=HEADERS, xs=XS):
    for name, x in zip(labels, xs, strict=True):
        label(x, 130, name, 11, True, MUTED, "mid")
    rule(141)


def number(v):
    return f"{v:.2f}".rstrip("0").rstrip(".")


def dims(c):
    return " × ".join(map(number, (c.w, c.d, c.h)))


@lru_cache(maxsize=3)
def render(case_id):
    return Image.open(WORK / (case_id + ".png")).convert("RGBA")


def show(case_id, pose, view, x, y, scale=SCALE):
    # Only extract the original orthographic frame. No perspective changes.
    raw = render(case_id)
    ppm = raw.width // (4 * 94)
    assert raw.size == (4 * 94 * ppm, 3 * 76 * ppm)
    left, top = view * 94 * ppm, pose * 76 * ppm
    im = raw.crop((left, top, left + 94 * ppm, top + 76 * ppm))
    r = im.getbbox()
    assert r and r[0] > 0 and r[1] > 0 and r[2] < im.width and r[3] < im.height
    corners = (r[0] - 2, r[1] - 2, r[2] + 2, r[3] + 2)
    im = im.crop(corners)
    flat = Image.new("RGB", im.size, PAPER)
    flat.paste(im, mask=im.getchannel("A"))
    encoded = io.BytesIO()
    flat.save(encoded, format="JPEG", quality=95, subsampling=0)
    encoded.seek(0)
    posx = x + (corners[0] / ppm - 47) * scale
    posy = height - y + (38 - corners[3] / ppm) * scale
    pdf.drawImage(
        ImageReader(encoded),
        posx,
        posy,
        im.width / ppm * scale,
        im.height / ppm * scale,
    )


def grid(name, title, items):
    dy = 184
    page(
        title,
        "Body W × D × H in mm with feet. Depth over the slider is listed separately. All views share one scale.",
        199 + dy * len(items),
        name,
    )
    header()
    for i, case_id in enumerate(items):
        c = CASES[case_id]
        cy = 141 + (i + 0.5) * dy
        label(30, cy - 26, c.title, 12, True)
        label(30, cy - 6, dims(c), 9.2, True, MUTED)
        label(30, cy + 12, f"{number(c.d + 1.65)} with slider", 9.0, False, MUTED)
        label(
            30, cy + 35, "Full pad growth" if c.pad else "Original pad", 9.5, True, TEAL
        )
        for v, x in enumerate(XS):
            show(c.id, 0, v, x, cy - c.dh * 0.7)
        rule(cy + dy / 2)
    label(
        30,
        height - 25,
        "At rest    /    The keys meet the outer line of the base. The single inset sits below the moving skirts.",
        10,
        False,
        MUTED,
    )
    pdf.showPage()


def pads():
    bodies = ["four-five", "three-four", "root", "golden", "deep", "wide-tall"]
    xs = [280, 575, 868]
    dy = 181
    page(
        "How the finger pads grow",
        "The skirts follow the base in every column. Only the raised portion changes. Switch spacing stays at 19.9 mm.",
        195 + dy * len(bodies),
        "pads",
        3.55,
    )
    header(["Original pad", "Half the increase", "Full increase"], xs)
    for i, body in enumerate(bodies):
        cy = 141 + (i + 0.5) * dy
        case = CASES[body + "-full"]
        label(30, cy - 10, case.title, 12, True)
        label(30, cy + 10, dims(case), 9.7, False, MUTED)
        for v, x in enumerate(xs):
            show(body + "-" + LABELS[v].lower(), 0, 0, x, cy - 9, 3.55)
            label(
                x,
                cy + 80,
                f"{number(1.90 + case.dx * (1.0 - v / 2))} mm outer shoulder",
                9.8,
                False,
                TEAL,
                "mid",
            )
        rule(cy + dy / 2)
    label(
        30,
        height - 22,
        "Outer shoulder measured at the straight side, from the pad root to the skirt perimeter. All dimensions in mm.",
        10,
        False,
        MUTED,
    )
    pdf.showPage()


def concealment():
    xs = [250, 570, 865]
    page(
        "The view into the center seam",
        "The same 44 × 36.5 × 20.8 mm body, viewed from above the slider. Each press is 3.05 mm.",
        765,
        "seam",
        4.75,
    )
    header(["At rest", "Left key down", "Right key down"], xs)
    for i, (case, title, note, color) in enumerate(
        [
            (
                "rev-c-original",
                "Revision C",
                "The opposite switch cover is visible through the center opening when the left key is down.",
                COPPER,
            ),
            (
                "compact-original",
                "Compact",
                "Inner lips follow each key into a slot. Short ribs on the switch plate block the remaining corner views.",
                TEAL,
            ),
        ]
    ):
        cy = 276 + 296 * i
        label(30, cy - 12, title, 12, True, color)
        for v, x in enumerate(xs):
            show(case, v, 3, x, cy, 4.75)
        label(30, cy + 133, note, 11, False, MUTED)
        rule(cy + 153)
    label(
        30,
        745,
        "The right key is nearer the far corner. See the depth-buffer measurements for these four camera directions.",
        10,
        False,
        MUTED,
    )
    pdf.showPage()


def detail(case, index):
    row = results[case.id]
    pad = ("Original pad", "Half extension", "Full extension")[case.pad]
    page(
        case.title + "    /    " + pad,
        f"{dims(case)} mm with feet. Depth over slider {number(case.d + 1.65)} mm. Key travel shown at 3.05 mm.",
        793,
        case.id,
    )
    header()
    for pose, name in enumerate(("At rest", "Left down", "Right down")):
        cy = 232 + pose * 182
        label(30, cy, name, 12, True, TEAL)
        for v, x in enumerate(XS):
            show(case.id, pose, v, x, cy - case.dh * 0.7)
        rule(cy + 91)
    for i, (feature, key, digits) in enumerate(
        [
            ("Outer shoulder", "outer_shoulder_mm", 2),
            ("Pad reach", "pad_root_reach_mm", 2),
            ("Cap to frame¹", "fixed_mm", 3),
            ("Between caps¹", "opposing_mm", 3),
            ("Cap volume", "cap_volume_mm3", 0),
        ]
    ):
        x = 30 + 198 * i
        label(x, 717, feature, 10, True, MUTED)
        label(
            x,
            739,
            f"{float(row[key]):.{digits}f} " + ("mm³" if digits == 0 else "mm"),
            14,
            True,
        )
    label(
        30,
        772,
        "¹ Smallest sampled distances. Pad reach runs from the switch axis to the outer pad root. Nominal geometry only.",
        10,
        False,
        MUTED,
    )
    pdf.showPage()


def main():
    global pdf, results
    with (HERE / "results.csv").open() as source:
        results = {r["case"]: r for r in csv.DictReader(source)}
    path = HERE / "profiles.pdf"
    pdf = canvas.Canvas(str(path), invariant=1, pageCompression=1)
    pdf.setTitle("Page Turner · Keycap and shell profiles")
    pdf.setAuthor("Page Turner")
    grid(
        "ratios",
        "Proportions at the original height",
        [
            "rev-c-original",
            "four-five-full",
            "three-four-full",
            "root-full",
            "golden-full",
            "deep-full",
        ],
    )
    grid(
        "bases",
        "More space beneath the switches",
        [
            "compact-original",
            "tall-original",
            "high-original",
            "stacked-original",
            "wide-tall-full",
        ],
    )
    pads()
    concealment()
    for i, case in enumerate(CASES.values()):
        detail(case, i)
    pdf.save()
    for i, name in enumerate(("ratios", "bases", "pads", "seam"), start=1):
        subprocess.run(
            [
                "pdftoppm",
                "-f",
                str(i),
                "-l",
                str(i),
                "-scale-to-x",
                "1680",
                "-scale-to-y",
                "-1",
                "-singlefile",
                "-png",
                str(path),
                str(HERE / name),
            ],
            check=True,
        )


if __name__ == "__main__":
    main()
