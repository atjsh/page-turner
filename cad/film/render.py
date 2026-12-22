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
sys.path[:0] = [str(here), str(here.parent / "review")]
from assembly import INVENTORY, bind
from parts import spring
from timing import FPS, TRAVEL, photos, press, sources, views

root = here.parent / "out"
out = root / "cr2032-launch"
work = out / "work"
lights = here / "rigs"
parser = argparse.ArgumentParser()
parser.add_argument("cases", nargs="+")
parser.add_argument(
    "--stage", choices=["look", "proof", "full", "still"], default="look"
)
parser.add_argument("--cpu", action="store_true")
parser.add_argument("--samples", type=int)
parser.add_argument("--width", type=int)
parser.add_argument("--force", action="store_true")
parser.add_argument("--save", action="store_true")
parser.add_argument("--save-only", action="store_true")
args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :])
prefs = bpy.context.preferences.addons["cycles"].preferences
gpu = False
if sys.platform == "darwin" and not args.cpu:
    prefs.compute_device_type = "METAL"
    for dev in prefs.get_devices_for_type("METAL"):
        dev.use = dev.type == "METAL"
        gpu |= dev.use


def mix_camera(tree, main, output, brightness, occlusion=False):
    def new(kind, x, y):
        n = tree.nodes.new("ShaderNode" + kind)
        n.location = (x, y)
        return n

    output.location.x = 1030
    add = tree.links.new
    path = new("LightPath", -140, -480)
    if occlusion:
        ao = new("AmbientOcclusion", -640, -840)
        ao.samples = 8
        ao.inputs["Distance"].default_value = 3.95
        power = new("Math", -380, -850)
        power.operation = "POWER"
        power.inputs[1].default_value = 2.45
        add(ao.outputs["AO"], power.inputs[0])
        lift = new("Math", -110, -850)
        lift.operation = "MULTIPLY_ADD"
        lift.inputs[1].default_value = 0.966
        lift.inputs[2].default_value = 0.034
        add(power.outputs[0], lift.inputs[0])
        emission = new("BsdfTransparent", 420, -710)
        position = new("NewGeometry", -630, -1140)
        radius = new("VectorMath", -380, -1150)
        radius.operation = "LENGTH"
        add(position.outputs["Position"], radius.inputs[0])
        outside = new("Math", -135, -1100)
        outside.operation = "GREATER_THAN"
        outside.inputs[1].default_value = 36
        add(radius.outputs["Value"], outside.inputs[0])
        limit = new("Math", 100, -840)
        limit.operation = "MAXIMUM"
        add(lift.outputs[0], limit.inputs[0])
        add(outside.outputs[0], limit.inputs[1])
        add(limit.outputs[0], emission.inputs[0])
    else:
        emission = new("Emission", 440, -285)
        emission.inputs[1].default_value = brightness
    mix = new("MixShader", 755, -12)
    add(path.outputs["Is Camera Ray"], mix.inputs[0])
    add(main, mix.inputs[1])
    add(emission.outputs[0], mix.inputs[2])
    add(mix.outputs[0], output.inputs["Surface"])


def field(s):
    s.render.film_transparent = True
    s.render.use_compositing = True
    group = bpy.data.node_groups.new("Paper", "CompositorNodeTree")
    s.compositing_node_group = group
    group.interface.new_socket(
        name="Image", in_out="OUTPUT", socket_type="NodeSocketColor"
    )
    render = group.nodes.new("CompositorNodeRLayers")
    paper = group.nodes.new("CompositorNodeAlphaOver")
    output = group.nodes.new("NodeGroupOutput")
    paper.location = (360, 0)
    output.location = (640, 0)
    paper.inputs["Background"].default_value = (5.78, 5.78, 5.78, 1)
    group.links.new(render.outputs["Image"], paper.inputs["Foreground"])
    group.links.new(paper.outputs["Image"], output.inputs["Image"])


def backdrop(s, dark):
    brightness = 0.0 if dark else 5.78
    ground = s.objects["Backdrop"]
    mat = ground.active_material
    mat.cycles.emission_sampling = "NONE"
    tree = mat.node_tree
    surf = tree.nodes["Principled BSDF"]
    surf.inputs["Base Color"].default_value = (
        (0.003, 0.003, 0.003, 1) if dark else (0.54, 0.54, 0.54, 1)
    )
    mix_camera(
        tree, surf.outputs[0], tree.nodes["Material Output"], brightness, not dark
    )
    tree = s.world.node_tree
    output = next(
        n for n in tree.nodes if n.type == "OUTPUT_WORLD" and n.is_active_output
    )
    if dark:
        mix_camera(
            tree, output.inputs["Surface"].links[0].from_socket, output, brightness
        )
    else:
        field(s)


