"""Export and verify a flat GLB with its parts list. Called by each web_model.py in Blender."""

import json
import struct

import bpy


def export(path, parts):
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_yup=True,
        export_cameras=False,
        export_lights=False,
        export_animations=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
    )
    with path.open("rb") as f:
        magic, version, total, length, kind = struct.unpack("<4sIII4s", f.read(20))
        assert (
            magic == b"glTF"
            and version == 2
            and total == path.stat().st_size
            and kind == b"JSON"
        )
        doc = json.loads(f.read(length))
    assert {n["name"] for n in doc["nodes"]} == {p["id"] for p in parts}
    assert all("mesh" in n for n in doc["nodes"])

    assert not any("uri" in image for image in doc.get("images", []))
    path.with_suffix(".json").write_text(json.dumps(parts, indent=2) + "\n")
    print("Exported", len(parts), "parts", total, "bytes")
    return doc
