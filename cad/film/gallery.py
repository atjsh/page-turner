import json
from pathlib import Path

import numpy as np
from PIL import Image

out = Path(__file__).resolve().parents[1] / "out/cr2032-launch"
checks = out / "checks"
finishes = ("beige", "white", "clear")
size = (1920, 1280)
paper = "#FAFAFA"
layouts = (
    (out / "Gallery.png", (0, 0, *size), 960),
    (checks / "Desktop.png", (0, 60, 1920, 1260), 800),
    (checks / "Mobile.png", (160, 0, 1760, 1280), 400),
)


def load(name):
    path = out / "stills" / f"{name}.png"
    metadata = out / "work/geometry" / f"{name}.json"
    bounds = json.loads(metadata.read_text())
    with Image.open(path) as src:
        if src.size != size or tuple(bounds["size"]) != size:
            raise ValueError(f"Expected a 1920 × 1280 frame and projection for {name}")
        if "A" in src.getbands() and src.getchannel("A").getextrema() != (255, 255):
            raise ValueError(f"Unflattened image at {path}")
        image = src.convert("RGB")
    body, full = (np.array(bounds[k], dtype=float) for k in ("silhouette", "full"))
    if not (
        np.all(full[:2] <= body[:2])
        and np.all(body[:2] < body[2:])
        and np.all(body[2:] <= full[2:])
    ):
        raise ValueError(f"Invalid mesh bounds at {metadata}")
    return image, body, full


def edge_contrast(rgb, body):
    x, y, r, b = np.rint(body).astype(int)

    def edge(a, start, stop, pos):
        strip = a[start:stop, max(0, pos - 5) : pos + 5].astype(np.int16)
        if strip.shape[0] < 8 or strip.shape[1] < 3:
            return 0
        delta = np.abs(strip[:, 2:] - strip[:, :-2]).max(axis=(1, 2))
        return int(np.partition(delta, -8)[-8])

    transposed = rgb.swapaxes(0, 1)
    return [
        edge(rgb, y, b, x),
        edge(transposed, x, r, y),
        edge(rgb, y, b, r),
        edge(transposed, x, r, b),
    ]


def margins(full, box):
    x, y, r, b = box
    return 100 * (full - box) / (r - x, b - y, x - r, y - b)


def numbers(values):
    return " / ".join(f"{v:.1f}" for v in values)


def main():
    checks.mkdir(parents=True, exist_ok=True)
    sheets = {}
    for path, (x, y, r, b), width in layouts:
        height = width * (b - y) // (r - x)
        sheets[path] = Image.new("RGB", (3 * width, 2 * height), paper)

    issues = []
    rows = []
    registration = []
    for i, suffix in enumerate(("-rear", "")):
        projections = []
        for j, finish in enumerate(finishes):
            name = finish + suffix
            image, body, full = load(name)
            projections.append(np.concatenate((body, full)))
            rgb = np.asarray(image)
            contrast = edge_contrast(rgb, body)
            if min(contrast) < 4:
                issues.append(f"{name} has weak contrast at a projected edge.")
            offset = 50 * ((body[:2] + body[2:]) / size - 1)
            if np.abs(offset).max() > 2:
                issues.append(f"{name} is over 2% off center.")
            gutters = []
            for path, box, width in layouts:
                sheet = sheets[path]
                height = sheet.height // 2
                frame = image.crop(box)
                pixels = np.asarray(frame)
                samples = pixels[:32], pixels[-32:, :32], pixels[-32:, -32:]
                if any(np.any(sample != 250) for sample in samples):
                    issues.append(
                        f"{name} background differs from {paper} in {path.stem}."
                    )
                gutter = margins(full, box)
                if gutter.min() < 2:
                    issues.append(f"{name} has less than 2% clearance in {path.stem}.")
                gutters.append(numbers(gutter))
                tile = frame.resize((width, height), Image.Resampling.LANCZOS)
                sheet.paste(tile, (j * width, i * height))
            rows.append(
                f"| {name} | {numbers(offset)} | {' | '.join(gutters)} | "
                f"{' / '.join(map(str, contrast))} |"
            )
        spread = np.ptp(projections, axis=0).max()
        view = "Rear" if suffix else "Controls"
        registration.append(f"{view} spread across finishes is {spread:.2f} px.")
        if spread > 1:
            issues.append(
                f"{view} projection differs by more than 1 px across finishes."
            )

    for path, sheet in sheets.items():
        sheet.save(path)
    report = [
        "# Gallery checks",
        "\n".join(f"- {issue}" for issue in issues) if issues else "All checks passed.",
        "[Masters](../Gallery.png) · [Desktop](Desktop.png) · [Mobile](Mobile.png)",
        " ".join(registration) + " The limit is 1 px at each projected edge.",
        (
            "Each 1920 × 1280 image uses the finish viewer’s centered horizontal crop "
            "and 75% vertical position. Desktop 8∶5 trims 60 px above and 20 px below. "
            "Mobile 5∶4 trims 160 px on each side."
        ),
        (
            "Center offsets are percentages of master width and height, positive right and down. "
            "They use the projected body without feet or slider. Margins include both, exclude "
            "shadows and use percentages of each visible frame in left, top, right, bottom order. "
            "The maximum center offset and minimum margin are both 2%."
        ),
        "| Image | Center X / Y | Master margins | Desktop margins | Mobile margins | Edge contrast |\n"
        "|---|---|---|---|---|---|\n" + "\n".join(rows),
        (
            f"The top 32 rows and bottom 32 × 32 corners must be exactly {paper} in all crops. "
            "Each projected body edge needs "
            "at least eight scanlines with a two-pixel change of four or more RGB levels "
            "within five pixels of the edge. This keeps clear resin and diffuse shadows "
            "from determining the bounds."
        ),
    ]
    (checks / "gallery.md").write_text("\n\n".join(report) + "\n")
    if issues:
        raise SystemExit("\n".join(issues))
    print(f"Verified six stills and both web crops. See {checks / 'gallery.md'}")


if __name__ == "__main__":
    main()
