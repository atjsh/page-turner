import argparse
import csv
import json
import os
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from timing import CONTACTS, FPS, HOLD, mapping, press, views

launch = Path(__file__).resolve().parents[1] / "out/cr2032-launch"
work = launch / "work"
labels = (
    "Twin highlights",
    "Corner",
    "The gap",
    "First portrait",
    "Finish change",
    "Inside the skirt",
    "Overhead",
    "Low rear view",
    "Right response",
    "Two taps",
    "Beige shoulder",
    "Skirt",
    "Center seam",
    "Closing portrait",
)
samples = (22, 49, 64, 85, 107, 128, 171, 240, 293, 341, 391, 414, 427, 448)


def alignment(dst, target):
    checks = target / "checks"
    checks.mkdir(exist_ok=True)
    for name, rows, w in [
        ("Travel", [list(range(t - 2, t + 4)) for t in CONTACTS], 320),
        ("Framing", [[85, 107, 128, 171], [213, 267, 320, 448]], 432),
    ]:
        h = w * 9 // 16
        sheet = Image.new(
            "RGB", ((w + 4) * len(rows[0]) - 4, (h + 30) * len(rows)), "#eeeeee"
        )
        draw = ImageDraw.Draw(sheet)
        for i, row in enumerate(rows):
            for j, frame in enumerate(row):
                x, y = j * (w + 4), i * (h + 30)
                with Image.open(dst / f"{frame:04d}.png") as im:
                    sheet.paste(im.resize((w, h), Image.Resampling.LANCZOS), (x, y))
                label = f"{frame:03}   {frame / FPS:.3f} s"
                if name == "Framing":
                    shot = next(k for k, v in enumerate(views, 1) if v.start == frame)
                    info = json.loads(
                        (work / f"geometry/shot-{shot:02}.json").read_text()
                    )
                    left, top, right, bottom = [
                        n * w / info["size"][0] for n in info["silhouette"]
                    ]
                    draw.rectangle(
                        (x + left, y + top, x + right, y + bottom), outline="#da6539"
                    )
                    draw.line((x + w // 2, y, x + w // 2, y + h), fill="#0a99ab")
                    label += f"     {100 * (right - left) / w:.2f}% width"
                if name == "Travel":
                    a, b = press(frame)
                    label += f"     L {a:.1f}     R {b:.1f} mm"
                draw.text(
                    (x + 6, y + h + 5),
                    label,
                    font=ImageFont.load_default(size=15),
                    fill="#232325",
                )
        sheet.save(checks / f"{name}.png")


def assemble(proof):
    target = work if proof else launch
    src = work / ("proof" if proof else "full")
    dst = work / ("proof-frames" if proof else "frames")
    dst.mkdir(parents=True, exist_ok=True)
    frames = mapping()
    paths = {i: src / f"{i:04d}.png" for i in set(frames.values())}
    for path in paths.values():
        with Image.open(path) as im:
            if im.size != ((640, 360) if proof else (1280, 720)):
                raise ValueError(path)
            im.verify()
    with (target / "timeline.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(
            (
                "frame",
                "seconds",
                "start_sample",
                "shot",
                "name",
                "finish",
                "master",
                "left_mm",
                "right_mm",
                "cue",
            )
        )
        for i, v in enumerate(views):
            for frame in range(v.start, v.end + 1):
                name = dst / f"{frame:04d}.png"
                if name.exists() or name.is_symlink():
                    name.unlink()
                os.link(paths[frames[frame]], name)
                cue = (
                    "bottom"
                    if frame in CONTACTS
                    else "poster"
                    if frame == HOLD
                    else "cut"
                    if frame == v.start
                    else ""
                )
                writer.writerow(
                    (
                        frame,
                        f"{frame / FPS:.6f}",
                        2000 * frame,
                        i + 1,
                        labels[i],
                        v.finish,
                        frames[frame],
                        *press(frame),
                        cue,
                    )
                )
    w, h = 416, 234
    img = Image.new("RGB", (2 * w + 36, 7 * (h + 38) + 12), "#e8e8e8")
    draw = ImageDraw.Draw(img)
    font = ImageFont.load_default(size=17)
    for i, f in enumerate(samples):
        x, y = 12 + (w + 12) * (i % 2), 12 + (h + 38) * (i // 2)
        with Image.open(dst / f"{f:04d}.png") as im:
            img.paste(
                im.convert("RGB").resize((w, h), Image.Resampling.LANCZOS), (x, y)
            )
        draw.text(
            (x + 2, y + h + 6), f"{i + 1:02}   {labels[i]}", font=font, fill="#1c1c1e"
        )
        draw.text(
            (x + w - 2, y + h + 6),
            f"{views[i].start:03} - {views[i].end:03}",
            anchor="rt",
            font=font,
            fill="#555559",
        )
    img.save(target / "Shots.png")
    if (work / "geometry" / "shot-14.json").exists():
        alignment(dst, target)
    print(f"{len(paths)} renders, {len(frames)} frames, {len(views)} shots")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--proof", action="store_true")
    assemble(parser.parse_args().proof)
