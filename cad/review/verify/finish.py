import json
import os
import shutil
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from studies import font, luminance, out


def project():
    blender = (
        os.environ.get("BLENDER")
        or shutil.which("blender")
        or "/Applications/Blender.app/Contents/MacOS/Blender"
    )
    subprocess.run(
        [
            blender,
            "-b",
            out.parent / "scenes/board.blend",
            "-t",
            "2",
            "--python-exit-code",
            "1",
            "-P",
            Path(__file__).with_name("project.py"),
        ],
        check=True,
    )
    return sorted(json.loads((out / "centres.json").read_text()).items())


def crop(image, point, side):
    h, w = image.shape[:2]
    x, y = round(point[0] * w), round(point[1] * h)
    r = side // 2
    return image[y - r : y + r, x - r : x + r]


def report():
    points = project()
    shots = [out.parent / "images/board.png", out.parent / "work/board-light.png"]
    thumbnails = Image.new("RGB", (830, 339), "#f5f6f8")
    dc = ImageDraw.Draw(thumbnails)
    dc.text((24, 16), "Seven ENIG test pads", fill="#132939", font=font(21, True))
    for i, (title, _) in enumerate(points):
        dc.text((148 + i * 97, 61), title, fill="#426071", font=font(15, True))
    rows = [
        "# Black mask and ENIG",
        "![Exposed pads under two light directions](pads.png)",
        "Each panel is an 88 px native crop. Pad centres are projected through the saved camera from the Gerber mask openings. The centre measurement spans 16 × 16 px in the main view and 10 × 10 px under rotated lighting. The visual check covers the entire exposed pad.",
        "| Lighting | Mean IC | Mean mask | Lead P99 | Solder P99 | Clipped pixels |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for i, (path, label) in enumerate(zip(shots, ("Main", "Rotated"))):
        image = np.array(Image.open(path).convert("RGB"))
        y = 88 + i * 110
        dc.text((24, y + 34), label, fill="#243c51", font=font(16, True))
        for j, (_, point) in enumerate(points):
            tc = crop(image, point, 88)
            thumbnails.paste(Image.fromarray(tc), (148 + j * 97, y))
            centre = crop(image, point, round(image.shape[1] / 120)).astype(float)
            assert (
                (centre[:, :, 0] > centre[:, :, 1])
                & (centre[:, :, 1] > centre[:, :, 2])
            ).mean() > 0.97
            lum = luminance(centre)
            assert lum.min() > lum.mean() * 0.60
        measures = []
        for x, y, side, kind in [
            (1130, 523, 64, 0),
            (1231, 733, 34, 0),
            (640, 337, 40, 1),
            (849, 687, 40, 1),
        ]:
            area = luminance(
                crop(image, (x / 1920, y / 1440), round(side * image.shape[1] / 1920))
            )
            measures.append(np.percentile(area, 99) if kind else area.mean())
        clipped = 100 * np.mean((image == 255).any(axis=2))
        rows.append(
            "| "
            + label
            + " | "
            + " | ".join(f"{m:.1f}" for m in measures)
            + f" | {clipped:.3f}% |"
        )
    thumbnails.save(out / "pads.png")
    rows += [
        "",
        "Both directions retain red > green > blue in at least 97% of every pad centre, with no centre pixels falling below 60% of the patch mean. These local checks catch dark streaks without penalizing normal specular changes.",
        "Measurements use 0–255 display luma. Clipping counts any channel at 255 anywhere in the frame. The IC is the radio package. The mask sample is beside it. The remaining two samples cover a small lead and a hand-soldered joint.",
        "The [photographic study](report.md) uses different camera framing and lighting. Compare material separation and highlight strength across the two boards. The [artwork comparison](artwork.md) checks their placement against the Page Turner board files.",
    ]
    for i in (0, 1, 2, -2, -3):
        rows[i] += "\n"
    (out / "board-review.md").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    report()
