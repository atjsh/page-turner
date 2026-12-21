import json
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

folder = Path(__file__).resolve().parents[3] / "cad/out/lighting"
main = ["beige", "white", "clear", "macro", "controls"]
regions = {
    "beige": (0.39, 0.42),
    "white": (0.39, 0.42),
    "clear": (0.46, 0.47),
    "controls": (0.306, 0.61),
    "macro": (0.355, 0.679),
    "board": (0.35, 0.384),
    "battery": (0.38, 0.45),
    "fastener": (0.47, 0.536),
}
label = {
    "soft": "Soft backlight",
    "soft+mist": "Light haze",
    "soft+air": "Light haze and dust",
    "base": "Original rig",
    "kelvin": "5000 K key",
    "studio": "5000 K + studio 118°",
    "studio212": "5000 K + studio 212°",
    "window": "Daylight studio",
    "finish": "Surface detail",
    "focus": "Selective focus",
    "handle": "Handling",
    "backlit": "Backlight",
    "backlit+air": "Haze and airborne dust",
    "backlit+mist": "Haze only",
    "pick": "Selected",
    "pick-turn": "Selected · 56°",
    "base-turn": "Original · 56°",
}
names = {
    "beige": "Warm beige",
    "white": "Matte white",
    "clear": "Polished clear",
    "macro": "PCB macro",
    "controls": "Controls",
    "battery": "Coin cell",
    "fastener": "M2 screw",
    "board": "Board",
}


def series(subjects, a, b):
    return [(k, a, b) for k in subjects]


cases = [
    ("Color temperature", series(main, "base", "kelvin")),
    ("Environment reflections", series(main, "kelvin", "studio")),
    ("Surface response", series(main, "base", "finish")),
    ("Detail focus", series(main, "base", "focus")),
    ("Metal and lacquer", series(["battery", "fastener", "board"], "base", "finish")),
    ("Daylight studio", series(main + ["board"], "base", "window")),
    ("Handling", series(["beige", "clear", "controls"], "base", "handle")),
    (
        "Optical effects",
        [
            ("clear", "studio", "studio212"),
            ("clear", "backlit", "backlit+mist"),
            ("clear", "backlit+mist", "backlit+air"),
        ],
    ),
    ("Combined look", series(main, "base", "pick")),
    (
        "Board and relight",
        series(["board"], "base", "pick")
        + series(["macro", "board"], "base-turn", "pick-turn"),
    ),
    (
        "Soft backlight",
        [
            ("clear", "backlit", "soft"),
            ("clear", "soft", "soft+mist"),
            ("clear", "soft+mist", "soft+air"),
        ],
    ),
]


def write(draw, xy, s, pt=17, bold=False, fill="#24282e"):
    path = Path("/System/Library/Fonts/Helvetica.ttc")
    font = (
        ImageFont.truetype(str(path), pt, index=int(bold))
        if path.exists()
        else ImageFont.truetype("DejaVuSans.ttf", pt)
    )
    draw.text(xy, s, font=font, fill=fill, anchor="la")


def make(blind=False):
    dest = folder / ("blind" if blind else "plates")
    dest.mkdir(exist_ok=True)
    manifest = {}
    for i, (name, rows) in enumerate(cases, 1):
        key = f"{i:02}"
        if any(
            not (folder / "tests" / k / (v + ".json")).is_file()
            for k, a, b in rows
            for v in (a, b)
        ):
            continue
        board = Image.new("RGB", (1336, 94 + len(rows) * 303), "#f7f7f6")
        d = ImageDraw.Draw(board)
        write(d, (25, 19), f"{key}    " + ("A    /    B" if blind else name), 30, True)
        write(d, (969, 30), "Gallery view and native detail on each side", 16)
        for j, (subject, a, b) in enumerate(rows, 1):
            line = f"{i:02}.{j}"
            if blind and random.Random(line).getrandbits(1):
                a, b = b, a
            manifest[line] = [subject, a, b]
            y = (j - 1) * 303 + 78
            xmid, ymid = regions[subject]
            if name == "Handling" and subject != "controls":
                xmid, ymid = 0.35, 0.27
            if name in ("Optical effects", "Soft backlight") and j >= 2:
                xmid, ymid = 0.59, 0.245
            for side, v in enumerate([a, b]):
                f = folder / "tests" / subject / (v + ".png")
                with Image.open(f) as im:
                    x = 25 + side * 658
                    text = (
                        line
                        + "   "
                        + names[subject]
                        + "     /     "
                        + (("A", "B")[side] if blind else label[v])
                    )
                    write(d, (x, y), text, 17, True)
                    cropx, cropy = round(im.width * xmid), round(im.height * ymid)
                    crop = im.crop((cropx - 119, cropy - 129, cropx + 119, cropy + 129))
                    im.thumbnail((389, 258), Image.Resampling.LANCZOS)
                    board.paste(
                        im, (x + (389 - im.width) // 2, y + 29 + (258 - im.height) // 2)
                    )
                    board.paste(crop, (x + 397, y + 29))
        board.save(dest / (key + ".png"))
    if blind:
        (folder / "work/key.json").write_text(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    make(True)
    make()
