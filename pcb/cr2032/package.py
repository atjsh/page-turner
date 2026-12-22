"""Bundle review artifacts for local, offline inspection. Omit plots and flash images."""

import hashlib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WORK = ROOT / "var/cr2032"
NOTES = """Page Turner H4
Engineering review only. Do not manufacture, order, flash or connect a cell.

Start with Review.pdf. The six KiCad projects use the revision C circuit for placement
comparisons. Power/ has four separate circuit experiments. The timing and interlock
controller X1 is conceptual. No power experiment has cleared the release checks.

Model/ contains the assembled and exploded Blender files, measured part dimensions
and quantities per unit. Use an inert cell gauge during closure tests.
Media/ includes the six rendered portraits, poster, 20-second film and piano score.
Measurements/ holds simulation and validation evidence. All results are software only.

To use the optional interactive viewer after extraction, serve this directory locally
with python3 -m http.server 8000 --bind 127.0.0.1 and open
http://127.0.0.1:8000/page-turner/ in a WebGL 2 browser. Stop the server with Ctrl+C.
"""


def main():
    media = json.loads((HERE / "model/media.json").read_text())
    files = {}

    def add(file, name):
        assert file.is_file() and name not in files, name
        files[name] = file

    add(HERE / "output/pdf/review.pdf", "Review.pdf")
    for folder, title in (
        ("boards", "Routed-layouts"),
        ("fit", "Mechanical-interfaces"),
        ("space", "Power-package-fit"),
    ):
        for file in sorted((HERE / folder).glob("*.pdf")):
            add(file, f"{title}.pdf")
    for item in (
        "model",
        "power",
        "reconnect",
        "firmware",
        "boards",
        "fit",
        "space",
        ".",
    ):
        for file in sorted((HERE / item).glob("*")):
            if file.suffix in (
                ".csv",
                ".json",
                ".pdf",
                ".png",
                ".kicad_sch",
                ".cir",
                ".blend",
            ):
                if item == "model":
                    dest = "Model"
                elif item == "power":
                    dest = "Power"
                elif file.suffix in (".csv", ".json"):
                    dest = "Measurements" + ("/" + item if item != "." else "")
                else:
                    continue
                add(file, dest + "/" + file.name)
    for file in sorted((HERE / "model/views").glob("*.png")):
        add(file, "Model/views/" + file.name)
    for sheet in ("Gallery.png", "Shots.png"):
        add(ROOT / "cad/out/cr2032-launch" / sheet, "Media/" + sheet)
    for name, digest in {**media["gallery"], "theme.wav": media["score"]}.items():
        file = ROOT / "cad/media" / name
        assert hashlib.sha256(file.read_bytes()).hexdigest() == digest
        add(file, "Media/" + name)
    for name in ("H4", "H2", "F4", "F2", "V4", "V2"):
        src = WORK / "boards" / name
        manifest = json.loads((src / "manifest.json").read_text())
        assert manifest["id"] == name
        for file, digest in manifest["sha256"].items():
            assert hashlib.sha256((src / file).read_bytes()).hexdigest() == digest
            add(src / file, f"Boards/{name}/{file}")
        for file in ("manifest.json", "checks.json", "HOLD.txt"):
            add(src / file, f"Boards/{name}/{file}")
        for folder in ("PageTurner.pretty", "models"):
            for file in sorted((src / folder).rglob("*")):
                if file.is_file() and not file.name.startswith("."):
                    add(file, f"Boards/{name}/{file.relative_to(src)}")
        add(WORK / "review" / name / "assembly.pdf", f"Boards/{name}/assembly.pdf")
    dist = ROOT / "website/dist"
    assert (dist / "index.html").is_file()
    movies = list(dist.rglob("*.mp4"))
    assert (
        len(movies) == 1
        and hashlib.sha256(movies[0].read_bytes()).hexdigest()
        == media["gallery"]["film.mp4"]
    )
    for file in sorted(dist.rglob("*")):
        if file.is_file():
            add(file, "page-turner/" + str(file.relative_to(dist)))
    target = WORK / "Page-Turner-H4-review.zip"
    with ZipFile(target, "w", compression=ZIP_DEFLATED, compresslevel=6) as archive:
        archive.writestr("Read-me.txt", NOTES)
        sums = []
        for key, file in sorted(files.items()):
            archive.write(file, key)
            sums.append(
                hashlib.sha256(file.read_bytes()).hexdigest() + "  " + key + "\n"
            )
        archive.writestr("SHA256SUMS", "".join(sums))
    with ZipFile(target) as archive:
        assert archive.testzip() is None
        for line in archive.read("SHA256SUMS").decode().splitlines():
            digest, name = line.split("  ", 1)
            assert hashlib.sha256(archive.read(name)).hexdigest() == digest
    print(target, len(files), "verified files", target.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
