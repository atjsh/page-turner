import argparse
import json
import math
import sys
import time
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
out = here.parents[1] / "out/lighting"
source = out.parent / "review/scenes"
work = out / "work"
for folder in (work, out / "cards", out / "scenes", out / "checks"):
    folder.mkdir(parents=True, exist_ok=True)

targets = {
    "beige": (0, 0, -0.12),
    "white": (0, 0, -0.12),
    "clear": (0, 0, -0.12),
    "controls": (5.3, 16.9, -4.32),
    "macro": (-12.9, 1.8, -3.96),
    "board": (0, 0, -2),
    "fastener": (13.64, -9.8, -9.07),
    "battery": (0, -0.2, -4.4),
}
focus = {
    "beige": (0, 3, 10.7),
    "white": (0, 3, 10.7),
    "clear": (0, 3, 10.7),
    "controls": (11.25, 19.85, -5.28),
    "macro": (-14.15, 3.9, -3.8),
}
rig = {"Silk": 5000, "Card": 6500, "Rim": 6950, "Low edge": 6100, "Thumb fill": 5100}
luma = np.array([0.2126, 0.7152, 0.0722])
parser = argparse.ArgumentParser()
parser.add_argument("cases", nargs="+")
parser.add_argument("--width", type=int, default=960)
parser.add_argument("--samples", type=int, default=28)
parser.add_argument("--stage", default="tests", choices=["tests", "final"])
parser.add_argument("--save", action="store_true")
parser.add_argument("--force", action="store_true")
args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :])
gpu = False
if sys.platform == "darwin":
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    for dev in prefs.get_devices_for_type("METAL"):
        dev.use = dev.type == "METAL"
        gpu |= dev.use


def load_scene(name):
    model = "board" if name == "macro" else name
    bpy.ops.wm.open_mainfile(filepath=str(source / (model + ".blend")), load_ui=False)
    bpy.context.preferences.filepaths.save_version = 0
    s = bpy.context.scene
    s.cycles.device = "GPU" if gpu else "CPU"
    s.cycles.seed = 422
    s.cycles.use_animated_seed = False
    s.cycles.use_adaptive_sampling = False
    s.cycles.use_denoising = True
    s.cycles.samples = args.samples
    s.render.use_persistent_data = False
    s.render.dither_intensity = 0
    s.render.resolution_y = round(
        args.width * s.render.resolution_y / s.render.resolution_x
    )
    s.render.resolution_x = args.width
    if name == "macro":
        v = Vector((-0.44, -0.72, -1.35)).normalized()
        s.camera.location = Vector(targets[name]) + v * 15 * 105 / 36
        s.render.resolution_y = round(args.width * 2 / 3)
    bpy.context.view_layer.update()
    return s


def world(s, angle, strength):
    path = next(
        i.path for i in bpy.context.preferences.studio_lights if i.name == "studio.exr"
    )
    tree = s.world.node_tree

    def node(key, x, y):
        n = tree.nodes.new("ShaderNode" + key)
        n.location = (x, y)
        return n

    coord = node("TexCoord", -1240, 145)
    rotate = node("Mapping", -1010, 130)
    rotate.inputs["Rotation"].default_value = (0, 0, math.radians(angle))
    env = node("TexEnvironment", -778, 175)
    env.image = bpy.data.images.load(path)
    env.image.pack()
    add = node("MixRGB", -401, 169)
    add.blend_type = "ADD"
    bg = tree.nodes["Background"]
    add.inputs[0].default_value = strength / 0.102
    add.inputs[1].default_value = bg.inputs[0].default_value
    tree.links.new(coord.outputs["Generated"], rotate.inputs[0])
    tree.links.new(rotate.outputs[0], env.inputs[0])
    tree.links.new(env.outputs[0], add.inputs[2])
    tree.links.new(add.outputs[0], bg.inputs[0])
    s.world.cycles.sampling_method = "MANUAL"
    s.world.cycles.sample_map_resolution = 1024


