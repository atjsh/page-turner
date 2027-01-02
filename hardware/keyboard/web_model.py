"""Website model of a keyboard. Build the Page Turner Air web palette first. From the repository root run, for example

cargo run --release -p split-keyboard-air-cad -- guide
cargo run --release -p split-keyboard-air-cad -- web
blender -b -P hardware/keyboard/web_model.py -- split-keyboard-air [output-directory]

The Pro keyboards and those of the 120 line need no guide:

cargo run --release -p split-keyboard-pro-cad -- web
blender -b -P hardware/keyboard/web_model.py -- split-keyboard-pro
"""

import csv
import json
import math
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "hardware"))
from common import glb
from common.web import export

PUBLIC = ROOT / "apps/website/public"


def publish(product, dest):
    source = ROOT / f"var/manual/{product}-web.glb"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.scale_length = 1
    nodes = json.loads(source.with_suffix(".json").read_text())
    # Each shape is a group of meshes, one for each material.
    layout = {}
    for name, mesh in glb.read(source).items():
        key, mat = name.split("/")
        layout.setdefault(key, []).append((mat, mesh))
    # Reuse the Page Turner Air palette without baking the other product's shadows.
    palette = dest / "page-turner-air.glb"
    if not palette.is_file():
        palette = PUBLIC / "page-turner-air.glb"
    with palette.open("rb") as f:
        f.seek(12)
        n = int.from_bytes(f.read(4), "little")
        f.read(4)
        colours = json.loads(f.read(n))
    for name, tint in {
        "Socket plastic": [0.022, 0.023, 0.026],
        "Orange": [0.96, 0.19, 0.015],
        "Glass": [0.49, 0.064, 0.012],
        "Fuse": [0.82, 0.47, 0.018],
        "Switch top": [0.42, 0.68, 0.88],
        "Pink stem": [0.84, 0.47, 0.52],
        "Rubber": [0.72, 0.69, 0.62],
        "Foil": [0.42, 0.46, 0.5],
    }.items():
        colour = dict(
            baseColorFactor=np.array([*tint, 1], dtype="f").tolist(),
            metallicFactor=0,
            roughnessFactor=float(np.float32(0.42)),
        )
        colours["materials"].append(dict(name=name, pbrMetallicRoughness=colour))
    materials = {}
    for entry in colours["materials"]:
        name = entry["name"]
        p = entry["pbrMetallicRoughness"]
        mat = bpy.data.materials.new(name)
        inputs = mat.node_tree.nodes["Principled BSDF"].inputs
        inputs["Base Color"].default_value = p["baseColorFactor"]
        inputs["Metallic"].default_value = p.get("metallicFactor", 1.0)
        inputs["Roughness"].default_value = p["roughnessFactor"]
        inputs["Alpha"].default_value = p["baseColorFactor"][3]
        if entry.get("alphaMode") == "BLEND":
            mat.surface_render_method = "BLENDED"
        materials[name] = mat
    meshes = {}
    for key, groups in layout.items():
        mesh = bpy.data.meshes.new(key)
        vertices = []
        faces = []
        indices = []
        for index, (mat, (points, triangles)) in enumerate(groups):
            t = triangles + len(vertices)
            vertices.extend(points.tolist())
            faces.extend(t.tolist())
            indices.extend([index] * len(t))
            mesh.materials.append(materials[mat])
        mesh.from_pydata(vertices, [], faces)
        mesh.polygons.foreach_set("material_index", np.array(indices, dtype="i"))
        mesh.shade_smooth()
        mesh.set_sharp_from_angle(angle=math.radians(40))
        # Large faces keep their own normal, or the rounding beside them shades them in streaks.
        ob = bpy.data.objects.new(key, mesh)
        scene.collection.objects.link(ob)
        weigh = ob.modifiers.new("Flat", "WEIGHTED_NORMAL")
        weigh.keep_sharp = True
        weigh.weight = 100
        ready = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
        meshes[key] = bpy.data.meshes.new_from_object(ready)
        bpy.data.objects.remove(ob)
    parts, dimensions = [], []
    for node in nodes:
        part = node["part"]
        parts.append(part)
        dimensions.append([part["id"], *part["size"], *node["min"], *node["max"]])
        ob = bpy.data.objects.new(part["id"], meshes[node["shape"]])
        scene.collection.objects.link(ob)
        ob.location = [n * 0.001 for n in node["position"]]
        ob.rotation_mode = "QUATERNION"
        ob.rotation_quaternion = Matrix(node["rotation"]).to_quaternion()
        ob.scale = (0.001,) * 3
        ob.select_set(True)
    dest.mkdir(parents=True, exist_ok=True)
    path = dest / f"{product}.glb"
    for part in parts:
        part["size"] = [round(x, 3) for x in part["size"]]
        if "out" in part:
            part["out"] = [x or 0 for x in part["out"]]
    doc = export(path, parts)
    palette = {entry["name"]: entry for entry in colours["materials"]}
    for mat in doc["materials"]:
        expected = palette[mat["name"]]
        assert mat["pbrMetallicRoughness"] == expected["pbrMetallicRoughness"], mat
        assert mat.get("alphaMode") == expected.get("alphaMode"), mat
    assert len(doc["meshes"]) == len(layout)
    triangles = sum(len(meshes[node["shape"]].polygons) for node in nodes)
    print(len(layout), "distinct meshes,", triangles, "drawn triangles")
    assert triangles <= 291000 and path.stat().st_size <= 5500000
    # A trial export keeps its table to itself.
    table = ROOT / "hardware" / product / "enclosure"
    if dest.resolve() != PUBLIC.resolve():
        table = dest
    with (table / "dimensions.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            [
                "Part",
                "Width mm",
                "Depth mm",
                "Height mm",
                "Min X",
                "Min Y",
                "Min Z",
                "Max X",
                "Max Y",
                "Max Z",
            ]
        )
        writer.writerows(dimensions)


product, *out = sys.argv[sys.argv.index("--") + 1 :]
publish(product, Path(out[0]) if out else PUBLIC)
