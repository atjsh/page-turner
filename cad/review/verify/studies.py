import csv
import hashlib
import json
import os
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter1d, map_coordinates

directory = Path(__file__).resolve().parent
root = directory.parents[2]
out = root / "cad/out/review/verify"
out.mkdir(parents=True, exist_ok=True)
probes = json.loads((directory / "probes.json").read_text())


def original(props):
    file = (
        Path(os.environ.get("REFERENCE_DIR", Path.home() / "Downloads"))
        / props["original"]
    )
    assert hashlib.sha256(file.read_bytes()).hexdigest() == props["sha256"]
    x, y, w, h = props["crop"]
    return np.array(Image.open(file).convert("RGB"))[y : y + h, x : x + w]


def luminance(a):
    return a @ np.array([0.2126, 0.7152, 0.0722])


def profile(luma, probe, reach=12):
    _name, x, y, angle, radius = probe
    angle = np.deg2rad(angle)
    a, b = np.cos(angle), np.sin(angle)
    u = np.arange(-reach, reach + 0.01, 0.125)
    v = np.arange(-radius, radius + 1)[:, None]
    p = map_coordinates(luma, [y + b * u + a * v, x + a * u - b * v], order=1).mean(
        axis=0
    )
    return u, p


def edge(image, probe):
    u, p = profile(image, probe, 10)
    gradient = np.gradient(gaussian_filter1d(p, 4), 0.125)
    valid = (
        (np.abs(u) <= 6)
        & (gradient > 2)
        & (gradient >= np.roll(gradient, 1))
        & (gradient > np.roll(gradient, -1))
    )
    if not valid.any():
        return np.nan, np.nan
    i = np.argmax(np.where(valid, gradient, -1))
    j = i - np.argmin(p[i : i - 25 : -1])
    k = i + np.argmax(p[i : i + 25])
    if k <= j or p[k] - p[j] < 10:
        return np.nan, np.nan
    lo, mid, hi = np.interp(
        [0.1, 0.5, 0.9],
        np.maximum.accumulate((p[j : k + 1] - p[j]) / (p[k] - p[j])),
        u[j : k + 1],
    )
    return mid, hi - lo


def rim_width(image, probe):
    u, p = profile(image, probe, 16)
    i = np.argmin(np.where((u >= -6) & (u <= 0), p, 999))
    high = min(p[(u >= -13) & (u <= -7)].max(), p[(u >= 4) & (u <= 10)].max())
    if high - p[i] < 10:
        return np.nan
    cut = (high + p[i]) / 2
    left = u[(u < u[i]) & (p >= cut)]
    right = u[(u > u[i]) & (p >= cut)]
    return right[0] - left[-1] if len(left) * len(right) > 0 else np.nan


def stats(props, rgb):
    luma = luminance(rgb)
    values = {}
    for key, (x, y, a, b) in props["patches"].items():
        patch = luma[y:b, x:a]
        values[key] = np.mean(patch)
        values[key + " sd"] = np.std(patch)
        if key in ("joints", "leads"):
            values[key + " P99"] = np.percentile(patch, 99)
            values[key + " bright %"] = 100 * np.mean(patch > 212)
    values["mould minus mask"] = values["mould"] - values["mask"]
    values["dark rim px"] = rim_width(luma, props["edges"][props["rim"]])
    landmarks = np.array([edge(luma, probe) for probe in props["edges"]])
    values["edge spread px"] = np.nanmedian(landmarks[:, 1])
    return values, landmarks


def fmt(n):
    return "—" if np.isnan(n) else f"{n:.2f}"


