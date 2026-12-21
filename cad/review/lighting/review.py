import csv
import json
import re
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from panels import cases, folder, label, names
from PIL import Image, ImageOps

here = Path(__file__).resolve().parent
subjects = [
    "beige",
    "white",
    "clear",
    "controls",
    "macro",
    "board",
    "fastener",
    "battery",
]


def overview():
    sheet = Image.new("RGB", (1812, 806), "#ffffff")
    for i, subject in enumerate(subjects[:6]):
        with Image.open(folder / f"final/{subject}/pick.png") as im:
            tile = ImageOps.fit(im, (600, 400), method=Image.Resampling.LANCZOS)
            sheet.paste(tile, (606 * (i % 3), 406 * (i // 3)))
    sheet.crop((0, 0, 1812, 400)).save(folder / "Finishes.png")
    sheet.save(folder / "Overview.png")


def votes():
    keys = json.loads((folder / "work/key.json").read_text())
    ballots = json.loads((here / "ballots.json").read_text())
    rows = [
        "# Blind comparisons",
        "",
        "Two AI reviewers independently compared the left and right images at gallery size and in native crops. Each row had its own randomized order. A tie means no reliable preference. Plate 09 uses the original white finish on both sides as a control.",
        "",
        "| Pair | View | A | B | Reviewer 1 | Reviewer 2 |",
        "|---|---|---|---|---|---|",
    ]
    for i, (_, caseset) in enumerate(cases, 1):
        key = f"{i:02}"
        reviews = ballots[key]
        assert all(len(b) == len(caseset) for b in reviews)
        for j, (view, first, second) in enumerate(caseset):
            pair = f"{key}.{j + 1}"
            subject, a, b = keys[pair]
            assert subject == view and {a, b} == {first, second}
            results = [
                {"A": label[a], "B": label[b], "-": "Tie"}[v[j]] for v in reviews
            ]
            rows.append(
                f"| [{pair}](../blind/{key}.png) | {names[subject]} | {label[a]} | {label[b]} | {results[0]} | {results[1]} |"
            )
    (folder / "checks/votes.md").write_text("\n".join(rows) + "\n")


def index():
    scenes = json.loads((folder / "checks/reopened.json").read_text())
    with (folder / "checks/measures.csv").open() as f:
        metrics = list(csv.DictReader(f))
    assert len(metrics) == len(list((folder / "tests").glob("*/*.png")))
    choices = json.loads((here / "choices.json").read_text())
    rows = [
        "# Page Turner",
        "",
        "![Selected finishes and details](Overview.png)",
        "",
        "The neutral lights keep the three finishes distinct. Satin beige picks up a narrower edge highlight. The clear shell retains a frosted slider. White and the coin cell keep their original materials. The board stays sharp in the full view. In the macro, focus falls on the chip leads.",
        "",
        "## Selected renders",
        "",
        "| View | Treatment | Files |",
        "|---|---|---|",
    ]
    for s in subjects:
        treatment = " and ".join(label[v].lower() for v in choices[s])
        rows.append(
            f"| {names[s]} | {treatment.capitalize()} | [PNG](final/{s}/pick.png) · [Blender](scenes/{s}-pick.blend) |"
        )
    rows += [
        "",
        "## Alternate light",
        "",
        "[Soft backlight](tests/clear/soft.png) keeps the stems visible. [Haze](tests/clear/soft+mist.png) softens the inner edges. [Airborne dust](tests/clear/soft+air.png) adds visible specks. The USB port stays dark in all three. The first backlight clipped highlights on both keys.",
        "",
        "![Soft backlight](tests/clear/soft.png)",
        "",
        "## Comparisons",
        "",
    ]
    rows += [
        f"- [{i:02} · {name}](plates/{i:02}.png)"
        for i, (name, _) in enumerate(cases, 1)
    ]
    rows += [
        "",
        f"Two AI reviewers compared {sum(len(v) for _, v in cases)} unlabeled pairs. Both favored the neutral light on all five views against the warm rig. Neither could reliably identify an improvement from the added studio environment. Both preferred the macro focus and found the handling marks distracting on the slider.",
        "",
        f"[Votes](checks/votes.md) · [Measurements for {len(metrics)} renders](checks/report.md) · [Scene checks](checks/reopened.json)",
        "",
        "The 56° relight kept the package distinct from the black mask. Some trace detail fell into shadow and the gold contact clipped in the red channel on the rotated macro. Finish and wear are visual estimates. All dimensions come from the existing assembly.",
        "",
        "## Editable tests",
        "",
    ]
    for item in scenes:
        name = item["scene"]
        if name.endswith("-pick.blend"):
            continue
        subject, mode = Path(name).stem.split("-", 1)
        rows.append(
            f"- {names[subject]} · {label[mode]} · [PNG]({item['image']}) · [Blender](scenes/{name})"
        )
    rows += [
        "",
        "Open the scenes in Blender 5.3. Keep the folders together for relative output paths. The environment image is packed into the scenes that use it. Re-rendering writes to the corresponding PNG.",
        "",
    ]
    (folder / "Review.md").write_text("\n".join(rows))


def archive():
    paths = [folder / p for p in ["Review.md", "Overview.png", "Finishes.png"]]
    for name in ("checks", "scenes", "tests", "final", "cards", "plates", "blind"):
        paths.extend(
            sorted(
                p
                for p in (folder / name).rglob("*")
                if p.suffix in (".md", ".csv", ".png", ".json", ".blend", ".exr")
            )
        )
    for p in paths:
        if p.suffix == ".md":
            for link in re.findall(r"\]\(([^)]+)\)", p.read_text()):
                assert (p.parent / link).resolve() in paths, (p, link)
    dest = folder / "Page-Turner-lighting.zip"
    with ZipFile(dest, "w", ZIP_DEFLATED, compresslevel=1) as z:
        for p in paths:
            z.write(p, "Page-Turner/" + p.relative_to(folder).as_posix())
    with ZipFile(dest) as z:
        assert z.testzip() is None
    print(dest, len(paths), "files")


if __name__ == "__main__":
    overview()
    votes()
    index()
    archive()
