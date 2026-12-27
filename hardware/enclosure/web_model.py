import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

import argparse
import csv
import json
import struct
from pathlib import Path

import bpy
import numpy as np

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
assert abs(scene.unit_settings.scale_length - 0.001) < 1e-7
objects = [o for o in scene.objects if o.type == "MESH"]
with (here / "dimensions.csv").open() as f:
    rows = list(csv.reader(f))[1:]
assert {o.name for o in objects} == {row[0] for row in rows}

# The printed parts in the .blend must be the ones released for printing.
printed = {
    "Frame": "prod2-frame",
    "Base": "prod2-base",
    "Slider": "slider",
    "Left keycap": "cap-left",
    "Right keycap": "cap-right",
}
facet = np.dtype([("normal", "<3f4"), ("corners", "<9f4"), ("attribute", "<u2")])
for name, stl in printed.items():
    path = here / "stl" / f"{stl}.stl"
    if not path.is_file():
        sys.exit(f"{path.relative_to(root)} is missing. Build the case STLs first.")
    corners = np.frombuffer(path.read_bytes(), facet, offset=84)["corners"]
    mesh = scene.objects[name].data
    points = np.empty(len(mesh.vertices) * 3, "f4")
    mesh.vertices.foreach_get("co", points)
    same = len(corners) == len(mesh.polygons) and np.array_equal(
        np.unique(corners.reshape(-1, 3), axis=0),
        np.unique(points.reshape(-1, 3), axis=0),
    )
    if not same:
        sys.exit(f"{name} in page-turner.blend differs from {stl}.stl. Import it again.")

bpy.ops.object.select_all(action="DESELECT")
parts = []
for index, (name, *values) in enumerate(rows):
    ob = scene.objects[name]
    identifier = f"part_{index:03}"
    parts.append(
        dict(
            id=identifier,
            name=name,
            group=ob.users_collection[0].name,
            size=[float(n) for n in values[:3]],
        )
    )
    ob.name = identifier
    ob.data.name = identifier
    ob.select_set(True)
    ob.scale = (0.001,) * 3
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
