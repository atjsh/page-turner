"""Render the picture of the Split Keyboard, white.png, in the light and with the lens of Page Turner's.

blender -b --factory-startup --python-exit-code 1 -P media/split-keyboard/gallery/photo.py
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

from math import radians
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

here = Path(__file__).resolve().parent
root = here.parents[2]
sys.path.insert(0, str(root / "media/page-turner/film"))
import photo

FRAME = 68  # width of Page Turner's picture in mm; the keyboard shrinks into it, so the light keeps its proportions
FILL = 0.84  # how much of the width it takes
HEIGHT = 24  # camera height in degrees, above Page Turner's 14, as this one is so flat
LAMPS = {"Silk": 1.07, "Rim": 0.8, "Card": 0.3, "Low edge": 0.95, "Thumb fill": 0.83}
MIDDLE = 3.2  # what it looks at, in mm above the ground


def model(s):
    known = set(bpy.data.materials)
    bpy.ops.import_scene.gltf(filepath=str(root / "apps/website/public/split-keyboard.glb"), merge_vertices=True)
    parts = [o for o in bpy.context.selected_objects if o.type == "MESH"]
    corners = [o.matrix_world @ Vector(c) for o in parts for c in o.bound_box]
    scale = FRAME * FILL / (max(c.x for c in corners) - min(c.x for c in corners))
    for o in parts:
        o.matrix_world = Matrix.Scale(scale, 4) @ o.matrix_world
    nylon = bpy.data.materials[s["finish material"]]
    for node in nylon.node_tree.nodes:
        if node.type == "BSDF_PRINCIPLED":  # the light enters less deep, too
            node.inputs["Subsurface Scale"].default_value *= scale / 1000
    for mesh in {o.data for o in parts}:
        # Shading for a still picture: flat faces stay flat, only the rounded edges turn the light.
        mesh.normals_split_custom_set([(0, 0, 0)] * len(mesh.loops))
        mesh.shade_smooth()
        mesh.set_sharp_from_angle(angle=radians(38))
        for i, material in enumerate(mesh.materials):
            if material not in known and material.name.startswith("White nylon"):
                mesh.materials[i] = nylon
    for o in parts:
        flat = o.modifiers.new("Flat faces", "WEIGHTED_NORMAL")
        flat.keep_sharp, flat.weight = True, 100
    s.objects["Backdrop"].location.z = -0.01


def scene(s):
    """Page Turner's lamps, further away and smaller, so that the small steps of the caps show."""
    model(s)
    photo.lights(s)
    bpy.context.view_layer.update()
    for name, power in LAMPS.items():
        lamp = s.objects[name]
        lamp.location *= 2
        lamp.data.energy *= 4 * power
        lamp.data.size /= 2
        if lamp.data.shape in ("RECTANGLE", "ELLIPSE"):
            lamp.data.size_y /= 2


# Small keys need a cleaner picture than two large ones.
view = HEIGHT, FRAME, (0, 0, MIDDLE)
photo.shoot(here / "white.png", scene, *view, reach=42, samples=256, noise=0.01)
