"""Render front and rear views."""

import argparse
import math
import sys
import time
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parent
FINISHES = ("beige", "white", "clear")


def aim(obj, pos, target=(0, 0, 0)):
    obj.location = pos
    obj.rotation_euler = (
        (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    )


def camera(sc, az, el, width, target=(0, 0, 0), lens=84):
    a, e = map(math.radians, (az, el))
    v = Vector((math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e)))
    cam = sc.camera
    cam.data.lens = lens
    cam.data.sensor_fit = "HORIZONTAL"
    cam.data.sensor_width = 36
    aim(cam, Vector(target) + v * (width * lens / 36), target)


def assembly(variant):
    return ROOT / ("page-turner.blend" if variant == "beige" else f"{variant}.blend")


def setup(variant, width, height, samples, threshold):
    bpy.ops.wm.open_mainfile(filepath=str(assembly(variant)), load_ui=False)
    sc = bpy.context.scene
    assert sc["finish"] == variant
    prefs = bpy.context.preferences.addons["cycles"].preferences
    try:
        prefs.compute_device_type = "METAL"
        devices = prefs.get_devices_for_type("METAL")
        for dev in devices:
            dev.use = dev.type == "METAL"
        sc.cycles.device = "GPU" if any(d.use for d in devices) else "CPU"
    except TypeError:
        sc.cycles.device = "CPU"
    print("Device", sc.cycles.device, flush=True)
    sc.render.resolution_x, sc.render.resolution_y = width, height
    sc.render.use_stamp = False
    sc.render.use_stamp_filename = False
    sc.render.use_persistent_data = True
    sc.render.image_settings.compression = 25
    sc.render.dither_intensity = 0.65
    sc.cycles.samples = samples
    sc.cycles.adaptive_threshold = threshold
    sc.cycles.use_denoising = True
    sc.cycles.use_animated_seed = False
    sc.view_settings.exposure = -0.16
    return sc


def area(sc, name, pos, energy, size, height, target=(0, 0, 0)):
    o = sc.objects[name]
    o.hide_render = energy == 0
    o.data.energy = energy
    o.data.shape = "RECTANGLE"
    o.data.size, o.data.size_y = size, height
    o.data.color = {"Silk": (1, 0.954, 0.912), "Rim": (0.84, 0.907, 1)}.get(
        name, (1, 1, 1)
    )
    aim(o, pos, target)
    return o


def light_scene(sc, variant, rear=False):
    clear = variant == "clear"
    floor = sc.objects["Backdrop"]
    floor.hide_render = False
    mat = floor.active_material.node_tree.nodes["Principled BSDF"]
    mat.inputs["Roughness"].default_value = 0.8
    mat.inputs["Base Color"].default_value = (0.37, 0.385, 0.40, 1)
    mat.inputs["Emission Color"].default_value = (0.96, 0.97, 1, 1)
    tree = floor.active_material.node_tree
    if not mat.inputs["Emission Strength"].is_linked:
        link = tree.links.new
        factor = tree.nodes.new("ShaderNodeMath")
        factor.operation = "MULTIPLY"
        geom = tree.nodes.new("ShaderNodeNewGeometry")
        scale = tree.nodes.new("ShaderNodeVectorMath")
        scale.operation = "MULTIPLY"
        scale.inputs[1].default_value = (0.022, 0.027, 0)
        link(geom.outputs["Position"], scale.inputs[0])
        length = tree.nodes.new("ShaderNodeVectorMath")
        length.operation = "LENGTH"
        link(scale.outputs[0], length.inputs[0])
        fade = tree.nodes.new("ShaderNodeMapRange")
        fade.interpolation_type = "SMOOTHERSTEP"
        fade.inputs[1].default_value = 0.17
        fade.inputs[2].default_value = 0.94
        fade.inputs[3].default_value = 0.05
        fade.inputs[4].default_value = 1.85
        link(length.outputs[1], fade.inputs[0])
        link(fade.outputs[0], factor.inputs[1])
        link(
            tree.nodes.new("ShaderNodeLightPath").outputs["Is Camera Ray"],
            factor.inputs[0],
        )
        link(factor.outputs[0], mat.inputs["Emission Strength"])
    bg = sc.world.node_tree.nodes["Background"].inputs
    bg[0].default_value = (0.96, 0.975, 1, 1)
    bg[1].default_value = 0.32 if clear else 0.12
    side = -1 if rear else 1
    area(sc, "Silk", (-94, side * 14, 104), 235000, 73, 108)
    area(sc, "Rim", (-46, -side * 88, 48), 164000, 74, 14)
    area(sc, "Card", (74, side * 44, 47), 50000, 48, 74)
    area(sc, "Low edge", (78, -side * 34, 27), 29000 if clear else 15000, 15, 36)
    area(sc, "Thumb fill", (0, side * 68, 7), 11900, 74, 9)


def save(sc, dest):
    start = time.monotonic()
    dest.parent.mkdir(exist_ok=True, parents=True)
    sc.render.filepath = str(dest)
    bpy.ops.render.render(write_still=True)
    print("Shot", dest.name, round(time.monotonic() - start, 2), flush=True)


def photos(args):
    for variant in args.finishes:
        sc = setup(
            variant,
            args.width,
            round(args.width * 2 / 3),
            args.samples or (128 if variant == "clear" else 64),
            args.threshold,
        )
        for rear in (False, True):
            light_scene(sc, variant, rear)
            camera(sc, -150 if rear else -30, 24, 76, (0, 0, -0.45))
            save(sc, args.out / (variant + ("-rear" if rear else "") + ".png"))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("out", type=lambda s: Path(s).resolve())
    p.add_argument("--width", type=int, default=2400)
    p.add_argument("--samples", type=int)
    p.add_argument("--threshold", type=float, default=0.018)
    p.add_argument("--finishes", nargs="+", default=FINISHES, choices=FINISHES)
    photos(p.parse_args(sys.argv[sys.argv.index("--") + 1 :]))