def shape_light(s, dark, opening):
    strip = s.objects["Low edge"]
    if not dark:
        strip.location.x += 73 if strip.location.y > 0 else -73
        strip.location.z = 47
        strip.rotation_euler = (-strip.location).to_track_quat("-Z", "Y").to_euler()
        return
    strip.location = (0, 91, 24)
    strip.rotation_euler = (-strip.location).to_track_quat("-Z", "Y").to_euler()
    strip.data.size_y = 7.5
    strip.data.energy *= 0.022
    if not opening:
        return
    black = bpy.data.materials.new("Black flags")
    if not black.use_nodes:
        black.use_nodes = True
    black.node_tree.nodes.clear()
    tree = black.node_tree
    out = tree.nodes.new("ShaderNodeOutputMaterial")
    emission = tree.nodes.new("ShaderNodeEmission")
    emission.inputs[1].default_value = 0
    tree.links.new(emission.outputs[0], out.inputs["Surface"])
    for j, sign in enumerate((-1, 1)):
        bpy.ops.mesh.primitive_plane_add(
            size=2, location=(sign * 23, 83, 23), rotation=(math.pi / 2, 0, 0)
        )
        card = bpy.context.object
        card.name = "Flag " + ("L", "R")[j]
        card.scale = (23, 12, 1)
        card.visible_camera = False
        card.data.materials.append(black)
        card.keyframe_insert("location", frame=5 + j * 11)
        card.location.x += sign * 23
        card.keyframe_insert("location", frame=11 + j * 11)


