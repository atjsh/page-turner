"""Make the local handoff PDF from the same CAD, board and simulation records."""

import csv
import json
import subprocess
import tempfile
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.pdfbase.pdfmetrics import stringWidth
from reportlab.pdfgen.canvas import Canvas

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / "var/cr2032/media"
MEDIA = ROOT / "cad/out/cr2032-launch/stills"
MODEL = HERE / "model/views"
W, H = 900, 640
INK, GRAY, SEA, RED, LINE, PAPER = (
    "#192A31",
    "#435A64",
    "#06685F",
    "#AD4023",
    "#B8C6C5",
    "#F7F8F6",
)
FONT, BOLD = "Helvetica", "Helvetica-Bold"


def read(path):
    return json.loads((HERE / path).read_text())


def table(path):
    with (HERE / path).open() as stream:
        return list(csv.DictReader(stream))


def text(x, y, content, size=12, color=INK, bold=False, align="left"):
    face = BOLD if bold else FONT
    c.setFillColor(HexColor(color))
    c.setFont(face, size)
    width = stringWidth(content, face, size)
    assert (x if align == "right" else x + width) <= W - 20, content
    printer = {"left": c.drawString, "right": c.drawRightString}[align]
    printer(x, H - y, content)


def block(x, y, w, content, size=12, leading=17, color=GRAY):
    line = ""
    for word in content.split():
        if line and stringWidth(line + " " + word, FONT, size) > w:
            text(x, y, line, size, color)
            y += leading
            line = ""
        line = (line + " " + word).strip()
    text(x, y, line, size, color)
    return y


def rule(x, y, w):
    c.setStrokeColor(HexColor(LINE))
    c.setLineWidth(0.6)
    c.line(x, H - y, x + w, H - y)


def panel(title, section):
    text(36, 33, "PAGE TURNER     /     H4", 10, SEA, True)
    text(864, 33, section.upper(), 10, GRAY, True, "right")
    rule(36, 46, 828)
    text(36, 87, title, 30, INK, True)
    rule(36, 595, 828)
    text(36, 617, "ENGINEERING REVIEW     /     FABRICATION ON HOLD", 9, RED, True)
    text(864, 617, f"CR2032     /     {c.getPageNumber():02}", 9, GRAY, True, "right")


def picture(file, x, y, w, h):
    dst = tmp / (file.stem + ".jpg")
    if not dst.exists():
        subprocess.run(
            [
                "ffmpeg",
                "-v",
                "error",
                "-y",
                "-i",
                file,
                "-frames:v",
                "1",
                "-q:v",
                "2",
                "-pix_fmt",
                "yuvj444p",
                dst,
            ],
            check=True,
        )
    c.drawImage(str(dst), x, H - y - h, w, h, preserveAspectRatio=True)


def note(x, y, width, label, paragraph):
    text(x, y, label, 14, SEA, True)
    return block(x, y + 23, width, paragraph)


def cover():
    panel("One replaceable cell, two retained screws", "01   /   Design decision")
    picture(MEDIA / "beige-rear.png", 36, 115, 516, 344)
    text(577, 142, "H4", 40, INK, True)
    text(577, 165, "HYBRID PLACEMENT    /    FOUR LAYERS", 11, SEA, True)
    block(
        577,
        199,
        276,
        "The 44 × 37.5 × 20.8 mm body is 1 mm deeper than revision C. The slider extends depth to 39.15 mm. Both keys retain the 19.90 mm pitch.",
        14,
        20,
    )
    note(
        577,
        336,
        281,
        "Keep the whole base removable",
        "Two captive M2 screws let the owner lift the base straight off. A single primary CR2032 sits over insulated contacts. There is no battery hatch or USB charging circuit.",
    )
    rule(36, 478, 828)
    note(
        36,
        509,
        383,
        "What the images show",
        "Every new image uses the H4 board, the retained closure and the revision C circuit. The routed boards let us compare six arrangements against one electrical reference.",
    )
    note(
        469,
        509,
        389,
        "What remains open",
        "None of the four new power circuits met every requirement. Test the split supplies with emulators first. Isolation, fast reconnection and the six-month target remain open.",
    )
    c.showPage()


