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
# Each collection is one assembly: one row in the table, one part on the website.
assert {o.users_collection[0].name for o in objects} == {row[0] for row in rows}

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

# The toe of the battery lock is printed long and filed at the first assembly.
# Show it filed by 0.6 mm; everything else stays as in the STL.
bpy.ops.mesh.primitive_cube_add(
    size=1, calc_uvs=False, location=(-10.25, 17.045, -8.35)
)
file = bpy.context.object
file.scale = (0.7, 2.489, 2.1)
file.hide_render = True
cut = scene.objects["Slider"].modifiers.new("Filed toe", "BOOLEAN")
cut.object, cut.operation, cut.solver = file, "DIFFERENCE", "EXACT"
scene.objects["Slider"].modifiers.move(len(scene.objects["Slider"].modifiers) - 1, 0)


def mark(ob, name, low, high):
    """Give the faces inside a box a material of their own, so the viewer can fade the rest."""
    material = ob.data.materials[0].copy()
    material.name = name
    ob.data.materials.append(material)
    count = 0
    for face in ob.data.polygons:
        if all(a < c < b for a, c, b in zip(low, face.center, high)):
            face.material_index = len(ob.data.materials) - 1
            count += 1
    assert count > 8, name


parts = []
graph = bpy.context.evaluated_depsgraph_get()
for index, (name, *values) in enumerate(rows):
    identifier = f"part_{index:03}"
    parts.append(
        dict(id=identifier, name=name, size=[float(n) for n in values[:3]])
    )
    pieces = [o for o in bpy.data.collections[name].objects if o.type == "MESH"]
    for ob in pieces:
        ob.data = bpy.data.meshes.new_from_object(
            ob.evaluated_get(graph), preserve_all_data_layers=True, depsgraph=graph
        )
        ob.modifiers.clear()
        if ob.name == "Base":
            mark(ob, "Base hook", (-12.61, 13.69, -9.89), (-6.69, 17.46, -5.39))
    bpy.ops.object.select_all(action="DESELECT")
    for ob in pieces:
        ob.select_set(True)
    bpy.context.view_layer.objects.active = pieces[0]
    if len(pieces) > 1:
        bpy.ops.object.join()
    ob = pieces[0]
    ob.name = ob.data.name = identifier
    ob.scale = (0.001,) * 3
bpy.data.objects.remove(file)
bpy.ops.object.select_all(action="SELECT")
scene.unit_settings.scale_length = 1
# The exporter reads soft shading from a node group with this name.
extra = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
extra.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
for material in bpy.data.materials:
    if not material.node_tree:
        continue
    tree = material.node_tree
    shader = tree.nodes.get("Principled BSDF")
    if shader is None:
        continue
    occlusion = tree.nodes.get("Occlusion")
    for n in list(tree.nodes):
        if n.type not in ("OUTPUT_MATERIAL", "BSDF_PRINCIPLED") and n != occlusion:
            tree.nodes.remove(n)
    if occlusion:
        group = tree.nodes.new("ShaderNodeGroup")
        group.node_tree = extra
        tree.links.new(occlusion.outputs["Color"], group.inputs["Occlusion"])
    tree.links.new(
        shader.outputs["BSDF"], tree.nodes["Material Output"].inputs["Surface"]
    )
    if material.name == "Polycarbonate":
        shader.inputs["Transmission Weight"].default_value = 0
        shader.inputs["Alpha"].default_value = 0.3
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
assert [image["name"] for image in doc["images"]] == ["occlusion"]
# All parts share the first set of picture coordinates.
assert not any(m.get("occlusionTexture", {}).get("texCoord") for m in doc["materials"])
assert not any("uri" in image for image in doc["images"])
(dest / "parts.json").write_text(json.dumps(parts, indent=2) + "\n")
print("Exported", len(parts), "parts", total, "bytes")
