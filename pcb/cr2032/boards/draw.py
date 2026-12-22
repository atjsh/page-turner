"""Matched views of the saved KiCad routes and the two separate control profiles."""

import hashlib
import json
import subprocess
import sys
from functools import cache

import interface as m
import shapely as sh
from reportlab.lib.colors import HexColor
from reportlab.pdfgen.canvas import Canvas
from shapely.affinity import rotate, scale, translate

sys.path[:0] = [str(m.ROOT / "pcb/placements"), str(m.ROOT / "pcb/single-cell/fit")]
import motion
from compare import PACKAGES
from fab_geometry import capsule, children, design, one, require, stroke, vals

W, H = 1500, 1100
INK, GRAY, TEAL, GOLD = "#163548", "#526E7B", "#006D63", "#AE511B"
FIELD, PAPER, EDGE = "#F4F7F6", "#FFFFFF", "#B9D1CA"
POWER = "#B44626"
BLU = "#4060A6"
PURPLE = "#725386"
GND = "#B0D0C4"
GROUPS = [
    ("Cell and protection", "#95651C", "BT1 BT2 R3 D1"),
    ("Storage", POWER, "C3 C7 C8 C9 C10 C11"),
    ("USB data", BLU, "J1 D3 D4 R1 R2"),
    ("Wired power", TEAL, "U2 D2 Q2 C1 C2 C5 C12 R5 R6 R8 R9"),
    (
        "Enable and sensing",
        PURPLE,
        "U3 U4 SW3 C13 C14 C15 R4 R7 R10 R11 R12 R13 R14 R15",
    ),
    ("Radio and bypass", INK, "U1 C4 C6"),
]
COLORS = {k: c for _, c, refs in GROUPS for k in refs.split()}
NAMES = ["Visual harmony", "Functional grouping", "Hybrid"]
XS = (260, 750, 1240)
METRICS = json.loads((m.HERE / "checks.json").read_text())


def text(x, y, label, size=13, color=INK, bold=False, align="left", angle=0):
    cv.saveState()
    cv.translate(x, y)
    cv.rotate(angle)
    cv.setFillColor(HexColor(color))
    cv.setFont("Helvetica-Bold" if bold else "Helvetica", size)
    attr = {
        "left": cv.drawString,
        "right": cv.drawRightString,
        "center": cv.drawCentredString,
    }
    attr[align](0, -0.33 * size, label)
    cv.restoreState()


def paint(color, edge=None, width=1):
    if color:
        cv.setFillColor(HexColor(color))
    if edge:
        cv.setStrokeColor(HexColor(edge))
    cv.setLineWidth(width)
    return {"stroke": int(bool(edge)), "fill": int(bool(color))}


def line(x, y, u, v, color=EDGE, width=1):
    paint(None, color, width)
    cv.line(x, y, u, v)


def title(page, heading, sub):
    cv.setLineCap(1)
    cv.rect(0, 0, W, H, **paint(FIELD))
    text(38, H - 35, "PAGE TURNER    /    CR2032    /    BOARD STUDIES", 15, TEAL, True)
    text(
        W - 38,
        H - 35,
        f"ENGINEERING REVIEW ONLY      /      {page:02}     OF     06",
        15,
        GRAY,
        True,
        "right",
    )
    text(38, H - 81, heading, 34, INK, True)
    text(38, H - 121, sub, 18, GRAY)
    line(38, H - 147, W - 38, H - 147, EDGE, 1.6)


@cache
def source(name):
    file = m.HERE / f"{name}.kicad_pcb"
    require(
        hashlib.sha256(file.read_bytes()).hexdigest() == METRICS[name]["board_sha256"],
        "Stale screen " + name,
    )
    return design(file)


