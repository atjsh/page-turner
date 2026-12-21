import argparse
import json
import math
import sys
import time
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parts import build, finish, out, root, spring, work

parser = argparse.ArgumentParser()
parser.add_argument("names", nargs="*")
parser.add_argument("--width", type=int, default=1920)
parser.add_argument("--samples", type=int, default=80)
parser.add_argument("--draft", action="store_true")
parser.add_argument("--scenes", action="store_true")
parser.add_argument("--shadow", type=float, default=0)
parser.add_argument("--light", type=float, default=0)
parser.add_argument("--detent", action="store_true")
parser.add_argument("--sheet", action="store_true")
parser.add_argument("--baseline", action="store_true")
parser.add_argument("--save-only", action="store_true")
parser.add_argument("--raw", action="store_true")
args = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :])
dest = work if args.draft else out / "images"
dest.mkdir(exist_ok=True, parents=True)
(out / "scenes").mkdir(exist_ok=True)
if args.baseline:
    assert args.draft and not (args.sheet or args.scenes or args.detent)
    assert args.names and set(args.names) <= {"board", "macro"}
    bpy.ops.wm.open_mainfile(
        filepath=str(root / "cad/page-turner.blend"), load_ui=False
    )
    sc = bpy.context.scene
    parts = {
        r["name"]: sc.objects[r["name"]]
        for r in json.loads((root / "website/public/parts.json").read_text())
    }
    allparts = parts
else:
    sc, parts, bank, joints = build(args.shadow)
    allparts = {**parts, "Reflow": joints}
floor = sc.objects["Backdrop"]
camera = sc.camera
sc.render.engine = "CYCLES"
sc.render.resolution_percentage = 100
sc.render.image_settings.color_depth = "8"
sc.render.image_settings.compression = 30
sc.render.use_persistent_data = True
sc.cycles.samples = args.samples
sc.cycles.adaptive_threshold = 0.076 if args.draft else 0.018
sc.cycles.use_denoising = not args.raw
sc.cycles.max_bounces = 22
sc.cycles.diffuse_bounces = 4
sc.cycles.glossy_bounces = 6
sc.cycles.transmission_bounces = 18
sc.cycles.sample_clamp_indirect = 5
sc.view_settings.look = "AgX - Medium High Contrast"
bpy.context.preferences.filepaths.save_version = 0
prefs = bpy.context.preferences.addons["cycles"].preferences
if sys.platform == "darwin":
    prefs.compute_device_type = "METAL"
    devices = prefs.get_devices_for_type("METAL")
    for device in devices:
        device.use = device.type == "METAL"
    if any(d.use for d in devices):
        sc.cycles.device = "GPU"
print("Cycles", sc.cycles.device, flush=True)


def aim(obj, position, center):
    obj.location = Vector(position)
    obj.rotation_euler = (
        (Vector(center) - obj.location).to_track_quat("-Z", "Y").to_euler()
    )


def view(direction, width, target=(0, 0, 0), lens=102):
    camera.data.lens = lens
    camera.data.sensor_fit = "HORIZONTAL"
    camera.data.sensor_width = 36
    p = Vector(target) + Vector(direction).normalized() * width * lens / 36
    aim(camera, p, target)
    camera.data.dof.use_dof = False


def light(label, position, power, w, h, rgb, center=(0, 0, 0)):
    ob = sc.objects[label]
    ob.hide_render = False
    ob.data.shape = "ELLIPSE" if label in ("Silk", "Rim") else "RECTANGLE"
    ob.data.size = w
    ob.data.size_y = h
    ob.data.color = rgb
    ob.data.energy = power
    aim(ob, position, center)


def studio(back=False, ground=-10.05, style="beige", accent=False):
    floor.hide_render = False
    floor.scale = (1, 1, 1)
    floor.location.z = ground
    floor.rotation_euler.x = math.pi if back else 0
    bs = floor.active_material.node_tree.nodes["Principled BSDF"]
    bg = (
        ((0.322, 0.341, 0.365) if accent else (0.503, 0.50, 0.483))
        if style != "white"
        else (0.34, 0.371, 0.405)
    )
    bs.inputs["Base Color"].default_value = (*bg, 1)
    bs.inputs["Roughness"].default_value = 0.79
    bs.inputs["Emission Strength"].default_value = 0.0
    sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.72, 0.795, 1, 1)
    sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.102
    sc.view_settings.exposure = -0.05
    a = -1 if back else 1
    r = Matrix.Rotation(math.radians(args.light), 3, "Z")

    def area(name, position, power, w, h, color):
        x, y, z = position
        light(name, r @ Vector((x, y, a * z)), power, w, h, color)

    area("Silk", (-72, 20, 90), 176000, 62, 92, (1, 0.941, 0.875))
    area("Rim", (81, -54, 62), 83000, 62, 35, (0.776, 0.877, 1))
    area("Card", (81, 67, 33), 30800, 52, 36, (1, 0.987, 0.945))
    area("Low edge", (-56, -75, 21), 37000, 72, 9, (0.899, 0.955, 1))
    area("Thumb fill", (-26, 98, 36), 13200, 46, 16, (1, 0.953, 0.926))
    if accent:
        area("Card", (71, 64, 33), 50000, 52, 53, (1, 0.987, 0.945))
        area("Rim", (23, -64, 27), 85000, 82, 12, (0.81, 0.903, 1))
        area("Low edge", (-75, -36, 19), 33000, 43, 8, (1, 0.897, 0.74))
        area("Silk", (-39, 33, 92), 115000, 110, 64, (1, 0.97, 0.925))


