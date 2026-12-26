import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

import argparse
import bpy
import csv
import json
import struct
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
parser = argparse.ArgumentParser()
parser.add_argument(
    "output", nargs="?", type=Path, default=root / "apps/website/public"
)
dest = parser.parse_args(argv).output
dest.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.open_mainfile(filepath=str(here / "page-turner.blend"), load_ui=False)
scene = bpy.context.scene
assert (
    scene["finish"] == "beige" and abs(scene.unit_settings.scale_length - 0.001) < 1e-7
)
objects = [o for o in scene.objects if o.type == "MESH" and o.name != "Backdrop"]
bpy.ops.object.select_all(action="DESELECT")
with (here / "dimensions.csv").open() as f:
    rows = list(csv.reader(f))[1:]
assert {o.name for o in objects} == {row[0] for row in rows}
parts = []
for index, (name, *values) in enumerate(rows):
    ob = scene.objects[name]
    group = ob.users_collection[0].name
    identifier = f"part_{index:03}"
    finish = group in ("Housing", "Collar", "Plate", "Keycaps") or name == "Base"
    surface = "finish" if finish else "slider" if name == "Slider" else None
    parts.append(
        dict(
            id=identifier,
            name=name,
            group=group,
            size=[float(n) for n in values[:3]],
            surface=surface,
        )
    )
    ob.name = identifier
    ob.data.name = identifier
    ob.select_set(True)
    ob.scale = (0.001,) * 3
    ob.location *= 0.001
scene.unit_settings.scale_length = 1
for material in bpy.data.materials:
    if not material.node_tree:
        continue
    tree = material.node_tree
    shader = tree.nodes.get("Principled BSDF")
    if shader is None:
        continue
    for n in list(tree.nodes):
        if n.type not in ("OUTPUT_MATERIAL", "BSDF_PRINCIPLED"):
            tree.nodes.remove(n)
    tree.links.new(
        shader.outputs["BSDF"], tree.nodes["Material Output"].inputs["Surface"]
    )
    if material.name == "Green resist":
        shader.inputs["Transmission Weight"].default_value = 0
    if material.name == "Polycarbonate":
        shader.inputs["Transmission Weight"].default_value = 0
        shader.inputs["Alpha"].default_value = 0.24
        material.surface_render_method = "BLENDED"

path = dest / "page-turner.glb"
bpy.ops.export_scene.gltf(
    filepath=str(path),
    export_format="GLB",
    use_selection=True,
    export_apply=True,
    export_yup=True,
    export_cameras=False,
    export_lights=False,
    export_animations=False,
    export_texcoords=False,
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
assert not doc.get("images")
(dest / "parts.json").write_text(json.dumps(parts, indent=2) + "\n")
print("Exported", len(parts), "parts", total, "bytes")
