import csv
import json
from pathlib import Path

import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[3]
folder = root / "cad/out/lighting"
out = folder / "checks"
shell = (0.32, 0.2, 0.66, 0.67)
regions = {
    "beige": shell,
    "white": shell,
    "clear": shell,
    "controls": (0.14, 0.44, 0.83, 0.72),
    "battery": (0.26, 0.16, 0.77, 0.80),
    "fastener": (0.31, 0.33, 0.59, 0.65),
    "board": (0.23, 0.14, 0.48, 0.55),
    "macro": (0.25, 0.52, 0.51, 0.89),
}
materials = {
    "board": (
        (1920, 1440),
        (1098, 491, 1162, 555),
        (1214, 716, 1248, 750),
        (620, 317, 660, 357),
    ),
    "macro": (
        (1488, 992),
        (539, 728, 601, 774),
        (699, 748, 764, 808),
        (373, 518, 565, 774),
    ),
}


def crop(a, box, scale=(1, 1)):
    x, y, r, b = np.rint(
        np.array(box) * ((a.shape[1] / scale[0], a.shape[0] / scale[1]) * 2)
    ).astype(int)
    return a[y:b, x:r]


def luma(rgb):
    return rgb @ np.array([0.2126, 0.7152, 0.0722], dtype="f")


def sharp(a, anchors=None):
    near = np.hypot(a[3:-3, 4:-2] - a[3:-3, 2:-4], a[4:-2, 3:-3] - a[2:-4, 3:-3])
    far = np.hypot(a[3:-3, 6:] - a[3:-3, :-6], a[6:, 3:-3] - a[:-6, 3:-3])
    if anchors is None:
        anchors = (near >= np.percentile(near, 92)) & (far > 3)
    concentration = near[anchors].sum() / max(1e-8, far[anchors].sum())
    blur = a
    for _ in range(2):
        blur = (
            blur[:-4] + 4 * blur[1:-3] + 6 * blur[2:-2] + 4 * blur[3:-1] + blur[4:]
        ).T / 16
    rms = np.sqrt(np.mean((a[2:-2, 2:-2] - blur) ** 2))
    return concentration, rms, anchors


def measure(subject, path, base):
    with Image.open(path) as image:
        rgb = np.asarray(image.convert("RGB"))
    y = luma(rgb)
    a = crop(y, regions[subject])
    if base and base[0] != y.shape:
        raise ValueError(f"Image size changed within the test set at {path}")
    edge, detail, anchors = sharp(a, base[-1] if base else None)
    if base is None:
        base = (y.shape, edge, detail, anchors)
        assert edge > 0 and detail > 0
    row = {
        "subject": subject,
        "variant": path.stem,
        "width": y.shape[1],
        "height": y.shape[0],
        "clip_pct": 100 * (rgb.max(2) == 255).mean(),
        "white_clip_pct": 100 * (rgb.min(2) == 255).mean(),
        "red_only_clip_pct": 100
        * ((rgb[:, :, 0] == 255) & (rgb[:, :, 1] < 255) & (rgb[:, :, 2] < 255)).mean(),
        "black_pct": 100 * (rgb.max(2) == 0).mean(),
        "edge_pct": 100 * edge / base[1],
        "detail_pct": 100 * detail / base[2],
        "edge_ratio": edge,
        "detail_rms": detail,
        "median_y": np.median(a),
    }
    if subject in materials:
        scale, *boxes = materials[subject]
        ic, mask, lead = [crop(y, b, scale) for b in boxes]
        row.update(
            ic_y=ic.mean(),
            mask_y=mask.mean(),
            delta_y=ic.mean() - mask.mean(),
            lead_y=lead.mean(),
            lead_p99=np.percentile(lead, 99),
            lead_bright_pct=100 * (lead > 212).mean(),
        )
    return row, base


def table(rows, columns, headers):
    lines = ["| " + headers + " |", "|" + "---|" * len(columns)]
    for row in rows:
        values = [row[k] for k in columns]
        lines.append(
            "| "
            + " | ".join(
                x
                if isinstance(x, str)
                else f"{x:.4f}"
                if k.endswith("clip_pct")
                else f"{x:.2f}"
                for x, k in zip(values, columns)
            )
            + " |"
        )
    return "\n".join(lines)


