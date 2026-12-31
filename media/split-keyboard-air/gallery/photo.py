"""Render the pictures of the Split Keyboard Air, all of it as white.png and each half, or white.png of the Solid Keyboard
Air, in the light and with the lens of Page Turner's.

blender -b --factory-startup --python-exit-code 1 -P media/split-keyboard-air/gallery/photo.py -- split-keyboard-air
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

from functools import partial
from math import radians
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

product = sys.argv[-1]
root = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(root / "media/page-turner/film"))
import photo

FRAME = 68  # width of Page Turner's picture in mm; the keyboard shrinks into it, so the light keeps its proportions
FILL = 0.84  # how much of the width it takes
HEIGHT = 24  # camera height in degrees, above Page Turner's 14, as this one is so flat
LAMPS = {"Silk": 1.07, "Rim": 0.8, "Card": 0.3, "Low edge": 0.95, "Thumb fill": 0.83}
MIDDLE = 3.2  # what it looks at, in mm above the ground
# The halves in the picture, and what fills the width. Both halves alone have the same scale.
PHOTOS = {
    "split-keyboard-air": {"white": ("LR", "LR"), "left": ("L", "R"), "right": ("R", "R")},
    "solid-keyboard-air": {"white": ("SLR", "SLR")},  # its keycaps have the names of Split Keyboard Air's
}[product]


def model(s, halves, widest):
    known = set(bpy.data.materials)
    bpy.ops.import_scene.gltf(filepath=str(root / f"apps/website/public/{product}.glb"), merge_vertices=True)
    every = [o for o in bpy.context.selected_objects if o.type == "MESH"]

    def of(names):
        return [o for o in every if any(f"-{half}" in o.name for half in names)]

    def box(objects):
        corners = [o.matrix_world @ Vector(c) for o in objects for c in o.bound_box]
        return Vector(map(min, zip(*corners))), Vector(map(max, zip(*corners)))

    low, high = box(of(widest))
    scale = FRAME * FILL / (high.x - low.x)
    parts = of(halves)
    low, high = box(parts)
    # The whole keyboard stands where the site has it, a half alone in the middle.
    middle = Vector() if len(halves) > 1 else Vector(((low.x + high.x) / 2, 0, 0))
    for o in every:
        if o not in parts:
            bpy.data.objects.remove(o)
    place = Matrix.Scale(scale, 4) @ Matrix.Translation(-middle)
    for o in parts:
        o.matrix_world = place @ o.matrix_world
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
    return scale


def scene(s, halves, widest):
    """Page Turner's lamps, further away and smaller, so that the small steps of the caps show."""
    scale = model(s, halves, widest)
    photo.lights(s)
    bpy.context.view_layer.update()
    for name, power in LAMPS.items():
        lamp = s.objects[name]
        lamp.location *= 2
        lamp.data.energy *= 4 * power
        lamp.data.size /= 2
        if lamp.data.shape in ("RECTANGLE", "ELLIPSE"):
            lamp.data.size_y /= 2
    return scale


# Small keys need a cleaner picture than two large ones.
for name, (halves, widest) in PHOTOS.items():
    view = HEIGHT, FRAME, (0, 0, MIDDLE)
    photo.shoot(root / f"media/{product}/gallery/{name}.png", partial(scene, halves=halves, widest=widest), *view, reach=42, samples=256, noise=0.01,
                product=product if name == "white" else None)
