import argparse
import os
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from timing import mapping, views

out = Path(__file__).resolve().parents[1] / "out"
work = out / "work"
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


def assemble(proof):
    target = work if proof else out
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
    for frame, source in frames.items():
        name = dst / f"{frame:04d}.png"
        if name.exists() or name.is_symlink():
            name.unlink()
        os.link(paths[source], name)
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
    print(f"{len(paths)} renders, {len(frames)} frames, {len(views)} shots")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--proof", action="store_true")
    assemble(parser.parse_args().proof)
