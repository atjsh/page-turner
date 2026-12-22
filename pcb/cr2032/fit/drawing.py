"""Dimensioned working drawing in the same coordinates as the enclosure model."""

import json
import subprocess

import enclosure as e
from reportlab.lib.colors import HexColor
from reportlab.pdfgen.canvas import Canvas

INK = "#163548"
TEAL = "#006D63"
FAINT = "#C8DCD8"
GRAY = "#526E7B"
GOLD = "#AB4E13"
PALE = "#F7F9F9"
WHITE = "#FFFFFF"
WIDTH, HEIGHT = 1440, 990


def draw():
    fn = e.HERE / "interfaces.pdf"
    cv = Canvas(str(fn), pagesize=(WIDTH, HEIGHT), invariant=1, pageCompression=1)
    cv.setTitle("Page Turner | CR2032 mechanical interfaces")

    def label(x, y, txt, size=16, color=INK, bold=False, center=False):
        cv.setFillColor(HexColor(color))
        cv.setFont("Helvetica-Bold" if bold else "Helvetica", size)
        op = cv.drawCentredString if center else cv.drawString
        op(x, HEIGHT - y, txt)

    def line(x, y, u, v, color=GRAY, width=1):
        cv.setLineWidth(width)
        cv.setStrokeColor(HexColor(color))
        cv.line(x, HEIGHT - y, u, HEIGHT - v)

    def path(points, stroke, fill=None, width=1.5):
        cv.setLineWidth(width)
        cv.setStrokeColor(HexColor(stroke))
        if fill:
            cv.setFillColor(HexColor(fill))
        q = cv.beginPath()
        for i, (x, y) in enumerate(points):
            (q.moveTo if i == 0 else q.lineTo)(x, HEIGHT - y)
        q.close()
        cv.drawPath(q, stroke=True, fill=bool(fill))

    def rect(x, y, w, h, color, fill=None, r=0):
        cv.setLineWidth(1.6)
        cv.setStrokeColor(HexColor(color))
        if fill:
            cv.setFillColor(HexColor(fill))
        cv.roundRect(x, HEIGHT - y - h, w, h, r, stroke=True, fill=bool(fill))

    def dot(x, y, r, c, fill=None):
        cv.setStrokeColor(HexColor(c))
        cv.setLineWidth(1.55)
        if fill:
            cv.setFillColor(HexColor(fill))
        cv.circle(x, HEIGHT - y, r, stroke=True, fill=bool(fill))

    def dim(x, y, w, txt):
        line(x, y, x + w, y)
        for dx in (0, w):
            line(x + dx, y - 6, x + dx, y + 6)
        label(x + w / 2, y - 8, txt, 15, GRAY, True, True)

    rect(0, 0, WIDTH, HEIGHT, PALE, PALE)
    label(
        35, 35, "PAGE TURNER     /     ENGINEERING MODEL     /     H4", 16, TEAL, True
    )
    label(35, 82, "CR2032 board and full-base closure", 35, INK, True)
    label(
        35,
        113,
        "View from below with USB at the top. Distances are in millimeters. The two fastener sections use a larger scale.",
        18,
        GRAY,
    )
    line(33, 137, 1407, 137, FAINT, 2)
    line(800, 163, 800, 944, FAINT, 2)
    ox, oy, k = 395, 505, 15.5

    def xy(x, y):
        return ox - x * k, oy - y * k

    def polygon(points, c, f=None):
        path([xy(*pt) for pt in points], c, f)

    def box(x, y, w, h, c, f=None):
        rect(*xy(x + w / 2, y + h / 2), w * k, h * k, c, f)

    dim(ox - 22 * k, 188, 44 * k, "44.00 body width")
    rect(*xy(22, 18.75), 44 * k, 37.5 * k, GRAY, "#ECEDE9", 6 * k)
    profile = e.interface.outline()
    data = json.loads((e.HERE / "H4.json").read_text())
    poses = e.read_board(e.interface.board("H4"))
    assert data["outline_segments"] == len(profile)
    polygon(profile, TEAL, "#E3F0EB")
    for x, y, w, h in e.drills():
        if w == h:
            dot(*xy(x, y), w * k / 2, GRAY, WHITE)
        else:
            box(x, y, w, h, GRAY, WHITE)
    box(*e.RADIO, 8, 8, GRAY, "#BACFD3")
    box(0, -12.8, 18, 3.9, TEAL, "#A9D5CB")
    label(*xy(0, -13.2), "Antenna exclusion", 14, TEAL, True, True)
    box(*e.SLIDE, 9.5, 2.8, GRAY, "#CCDAD8")
    label(*xy(e.SLIDE[0], e.SLIDE[1] - 0.3), "Slider", 16, INK, True, True)
    box(0, 14, 7.8, 6.46, GRAY, "#D2DBDD")
    label(*xy(0, 13.55), "USB-C", 16, INK, True, True)
    for x, y in e.SCREWS:
        dot(*xy(x, y), 3.45 * k, INK, "#EADAC2")
        dot(*xy(x, y), 1.25 * k, INK, WHITE)
    for i, (x, y) in enumerate(e.SUPPORTS, 1):
        dot(*xy(x, y), 0.875 * k, TEAL, WHITE)
        label(*xy(x, y - 0.3), str(i), 13, TEAL, True, True)
    for x, y in ((-e.PITCH / 2, 0), (e.PITCH / 2, 0)):
        u, v = xy(x, y)
        line(u - 7, v, u + 7, v)
        line(u, v - 7, u, v + 7)
    for name in ("BT1", "BT2"):
        x, y, _ = poses[name]
        dot(*xy(x, y), 8, GOLD, "#F0B681")
        label(*xy(x, y - 1.5), name, 14, GOLD, True, True)
    cv.setDash(5, 4)
    dot(*xy(0, 0), k * 10, INK)
    for pts in e.s.L.outline(e.md).to_polygons():
        polygon(pts, GOLD)
    cv.setDash()
    dim(ox - k * 9.95, oy - 18, k * e.PITCH, "19.90 key pitch")
    label(ox, oy + 26, "CR2032     /     Ø20.00", 17, INK, True, True)
    label(ox, oy + 88, "16 mm axial lift", 16, INK, False, True)
    line(752, oy - 18.75 * k, 752, oy + 18.75 * k)
    for sy in (-1, 1):
        y = oy + sy * 18.75 * k
        line(746, y, 758, y)
    cv.saveState()
    cv.translate(776, HEIGHT - oy)
    cv.rotate(90)
    cv.setFillColor(HexColor(GRAY))
    cv.setFont("Helvetica-Bold", 15)
    cv.drawCentredString(0, 0, "37.50 body depth")
    cv.restoreState()
    label(54, 835, "H4 board", 16, TEAL, True)
    label(160, 835, "Rev C board in dashed amber", 16, GOLD, True)
    label(
        54,
        865,
        "USB edge and slider move 0.50 toward +Y. Radio moves 0.50 toward -Y.",
        16,
    )
    label(
        54,
        894,
        "M2 axes (-13.30, 10.85) and (13.30, -10.85). Towers Ø6.90, relief R3.85.",
        16,
    )
    label(
        54,
        923,
        "Numbered circles locate the four posts. Cell, holes and posts are projected.",
        16,
    )
    label(835, 183, "Independent release", 24, INK, True)
    label(835, 213, "M2 × 6 PH0 with a custom reduced neck and split washer", 16, GRAY)
    # Take axial sections through real solids using the plane normal to Y.
    parts = e.structure(captive=True)
    x, y = e.SCREWS[0]
    for center, release in ((975, 0), (1265, 2)):
        label(
            center,
            260,
            "Seated" if not release else "After five turns",
            17,
            TEAL,
            True,
            True,
        )
        scale = 30

        def uv(u, z, center=center, scale=scale):
            return center + u * scale, 265 - z * scale

        def section(key, color, fill, release=release, uv=uv):
            obj = e.shift(parts[key], -x, -y, z=-release if key == "M2 screw 0" else 0)
            obj = obj ^ e.box(7.4, 4, -14, -1.2)
            cross = obj.rotate([-90, 0, 0]).slice(0.001)
            for pts in cross.to_polygons():
                path([uv(i, j) for i, j in pts], color, fill, 0.9)

        section("Sleeve", GRAY, "#DFE9E6")
        section("Base", GRAY, "#D6C4A7")
        section("M2 nut 0", TEAL, "#9DC8BC")
        section("Retainer 0", GOLD, "#E19758")
        section("M2 screw 0", INK, "#778D9A")
        if release:
            tx, ty = uv(1.2, -5.28)
            line(tx, ty, tx + 27, ty, TEAL)
            line(tx, ty + 0.28 * scale, tx + 27, ty + 0.28 * scale, TEAL)
            line(tx + 27, ty + 4, 1365, ty + 4, TEAL)
            label(1370, ty + 8, "0.28", 14, TEAL, True)
    for ix, (name, c) in enumerate(
        [
            ("Sleeve", "#DFE9E6"),
            ("Nut", "#9DC8BC"),
            ("Base", "#D6C4A7"),
            ("Retainer", "#E19758"),
            ("Screw", "#778D9A"),
        ]
    ):
        xx = 840 + ix * 112
        rect(xx, 644, 15, 15, GRAY, c)
        label(xx + 21, 657, name, 15)
    for i, (key, val) in enumerate(
        [
            ("Threaded end", "2.20 long, pitch 0.40"),
            ("Neck and washer", "Ø1.40 neck through Ø1.65 bore"),
            ("Travel to clear nut", "1.72 nominal"),
            ("Travel before capture", "2.22 nominal"),
            ("Travel reserve", "0.50 nominal, 0.25 at worst trial corner"),
        ]
    ):
        y = 711 + i * 38
        label(836, y, key, 16, TEAL, True)
        label(1040, y, val, 16)
        line(835, y + 11, 1399, y + 11, FAINT)
    label(
        835,
        917,
        "Test washer retention, thread engagement and wear on samples.",
        16,
        GRAY,
    )
    label(
        835,
        944,
        "These motion checks do not qualify child safety or manufacture.",
        16,
        GRAY,
    )
    cv.showPage()
    cv.save()
    subprocess.run(
        [
            "pdftoppm",
            "-png",
            "-singlefile",
            "-scale-to",
            "1660",
            str(fn),
            str(fn.with_suffix("")),
        ],
        check=True,
    )


if __name__ == "__main__":
    draw()