def check(key, aim):
    props = probes[key]
    study = out.parent / key
    source = original(props)
    archive = (study / "first.png").exists()
    fields = ["source", "first" if archive else "denoised", "render"]
    before = study / "first.png" if archive else out / (key + "-denoised.png")
    photos = [source] + [
        np.array(Image.open(file).convert("RGB"))
        for file in (before, study / "render.png")
    ]
    assert all(p.shape == source.shape for p in photos)
    chart = []
    points = []
    for i, p in enumerate(photos):
        measured, positions = stats(props, p)
        if not chart:
            base = positions
            assert not np.isnan(base).any()
        chart.append(measured)
        points.append(positions)
        failure = ~np.isfinite(positions[:, 0])
        errors = np.abs(positions[:, 0] - base[:, 0])
        measured["missed edges"] = failure.sum()
        measured["median shift px"], measured["P95 shift px"] = np.nanpercentile(
            errors, [50, 95]
        )
        measured["RGB error"] = np.abs(p.astype(float) - source).mean()
        measured["clipped %"] = np.mean((p == 255).any(axis=-1)) * 100
        print(
            key,
            fields[i],
            {
                k: fmt(v)
                for k, v in measured.items()
                if "sd" not in k and k not in ("joints", "leads")
            },
        )
    path = out / (key + "-edges.csv")
    with path.open("w") as f:
        writer = csv.writer(f)
        writer.writerow(
            ["probe", "x", "y", "direction", "half length"]
            + [
                f"{q} {col}"
                for q in fields
                for col in ("offset", "spread", "abs displacement")
            ]
        )
        for i, probe in enumerate(props["edges"]):
            vals = [
                [row[i, 0], row[i, 1], abs(row[i, 0] - base[i, 0])] for row in points
            ]
            writer.writerow([*probe, *[fmt(v) for item in vals for v in item]])
    with (out / (key + "-stats.csv")).open("w") as f:
        writer = csv.writer(f)
        writer.writerow(["stat", *fields])
        for k in chart[0]:
            writer.writerow([k, *[fmt(row[k]) for row in chart]])
    plate(key, aim, *photos, archive)
    return chart


def font(size, strong=False):
    for file, index in [
        ("/System/Library/Fonts/Helvetica.ttc", 1 if strong else 0),
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans"
            + ("-Bold" if strong else "")
            + ".ttf",
            0,
        ),
    ]:
        if Path(file).exists():
            return ImageFont.truetype(file, size, index=index)
    return ImageFont.load_default(size=size)