def report(rows):
    with (out / "measures.csv").open("w") as f:
        writer = csv.DictWriter(
            f, fieldnames=list(dict.fromkeys(k for r in rows for k in r))
        )
        writer.writeheader()
        writer.writerows(rows)
    text = [
        "# Lighting checks",
        "Run `python cad/review/lighting/measure.py` from the repository root. Only completed PNG and metadata pairs under `cad/out/lighting/tests` are included. Each test matches its base camera matrix, lens, frame size, display transform, exposure, sample count, random seed and denoising setting.",
        "## Same-camera comparisons",
        "Clip is the percentage of frame pixels with at least one channel at 255. Edge and detail are relative to the base image at 100. An increase can reflect stronger shadows, texture or noise. A linear grey-card R/B above the base ratio indicates warmer light. The [CSV](measures.csv) also separates all-white clipping, red-only clipping and black pixels.",
        table(
            rows,
            [
                "subject",
                "variant",
                "clip_pct",
                "edge_pct",
                "detail_pct",
                "median_y",
                "card_rb",
            ],
            "View | Test | Clip % | Edge | Detail | Median Y′ | Card R/B",
        ),
    ]
    close = [r for r in rows if "ic_y" in r]
    if close:
        text += [
            "## Board materials",
            "Values are display luma Y′ on a scale of 0–255. Δ is package minus mask. Lead P99 is the 99th percentile of the lead region. Bright gives the proportion of that region above 212.",
            table(
                close,
                [
                    "subject",
                    "variant",
                    "ic_y",
                    "mask_y",
                    "delta_y",
                    "lead_y",
                    "lead_p99",
                    "lead_bright_pct",
                ],
                "View | Test | IC | Mask | Δ | Lead | Lead P99 | Bright %",
            ),
            "For context, the two native photo crops from the assembly review showed lead-region P99 values of 247 and 243 with 12.1% and 3.6% bright area. The green board’s IC was 36 codes darker than its mask. The dark board’s was 47 codes lighter. Different cameras, parts, masks and lighting preclude direct numerical matching.",
        ]
        index = {(r["subject"], r["variant"]): r for r in close}
        for key in ("board", "macro"):
            a = index.get((key, "pick"))
            b = index.get((key, "pick-turn"))
            if a and b:
                text.append(
                    f"**{key.capitalize()} selection.** Rotation changed the package-to-mask difference from {a['delta_y']:+.1f} to {b['delta_y']:+.1f} codes. The lead P99 changed from {a['lead_p99']:.1f} to {b['lead_p99']:.1f}. Of the rotated frame, {b['red_only_clip_pct']:.4f}% clipped in red alone and {b['white_clip_pct']:.4f}% clipped in all three channels."
                )
        relit = []
        for (s, v), r in index.items():
            if v.endswith("-turn") and (s, v[:-5]) in index:
                q = index[s, v[:-5]]
                d = {
                    k: r[k] - q[k]
                    for k in ("delta_y", "lead_p99", "lead_bright_pct", "clip_pct")
                }
                relit.append(
                    dict(
                        subject=s,
                        variant=v[:-5],
                        order="preserved"
                        if r["delta_y"] * q["delta_y"] > 0
                        else "changed",
                        **d,
                    )
                )
        if relit:
            text += [
                "## Lighting rotation",
                "Each rotated pair shares the same power and card measurement. The rotation also changes the card brightness compared with the original angle. See card_y_drift_pct in the CSV. Changes are rotated minus original. The order column tracks which surface is brighter, the IC or the mask. Bright and clip changes use percentage points.",
                table(
                    relit,
                    [
                        "subject",
                        "variant",
                        "order",
                        "delta_y",
                        "lead_p99",
                        "lead_bright_pct",
                        "clip_pct",
                    ],
                    "View | Test | Order | Δ separation | Δ P99 | Δ bright | Δ clip",
                ),
            ]
    text += [
        "## Method",
        "Edge uses the summed two-pixel gradient magnitude divided by the six-pixel magnitude at the same locations. These are the strongest 8% of short gradients in each base crop with a long gradient above three codes. Detail is RMS luma after subtracting a 5 × 5 binomial blur in that crop. Both ratios are sensitive to registration. Fixed sample rectangles in the script cover the key seam, controls, cell rim, screw or electronics. The board samples the radio package. The macro samples a different, smaller IC.",
    ]
    (out / "report.md").write_text("\n\n".join(text) + "\n")


def main():
    rows = []
    for subject in regions:
        source = folder / "tests" / subject
        if not all((source / name).exists() for name in ("base.png", "base.json")):
            continue
        reference = json.loads((source / "base.json").read_text())
        base = None
        for png in sorted(
            source.glob("*.png"), key=lambda p: (p.stem != "base", p.stem)
        ):
            meta = png.with_suffix(".json")
            if not meta.exists():
                continue
            info = json.loads(meta.read_text())
            for k in (
                "camera",
                "lens",
                "size",
                "view",
                "look",
                "exposure",
                "seed",
                "denoise",
                "samples",
            ):
                if info[k] != reference[k]:
                    raise ValueError(f"{k} changed in {png}")
            row, base = measure(subject, png, base)
            if info["size"] != [row["width"], row["height"]]:
                raise ValueError(png)
            card = info["card"]
            r, _, b = card["rgb"]
            row.update(
                card_rb=r / b,
                card_y_drift_pct=100 * (card["Y"] / reference["card"]["Y"] - 1),
                seed=info["seed"],
                exposure=info["exposure"],
                samples=info["samples"],
                denoise=info["denoise"],
            )
            rows.append(row)
    if rows:
        out.mkdir(exist_ok=True, parents=True)
        report(rows)
    print(len(rows), "images measured")


if __name__ == "__main__":
    main()