class View:
    """Viewed from the service side. USB up, slider left."""

    def __init__(self, x, y, k):
        self.x, self.y, self.k = x, y, k

    def xy(self, x, y):
        return self.x - x * self.k, self.y + y * self.k

    def disc(self, x, y, r, c, edge=None, width=1):
        cv.circle(*self.xy(x, y), r * self.k, **paint(c, edge, width))

    def poly(self, shape, c, edge=None, width=1):
        path = cv.beginPath()
        for i, p in enumerate(shape.exterior.coords):
            (path.moveTo if i == 0 else path.lineTo)(*self.xy(*p))
        path.close()
        cv.drawPath(path, **paint(c, edge, width))

    def track(self, a, b, w, c):
        line(*self.xy(*a), *self.xy(*b), c, w * self.k)

    def word(self, x, y, label, size=10, c=INK, angle=0):
        text(*self.xy(x, y), label, size, c, True, "center", angle)

    def base(self, assembly=False):
        self.poly(sh.Polygon(m.outline()), "#E0EDE8" if assembly else PAPER, TEAL, 1.4)
        if assembly:
            for x, y in m.SCREWS:
                self.disc(x, y, 3.45, "#E7DDD2", "#88745E", 1)
                self.disc(x, y, 1.1, FIELD, "#88745E", 1)

    def pads(self, pads, layer=None):
        for p in pads:
            if p.hole and not p.hole[0]:
                continue
            if layer and layer != "F.Cu" and not p.hole:
                continue
            if layer is None and p.ref == "VIA":
                continue
            shape = scale(translate(p.metal, -100, 100), 1, -1, origin=(0, 0))
            self.poly(
                shape,
                "#D3A659"
                if not layer
                else ("#8EA994" if p.net == "/GND" else "#C49652"),
            )
        for p in pads:
            if p.hole and (layer or p.ref != "VIA"):
                _, a, b, w = p.hole
                self.poly(
                    stroke((a[0] - 100, -a[1] - 100), (b[0] - 100, -b[1] - 100), w),
                    FIELD if layer else "#93ACA7",
                )

    def board(self, name, mode):
        _, parts, pads = source(name)
        self.base(True)
        self.pads(pads)
        for ref, fp in parts.items():
            x, y, *a = vals(fp, "at")
            x, y = x - 100, y - 100
            if ref in ("SW1", "SW2") or ref.startswith("TP"):
                if mode == "groups":
                    self.word(x, y, ref, 6.4 if ref.startswith("TP") else 10)
                continue
            package = fp[1].split(":")[1]
            w, h = PACKAGES[package]
            y += {"USB4215": 3.425, "SW_SPDT_PCM12": 0.33}.get(package, 0)
            body = rotate(
                sh.box(x - w / 2, y - h / 2, x + w / 2, y + h / 2), -(a or [0])[0]
            )
            fill = COLORS[ref] if mode == "groups" or COLORS[ref] == POWER else INK
            self.poly(body, fill)
            if mode == "groups" or ref in ("U1", "J1", "SW3") or fill == POWER:
                font = min(
                    12,
                    self.k * (0.8 * min(w, h)),
                    self.k * (1.35 * max(w, h)) / len(ref),
                )
                label = {"J1": "USB-C", "U1": "BLE", "SW3": "Slider"}.get(ref, ref)
                self.word(
                    x,
                    y,
                    label,
                    font,
                    PAPER,
                    (90 if w < h else 0) + (a or [0])[0] if ref != "BT1" else -30,
                )
        for point in m.SUPPORTS:
            self.disc(*point, 0.875, PAPER, TEAL, 1.4)
        if mode == "cell":
            self.disc(0, 0, 10, "#D2DAD9", GRAY, 1.4)
            self.disc(0, 0, 9.57, "#E9EFEE", PAPER, 2)
            self.disc(0, 0, 8.8, None, "#ACBAB6")
            self.word(0, 1.2, "CR2032", 18)
            self.word(0, -1.1, "3 V   /   PRIMARY", 10, GRAY)
        elif mode == "bare":
            cv.setDash(3, 3)
            self.disc(0, 0, 10, None, "#89A399", 1)
            cv.setDash()

    def copper(self, name, layer):
        board, _, pads = source(name)
        self.base()
        for zone in children(board, "zone"):
            for poly in children(zone, "filled_polygon"):
                if one(poly, "layer") != layer:
                    continue
                pts = [
                    (p[1] - 100, p[2] - 100) for p in children(vals(poly, "pts"), "xy")
                ]
                self.poly(sh.Polygon(pts), GND)
        for t in children(board, "segment"):
            if one(t, "layer") != layer:
                continue
            net = one(t, "net")
            color = (
                POWER
                if net.startswith("/USB_")
                else TEAL
                if net
                in (
                    "/CELL",
                    "/LIMIT",
                    "/REG",
                    "/SOFT",
                    "/SOURCE",
                    "/USB5",
                    "/VBUS",
                    "/VDD",
                )
                else INK
            )
            pts = [tuple(n - 100 for n in vals(t, tag)) for tag in ("start", "end")]
            self.track(*pts, one(t, "width"), color)
        self.pads(pads, layer)