def pose(s, v, f):
    loc, target = v.camera(f)
    cam = s.camera
    cam.location = loc
    cam.rotation_euler = (
        (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        if v.elevation != 90
        else (0, 0, 0)
    )
    cam.data.lens = 94
    cam.data.sensor_fit = "HORIZONTAL"
    cam.data.sensor_width = 36
    cam.data.dof.use_dof = False
    cam.data.clip_start = 0.04
    cam.data.clip_end = 4500
    bpy.context.view_layer.update()


def keyframes(s, v):
    s.frame_start = v.start
    s.frame_end = v.end
    if v.dx:
        for f in range(v.start + 3, v.start + 16):
            pose(s, v, f)
            s.camera.keyframe_insert("location", frame=f)
    for i, key in enumerate(("Left plateau", "Right plateau")):
        frames = [
            (f, press(f)[i])
            for f in range(v.start, v.end + 1)
            if any(press(g)[i] > 0 for g in (f - 1, f, f + 1))
        ]
        if not frames:
            continue
        coil = s.objects[f"Return spring {i}"]
        basis = coil.shape_key_add(name="Rest")
        spring(coil, TRAVEL)
        pressed = coil.shape_key_add(name="Full stroke", from_mix=False)
        for a, b, c in zip(pressed.data, basis.data, coil.data.vertices):
            a.co = c.co.copy()
            c.co = b.co.copy()
        coil.data.update()
        for f, d in frames:
            for name in (key, f"Whale stem {i}"):
                o = s.objects[name]
                o.location.z = -d
                o.keyframe_insert("location", frame=f)
            pressed.value = d / TRAVEL
            pressed.keyframe_insert("value", frame=f)
    s.frame_set(v.start)


def load(v, still):
    bpy.ops.wm.open_mainfile(
        filepath=str(lights / (v.finish + "-pick.blend")), load_ui=False
    )
    s = bpy.context.scene
    bind(s, v.finish)
    with bpy.data.libraries.load(str(lights / "clear-soft.blend")) as (src, dst):
        dst.worlds = [src.worlds[0]]
        dst.objects = [o.name for o in s.objects if o.type == "LIGHT"]
    s.world = dst.worlds[0]
    s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.087
    rotation = 0 if still and v.angle == 0 else math.radians(180)
    for ref in dst.objects:
        key = ref.name.rsplit(".", 1)[0]
        light = s.objects[key]
        light.data = ref.data
        light.matrix_world = Matrix.Rotation(rotation, 4, "Z") @ Matrix.LocRotScale(
            ref.location, ref.rotation_euler, ref.scale
        )
        bpy.data.objects.remove(ref, do_unlink=True)
    dark = not still and v.end < 85
    backdrop(s, dark)
    if dark:
        s.world.node_tree.nodes["Background"].inputs[1].default_value *= 0.08
        for name, scale in zip(
            ("Silk", "Card", "Rim", "Low edge", "Thumb fill"),
            (0.14, 0.1, 0.38, 0.58, 0.035),
        ):
            s.objects[name].data.energy *= scale
    shape_light(s, dark, dark and v.start == 0)
    if v.elevation == 90:
        fill = s.objects["Card"]
        fill.location = (-6, -41, 109)
        fill.rotation_euler = (-fill.location).to_track_quat("-Z", "Y").to_euler()
        fill.data.size = 97
        fill.data.size_y = 36
        fill.data.energy = 92000
    width = (
        args.width
        or {"look": 640, "proof": 640, "full": 1280, "still": 1920}[args.stage]
    )
    s.render.resolution_x = width
    s.render.resolution_y = round(width * (2 / 3 if still else 9 / 16))
    s.render.resolution_percentage = 100
    s.render.fps = FPS
    s.render.fps_base = 1
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_depth = "8"
    s.render.image_settings.color_mode = "RGB"
    s.render.dither_intensity = 0
    s.render.use_persistent_data = True
    s.cycles.device = "GPU" if gpu else "CPU"
    s.cycles.use_adaptive_sampling = True
    s.cycles.adaptive_min_samples = 4 if args.stage in ("look", "proof") else 12
    s.cycles.adaptive_threshold = 0.064 if args.stage in ("look", "proof") else 0.023
    s.cycles.samples = args.samples or (
        16
        if args.stage in ("look", "proof")
        else 96
        if v.finish == "clear" and not dark
        else 56
    )
    s.cycles.use_animated_seed = False
    s.cycles.seed = 422
    s.cycles.use_denoising = True
    s.view_settings.exposure = -0.05
    bpy.context.preferences.filepaths.save_version = 0
    pose(s, v, v.start)
    keyframes(s, v)
    bpy.context.view_layer.update()
    return s


def bounds(s):
    cam = s.camera
    w, h = s.render.resolution_x, s.render.resolution_y
    m = np.asarray(cam.matrix_world.inverted())
    boxes = {}
    for o in s.objects:
        if "CAD name" not in o:
            continue
        pts = np.empty(len(o.data.vertices) * 3, dtype=np.float32)
        o.data.vertices.foreach_get("co", pts)
        mat = m @ np.asarray(o.matrix_world)
        vv = pts.reshape(-1, 3) @ mat[:3, :3].T + mat[:3, 3]
        xy = np.array([w / 2, h / 2]) + vv[:, :2] * np.array([-1, 1]) / vv[
            :, 2, None
        ] * (94 * w / 36)
        boxes[o["CAD name"]] = np.r_[xy.min(axis=0), xy.max(axis=0)]
    assert boxes.keys() == INVENTORY

    def rect(seq):
        return np.round(
            np.r_[np.min(seq, axis=0)[:2], np.max(seq, axis=0)[2:]], 3
        ).tolist()

    return {
        "size": [w, h],
        "silhouette": rect(
            [a for k, a in boxes.items() if not k.startswith(("Foot", "Slider"))]
        ),
        "full": rect(list(boxes.values())),
    }


def shoot(case):
    name, _, frames = case.partition(":")
    still = name in photos
    v = photos[name] if still else views[int(name) - 1]
    base = work / args.stage if args.stage != "still" else out / "stills"
    base.mkdir(exist_ok=True, parents=True)
    to_render = [v.start] if still else list(dict.fromkeys(sources(v).values()))
    if frames:
        to_render = [int(n) for n in frames.split(",")]
    if args.stage == "look" and not frames and not still:
        to_render = [v.start + min(23, v.end - v.start)]

    def image(f):
        return base / ((name if still else f"{f:04}") + ".png")

    if not args.force:
        to_render = [f for f in to_render if not image(f).exists()]
    if not to_render and not (args.save or args.save_only):
        return
    s = load(v, still)
    title = name if still else f"shot-{int(name):02}"
    if args.stage in ("still", "full"):
        (work / "geometry").mkdir(exist_ok=True)
        (work / "geometry" / (title + ".json")).write_text(
            json.dumps(bounds(s), indent=2)
        )
    if args.save or args.save_only:
        (out / "scenes").mkdir(exist_ok=True)
        s.render.filepath = (
            "//../stills/" + name + ".png" if still else "//../work/full/####.png"
        )
        bpy.ops.wm.save_as_mainfile(
            filepath=str(out / "scenes" / (title + ".blend")),
            compress=True,
            relative_remap=False,
        )
    if args.save_only:
        return
    for f in to_render:
        s.frame_set(f)
        bpy.context.view_layer.update()
        t = time.monotonic()
        s.render.filepath = str(image(f))
        bpy.ops.render.render(write_still=True)
        print(
            "Frame",
            title,
            image(f).name,
            s.cycles.samples,
            round(time.monotonic() - t, 2),
            flush=True,
        )


for case in args.cases:
    shoot(case)
