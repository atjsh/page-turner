import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parents[2]
out = root / "cad/out/review"
font = Path("/System/Library/Fonts/Helvetica.ttc")
paper = "#faf9f6"
ink = "#202225"
grey = "#64676d"


def text(draw, x, y, s, size=24, strong=False, colour=ink, right=False):
    if font.is_file():
        face = ImageFont.truetype(str(font), size, index=int(strong))
    else:
        face = ImageFont.truetype(
            "DejaVuSans-Bold.ttf" if strong else "DejaVuSans.ttf", size
        )
    draw.text((x, y), s, font=face, fill=colour, anchor="ra" if right else "la")


def label(canvas, title, sub):
    d = ImageDraw.Draw(canvas)
    text(d, 44, 31, title, 42, True)
    text(d, canvas.width - 44, 48, sub, 20, False, grey, True)
    return d


def parts():
    rows = json.loads((root / "website/public/parts.json").read_text())
    order = [
        35,
        58,
        67,
        60,
        17,
        3,
        61,
        29,
        30,
        44,
        16,
        59,
        74,
        63,
        72,
        56,
        27,
        65,
        75,
        64,
        73,
        57,
        28,
        66,
        38,
        39,
        36,
        37,
        0,
        1,
        43,
        21,
        32,
        40,
        69,
        71,
        70,
        20,
        18,
        19,
        31,
        2,
        41,
        62,
        33,
        34,
        42,
        68,
        45,
        46,
        22,
        23,
        24,
        25,
        26,
        4,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        15,
        5,
        6,
        7,
        47,
        48,
        49,
        50,
        51,
        52,
        53,
        54,
        55,
    ]
    assert sorted(order) == list(range(76)) and len(rows) == 76
    by_id = {r["id"]: r for r in rows}
    canvas = Image.new("RGB", (88 + 5 * 19 + 6 * 360, 118 + 13 * 318), paper)
    d = label(
        canvas,
        "Page Turner   /   Parts",
        "76 CAD parts     ·     Individual magnifications     ·     Dimensions in mm",
    )
    for i, k in enumerate(order):
        key = f"part_{k:03}"
        entry = by_id[key]
        im = Image.open(out / "tiles" / (key + ".png"))
        assert im.size == (360, 240) and np.asarray(im).std() > 1
        x = 44 + i % 6 * 379
        y = 113 + i // 6 * 318
        canvas.paste(im, (x, y))
        name = (
            entry["name"]
            .replace("Copper and vias.001", "Copper and vias 2")
            .replace("M2 x 6", "M2 × 6")
        )
        text(d, x, y + 248, name, 20, True)
        text(d, x + 360, y + 250, key, 16, False, grey, True)
        size = " × ".join(f"{a:.3f}".rstrip("0").rstrip(".") for a in entry["size"])
        text(d, x, y + 275, size, 17, False, grey)
    canvas.save(out / "parts.png")


