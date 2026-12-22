import csv
import json
import struct
from pathlib import Path

root = Path(__file__).resolve().parents[1]
public = root / "website/public"
with (root / "pcb/cr2032/model/dimensions.csv").open() as f:
    expected = {name: list(map(float, dims)) for name, *dims in list(csv.reader(f))[1:]}
parts = json.loads((public / "parts.json").read_text())
model = public / "page-turner.glb"
with model.open("rb") as f:
    magic, version, total, length, chunk = struct.unpack("<4sIII4s", f.read(20))
    assert (magic, version, total, chunk) == (b"glTF", 2, model.stat().st_size, b"JSON")
    doc = json.loads(f.read(length))
    size, kind = struct.unpack("<I4s", f.read(8))
    data = f.read(size)
    assert kind == b"BIN\0" and len(data) == size


def positions(node):
    assert not set(node).intersection(("matrix", "rotation", "children"))
    scale = node.get("scale", [1] * 3)
    offset = node.get("translation", [0] * 3)
    for prim in doc["meshes"][node["mesh"]]["primitives"]:
        a = doc["accessors"][prim["attributes"]["POSITION"]]
        v = doc["bufferViews"][a["bufferView"]]
        assert a["componentType"] == 5126 and a["type"] == "VEC3"
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        for i in range(a["count"]):
            point = struct.unpack_from("<3f", data, start + i * v.get("byteStride", 12))
            x, y, z = (1000 * (n * s + t) for n, s, t in zip(point, scale, offset))
            yield x, -z, y


nodes = {n["name"]: n for n in doc["nodes"]}
assert len(nodes) == len(parts) == len(expected)
assert set(nodes) == {p["id"] for p in parts}
assert set(expected) == {p["name"] for p in parts}
for p in parts:
    dims = expected[p["name"]]
    assert dims[:3] == p["size"]
    axes = list(zip(*positions(nodes[p["id"]])))
    bounds = (
        [max(a) - min(a) for a in axes] + list(map(min, axes)) + list(map(max, axes))
    )
    assert len(bounds) == 9 and all(abs(a - b) < 0.001 for a, b in zip(dims, bounds)), (
        p,
        bounds,
        dims,
    )
print(len(nodes), "parts match CAD sizes and positions within 0.001 mm")