def illumination(s, kind, turn, name):
    if kind in ("window", "backlit", "soft"):
        temps = {
            "Silk": 6000,
            "Card": 6850,
            "Rim": 7500,
            "Low edge": 7200,
            "Thumb fill": 5850,
        }
        if name not in ("board", "macro", "fastener", "battery"):
            layout = {
                "Silk": ((-88, 0, 76), 174000, 57, 98),
                "Card": ((76, 60, 34), 14100, 54, 62),
                "Rim": ((84, -40, 59), 75000, 58, 15),
                "Low edge": ((-38, -68, 45), 31000, 87, 8),
                "Thumb fill": ((-30, 106, 21), 13700, 53, 21),
            }
            if kind == "soft":
                layout["Low edge"] = ((-13, -91, 23), 51000, 77, 22)
                layout["Silk"] = ((-73, 15, 89), 148000, 76, 109)
                layout["Rim"] = ((93, -56, 71), 56000, 68, 27)
                layout["Card"] = ((75, 60, 32), 37700, 71, 50)
                floor = s.objects["Backdrop"].active_material.node_tree.nodes[
                    "Principled BSDF"
                ]
                floor.inputs["Base Color"].default_value = (0.048, 0.060, 0.081, 1)
            if kind == "backlit":
                layout["Low edge"] = ((13, -70, 32), 110000, 66, 12)
                layout["Silk"] = ((-92, 3, 73), 113000, 57, 104)
                floor = s.objects["Backdrop"].active_material.node_tree.nodes[
                    "Principled BSDF"
                ]
                floor.inputs["Base Color"].default_value = (0.045, 0.054, 0.064, 1)
            for key, (pos, power, w, h) in layout.items():
                ob = s.objects[key]
                ob.location = pos
                ob.rotation_euler = (-ob.location).to_track_quat("-Z", "Y").to_euler()
                ob.data.energy = power
                ob.data.size = w
                ob.data.size_y = h
                ob.data.color = (1, 1, 1)
        bpy.context.view_layer.update()
    else:
        temps = rig
    for key, temp in temps.items():
        ob = s.objects[key]
        if turn:
            ob.matrix_world = (
                Matrix.Rotation(math.radians(56), 4, "Z") @ ob.matrix_world
            )
        if kind != "base":
            ob.data.energy *= float(luma @ np.array(ob.data.color[:]))
            ob.data.use_temperature = True
            ob.data.temperature = temp
            ob.data.color = (1, 1, 1)
    if kind in ("window", "backlit", "soft"):
        world(s, 212 + (56 if turn else 0), 0.087)
    if kind.startswith("studio"):
        angle = int(kind[6:] or "118")
        world(s, angle + (56 if turn else 0), 0.087)


def scale(s, factor):
    for ob in s.objects:
        if ob.type == "LIGHT":
            ob.data.energy *= factor
    s.world.node_tree.nodes["Background"].inputs[1].default_value *= factor


def swatch(s, tag, target):
    cam = s.camera
    old = [
        x
        for x in s.objects
        if x.type == "MESH" and not x.hide_render and x.name != "Backdrop"
    ]
    for ob in old:
        ob.hide_render = True
    face = cam.matrix_world.to_quaternion()
    size = (cam.location - Vector(target)).length * 36 / cam.data.lens * 0.215
    bpy.ops.mesh.primitive_plane_add(size=size, location=target)
    card = bpy.context.object
    card.rotation_euler = face.to_euler()
    material = bpy.data.materials.new("18% grey")
    tree = material.node_tree
    diffuse = tree.nodes.new("ShaderNodeBsdfDiffuse")
    diffuse.inputs[0].default_value = (0.18, 0.18, 0.18, 1)
    tree.links.new(diffuse.outputs[0], tree.nodes["Material Output"].inputs[0])
    card.data.materials.append(material)
    render = s.render
    settings = render.image_settings
    previous = (
        render.resolution_x,
        render.resolution_y,
        s.cycles.samples,
        s.cycles.use_denoising,
        settings.file_format,
        settings.color_depth,
    )
    render.resolution_x = 80
    render.resolution_y = 64
    s.cycles.samples = 96
    s.cycles.use_denoising = False
    settings.file_format = "OPEN_EXR"
    settings.color_depth = "32"
    for attempt in range(2 if tag["match"] else 1):
        render.filepath = str(
            out / "cards" / (tag["id"] + ("-check" if attempt else "") + ".exr")
        )
        bpy.ops.render.render(write_still=True)
        im = bpy.data.images.load(render.filepath)
        rgb = (
            np.array(im.pixels[:])
            .reshape(64, 80, -1)[26:38, 34:46, :3]
            .mean(axis=(0, 1))
        )
        bpy.data.images.remove(im)
        assert np.all(np.isfinite(rgb)) and rgb.min() > 0.001, rgb
        tag["rgb"] = rgb.tolist()
        tag["Y"] = float(luma @ rgb)
        if not attempt:
            tag["factor"] = tag["match"] / tag["Y"] if tag["match"] else 1
            scale(s, tag["factor"])
    if tag["match"]:
        assert abs(tag["Y"] / tag["match"] - 1) < 0.02, tag
    (
        render.resolution_x,
        render.resolution_y,
        s.cycles.samples,
        s.cycles.use_denoising,
        settings.file_format,
        settings.color_depth,
    ) = previous
    bpy.data.objects.remove(card, do_unlink=True)
    bpy.data.materials.remove(material)
    for ob in old:
        ob.hide_render = False


