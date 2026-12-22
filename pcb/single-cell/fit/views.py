"""Compose report sheets from orthographic renders at a single scale per sheet."""

import io
import json
import subprocess

from motion import CASES, HERE, WORK

# motion adds the shared architecture drawing scripts to sys.path.
import plates as p  # isort: skip


def exteriors():
    p.WORK = WORK
    outfile = HERE / "views.pdf"
    p.pdf = p.canvas.Canvas(str(outfile), invariant=1, pageCompression=1)
    rows = json.loads((HERE / "motion.json").read_text())
    for pose, label in enumerate(["At rest", "Left key down", "Right key down"]):
        p.page(
            label + "   /   single-cell studies",
            "Body dimensions include the feet. The slider adds 1.65 mm of depth. Key travel is 3.05 mm.",
            1162,
            str(pose),
        )
        p.header()
        for i, (c, row) in enumerate(zip(CASES, rows, strict=True)):
            assert c.id == row["case"]
            cy = 235 + i * 177
            p.label(30, cy - 28, c.title, 15, True, p.TEAL if i else p.MUTED)
            p.label(30, cy - 7, p.dims(c), 11)
            p.label(30, cy + 12, "mm with feet", 10, False, p.MUTED)
            p.label(30, cy + 36, f"Gap   {row['fixed_mm']:.3f} mm", 10, False, p.MUTED)
            for j, x in enumerate(p.XS):
                p.show(c.id, pose, j, x, cy - 1.25 * c.dh)
            p.rule(cy + 89)
        p.label(
            30,
            1062,
            "Same 19.9 mm key pitch and dished pads in every row. The skirts follow the body and the stepped internal ribs conceal the switches.",
            11.6,
            False,
            p.INK,
        )
        p.label(
            30,
            1088,
            "Gap is the closest sampled distance between keycaps and fixed parts over all 434 positions for that body.",
            11,
            False,
            p.MUTED,
        )
        p.label(
            30,
            1113,
            "The first row is revision C. Other rows require new blanks and keep the same screw centers. These are geometry studies only.",
            11,
            False,
            p.MUTED,
        )
        p.pdf.showPage()
    p.pdf.save()
    thumbnail(outfile, "sizes")


def stages(xs, kind):
    raw = p.Image.open(WORK / (kind + ".png")).convert("RGBA")
    for i, label in enumerate(
        ["CR2032   /   37.5 mm deep", "CR2450   /   42.5 mm deep"]
    ):
        y = 169 + i * 305
        for j, x in enumerate(xs):
            image = raw.crop((j * 930, i * 930, (j + 1) * 930, (i + 1) * 930))
            box = image.getbbox()
            assert min(box[:2]) > 0 and max(box[2:]) < 930
            flat = p.Image.new("RGB", image.size, p.PAPER)
            flat.paste(image, mask=image.getchannel("A"))
            encoded = io.BytesIO()
            flat.save(encoded, format="JPEG", quality=95, subsampling=0)
            encoded.seek(0)
            width = 4.5 * 65
            p.pdf.drawImage(
                p.ImageReader(encoded),
                x - width / 2,
                p.height - y - 138 - width / 2,
                width,
                width,
            )
        p.label(30, y, label, 13, True, p.TEAL)
        p.rule(y + 275)


def replacement():
    pdf = HERE / "service.pdf"
    p.pdf = p.canvas.Canvas(str(pdf), invariant=1, pageCompression=1)
    p.page(
        "Lift off the complete base",
        "Inert cell models for the fit check. Power off and unplug USB before service. Screws and contact force still need physical trials.",
        921,
        "swap",
        4.5,
    )
    xs = [205, 520, 835]
    p.header(
        [
            "1   Loosen both screws",
            "2   Lift the base away",
            "3   Lift the cell straight out",
        ],
        xs,
    )
    stages(xs, "service")
    p.label(
        30,
        781,
        "Keep the film over the solder joints. Keep the four shims, pressure pad and feet attached to the underside plate.",
        12,
        True,
    )
    p.label(
        30,
        811,
        "The positive face points out toward the base in both studies. The plus sign only illustrates orientation. Check the internal polarity mark.",
        11,
    )
    p.label(
        30,
        837,
        "Reverse the sequence to close. Seat the base without force, then verify the saved reader and key assignments.",
        11,
    )
    p.label(
        30,
        876,
        "Both studies use separate rim and face contacts. Rigid probes cannot establish finger access. Test removal without prying against the board.",
        10.5,
        False,
        p.MUTED,
    )
    p.pdf.showPage()
    p.page(
        "An optional lift strip for the cell",
        "The orange PET strip wraps under the cell. The base and both screws have been removed in all views.",
        921,
        "lift",
        4.5,
    )
    p.header(["Folded beneath the pad", "Free end at 55°", "Free end upright"], xs)
    stages(xs, "lift")
    p.label(
        30,
        781,
        "An 8 mm tail gives the user something to grasp. The test only checks space for the free end to move.",
        12,
        True,
    )
    p.label(
        30,
        811,
        "The 4 mm strip attaches to the fixed insulation. A shallow channel in the pressure pad leaves room for the folded tail.",
        11,
    )
    p.label(
        30,
        837,
        "With inert gauges, check whether the strip lifts the cell without peeling the insulation or pulling on the contacts.",
        11,
    )
    p.label(
        30,
        876,
        "The strip is shown in orange for visibility. Grip, contact pressure, fatigue, bond strength and the actual lift still need physical tests.",
        10.5,
        False,
        p.MUTED,
    )
    p.pdf.showPage()
    p.pdf.save()
    thumbnail(pdf, "replacement")
    thumbnail(pdf, "lift", 2)


def thumbnail(path, name, page=1):
    subprocess.run(
        [
            "pdftoppm",
            "-f",
            str(page),
            "-singlefile",
            "-scale-to-x",
            "1480",
            "-scale-to-y",
            "-1",
            "-png",
            str(path),
            str(HERE / name),
        ],
        check=True,
    )


if __name__ == "__main__":
    exteriors()
    replacement()