def plate(output, title, sub, rows, columns, w, h):
    canvas = Image.new(
        "RGB",
        (
            2 * 44 + (w + 20) * columns - 20,
            124 + ((len(rows) + columns - 1) // columns) * (h + 68),
        ),
        paper,
    )
    d = label(canvas, title, sub)
    for i, (filename, desc) in enumerate(rows):
        im = Image.open(out / filename)
        im.thumbnail((w, h), Image.Resampling.LANCZOS)
        x = 44 + (i % columns) * (w + 20)
        y = 112 + (i // columns) * (h + 68)
        canvas.paste(im, (x + (w - im.width) // 2, y + (h - im.height) // 2))
        text(d, x, y + h + 11, desc, 24, True)
    canvas.save(out / output)


def gallery():
    main = ["beige", "white", "clear"]
    finishes = ["Warm beige", "Matte white", "Polished clear"]
    plate(
        "finishes.png",
        "Page Turner   /   Finishes",
        "44 × 36.5 × 20.8 mm     ·     38.15 mm deep with slider",
        [
            (f"images/{key}{suffix}.png", title + "    /    " + label)
            for suffix, label in (("", "Controls"), ("-rear", "Rear"))
            for key, title in zip(main, finishes)
        ],
        3,
        720,
        480,
    )
    plate(
        "slider.png",
        "Page Turner   /   Slider",
        "Nominal travel 1.50 mm",
        [
            ("work/controls-home.png", "First detent"),
            ("work/controls-end.png", "Second detent"),
        ],
        2,
        864,
        540,
    )
    detail = [
        ("board", "Black solder mask and ENIG"),
        ("battery", "CR2032 and spring contact"),
        ("controls", "USB-C and power slider"),
        ("fastener", "Recessed M2 screw"),
        ("switch", "Switch at rest"),
        ("switch-pressed", "2.8 mm press"),
    ]
    plate(
        "details.png",
        "Page Turner   /   Details",
        "Component side     ·     Controls     ·     Switch travel",
        [(f"images/{key}.png", name) for key, name in detail],
        2,
        840,
        630,
    )
    plate(
        "comparison.png",
        "Page Turner   /   Board",
        "Same camera and lights     ·     Before and after",
        [
            ("work/original.png", "Existing CAD materials"),
            ("images/board.png", "Revised materials and solder"),
        ],
        2,
        1024,
        768,
    )
    plate(
        "macro.png",
        "Page Turner   /   Close inspection",
        "Same camera and lights     ·     Approximate field width 15 mm",
        [
            ("work/original-macro.png", "Existing CAD materials"),
            ("work/macro.png", "Revised materials and solder"),
        ],
        2,
        1024,
        683,
    )
    rows = (
        list(zip(main, finishes))
        + [(k + "-rear", d + " rear") for k, d in zip(main, finishes)]
        + [("exploded", "Assembly stack"), ("caps", "Finger pad and underside")]
        + detail
    )
    assert len(rows) == 14
    lines = [
        "# Page Turner",
        "",
        "![Three finishes](finishes.png)",
        "",
        "[Parts sheet](parts.png) · [Board comparison](comparison.png) · [Component close-up](macro.png) · [Slider travel](slider.png) · [Shared materials](materials.blend)",
        "",
        "## Assembly",
        "",
        "Standard black solder mask with ENIG. The seven test lands stay bare. Solder wets the fitted parts. The clear case uses a frosted slider.",
        "",
        "These are visual checks. Solder shapes, the switch interior and printed finishes are estimates. Eight of 24 slider tolerance cases exceed the sampled travel. The PCB remains on fabrication hold.",
        "",
        "| View | Full size | Editable scene |",
        "| --- | --- | --- |",
    ]
    for name, desc in rows:
        lines.append(
            f"| {desc} | [PNG](images/{name}.png) | [Blender](scenes/{name}.blend) |"
        )
    lines.extend(
        [
            "",
            "## Reference studies",
            "",
            "Each editable study reconstructs a small area of a photograph. Their scales and hidden routes are estimates. Use the KiCad fragments for appearance only.",
            "",
            "The reference photographs were used for comparison. Only the lighting and material treatment carry over to the Page Turner.",
            "",
            "[Independent comparison](verify/report.md) · [PCB alignment](verify/artwork.md) · [Lighting and pads](verify/board-review.md)",
            "",
            "| Study | Comparison | Render | Alternate light | Geometry |",
            "| --- | --- | --- | --- | --- |",
        ]
    )
    for key, name in (("dvd", "Fine leads and tracks"), ("smd", "Surface-mount parts")):
        lines.append(
            f"| {name} | [Pixels](verify/{key}.png) | [PNG]({key}/render.png) | [PNG]({key}/relit.png) | [Blender]({key}/study.blend) · [KiCad]({key}/study.kicad_pcb) |"
        )
    lines.extend(
        [
            "",
            "![Board and switch details](details.png)",
            "",
            "[Dimensions](dimensions.csv) · [Validation data](verify/assembly.json) · [Fine leads study notes](dvd/Notes.md) · [Dark board study notes](smd/README.md)",
        ]
    )
    (out / "dimensions.csv").write_bytes((root / "pcb/dimensions.csv").read_bytes())
    for src, target in [("dvd", "dvd/Notes.md"), ("smd", "smd/README.md")]:
        (out / target).write_bytes(
            (Path(__file__).parent / src / "README.md").read_bytes()
        )
    (out / "Review.md").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parts()
    if (out / "images/clear-rear.png").exists():
        gallery()