def balance(s, subject, lighting, turn):
    def cache(light):
        return (
            out
            / "cards"
            / (subject + "-" + light + ("-turn" if turn else "") + ".json")
        )

    path = cache(lighting)
    if path.exists() and not args.force:
        result = json.loads(path.read_text())
        scale(s, result["factor"])
    else:
        result = {
            "id": path.stem,
            "match": 0
            if lighting == "base"
            else json.loads(cache("base").read_text())["Y"],
        }
        swatch(s, result, targets[subject])
        path.write_text(json.dumps(result, indent=2))
    return result


def render(subject, variant):
    if args.stage == "final" and variant != "pick":
        raise ValueError("Final scenes require the pick variant")
    if args.save and args.stage == "tests" and variant == "pick":
        raise ValueError("Save selected scenes with --stage final")
    dest = out / args.stage / subject
    dest.mkdir(exist_ok=True, parents=True)
    file = dest / (variant + ".png")
    record = file.with_suffix(".json")
    cached = not args.force and file.exists() and record.exists()
    start = time.monotonic()
    s = load_scene(subject)
    turn = variant.endswith("-turn")
    mode = variant.removesuffix("-turn")
    options = mode.split("+")
    if mode == "pick":
        options = json.loads((here / "choices.json").read_text())[subject]
    light = next(
        (
            k
            for k in options
            if k.startswith("studio") or k in ("kelvin", "window", "backlit", "soft")
        ),
        "base",
    )
    illumination(s, light, turn, subject)
    card = balance(s, subject, light, turn)
    cam = s.camera
    if "focus" in options:
        axis = cam.matrix_world.to_quaternion() @ Vector((0, 0, -1))
        cam.data.dof.focus_distance = (Vector(focus[subject]) - cam.location).dot(axis)
        cam.data.dof.aperture_fstop = {"macro": 0.064, "controls": 0.032}.get(
            subject, 0.018
        )
        cam.data.dof.aperture_blades = 9
        cam.data.dof.use_dof = True
    if (
        "finish" in options
        or "handle" in options
        or "air" in options
        or "mist" in options
    ):
        import surfaces

        surfaces.setup(s, subject, options)
    bpy.context.view_layer.update()
    info = {
        "subject": subject,
        "variant": variant,
        "options": options,
        "card": card,
        "turned": turn,
        "camera": [[float(x) for x in row] for row in cam.matrix_world],
        "lens": cam.data.lens,
        "size": [s.render.resolution_x, s.render.resolution_y],
        "samples": s.cycles.samples,
        "seed": s.cycles.seed,
        "denoise": s.cycles.use_denoising,
        "exposure": s.view_settings.exposure,
        "view": s.view_settings.view_transform,
        "look": s.view_settings.look,
        "dof": cam.data.dof.use_dof,
        "focus_distance": cam.data.dof.focus_distance if cam.data.dof.use_dof else None,
    }
    if cached:
        if info != json.loads(record.read_text()):
            raise RuntimeError(f"Different settings in {record}. Rebuild with --force.")
        if not args.save:
            return
    if args.save:
        s.render.filepath = "//../" + file.relative_to(out).as_posix()
        bpy.ops.wm.save_as_mainfile(
            filepath=str(out / "scenes" / (subject + "-" + variant + ".blend")),
            compress=True,
            relative_remap=False,
        )
    if cached:
        return
    s.render.filepath = str(file)
    bpy.ops.render.render(write_still=True)
    record.write_text(json.dumps(info, indent=2))
    print("Done", file.relative_to(out), round(time.monotonic() - start, 2), flush=True)


for case in args.cases:
    names, kinds = case.split(":")
    for key in names.split(","):
        for kind in kinds.split(","):
            render(key, kind)
