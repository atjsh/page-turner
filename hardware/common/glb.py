"""Named triangle meshes in a GLB, in millimetres with z up, for Blender and the Split Keyboard. The same as rust/cad/src/glb.rs."""

import json
import struct

import numpy as np


def write(path, parts):
    """`parts` maps a name to its points and triangles."""
    blob, nodes, meshes, views, accessors = b"", [], [], [], []
    for i, (name, (points, triangles)) in enumerate(parts.items()):
        points = np.ascontiguousarray(points, "<f4").reshape(-1, 3)
        corners = np.ascontiguousarray(triangles, "<u4").reshape(-1)
        for data, kind, code in ((points, "VEC3", 5126), (corners, "SCALAR", 5125)):
            views.append(dict(buffer=0, byteOffset=len(blob), byteLength=data.nbytes))
            accessors.append(
                dict(
                    bufferView=len(accessors),
                    componentType=code,
                    count=len(data),
                    type=kind,
                )
            )
            blob += data.tobytes()
        accessors[-2].update(min=points.min(0).tolist(), max=points.max(0).tolist())
        nodes.append(dict(name=name, mesh=i))
        meshes.append(
            dict(
                primitives=[dict(attributes=dict(POSITION=2 * i), indices=2 * i + 1)]
            )
        )
    text = json.dumps(
        dict(
            asset=dict(version="2.0"),
            scene=0,
            scenes=[dict(nodes=list(range(len(nodes))))],
            nodes=nodes,
            meshes=meshes,
            accessors=accessors,
            bufferViews=views,
            buffers=[dict(byteLength=len(blob))],
        )
    ).encode()
    text += b" " * (-len(text) % 4)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(
        struct.pack("<4sII", b"glTF", 2, 28 + len(text) + len(blob))
        + struct.pack("<I4s", len(text), b"JSON")
        + text
        + struct.pack("<I4s", len(blob), b"BIN\0")
        + blob
    )


def read(path):
    """The parts of a file from `write`."""
    data = path.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    doc, start = json.loads(data[20 : 20 + size]), 28 + size
    offsets = [start + v["byteOffset"] for v in doc["bufferViews"]]
    parts = {}
    for i, node in enumerate(doc["nodes"]):
        count, corners = (doc["accessors"][2 * i + k]["count"] for k in (0, 1))
        points = np.frombuffer(data, "<f4", count * 3, offsets[2 * i]).reshape(-1, 3)
        faces = np.frombuffer(data, "<u4", corners, offsets[2 * i + 1]).reshape(-1, 3)
        parts[node["name"]] = (points, faces)
    return parts