def rake(position):
    return Matrix.Rotation(math.radians(args.light), 3, "Z") @ Vector(position)


def shot(name):
    style = name.split("-")[0]
    if style not in ("clear", "white", "beige"):
        style = "beige"
    if not args.baseline:
        finish(parts, bank, style)
    sc["finish"] = style
    for ob in allparts.values():
        ob.hide_render = False
        ob.hide_set(False)
        ob.matrix_world = Matrix.Identity(4)

    def only(groups):
        for ob in allparts.values():
            ob.hide_render = ob.users_collection[0].name not in groups

    camera.data.clip_start = 0.04
    if name.split("-")[0] in ("beige", "white", "clear"):
        studio(style=style)
        rear = name.endswith("-rear")
        view(
            (-0.55 if not rear else -0.58, -1 if rear else 1, 0.546),
            72,
            (0, 0, -0.12),
            94,
        )
    elif name in ("board", "macro"):
        only(["Electronics", "Switch 0", "Switch 1"])
        studio(True, 7.401, accent=True)
        view((-0.44, -0.72, -1.35), 63, (0, 0, -2), 105)
        light("Thumb fill", rake((-62, 14, -46)), 12800, 21, 6, (1, 0.82, 0.64))
        light("Rim", rake((21, -70, -24)), 68000, 92, 7, (0.859, 0.935, 1))
        if name == "macro":
            view((-0.44, -0.72, -1.35), 15, (-12.9, 1.8, -3.96), 105)
    elif name == "controls":
        studio(style=style)
        view((0.125, 1, 0.18), 32, (5.3, 16.9, -4.32), 104)
    elif name == "battery":
        only(
            [
                "Electronics",
                "Nuts",
                "Housing",
                "Collar",
                "Slider",
                "Insulation",
                "Battery",
                "Plate",
                "Switch 0",
                "Switch 1",
            ]
        )
        studio(True, 7.401, accent=True)
        view((-0.24, -0.51, -1.26), 52, (0, -0.2, -4.4))
    elif name == "fastener":
        studio(True, 10.751, accent=True)
        light("Silk", (-64, 10, -85), 119000, 62, 73, (1, 0.972, 0.933))
        light("Rim", (-15, -74, -30), 54500, 68, 27, (0.885, 0.944, 1))
        view((0.41, -0.77, -1), 17, (13.64, -9.8, -9.07))
    elif name == "caps":
        only(["Keycaps"])
        studio(ground=-0.001)
        parts["Left plateau"].rotation_euler.x = math.pi
        parts["Left plateau"].location = (-3.3, 0, 10.7498)
        parts["Right plateau"].location = (3.3, 0, -2.09)
        view((0.35, 1, 1.55), 72, (0, 0, 3.8))
    elif name == "exploded":
        studio(ground=-69)
        floor.scale = (12, 12, 12)
        light("Low edge", (-87, -47, 30), 41500, 52, 10, (0.9, 0.947, 1))
        light("Thumb fill", (-27, 111, 11), 51000, 65, 116, (1, 0.972, 0.956))
        light("Card", (85, 42, -12), 45800, 34, 96, (0.871, 0.924, 1))
        for ob in allparts.values():
            group = ob.users_collection[0].name
            ob.location.z = {
                "Keycaps": 49,
                "Switch 0": 32,
                "Switch 1": 32,
                "Plate": 21,
                "Housing": 12,
                "Nuts": 12,
                "Collar": -15,
                "Slider": -15,
                "Insulation": -11,
                "Battery": -28,
                "Base": -39,
                "Screws": -54,
            }.get(group, 0)
        for v in parts["BT2"].data.vertices:
            v.co.z -= 0.275 * min(1, max(0, (-3.75 - v.co.z) / 1.125))
        view((0.71, 1.32, 0.39), 85, (0, 0, -2), 154)
    elif name.startswith("switch"):
        only(["Switch 0"])
        studio(ground=-4.501, accent=True)
        view((0.77, 1, 0.555), 25, (-9.95, 0, 1.6), 105)
        if name.endswith("pressed"):
            parts["Whale stem 0"].location.z = -2.8
            spring(parts["Return spring 0"], 2.8)
    else:
        raise ValueError(name)
    if args.detent:
        parts["Slider"].location.x = 1.5
    bpy.context.view_layer.update()
    sc.render.resolution_x = args.width
    sc.render.resolution_y = round(
        args.width
        * (
            1.71
            if name == "exploded"
            else 0.75
            if name
            in ("board", "battery", "caps", "switch", "switch-pressed", "fastener")
            else 0.625
            if name == "controls"
            else 2 / 3
        )
    )
    for ob in allparts.values():
        ob.hide_set(ob.hide_render)
    if args.scenes or args.save_only:
        save(name)
    if not args.save_only:
        if args.baseline:
            draw("original" if name == "board" else "original-macro")
        else:
            draw(name)
    if name == "switch-pressed":
        original = parts["Return spring 1"].data.copy()
        original.transform(Matrix.Rotation(math.pi, 4, "Z"))
        parts["Return spring 0"].data = original
    if name == "exploded":
        for v in parts["BT2"].data.vertices:
            v.co.z += 0.275 * min(1, max(0, (-3.75 - v.co.z) / 1.4))


