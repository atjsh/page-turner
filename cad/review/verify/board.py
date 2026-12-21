import csv
import hashlib
import io
import json
import subprocess
from pathlib import Path

import cairosvg
import gerbonara as gb
import numpy as np
from PIL import Image
from scipy import ndimage

root = Path(__file__).resolve().parents[3]
out = root / "cad/out/review/verify"
ids = out.parent / "work/ids"
plots = out / "gerbers"
pcb = root / "pcb/page-turner.kicad_pcb"
width, height = 4000, 3400
plots.mkdir(parents=True, exist_ok=True)


def plot():
    for cmd, flags in [
        (
            "gerbers",
            ["--check-zones", "--layers", "F.Cu,B.Cu,F.Mask,B.Mask,F.Paste,Edge.Cuts"],
        ),
        ("drill", ["--excellon-separate-th", "--excellon-oval-format", "route"]),
    ]:
        subprocess.run(
            ["kicad-cli", "pcb", "export", cmd, *flags, "-o", str(plots) + "/", pcb],
            check=True,
        )


def read(name):
    f = next(plots.glob(f"page-turner-{name}.*"))
    return (gb.ExcellonFile if f.suffix == ".drl" else gb.GerberFile).open(f)


def raster(obj):
    svg = obj.to_svg(force_bounds=((80, -117), (120, -83)), fg="white", bg="black")
    png = cairosvg.svg2png(
        bytestring=str(svg).encode(),
        output_width=width,
        output_height=height,
        background_color="black",
    )
    return np.array(Image.open(io.BytesIO(png)).convert("L"))[::-1] > 127


def get_view(name):
    image = Image.open(ids / f"{name}.png")
    assert image.size == (width, height)
    return np.array(image.convert("L")) > 127


def edges(a):
    b = ndimage.maximum_filter(a, 3) ^ ndimage.minimum_filter(a, 3)
    return b


def compare(name, expected):
    actual = get_view(name)
    delta = expected ^ actual
    off = delta & ~edges(expected)
    values = (
        int(expected.sum()),
        int(actual.sum()),
        int(delta.sum()),
        int((off & expected).sum()),
        int((off & actual).sum()),
    )
    print(name, *values, flush=True)
    a = np.zeros((height, width, 3), np.uint8)
    a[expected & actual] = [65, 95, 115]
    a[delta] = [170, 177, 181]
    a[off & expected] = [255, 50, 33]
    a[off & actual] = [231, 201, 10]
    Image.fromarray(a).save(out / (name + ".png"))
    return [name, *values]


def outline():
    cuts = read("Edge_Cuts")
    assert all(type(p).__name__ == "Line" for p in cuts.objects)
    for p in cuts.objects:
        from dataclasses import replace

        p.aperture = replace(p.aperture, diameter=0.012)
    contour = raster(cuts)
    return ndimage.binary_fill_holes(contour)


def coords(x, y):
    return round((y + 117) * 100), round((x - 80) * 100)


def main():
    plot()
    shape = outline()
    holes = read("PTH")
    assert len(holes.objects) == 65
    npth = read("NPTH")
    assert len(npth.objects) == 4
    drills = raster(holes) | raster(npth)
    core = shape & ~drills
    rows = [compare("core", core)]
    for i, side in enumerate("FB"):
        mask = raster(read(side + "_Mask"))
        rows.append(compare(f"mask{i}", shape & ~mask))
        copper = raster(read(side + "_Cu")) & ~drills
        rows.append(compare(f"copper{i}", copper))
        rows.append(compare(f"pads{i}", mask & copper))
    paste = read("F_Paste")
    assert len(paste.objects) == 121
    paste.objects = [f for f in paste.objects if f.attrs[".C"][0] != "U1"]
    assert len(paste.objects) == 86
    rows.append(compare("paste", raster(paste)))
    with (out / "gerbers.csv").open("w") as f:
        writer = csv.writer(f)
        writer.writerow(
            (
                "layer",
                "reference area px",
                "render area px",
                "xor px",
                "missing outside band px",
                "extra outside band px",
            )
        )
        writer.writerows(rows)
    spot_checks(holes.objects, npth.objects, paste.objects, rows)


def spot_checks(holes, npth, paste, rows):
    mask1, mask2 = [get_view("mask" + side) for side in ("0", "1")]
    core = get_view("core")
    pads = get_view("pads0")
    actual = get_view("paste")
    contacts = [p for p in read("F_Mask").objects if p.attrs[".C"][0].startswith("TP")]
    assert len(contacts) == 7
    (out / "tp.json").write_text(
        json.dumps({p.attrs[".C"][0]: [p.x, p.y] for p in contacts})
    )
    vias, anchors, pins = 0, 0, 0
    for p in holes + npth:
        if hasattr(p, "x1"):
            y, x = coords((p.x1 + p.x2) / 2, (p.y1 + p.y2) / 2)
            anchors += 1
        else:
            y, x = coords(p.x, p.y)
        assert not core[y, x]
        if p.aperture.diameter == 0.35:
            assert mask1[y, x] and mask2[y, x]
            vias += 1
        else:
            assert not mask1[y, x] and not mask2[y, x]
            if p.aperture.diameter == 1.3:
                pins += 1
    assert (vias, pins, anchors) == (57, 4, 4)
    for p in contacts:
        y, x = coords(p.x, p.y)
        patch = np.s_[y - 55 : y + 55, x - 55 : x + 55]
        assert pads[patch].all() and not mask1[patch].any() and not actual[patch].any()
    labels, n = ndimage.label(actual)
    assert n == 86
    hits = {int(labels[coords(p.x, p.y)]) for p in paste}
    assert hits == set(range(1, 87))
    text = [
        "# Board artwork check",
        "Eight orthographic Blender passes compared with a fresh KiCad Gerber and Excellon export at 100 px/mm. The 4,000 × 3,400 grid is centred on (100, 100) mm in KiCad. The vertical axis is inverted to align with the assembly. No registration correction was applied.",
        f"Board SHA-256 `{hashlib.sha256(pcb.read_bytes()).hexdigest()}`",
        "All 69 drill or slot centres fall inside the modelled holes. Both masks cover 57 vias and leave four unplated holes, four switch holes and four USB slots open. All seven 1.15 mm test lands have exposed 1.10 mm square centres without solder.",
        "The 86 visible solder deposits intersect 86 distinct aperture centres. The 35 concealed radio lands are excluded. The paste row compares the actual artwork with shaped solder, so a smaller rendered area is expected.",
        "| Pass | Reference px | Rendered px | XOR px | Missing | Extra |",
        "|---|---:|---:|---:|---:|---:|",
    ]
    for name, *values in rows:
        text.append(
            f"| [{name}]({name}.png) | " + " | ".join(f"{n:,}" for n in values) + " |"
        )
    for i in range(5):
        text[i] += "\n"
    text.extend(
        [
            "",
            "Missing and extra counts exclude the reference’s one-pixel edge band. The XOR column includes the band. Click a pass for the map. Blue-grey shows agreement, light grey shows boundary variation, red is missing and yellow is excess.",
            "Differences include small arcs on tessellated holes and the copper walls of plated slots. These render checks leave manufacturing tolerances and electrical checks to the engineering review.",
        ]
    )
    (out / "artwork.md").write_text("\n".join(text) + "\n")


if __name__ == "__main__":
    main()
