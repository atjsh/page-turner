"""Exports a flat GLB with its parts list. Called by each web_model.py in Blender.
`cargo run -p tools -- model` checks the files."""

import json
import struct

import bpy


def export(path, parts):
    """Returns the glTF description of the file."""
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
    path.with_suffix(".json").write_text(json.dumps(parts, indent=2) + "\n")
    print("Exported", len(parts), "parts", path.stat().st_size, "bytes")
    with path.open("rb") as f:
        length, = struct.unpack("<12xI4x", f.read(20))
        return json.loads(f.read(length))