def assembly():
    title(
        1,
        "One cell, three placements",
        "Service side with the base removed. USB-C faces up. The red parts are six 220 µF capacitors. The same component positions apply to both stacks.",
    )
    for i, (x, layout) in enumerate(zip(XS, "VFH")):
        text(x, 919, layout + "    /    " + NAMES[i], 21, INK, True, "center")
        text(
            x,
            888,
            (
                "Matching banks at 2.25 mm pitch",
                "Five capacitors near the load switch",
                "A 2.45 mm pitch across two banks",
            )[i],
            16,
            GRAY,
            False,
            "center",
        )
        for y, mode in ((664, "cell"), (248, "bare")):
            View(x, y, 11.6).board(layout + "4", mode)
    line(38, 455, W - 38, 455)
    text(
        38,
        27,
        "Dashed circles show the 20 mm cell footprint. White rings mark four supports. Contact bodies are schematic. The lift strip is omitted for clarity.",
        15,
        GRAY,
    )
    cv.showPage()


def groups():
    title(
        2,
        "Electrical groups and test access",
        "Labels follow the control schematic. Seven gold test pads are accessible with the cell and insulation removed. Key bodies sit on the opposite face.",
    )
    for i, (x, layout) in enumerate(zip(XS, "VFH")):
        text(x, 904, NAMES[i], 21, INK, True, "center")
        View(x, 654, 12.2).board(layout + "4", "groups")
        lines = [
            [
                "Two banks of three flank the cell.",
                "The reset and VDD probe pads move",
                "to clear the aligned battery-side bank.",
            ],
            [
                "The key hole breaks the bank into 3 + 2.",
                "R7 moves alongside R5. C9 shifts toward",
                "USB to keep the nearby support clear.",
            ],
            [
                "Two capacitors line up below the clip.",
                "A third moves past R3 and D1. All three",
                "opposite the clip share one straight edge.",
            ],
        ][i]
        for j, label in enumerate(lines):
            text(x, 401 - j * 24, label, 17, GRAY, False, "center")
    line(38, 301, W - 38, 301)
    for i, (label, color, _) in enumerate(GROUPS):
        x = 42 + (i % 3) * 489
        y = 254 - (i // 3) * 49
        cv.roundRect(x, y - 9, 18, 18, 3, **paint(color))
        text(x + 30, y, label, 18, INK, True)
    line(38, 156, W - 38, 156)
    text(40, 116, "Tool clearances", 20, INK, True)
    text(
        40,
        82,
        "Across all six boards, the tightest vertical probe path is TP1 beside D1 at 0.695 mm. The tightest iron approach leaves 0.170 mm at a switch pin.",
        17,
        GRAY,
    )
    text(
        40,
        49,
        "The gauges use a 0.65 mm probe and a 0.80 mm iron tip. Check actual solder fillets, tool angles, hidden stakes and probe compression on hardware.",
        17,
        GRAY,
    )
    cv.showPage()


def copper(page, heading, layers, sub):
    title(page, heading, sub)
    for i, (x, layout) in enumerate(zip(XS, "VFH")):
        text(x, 920, NAMES[i], 19, INK, True, "center")
        for j, (suffix, layer) in enumerate(layers):
            name = layout + suffix
            y = (696, 256)[j]
            View(x, y, 11.4).copper(name, layer)
            r = METRICS[name]
            text(
                x,
                y - 196,
                f"{name}    /    {layer}    /    {r['vias']} vias    /    {r['length_mm']:.2f} mm total",
                15,
                INK,
                True,
                "center",
            )
    line(38, 476, W - 38, 476)
    text(
        40,
        23,
        "Same viewing direction throughout. Pale green shows ground pours. Teal marks supply traces, navy marks signals and orange marks USB data. Length totals cover both faces.",
        15,
        GRAY,
    )
    cv.showPage()


def overlay():
    title(
        6,
        "Changing the board around fixed keys",
        "The rounded reference and the longer fit blank serve different purposes. Both are shown at the same scale as the routed trial. Dimensions are in millimeters.",
    )
    v = View(448, 510, 20)
    v.base()
    for case, color, dashes in zip(motion.CASES[:2], (GRAY, GOLD), ((2, 3), (7, 4))):
        sections = motion.blank(case).slice(-2).to_polygons()
        outer = max((sh.Polygon(p) for p in sections), key=lambda p: p.area)
        cv.setDash(*dashes)
        v.poly(outer, None, color, 2)
        cv.setDash()
    v.poly(sh.Polygon(m.outline()), None, TEAL, 2.4)
    for x, y, w, h in m.drills():
        v.poly(stroke(*capsule((x, y), w, h)), FIELD, GRAY, 1.4)
    for x, y in m.SCREWS:
        v.disc(x, y, 3.45, "#E7DDD2", GRAY, 1.5)
        v.disc(x, y, 1.1, PAPER, GRAY, 1)
        v.word(x, y, "M2", 15)
    for pt in m.SUPPORTS:
        v.disc(*pt, 0.875, PAPER, TEAL, 2)
    v.disc(0, 0, 10, None, "#637786", 1.3)
    v.word(0, 0, "Ø20 cell", 15)
    v.poly(sh.box(-9, -15.1, 9, -10.85), "#D3E7DF")
    v.word(0, -13, "18.00 antenna exclusion", 15, TEAL)
    v.word(0, 14.2, "USB-C", 14)
    v.word(m.SLIDE[0], 12, "Slider", 14)
    line(72, 891, 824, 891, INK)
    for x in (72, 824):
        line(x, 885, x, 897, INK)
    text(448, 910, "37.60 board width", 16, INK, True, "center")
    x = 902
    text(x, 875, "Net blank area after 12 component cuts", 21, INK, True)
    for i, (label, color) in enumerate(
        [
            ("Revision C     /     951.512 mm²", GRAY),
            ("Rounded CR2032 fit blank     /     979.563 mm²", GOLD),
            ("Routed trial     /     972.668 mm²", TEAL),
        ]
    ):
        y = 831 - 43 * i
        line(x, y, x + 43, y, color, 3)
        text(x + 60, y, label, 18, color, True)
    line(x, 704, 1450, 704)
    items = [
        ("Interface", "Revision C", "Trial"),
        ("Body depth", "36.50", "37.50"),
        ("Key pitch", "19.90", "19.90"),
        ("Port mouth Y", "+16.73", "+17.23"),
        ("Slider Y", "+12.65", "+13.15"),
        ("Radio Y", "−10.35", "−10.85"),
        ("Tower diameter", "7.35", "6.90"),
        ("Cutout radius¹", "4.05", "3.85"),
    ]
    for i, (key, a, b) in enumerate(items):
        for u, t in zip((x, x + 258, x + 440), (key, a, b)):
            text(u, 665 - 40 * i, t, 17, INK if i == 0 else GRAY, i == 0)
    line(x, 345, 1450, 345)
    for i, t in enumerate(
        [
            "Positive Y points toward USB. The centers of the keys,",
            "contacts, supports and two screws remain fixed.",
            "¹ Minimum distance to a straight shoulder in the trial.",
        ]
    ):
        text(x, 300 - 29 * i, t, 16, GRAY)
    text(
        45,
        93,
        "The 20 straight edges add 21.156 mm² over revision C. They give up 6.895 mm² against the longer rounded blank.",
        18,
        INK,
        True,
    )
    text(
        45,
        55,
        "M2 tower clearance is 0.40 mm at nominal geometry. Insertion into the sleeve leaves 0.15 mm. Account for router radius, tolerances and retainer wear before release.",
        16,
        GRAY,
    )
    cv.showPage()


if __name__ == "__main__":
    pdf = m.HERE / "comparison.pdf"
    cv = Canvas(str(pdf), pagesize=(W, H), invariant=1, pageCompression=1)
    cv.setTitle("Page Turner • CR2032 board comparison")
    cv.setLineCap(1)
    assembly()
    groups()
    copper(
        3,
        "Component-side copper",
        (("2", "F.Cu"), ("4", "F.Cu")),
        "Two layers above, four below. The two-layer pair widens to 0.96 mm for its middle run. Both use 0.20 mm at the ends.",
    )
    copper(
        4,
        "Switch-side copper",
        (("2", "B.Cu"), ("4", "B.Cu")),
        "The two-layer return shares the reverse face with signals. The four-layer return has a dedicated internal plane.",
    )
    copper(
        5,
        "Internal copper on four layers",
        (("4", "In1.Cu"), ("4", "In2.Cu")),
        "Both inner planes carry ground. The antenna exclusion and the openings around drilled features remain visible on each layer.",
    )
    overlay()
    cv.save()
    for page, name in enumerate(
        ["placements", "groups", "front", "back", "inner", "overlay"], 1
    ):
        subprocess.run(
            [
                "pdftocairo",
                "-f",
                str(page),
                "-l",
                str(page),
                "-singlefile",
                "-png",
                "-scale-to",
                "1700",
                pdf,
                m.HERE / name,
            ],
            check=True,
        )