def draw(name):
    start = time.monotonic()
    sc.render.filepath = str(dest / (name + ".png"))
    bpy.ops.render.render(write_still=True)
    print("Rendered", name, round(time.monotonic() - start, 1), "s", flush=True)


def save(name):
    sc.render.filepath = "//../images/" + name + ".png"
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.region_3d.view_perspective = "CAMERA"
            space.shading.color_type = "MATERIAL"
    bpy.ops.wm.save_as_mainfile(
        filepath=str(out / "scenes" / (name + ".blend")),
        compress=True,
        relative_remap=False,
    )


def tiles():
    catalogue = json.loads((root / "website/public/parts.json").read_text())
    assert set(parts) == {p["name"] for p in catalogue}
    assert len({r["id"] for r in catalogue}) == len(parts)
    finish(parts, bank, "beige")
    sc.render.resolution_x = 360
    sc.render.resolution_y = 240
    sc.cycles.adaptive_threshold = 0.05
    camera.data.clip_start = 0.005
    for ob in allparts.values():
        ob.hide_render = True
    for row in catalogue:
        if args.names and row["id"] not in args.names:
            continue
        name = row["name"]
        item = parts[name]
        item.hide_render = False
        if row["group"] == "Screws":
            item.rotation_euler.y = math.pi / 2
            item.rotation_euler.z = -0.42
            center = sum((Vector(v) for v in item.bound_box), Vector()) / 8
            item.location = -(item.rotation_euler.to_matrix() @ center)
        bpy.context.view_layer.update()
        bb = [item.matrix_world @ Vector(v) for v in item.bound_box]
        target = sum(bb, Vector()) / 8
        reverse = row["group"] in ("Electronics",) or name in (
            "Left plateau",
            "Positive case",
        )
        if name == "Back mask":
            reverse = False
        sign = -1 if reverse else 1
        direction = Vector((0.50, 1, sign * 0.92))
        if row["group"] == "Electronics":
            direction = Vector((-0.45, -0.74, sign * 1.41))
        if name.startswith(("Whale stem", "M2 x", "Return spring")):
            direction = Vector((0.54, 1, sign * 0.5))
        if name.startswith("M2 x"):
            direction = Vector((-0.85, 1, 0.85))
        if name in ("USB", "USB contacts", "USB tongue", "SW3", "Slider"):
            direction = Vector((0.52, 1, sign * 0.64))
        if name.startswith("Foot"):
            direction = Vector((1, 0.38, 0.73))
        near = min(p.z * sign for p in bb)
        studio(reverse, sign * (near - 0.005), accent=row["group"] != "Keycaps")
        if name in ("Pin 1", "Copper and vias.001", "Pads", "Cell insulation"):
            floor.active_material.node_tree.nodes["Principled BSDF"].inputs[
                "Base Color"
            ].default_value = (0.054, 0.065, 0.084, 1)
        mat = direction.to_track_quat("Z", "Y").to_matrix().transposed()
        uv = [mat @ (p - target) for p in bb]
        lens = 128
        width = (
            2 * max(max(abs(v.x), abs(v.y) * 1.5) + v.z * 18 / lens for v in uv) * 1.085
        )
        view(direction, width, target, lens)
        draw(row["id"])
        item.hide_render = True
        item.matrix_world = Matrix.Identity(4)


names = [
    "beige",
    "white",
    "clear",
    "board",
    "exploded",
    "controls",
    "caps",
    "battery",
    "fastener",
    "switch",
    "switch-pressed",
    "beige-rear",
    "white-rear",
    "clear-rear",
]
if args.detent:
    for v in parts["SW3"].data.vertices:
        if 10.41 < v.co.x < 11.73 and v.co.y > 14.17:
            v.co.x += 1.5
    parts["SW3"].data.update()
if args.scenes:
    bpy.data.libraries.write(
        str(out / "materials.blend"), set(bank.values()), fake_user=True, compress=True
    )
if args.sheet:
    dest = out / "tiles"
    dest.mkdir(exist_ok=True)
    tiles()
else:
    for n in args.names or names:
        shot(n)
