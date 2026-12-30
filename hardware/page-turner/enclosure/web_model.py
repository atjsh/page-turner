"""Page Turner assembly. From the repository root (same KiCad and Python as the guide):

blender -b -P hardware/page-turner/manual/parts.py
python hardware/page-turner/enclosure/web_model.py
blender -b -P hardware/page-turner/enclosure/web_model.py [-- output-directory]
"""

import sys

sys.dont_write_bytecode = True

import csv
from pathlib import Path

import numpy as np

here = Path(__file__).resolve().parent
root = here.parents[2]
public = root / "apps/website/public"
board = root / "var/manual/page-turner-web.glb"
sys.path[:0] = [str(here.parents[1]), str(here.parent)]
from common import glb


def prepare():
    from case import TH, BOARD
    from manual.parts import assembly
    from common.cad import solid

    parts = assembly(both_faces=True)
    keep = {n: q for n, q in parts.items() if n.startswith(("Board/", "Key joint ")) or " switch " in n}
    for side, surface in zip(("Top", "Bottom"), TH.artwork(board.with_suffix(".stl"), BOARD, "tracks")):
        keep[side] = surface
    # Weld coplanar KiCad facets. Only the small fillets of pads, holes and solder need fewer sides.
    for name, (points, faces) in keep.items():
        if name in ("Top", "Bottom") or name.endswith("/Letters"):
            points, remap = np.unique(points, axis=0, return_inverse=True)
            keep[name] = points, remap[faces]
        elif name.startswith(("Board/PCB", "Board/fine/Pad ", "Board/Joint ", "Key joint ")):
            mesh = solid(points, faces).simplify(0.018).to_mesh()
            # Preserve the seating planes, especially the cut ends inside the holes.
            vertices = mesh.vert_properties[:, :3].copy()
            planes = np.unique(points[:, 2])
            vertices[:, 2] = planes[np.abs(vertices[:, 2, None] - planes).argmin(1)]
            keep[name] = vertices, mesh.tri_verts
    glb.write(board, keep)


if "bpy" not in sys.modules:
    prepare()
    sys.exit()

import bpy

from common.web import export

args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
dest = Path(args[0]) if args else public
dest.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.open_mainfile(filepath=str(here / "page-turner.blend"), load_ui=False)
scene = bpy.context.scene
assert abs(scene.unit_settings.scale_length - 0.001) < 1e-7
order = ("Left keycap", "Right keycap", "Left switch", "Right switch", "Frame", "Slider",
         "Board", "CR2032", "Base", "Rear screw", "Switch lever")
assert {o.users_collection[0].name for o in scene.objects} == set(order)

# The printed parts in the .blend must be the ones released for printing.
printed = {
    "Frame": "prod2-th-frame",
    "Base": "base",
    "Slider": "slider-2",  # the middle one of the three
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



def finish(name, colour):
    material = bpy.data.materials.new(name)
    shader = material.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (*colour, 1)
    shader.inputs["Roughness"].default_value = 0.43


finish("Capacitor sleeve", (0.009, 0.033, 0.09))
finish("Metal film", (0.17, 0.43, 0.62))
finish("Red band", (0.60, 0.025, 0.012))
finish("Violet band", (0.23, 0.016, 0.32))
finish("Brown band", (0.19, 0.044, 0.008))


def add(name, points, faces, material):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points.tolist(), [], faces.tolist())
    mesh.materials.append(bpy.data.materials[material])
    if name == "Board/PCB":
        mesh.materials.append(bpy.data.materials["FR4 edge"])
        for face in mesh.polygons:
            if abs(face.normal.z) < 0.5:
                face.material_index = 1
    mesh.shade_smooth()
    mesh.set_sharp_from_angle(angle=np.deg2rad(35))
    obj = bpy.data.objects.new(name, mesh)
    bpy.data.collections["Board"].objects.link(obj)
    weight = obj.modifiers.new("Flat faces", "WEIGHTED_NORMAL")
    weight.keep_sharp = True


def populate():
    colours = {
        "PCB": "Green resist",
        "Letters": "Silkscreen",
        "Holder": "Brown PPA",
        "Holder contacts": "Gold flash",
        "R1 body": "Metal film",
        "C1 body": "Capacitor sleeve",
        "C1 stripe": "Silkscreen",
        "C2 body": "Ceramic",
        "Q1 body": "Package",
        "Top": "Covered copper",
        "Bottom": "Covered copper",
    }
    purchased = {}
    for name, (points, faces) in glb.read(board).items():
        if " switch " in name:
            # The film animates the cached stem. Its geometry must match the guide.
            mesh = scene.objects[name].data
            assert len(mesh.vertices) == len(points) and len(mesh.polygons) == len(faces)
            v = np.empty(points.size, "f")
            mesh.vertices.foreach_get("co", v)
            assert np.array_equal(v, points.ravel()), name
            continue
        label = name.split("/")[-1]
        if label.startswith(("SW1", "XIAO")):
            purchased[label.replace("XIAO USB-C", "USB-C")] = points
            continue
        if label == "R1 bands":
            # 270 ohms, 1%. Each band is a separate cylinder along x.
            order = np.argsort(points[faces, 0].mean(1))
            bands = ["Red band", "Violet band", "Package", "Package", "Brown band"]
            for i, (idx, mat) in enumerate(zip(np.split(order, 5), bands)):
                vertices, remap = np.unique(faces[idx], return_inverse=True)
                add(f"Band {i}", points[vertices], remap.reshape(-1, 3), mat)
            continue
        if label.startswith(("Pad ", "Joint ", "Key joint ")) or label.endswith(" leads"):
            mat = "Solder finish"
        else:
            mat = colours[label]
        add(name, points, faces, mat)
    return purchased


purchased = populate()
bpy.context.view_layer.update()
parts, rows = [], []
graph = bpy.context.evaluated_depsgraph_get()
for index, name in enumerate(order):
    identifier = f"part_{index:03}"
    pieces = [o for o in bpy.data.collections[name].objects if o.type == "MESH"]
    for ob in pieces:
        ob.data = bpy.data.meshes.new_from_object(
            ob.evaluated_get(graph), preserve_all_data_layers=True, depsgraph=graph
        )
        ob.modifiers.clear()
        if ob.name in purchased:
            # Retain the bought parts' split normals and material slots at the guide's placements.
            points = purchased.pop(ob.name)
            assert len(ob.data.vertices) == len(points)
            ob.data.vertices.foreach_set("co", points.ravel())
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
    points = np.empty(len(ob.data.vertices) * 3, "f4")
    ob.data.vertices.foreach_get("co", points)
    points = points.reshape(-1, 3).astype(float)
    size = np.ptp(points, axis=0).round(4).tolist()
    parts.append(dict(id=identifier, name=name, size=size))
    rows.append([name, *size, *points.min(0).round(4), *points.max(0).round(4)])
    ob.scale = (0.001,) * 3
assert not purchased, purchased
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
doc = export(path, parts)
assert [image["name"] for image in doc["images"]] == ["occlusion"]
# All parts share the first set of picture coordinates.
assert not any(m.get("occlusionTexture", {}).get("texCoord") for m in doc["materials"])

assert path.stat().st_size <= 4593532
table = here if dest.resolve() == public.resolve() else dest
with (table / "dimensions.csv").open("w", newline="") as f:
    writer = csv.writer(f, lineterminator="\n")
    writer.writerow(["Part", "Width mm", "Depth mm", "Height mm", "Min X", "Min Y", "Min Z", "Max X", "Max Y", "Max Z"])
    writer.writerows(rows)
