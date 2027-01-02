"""Render the case pictures for the gallery into media/page-turner-air/out/stills. The camera and the lamps of white.png go
into media/stills.json, from where the 3D model on the website has them.

blender -b --factory-startup --python-exit-code 1 -P media/page-turner-air/film/photo.py
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

import csv
import json
from math import cos, pi, radians, sin
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from kit import metal

MODEL = here.parents[2] / "hardware/page-turner-air/enclosure"
RIGS = here / "rigs"
EXPOSURE = 0.75
WHITE = 5.78 * 2 ** (-0.05 - EXPOSURE)  # the paper stays #fafafa at any exposure
CONTACT = 3.95  # how far the shadow on the paper goes, in mm
# Camera height in degrees, width of the picture and what it looks at, in millimetres.
PHOTOS = {
    "white": (14, 68, (0, 0, 0.35)),
    # For the home page: small, and on the ground line of the Split Keyboard Air beside it.
    "tile": (14, 130.6, (0, 0, -4.8)),
    "assembled": (22, 82, (0, 0, -0.56)),
}


def nylon(s):
    """The finish of the prints: white laser-sintered PA12, matt and a little grainy, in the colour of the models on the website."""
    surf = bpy.data.materials[s["finish material"]].node_tree.nodes["Principled BSDF"].inputs
    surf["Base Color"].default_value = (0.87, 0.868, 0.855, 1)
    rough = surf["Roughness"]
    rough.id_data.links.remove(rough.links[0])
    rough.default_value = 0.72


def model(s):
    with (MODEL / "dimensions.csv").open() as f:
        bottom = min(float(row["Min Z"]) for row in csv.DictReader(f))
    with bpy.data.libraries.load(str(MODEL / "page-turner-air.blend")) as (src, dst):
        dst.objects = sorted(src.objects)
    for o in dst.objects:
        if o.name in ("Left keycap", "Right keycap", "Frame", "Base", "Slider"):
            role = "slider" if o.name == "Slider" else "finish"
            o.data.materials[0] = bpy.data.materials[s[role + " material"]]
        s.collection.objects.link(o)
    s.objects["Backdrop"].location.z = bottom - 0.01


def lights(s):
    with bpy.data.libraries.load(str(RIGS / "clear-soft.blend")) as (src, dst):
        dst.worlds = [src.worlds[0]]
        dst.objects = [o.name for o in s.objects if o.type == "LIGHT"]
    s.world = dst.worlds[0]
    sky = s.world.node_tree.nodes["Background"].inputs
    s.world.node_tree.links.remove(sky["Color"].links[0])
    sky["Color"].default_value, sky["Strength"].default_value = (0.8, 0.8, 0.8, 1), 0.087
    for soft in dst.objects:
        o = s.objects[soft.name.rsplit(".", 1)[0]]
        o.data = soft.data
        o.matrix_world = Matrix.Rotation(pi, 4, "Z") @ Matrix.LocRotScale(
            soft.location, soft.rotation_euler, soft.scale
        )
        o.data.use_temperature = False  # neutral white, so that the colour is that of the nylon
        bpy.data.objects.remove(soft, do_unlink=True)
    strip = s.objects["Low edge"]
    strip.location.x += 73 if strip.location.y > 0 else -73
    strip.location.z = 47
    strip.rotation_euler = (-strip.location).to_track_quat("-Z", "Y").to_euler()


def wires(file):
    """Cables from apps/website/cable.ts."""
    known = set(bpy.data.objects)
    bpy.ops.wm.obj_import(filepath=str(file), global_scale=1000)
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


def finish(s, objects, known):
    """A model of the website with the finish of the prints, for a still picture. The known materials are not its own."""
    white = bpy.data.materials[s["finish material"]]
    for mesh in {o.data for o in objects}:
        # Flat faces stay flat, only the rounded edges turn the light.
        mesh.normals_split_custom_set([(0, 0, 0)] * len(mesh.loops))
        mesh.shade_smooth()
        mesh.set_sharp_from_angle(angle=radians(38))
        for i, material in enumerate(mesh.materials):
            if material not in known and material.name.startswith("White nylon"):
                mesh.materials[i] = white
    for o in objects:
        flat = o.modifiers.new("Flat faces", "WEIGHTED_NORMAL")
        flat.keep_sharp, flat.weight = True, 100


def ground(s, reach):
    """White paper that shows nothing but the contact shadow, up to a distance from the middle."""
    m = s.objects["Backdrop"].active_material
    m.cycles.emission_sampling = "NONE"
    tree = m.node_tree
    surf, output = tree.nodes["Principled BSDF"], tree.nodes["Material Output"]
    surf.inputs["Base Color"].default_value = (0.54, 0.54, 0.54, 1)

    def add(kind, *inputs, **options):
        n = tree.nodes.new("ShaderNode" + kind)
        for key, value in options.items():
            setattr(n, key, value)
        for socket, value in zip(n.inputs, inputs):
            if isinstance(value, bpy.types.NodeSocket):
                tree.links.new(value, socket)
            elif value is not None:
                socket.default_value = value
        return n

    where = add("NewGeometry").outputs["Position"]
    far = CONTACT
    if "gap" in s:
        # Less and less towards the middle between two halves. share() in light.ts does the same for the 3D model.
        clear, *middles = s["gap"]
        x = add("SeparateXYZ", where).outputs["X"]
        far = add("Math", x, middles[0], operation="SUBTRACT").outputs[0]
        for middle in middles[1:]:
            other = add("Math", x, middle, operation="SUBTRACT").outputs[0]
            far = add("Math", add("Math", far, operation="ABSOLUTE").outputs[0],
                      add("Math", other, operation="ABSOLUTE").outputs[0], operation="MINIMUM").outputs[0]
        far = add("Math", far, clear, operation="DIVIDE").outputs[0]
        far = add("Math", far, far, operation="MULTIPLY").outputs[0]
        far = add("Math", far, 1, operation="MINIMUM").outputs[0]
        far = add("Math", far, CONTACT, operation="MULTIPLY").outputs[0]
    ao = add("AmbientOcclusion", None, far, samples=8).outputs["AO"]
    ao = add("Math", ao, 2.45, operation="POWER").outputs[0]
    ao = add("Math", ao, 0.966, 0.034, operation="MULTIPLY_ADD").outputs[0]
    away = add("VectorMath", where, operation="LENGTH").outputs["Value"]
    away = add("Math", away, reach, operation="GREATER_THAN").outputs[0]
    clear = add("Math", ao, away, operation="MAXIMUM").outputs[0]
    clear = add("BsdfTransparent", clear).outputs[0]
    camera = add("LightPath").outputs["Is Camera Ray"]
    mix = add("MixShader", camera, surf.outputs[0], clear)
    tree.links.new(mix.outputs[0], output.inputs["Surface"])

    s.render.film_transparent = s.render.use_compositing = True
    group = bpy.data.node_groups.new("Paper", "CompositorNodeTree")
    s.compositing_node_group = group
    group.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    render = group.nodes.new("CompositorNodeRLayers")
    paper = group.nodes.new("CompositorNodeAlphaOver")
    out = group.nodes.new("NodeGroupOutput")
    paper.inputs["Background"].default_value = (WHITE, WHITE, WHITE, 1)
    group.links.new(render.outputs["Image"], paper.inputs["Foreground"])
    group.links.new(paper.outputs["Image"], out.inputs["Image"])


def camera(s, height, width, target):
    e, distance = radians(height), width * 94 / 36
    shot, away = s.camera, Vector((0, -cos(e), sin(e))) * distance
    shot.location = Vector(target) + away
    shot.rotation_euler = (-away).to_track_quat("-Z", "Y").to_euler()
    lens = shot.data
    lens.lens, lens.sensor_fit, lens.sensor_width = 94, "HORIZONTAL", 36
    lens.dof.use_dof, lens.clip_start, lens.clip_end = False, 0.04, 4500


def record(s, product, scale, height, width, target):
    """Camera and lamps in mm of the real product. The brightness is that on the film."""
    file = here.parents[1] / "stills.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    exposed = 2**EXPOSURE
    lamps = []
    for o in sorted((o for o in s.objects if o.type == "LIGHT"), key=lambda o: o.name):
        lamp, round_ = o.data, o.data.shape == "ELLIPSE"
        sizes = lamp.size, lamp.size_y
        area = sizes[0] * sizes[1] * (pi / 4 if round_ else 1)
        across, up = (o.matrix_world.to_3x3().col[i].normalized() * sizes[i] / 2 / scale for i in (0, 1))
        middle = o.matrix_world.translation / scale
        lamps.append({
            "name": o.name, "round": round_, "light": round(exposed * lamp.energy / (pi * area), 3),
            **{key: [round(n, 2) for n in v] for key, v in (("middle", middle), ("across", across), ("up", up))},
        })
    sky = s.world.node_tree.nodes["Background"].inputs
    known[product] = {
        "width": round(width / scale, 1), "middle": round(target[2] / scale, 2), "elevation": height, **({"angle": s["angle"]} if "angle" in s else {}),
        "contact": round(CONTACT / scale, 2), "desk": round(s.objects["Backdrop"].location.z / scale, 2),
        "sky": round(exposed * sky["Color"].default_value[0] * sky["Strength"].default_value, 3), "lamps": lamps,
    }
    if "split" in s:
        known[product]["split"] = s["split"].to_dict()
    file.write_text(json.dumps(known, sort_keys=True) + "\n")


def page_turner_air(s):
    model(s)
    lights(s)
    return 1


def shoot(path, scene, height, width, target, reach=36, samples=56, noise=0.023, least=12, product=None, across=1920):
    """The scene says how large it is beside the real product, whose name keeps the camera and the lamps. Pixels across."""
    bpy.ops.wm.open_mainfile(filepath=str(RIGS / "white-pick.blend"), load_ui=False)
    s = bpy.context.scene
    nylon(s)
    scale = scene(s)
    ground(s, reach)
    camera(s, height, width, target)
    bpy.context.view_layer.update()
    if product:
        record(s, product, scale, height, width, target)
    r, c = s.render, s.cycles
    r.resolution_x, r.resolution_y, r.resolution_percentage = across, across * 2 // 3, 100
    r.image_settings.file_format = "PNG"
    r.image_settings.color_mode, r.image_settings.color_depth = "RGB", "8"
    r.dither_intensity = 0
    r.use_stamp_filename = False  # keep local paths out of the PNG
    c.device = metal()
    c.samples, c.seed, c.use_animated_seed = samples, 422, False
    c.use_adaptive_sampling, c.adaptive_threshold = True, noise
    c.adaptive_min_samples, c.use_denoising = least, True
    s.view_settings.exposure = EXPOSURE
    r.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    print("Photo", r.filepath, flush=True)


if __name__ == "__main__":
    for name, view in PHOTOS.items():
        shoot(here.parent / f"out/stills/{name}.png", page_turner_air, *view, product="page-turner-air" if name == "white" else None,
              across=2880 if name == "tile" else 1920)
