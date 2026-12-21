import json
import re
import struct
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

root = Path(__file__).resolve().parents[2]
board = root / "pcb/page-turner.kicad_pcb"
work = root / "cad/out/review/work"
work.mkdir(parents=True, exist_ok=True)
file = work / "visual.glb"


def export():
    subprocess.run(
        [
            "kicad-cli",
            "pcb",
            "export",
            "glb",
            "--force",
            "--user-origin",
            "100x100mm",
            "--cut-vias-in-body",
            "--include-pads",
            "--include-tracks",
            "--include-zones",
            "--include-soldermask",
            "-o",
            file,
            board,
        ],
        check=True,
    )
    subprocess.run(
        [
            "kicad-cli",
            "pcb",
            "export",
            "gerbers",
            "--layers",
            "F.Paste",
            "--check-zones",
            "-o",
            work,
            board,
        ],
        check=True,
    )


def artwork():
    with file.open("rb") as f:
        magic, version, size, length, tag = struct.unpack("<4sIII4s", f.read(20))
        assert magic == b"glTF" and version == 2 and tag == b"JSON"
        doc = json.loads(f.read(length))
        size, tag = struct.unpack("<I4s", f.read(8))
        buf = f.read(size)

    def read(i):
        a = doc["accessors"][i]
        v = doc["bufferViews"][a["bufferView"]]
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        k = {"SCALAR": 1, "VEC3": 3}[a["type"]]
        return np.frombuffer(
            buf,
            {5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]],
            k * a["count"],
            start,
        ).reshape(-1, 3)

    masks = [Image.new("L", (4000, 3400), 0) for _ in range(2)]
    layers = [ImageDraw.Draw(a) for a in masks]
    heights = {}
    for m in doc["meshes"]:
        layer = m["name"].split("_")[-1]
        if layer not in ("copper", "pad", "via"):
            continue
        triangles = []
        for p in m["primitives"]:
            pos = read(p["attributes"]["POSITION"]) * 1000
            triangles.extend(pos[read(p["indices"])])
        tris = np.array(triangles)
        heights[layer] = np.max(tris[:, :, 1])
        for k, ref in enumerate((2.345, -0.035)):
            face = tris[(np.abs(tris[:, :, 1] - ref) < 0.007).all(1)]
            pixels = (
                (face[:, :, [0, 2]] * [100, -100] + [2000, 1700]).round().astype(int)
            )
            for tri in pixels:
                layers[k].polygon(tri.flatten().tolist(), fill=255)
    offset = float(heights["pad"] - heights["copper"])
    assert abs(offset - 0.005) < 1e-5
    for i, mask in enumerate(masks):
        mask.filter(ImageFilter.GaussianBlur(3.4)).save(work / f"copper{i}.png")
    return offset


def stencil():
    apertures = {}
    shots = []
    for line in (work / "page-turner-F_Paste.gtp").read_text().splitlines():
        if m := re.match(r"%ADD(\d+)(?:R|RotRect),([0-9.X-]+)\*", line):
            apertures[m[1]] = list(map(float, m[2].split("X")))
        elif m := re.match(r"D(\d+)\*", line):
            tool = apertures[m[1]]
        elif m := re.match(r"%TO.C,(\w+)\*", line):
            ref = m[1]
        elif m := re.match(r"X(-?\d+)Y(-?\d+)D03", line):
            shots.append(
                [
                    ref,
                    round(int(m[1]) / 1e6 - 100, 5),
                    round(-int(m[2]) / 1e6 - 100, 5),
                    *tool,
                ]
            )
    assert len(shots) == 121 and len({p[0] for p in shots}) == 34
    assert not any(s[0].startswith("TP") for s in shots)
    testpoints = {
        n: [float(x) - 100, float(y) - 100]
        for x, y, n in re.findall(
            r'\(at ([\d.]+) ([\d.]+)\)\s+\(property "Reference" "(TP\d+)"',
            board.read_text(),
        )
    }
    assert len(testpoints) == 7
    return {"paste": shots, "testpoints": testpoints}


if __name__ == "__main__":
    export()
    d = stencil()
    d["offset"] = artwork()
    (work / "layout.json").write_text(json.dumps(d, indent=2))
    print(
        "Pad separation",
        d["offset"],
        "mm",
        len(d["paste"]),
        "paste openings",
        d["testpoints"],
    )
