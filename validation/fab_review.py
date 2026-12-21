"""Inspect the placement sheet and generate independent vector artwork for review."""

import csv
import subprocess
import xml.etree.ElementTree as ET

import shapely as sh
from fab_geometry import artwork, pos, require, stroke, vals


def assembly_table(root, bom, smt, parts):
    pdf = root / "assembly.pdf"
    require(pdf.is_file(), "Missing assembly.pdf in review archive")
    text = subprocess.run(
        ["pdftotext", "-raw", pdf, "-"],
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    ).stdout
    pages = text.rstrip().split("\f")
    require(len(pages) == 2, "Expected two assembly drawing pages")
    # Inspect the actual printed map. Header/footer references may also occur
    # in the soldering notes and cannot stand in for correctly located labels.
    xml = subprocess.run(
        ["pdftotext", "-raw", "-bbox", "-f", "1", "-l", "1", pdf, "-"],
        capture_output=True,
        check=True,
        timeout=30,
    ).stdout
    labels = ET.fromstring(xml).findall(".//{*}word")
    for ref, fp in parts.items():
        x, y = pos(fp, "at")
        # PDF uses a downward text axis and 16 points/mm about the PCB datum.
        allowed = (360 + 16 * (x - 100), 412 - 16 * (y + 100))
        matches = [
            word
            for word in labels
            if word.text == ref
            and all(
                abs(
                    0.5
                    * (float(word.get(axis + "Min")) + float(word.get(axis + "Max")))
                    - expected
                )
                < 1
                for axis, expected in zip("xy", allowed)
            )
        ]
        require(len(matches) == 1, f"{ref} label absent or displaced in assembly map")
    with (root / "purchasing.csv").open(newline="") as f:
        items = {item["Reference"]: item for item in csv.DictReader(f)}
    mounted = {item["Ref"]: item for item in smt}
    for part in bom:
        ref = part["Reference"]
        rows = [
            row.split()
            for row in pages[1].splitlines()
            if row.strip().startswith(ref + " ")
        ]
        require(len(rows) == 1, f"{ref} missing or repeated on assembly table")
        row = rows[0]
        require(items[ref]["MPN"] in row, f"{ref} MPN mismatch on assembly drawing")
        target = mounted.get(ref)
        if target:
            coords = [float(target[k]) for k in ("PosX", "PosY", "Rot")]
            side = target["Side"]
        else:
            fp = parts[ref]
            coords = [*pos(fp, "at"), (vals(fp, "at") + [0])[2]]
            side = "manual"
        require(
            row[2:] == [*(f"{coord:.3f}" for coord in coords), side],
            f"{ref} position, rotation or process mismatch on drawing",
        )
    return f"{len(parts)} located labels. Matched {len(bom)} MPNs, coordinates, rotations and placement processes."


def overlay(out, profile, names, faces, groups, layers, holes, paths, parts):
    """Vector proof in original XY registration. Show buried plane interruptions in red."""
    cols = (len(names) + 2) // 2
    width = cols * 460 + 36
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="930" viewBox="0 0 {width} 930">',
        f'<rect width="{width}" height="930" fill="#F7F6F2"/>',
        '<g font-family="Helvetica, Arial, sans-serif" fill="#102C39">',
        '<text x="36" y="52" font-size="29" font-weight="600">Page Turner · Gerber and drill registration</text>',
        '<text x="36" y="82" font-size="16">Engineering review only · all layers viewed from F.Cu · USB at bottom · profile and drills at nominal size</text>',
    ]

    def draw(item, color, opacity=1, border="none"):
        if item.is_empty:
            return
        rings = []
        # Simplify only this proof, never the shapes used for measurements.
        for poly in sh.get_parts(item.simplify(0.002)):
            if poly.area > 0:
                for ring in [poly.exterior, *poly.interiors]:
                    rings.append(
                        "M"
                        + " ".join(
                            f"{x - 100:.4f},{-y - 100:.4f}" for x, y in ring.coords
                        )
                        + "Z"
                    )
        svg.append(
            f'<path d="{"".join(rings)}" fill="{color}" fill-rule="evenodd" opacity="{opacity}" stroke="{border}" stroke-width=".04"/>'
        )

    gnd = "#297785"
    land = "#C78439"
    green = "#40CF82"
    red = "#C51B32"
    pad = "#7053B5"
    opening = "#9CC7C3"
    x, y = pos(parts["U1"], "at")
    data = sh.union_all([lines.buffer(w / 2) for lines, _, w, _ in paths])
    cuts = [stroke(*d[1:]) for d in holes]
    for i, label in enumerate([*names, "F.Mask + F.Paste", "B.Mask"]):
        col, row = i % cols, i // cols
        svg.append(
            f'<g transform="translate({248 + 460 * col} {284 + 391 * row})"><text font-size="18" font-weight="600" x="-204" y="-157">{label}</text><g transform="scale(10)">'
        )
        draw(profile, "#E0E4E4", border="#364950")
        if i < len(names):
            for j, poly in enumerate(faces[i]):
                draw(poly, gnd if groups[i, j].lstrip("/") == "GND" else land)
            if i == 1:
                ground = sh.union_all(
                    [
                        p
                        for j, p in enumerate(faces[i])
                        if groups[i, j].lstrip("/") == "GND"
                    ]
                )
                draw(data, green)
                draw(data.difference(ground), red)
            if i == 0:
                draw(data, green)
            draw(sh.box(x - 9, y, x + 9, profile.bounds[3]), red, 0.17, red)
        else:
            draw(artwork(layers[label[:6]]), opening, border=gnd)
            if label.startswith("F"):
                draw(artwork(layers["F.Paste"]), pad)
        for cut in cuts:
            draw(cut, "#FFFFFF", border="#364950")
        svg.append("</g></g>")
    for i, (color, label) in enumerate(
        [
            (gnd, "GND"),
            (land, "Other Cu"),
            (green, "USB D+/D−"),
            (red, "Return gaps"),
            (opening, "Mask"),
            (pad, "Paste"),
        ]
    ):
        x = 36 + i * (width - 66) // 6
        svg.append(
            f'<rect x="{x}" y="860" width="18" height="18" fill="{color}"/><text x="{x + 26}" y="875" font-size="15">{label}</text>'
        )
    svg += [
        '<text x="36" y="906" font-size="15">Tinted antenna area allows mechanical pads only. USB paths are projected onto layer 2 for return inspection.</text>',
        "</g></svg>",
    ]
    (out / "factory-overlay.svg").write_text("\n".join(svg))
    return f"factory-overlay.svg renders {len(names)} copper layers plus both masks, top paste and {len(holes)} holes."