def profiles():
    panel("The key skirts move with the pads", "02   /   Profile comparison")
    text(
        36,
        112,
        "Each column uses a fixed view. Only the active cap, stem and return spring move through 2.8 mm.",
        12,
        GRAY,
    )
    for i, (model, view) in enumerate(
        [("C", "corner"), ("H4", "corner"), ("C", "side"), ("H4", "side")]
    ):
        x = 92 + i * 195
        text(
            x,
            141,
            ("Revision C" if model == "C" else "H4") + "  /  " + view,
            11,
            SEA if model == "H4" else GRAY,
            True,
        )
        for j, state in enumerate(("rest", "left", "right")):
            y = 153 + j * 131
            picture(CACHE / f"profiles/{model}-{state}-{view}.png", x, y, 188, 123)
            if not i:
                text(36, y + 65, state.title(), 11, INK, True)
    block(
        36,
        564,
        828,
        "The wider shoulders follow the base. In the corner view the center rib screens the switches when one key bottoms out. The single recessed band continues around the shell. Left and right here follow the rear camera.",
        12,
        16,
    )
    c.showPage()


def opening():
    panel("Access through the full base", "03   /   Mechanical trial")
    views = [
        ("underside", "1   /   Two recessed PH0 heads"),
        ("fastener", "2   /   Custom M2 neck and split retainer"),
        ("battery", "3   /   Base removed, positive face up"),
        ("contacts", "4   /   Insulated contact area"),
        ("circuit", "5   /   Component face and switches"),
        ("switch-side", "6   /   Switch face before soldering"),
    ]
    for j, (file, label) in enumerate(views):
        x = 36 + 278 * (j % 3)
        y = 108 + 201 * (j // 3)
        picture(MODEL / f"{file}.png", x, y, 272, 175)
        text(x + 17, y + 190, label, 11, INK, True)
    note(
        36,
        530,
        392,
        "Check the motion with inert gauges",
        "The screw can travel 2.22 mm. It needs 1.72 mm to clear the nut. The modeled reserve is 0.25 to 0.75 mm across 64 tolerance combinations.",
    )
    note(
        466,
        530,
        394,
        "Confirm retention on physical samples",
        "Check the split ring, adhesive, nut capture, repeated opening, shim support and cell contact pressure. Two rigid tabs collided in 66 of 141 opening poses.",
    )
    c.showPage()


def copper():
    panel("What the extra copper layers buy", "04   /   Layout trials")
    picture(HERE / "boards/placements.png", 36, 113, 473, 347)
    checks = read("boards/checks.json")
    for i, line in enumerate(
        [("Board", "Trace mm", "Supply mm", "Vias")]
        + [
            (
                name,
                f"{checks[name]['length_mm']:.2f}",
                f"{checks[name]['supply_mm']:.2f}",
                str(checks[name]["vias"]),
            )
            for name in ("V2", "V4", "F2", "F4", "H2", "H4")
        ]
    ):
        y = 139 + 27 * i
        rule(534, y + 8, 330)
        for j, (x, v) in enumerate(zip((534, 684, 788, 861), line)):
            text(
                x,
                y,
                v,
                11 if not i else 12,
                SEA if i == 6 else INK,
                i in (0, 6),
                "right" if j else "left",
            )
    note(
        534,
        346,
        328,
        "H4 keeps the two banks aligned",
        "F4 uses 19.61 mm less trace and one fewer via. H4 distributes the capacitors across both sides of the cell and keeps each local group in a straight row.",
    )
    text(534, 463, "Three units with labor, per unit", 11, GRAY)
    text(534, 484, "$87.87 on two layers    /    $91.28 on four", 12, INK, True)
    note(
        36,
        515,
        390,
        "All six pass the geometric checks",
        "Each board has 154 verified pins, 43 factory placements and two hand-soldered switches. A connected ground reference runs under both USB signals.",
    )
    note(
        470,
        515,
        392,
        "The impedance check remains open",
        "Two-layer ends exceed the project window. Four layers fit at nominal dimensions, but a combined etch corner falls near 74 ohms. Confirm the stack and measure a coupon.",
    )
    c.showPage()


def power():
    panel("A fast reconnect can still stop the device", "05   /   Power simulations")
    block(
        36,
        116,
        820,
        "At 2.90 V and 45 ohms, the regulator must survive the initial Bluetooth traffic before a reader can grant a slower interval. The warning stays at 2.30 V. Each trial uses four capacitors at 100 µF effective each.",
        13,
        18,
    )
    lines = [
        ("Supply concept", "7.5 ms", "15 ms", "30 ms", "USB only", "Main limitation")
    ]
    labels = [
        "Shared storage",
        "Separate supplies",
        "Regulated cell",
        "Select then regulate",
    ]
    issues = [
        "Low voltage on fast starts",
        "Low voltage on fast starts",
        "14 mV of headroom at 7.5 ms",
        "Converter input falls to 1.731 V",
    ]
    for desc, r, issue in zip(
        labels, table("power/comparison.csv"), issues, strict=True
    ):
        assert r["release"] == "hold"
        lines.append(
            (
                desc,
                *[
                    f"{float(r[k]):.3f} V"
                    for k in ("fast_V", "pair_V", "normal_V", "wired16_low_V")
                ],
                issue,
            )
        )
    for i, row in enumerate(lines):
        y = 190 + 35 * i
        rule(36, y + 11, 828)
        for j, (x, s) in enumerate(zip((36, 268, 360, 452, 553, 589), row)):
            text(
                x,
                y,
                s,
                12,
                RED if j in (1, 2) and i in (1, 2) else INK,
                i in (0, 2),
                "right" if 1 <= j <= 4 else "left",
            )
    text(
        36,
        365,
        "The USB column uses a 4.75 V input, a 16 mA wired load and no cell. The control fell to 2.072 V under adverse conditions.",
        11,
        GRAY,
    )
    note(
        36,
        410,
        386,
        "Next bench test with emulators",
        "Start with separate battery and USB supplies. In the bounce model the rail recovered in 40.55 ms with one restart. A recently inserted cell needed much longer. A valid supply must gate reset and input.",
    )
    note(
        471,
        410,
        389,
        "Six months depends on usable capacity",
        "Two hours, 100 turns and four sessions per day require 95.25 mAh over 183 days for the fast split-supply case. The Panasonic curve provides only 59.3 mAh before the modeled wake limit, even without extra reserve.",
    )
    rule(36, 520, 828)
    text(36, 544, "DO NOT CONNECT A PRIMARY CELL", 11, RED, True)
    block(
        36,
        565,
        828,
        "The lower-resistance alternative improves the model but leaves reverse current and single faults unresolved. X1 represents control behavior. Its circuit, package, current and cost remain open.",
        12,
        16,
    )
    c.showPage()


def firmware():
    panel("A restart must never turn a page", "06   /   Firmware and release tests")
    picture(MODEL / "exploded.png", 36, 108, 404, 303)
    note(
        470,
        133,
        380,
        "When the cable moves",
        "Invalidate queued input and recheck the supply after 50 ms without another edge. The trial checks the raw cell and the rail independently. A power warning shuts down even while VBUS is present.",
    )
    note(
        470,
        251,
        380,
        "When the reader reconnects",
        "For a known peer, ignore early input for 1.2 seconds. After both simulated peers restarted, the first fresh tap arrived in 1.35 to 1.38 seconds. Held keys require a release.",
    )
    note(
        470,
        370,
        380,
        "When the device is idle",
        "Sleep after 15 minutes on battery. A normal wake press only wakes the device. A low-voltage shutdown disables key wake.",
    )
    rule(36, 462, 828)
    note(
        36,
        494,
        389,
        "Checked in software",
        "The ARM build and all 15 storage tests passed. Guarded virtual readers received all 1,632 taps. Tests also covered 240 source changes, 1,212 cold starts and a nested ADC callback.",
    )
    note(
        470,
        494,
        390,
        "Still requires hardware",
        "Measure rail recovery and the first accepted wireless tap separately. Check settings during a save, stale keys on the former host, both plug orientations, enumeration, suspend, resume and wired setup.",
    )
    c.showPage()


def album():
    panel("One assembly in three finishes", "07   /   Rendered portraits")
    for i, color in enumerate(("beige", "white", "clear")):
        x = 36 + i * 278
        text(x, 124, color.title(), 14, SEA, True)
        for j, suffix in enumerate(("", "-rear")):
            picture(MEDIA / f"{color}{suffix}.png", x, 141 + j * 187, 271, 181)
    block(
        36,
        543,
        820,
        "The viewer and film use the same 91 modeled parts. The 20-second film keeps the 14 shots, four keypresses and original piano score. The last 32 frames hold the closing view.",
        13,
        18,
    )
    c.showPage()


if __name__ == "__main__":
    dest = HERE / "output/pdf"
    dest.mkdir(parents=True, exist_ok=True)
    scratch = ROOT / "var/cr2032/tmp/pdfs"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        tmp = Path(folder)
        c = Canvas(
            str(dest / "review.pdf"), pagesize=(W, H), invariant=1, pageCompression=1
        )
        c.setTitle("Page Turner H4 | CR2032 design review")
        c.setAuthor("Page Turner")
        cover()
        profiles()
        opening()
        copper()
        power()
        firmware()
        album()
        c.save()
