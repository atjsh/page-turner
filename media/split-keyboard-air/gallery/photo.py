"""Render the pictures of a Split Keyboard, all of it as white.png and each half, or white.png of a Solid Keyboard, in the
light and with the lens of Page Turner's.

blender -b --factory-startup --python-exit-code 1 -P media/split-keyboard-air/gallery/photo.py -- split-keyboard-air
Add --pair before the Split Keyboard name for the home page, with the other keyboards of its line to the right.
A wired keyboard in the picture also needs --cables and the folder with the files from apps/website/cable.ts.
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

from functools import partial
from math import radians
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

product = sys.argv[-1]
pair = "--pair" in sys.argv
cables = Path(sys.argv[sys.argv.index("--cables") + 1]) if "--cables" in sys.argv else None
root = Path(__file__).resolve().parents[3]
PUBLIC = root / "apps/website/public"
sys.path.insert(0, str(root / "media/page-turner/film"))
import photo

FRAME = 68  # width of Page Turner's picture in mm; the keyboard shrinks into it, so the light keeps its proportions
FILL = 0.84  # how much of the width it takes
HEIGHT = 24  # camera height in degrees, above Page Turner's 14, as this one is so flat
LAMPS = {"Silk": 1.07, "Rim": 0.8, "Card": 0.3, "Low edge": 0.95, "Thumb fill": 0.83}
MIDDLE = 3.2  # what it looks at, in mm above the ground
TURN = 7  # degrees per half, about the inner rear corners
REAR_GAP = 18  # mm between the cases at the rear
CLEAR = 30  # mm from the middle between the halves, where the shadow begins to get narrower
PAIR_WIDTH = {2: 740, 3: 1330, 4: 1494}  # width in real mm by the number of keyboards, the same margin for all lines
GAP = 54  # mm between keyboards, wider than the opening at the front of the Split
PAIR_HEIGHT = 42
# The halves in the picture, and what fills the width. Both halves alone have the same scale.
PHOTOS = {
    "split": {"white": ("LR", "LR"), "left": ("L", "R"), "right": ("R", "R")},
    "solid": {"white": ("SLR", "SLR")},  # its keycaps have the names of a Split Keyboard's
}[product.split("-")[0]]
if pair:
    if not product.startswith("split-keyboard-"):
        raise ValueError("Use --pair with a Split Keyboard")
    photo.CONTACT /= 2  # Keep the shadow close to each case when two keyboards share the frame.
    PHOTOS = {"pair": ("LR", "LR")}


def wire(slug):
    """The cables of a wired keyboard, which already lie where its still has them."""
    if not slug.endswith("-se"):
        return []
    if not cables:
        raise ValueError("Use --cables, or nothing is connected")
    known = set(bpy.data.objects)
    bpy.ops.wm.obj_import(filepath=str(cables / f"{slug}.obj"), global_scale=1000)
    found = [o for o in bpy.data.objects if o not in known]
    # The colours are those of cables.ts.
    for name, colour, metallic, rough in (("metal", 0xB9BCC2, 1, 0.35), ("rubber", 0x33363B, 0, 0.62), ("fading", 0x33363B, 0, 0.62)):
        m = bpy.data.materials.new(f"Cable {name}")
        m.use_nodes = True
        surf = m.node_tree.nodes["Principled BSDF"].inputs
        rgb = [((colour >> shift & 255) / 255 + 0.055) / 1.055 for shift in (16, 8, 0)]
        surf["Base Color"].default_value = (*(c**2.4 for c in rgb), 1)
        surf["Metallic"].default_value, surf["Roughness"].default_value = metallic, rough
        if name == "fading":  # cable.ts says how much of it shows, of its outside only
            nodes, link = m.node_tree.nodes, m.node_tree.links.new
            across, side = nodes.new("ShaderNodeSeparateXYZ"), nodes.new("ShaderNodeMath")
            side.operation = "GREATER_THAN"
            less = nodes.new("ShaderNodeMath")
            less.operation = "MULTIPLY"
            link(nodes.new("ShaderNodeUVMap").outputs[0], across.inputs[0])
            side.inputs[0].default_value = 0.5
            link(nodes.new("ShaderNodeNewGeometry").outputs["Backfacing"], side.inputs[1])
            link(across.outputs["X"], less.inputs[0])
            link(side.outputs[0], less.inputs[1])
            link(less.outputs[0], surf["Alpha"])
        for o in found:
            if o.name.startswith(name):
                o.data.materials.clear()
                o.data.materials.append(m)
    for o in found:
        # A cable that fades has the shadow of a thinner one inside it.
        o.visible_camera = not o.name.startswith("shadow")
        o.visible_shadow = not o.name.startswith("fading")
    bpy.context.view_layer.update()
    return found


def model(s, halves, widest):
    known = set(bpy.data.materials)

    def load(slug):
        bpy.ops.import_scene.gltf(filepath=str(PUBLIC / f"{slug}.glb"), merge_vertices=True)
        return [o for o in bpy.context.selected_objects if o.type == "MESH"]

    def of(names):
        return [o for o in every if any(f"-{half}" in o.name for half in names)]

    def box(objects):
        corners = [o.matrix_world @ Vector(c) for o in objects for c in o.bound_box]
        return Vector(map(min, zip(*corners))), Vector(map(max, zip(*corners)))

    def split(every):
        # Only the assembled keyboard turns. Record the placement for the closed 3D view and AR.
        left, right = ([o for o in every if f"-{side}" in o.name] for side in "LR")
        a, b = box(left)[1], box(right)[0]
        b.y = box(right)[1].y
        a.z = b.z = 0
        apart = (REAR_GAP - (b.x - a.x)) / 2
        for objects, pivot, side in ((left, a, -1), (right, b, 1)):
            move = Matrix.Translation(pivot + Vector((side * apart, 0, 0)))
            move @= Matrix.Rotation(radians(side * TURN), 4, "Z") @ Matrix.Translation(-pivot)
            for o in objects:
                o.matrix_world = move @ o.matrix_world
        bpy.context.view_layer.update()
        first, last = box(every)
        shift = -(first.y + last.y) / 2
        for o in every:
            o.location.y += shift
        bpy.context.view_layer.update()
        s["split"] = {"angle": TURN, "left": list(a.xy), "right": list(b.xy), "apart": apart, "shift": shift, "clear": CLEAR}
        return (a.x + b.x) / 2

    every = load(product)
    if halves == "LR":
        between = split(every)

    low, high = box(of(widest))
    scale = FRAME * FILL / (high.x - low.x)
    parts = of(halves)
    low, high = box(parts)
    # The whole keyboard stands where the site has it, a half alone in the middle.
    middle = Vector() if len(halves) > 1 else Vector(((low.x + high.x) / 2, 0, 0))
    for o in every:
        if o not in parts:
            bpy.data.objects.remove(o)
    wires = wire(product) if len(halves) > 1 else []
    if pair:
        line = product.removesuffix("-se")
        groups, gaps, beside = [parts], [between], [wires]
        solid = line.replace("split-", "solid-")
        for slug in (line, f"{solid}-se", solid):
            if slug == product or not (PUBLIC / f"{slug}.glb").exists():
                continue
            groups.append(load(slug))
            beside.append(wire(slug))
            if slug == line:
                gaps.append(split(groups[-1]))
        bounds = [box(group) for group in groups]
        x = -(sum(b.x - a.x for a, b in bounds) + GAP * (len(groups) - 1)) / 2
        scale = FRAME / PAIR_WIDTH[len(groups)]
        parts = []
        for i, (group, (a, b)) in enumerate(zip(groups, bounds)):
            for o in group + beside[i]:
                o.location.x += x - a.x
                o.location.y += low.y - a.y
            if i < len(gaps):
                gaps[i] += x - a.x
            x += b.x - a.x + GAP
            parts.extend(group)
        wires = sum(beside, [])
        bpy.context.view_layer.update()
    parts += wires
    if halves == "LR":
        s["gap"] = [CLEAR * scale, *(x * scale for x in (gaps if pair else [between]))]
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


# Small keys need a cleaner picture than two large ones, and a cable that fades all samples everywhere.
for name, (halves, widest) in PHOTOS.items():
    view = (PAIR_HEIGHT, FRAME, (0, 0, 1.5)) if pair else (HEIGHT, FRAME, (0, 0, MIDDLE))
    photo.shoot(root / f"media/{product}/gallery/{name}.png", partial(scene, halves=halves, widest=widest), *view, reach=42, samples=256, noise=0.01, least=256,
                product=product if name == "white" else None,
                across=5120 if pair else 1920)  # the home page is up to 2560 px wide, twice as many on a fine screen