def plate(key, title, source, first, final, archive):
    relit = out.parent / key / "relit.png"
    h, w = source.shape[:2]
    labels = [
        "Photograph",
        "First render" if archive else "Denoised check",
        "Revised render",
        "Overlay · 50%",
        "Absolute RGB error",
        "Lighting check",
    ]
    raw = final.astype(float) - source
    shots = [
        source,
        first,
        final,
        np.round(source + raw / 2).astype("uint8"),
        np.abs(raw).astype("uint8"),
    ]
    shots.append(np.array(Image.open(relit).convert("RGB")))
    border, gap, header, footer = 24, 16, 86, 69
    frame = Image.new(
        "RGB",
        (2 * border + 3 * w + 2 * gap, header + 2 * h + gap + 34 + footer),
        "#f5f6f8",
    )
    dc = ImageDraw.Draw(frame)
    dc.text((border, 11), title, fill="#182633", font=font(23, True))
    dc.text(
        (frame.width - border, 17),
        f"{w} × {h} px    /    1:1",
        fill="#436279",
        font=font(15),
        anchor="rt",
    )
    for i, values in enumerate(shots):
        x = border + (i % 3) * (w + gap)
        y = header + (i // 3) * (h + gap + 34)
        dc.text((x, y - 25), labels[i], fill="#1e3446", font=font(16, True))
        assert values.shape == source.shape
        frame.paste(Image.fromarray(values), (x, y))
    credit = (
        "© Raimond Spekking / CC BY-SA 4.0 via Wikimedia Commons"
        if key == "dvd"
        else "Zephyris / CC BY-SA 3.0 via Wikimedia Commons"
    )
    x, y = probes[key]["crop"][:2]
    dc.text(
        (border, frame.height - footer + 13),
        f"Photograph, cropped at ({x}, {y})     {credit}",
        font=font(13),
        fill="#425a6c",
    )
    dc.text(
        (border, frame.height - footer + 34),
        "All panels use native pixels. No warping, exposure matching or difference amplification.",
        font=font(13),
        fill="#425a6c",
    )
    frame.save(out / (key + ".png"))


def compare():
    report = [
        "# Photograph checks",
        "The measurements compare unwarped native crops. Each study uses twelve probes selected on the photograph before the first render. Displacements are measured perpendicular to each edge. This tests local registration, with no global fit.",
        "The one-pixel aim applies to the median edge displacement. The pixel values still differ. Missing edges are listed separately and excluded from the shift statistics. Image noise, the camera response and specular reflections still differ.",
    ]
    for key, title in [
        ("dvd", "A   /   Fine leads and copper"),
        ("smd", "B   /   Dark mask and packages"),
    ]:
        history = check(key, title)
        final = history[-1]
        second = "Initial" if (out.parent / key / "first.png").exists() else "Denoised"
        scene = json.loads((out / "scene-check.json").read_text())[key]
        test = np.array(Image.open(out / (key + "-denoised.png")).convert("RGB"))
        after, _ = stats(probes[key], test)
        label = (
            "[SEG DVD 430](https://commons.wikimedia.org/wiki/File:SEG_DVD_430_-_Printed_circuit_board-4276.jpg), © Raimond Spekking / [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)"
            if key == "dvd"
            else "[Surface Mount Components](https://commons.wikimedia.org/wiki/File:Surface_Mount_Components.jpg), Zephyris / [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)"
        )
        result = (
            "met"
            if final["missed edges"] == 0 and final["median shift px"] <= 1
            else "missed"
        )
        report += [
            "## " + title,
            f"![{title}]({key}.png)",
            f"Photo crop and comparison overlays from {label} via Wikimedia Commons. The revised render {result} the one-pixel median aim across all probes.",
        ]
        if key == "dvd":
            report.append(
                "The 55 mm perspective camera fits a nominal 0.40 mm lead pitch. The dark rim is narrower than in the photograph. The lead reflections and the solder near the printed numbers are more regular."
            )
        else:
            report.append(
                "The small crop uses an orthographic fit with 30.2 pixels per assumed 1.27 mm pitch. Shadows are narrower and a greater fraction of the metal highlights clip. Markings and routes beneath the mask are estimates."
            )
        desc = [
            f"| Measure | Photograph | {second} | Revised |",
            "|---|---:|---:|---:|",
        ]
        for k, l in [
            ("missed edges", "Unresolved edges"),
            ("median shift px", "Median shift · px"),
            ("P95 shift px", "95th percentile · px"),
            ("RGB error", "Mean absolute RGB error"),
            ("mould minus mask", "Package minus mask · Y′"),
            ("joints P99", "Solder patch 99th percentile · Y′"),
            ("leads bright %", "Bright lead area · %"),
            ("dark rim px", "Dark rim width · px"),
            ("edge spread px", "Median edge spread · px"),
            ("clipped %", "Clipped pixels · %"),
        ]:
            desc.append(
                "| " + l + " | " + " | ".join(fmt(row[k]) for row in history) + " |"
            )
        report.extend(
            [
                "\n".join(desc),
                f"[Probe data]({key}-edges.csv) · [Patch data]({key}-stats.csv)",
            ]
        )
        report.append(
            f"The reopened [Blender scene](../{key}/study.blend) contains {scene['meshes']} mesh objects and no file image with an active user. The [KiCad file](../{key}/study.kicad_pcb) is a visual fragment. The [EXR](../{key}/render.exr) is scene-linear. The saved {scene['samples']}-sample render keeps denoising off."
        )
        report.append(
            f"A separate [denoised render]({key}-denoised.png) on the CPU changed the lead patch’s 99th percentile from {fmt(final['leads P99'])} to {fmt(after['leads P99'])} and the package standard deviation from {fmt(final['mould sd'])} to {fmt(after['mould sd'])}. Device sampling can affect these differences."
        )
    report.extend(
        [
            "## Measurement method",
            "Y′ is Rec. 709 weighted display code on a 0–255 scale. Lead highlights exceed 212. A clipped pixel reaches 255 in any channel. Colour error averages absolute sRGB differences across the complete crop.",
            "The strongest ascending edge within ±6 pixels of each fixed line centre is measured from the midpoint of its local contrast. Edge spread is the 10–90% width across this transition. A 0.5 px Gaussian stabilizes peak selection. Edges with a peak under 2 codes per pixel or under 10 codes of contrast are unresolved. Strong adjacent edges can confuse this measure, especially along lettering.",
            "Dark rim width is the half-depth width of the trough between a lead and the package along one fixed section. It is a proxy for contact shadow that also includes the gap, surface colour and lens blur.",
        ]
    )
    report.extend(
        [
            "[Page Turner board checks](board-review.md) · [Gerber and drill checks](artwork.md) · [Rerun instructions](README.md)"
        ]
    )
    guide = (
        (directory / "README.md").read_text().replace("../../out/review/verify/", "")
    )
    (out / "README.md").write_text(guide)
    (out / "probes.json").write_bytes((directory / "probes.json").read_bytes())
    (out / "report.md").write_text("\n\n".join(report) + "\n")


if __name__ == "__main__":
    compare()
