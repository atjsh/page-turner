import bpy
import numpy as np
from pathlib import Path
from mathutils import Vector, Matrix
import os, sys, math

root = Path(__file__).resolve().parents[1]
review = os.getenv("CR2032_REVIEW") == "1"
src = root / ("var/cr2032/media" if review else "pcb/out/detail")
model = root / ("pcb/cr2032/model" if review else "cad")
dimensions = (model if review else root / "pcb") / "dimensions.csv"
dest = model / "views" if review else root / "pcb/views"
dest.mkdir(exist_ok=True)
depth = 37.5 if review else 36.5
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
if review:
    import json
    import hashlib
    manifest = json.loads((src / "assembly.json").read_text())
    for filename, digest in manifest["exports"].items():
        assert hashlib.sha256((src / filename).read_bytes()).hexdigest() == digest
    sc["board_digest"] = manifest["board_digest"]
    sc["variant"] = manifest["variant"]
sc.unit_settings.system = "METRIC"
sc.unit_settings.scale_length = 0.001
sc.unit_settings.length_unit = "MILLIMETERS"
sc.render.engine = "CYCLES"
sc.render.resolution_x = 1440
sc.render.resolution_y = 1080
sc.render.resolution_percentage = int(os.getenv("SIZE", "100"))
sc.render.image_settings.file_format = "PNG"
sc.render.image_settings.color_mode = "RGB"
sc.view_settings.view_transform = "AgX"
sc.view_settings.look = "AgX - Medium High Contrast"
sc.cycles.samples = int(os.getenv("SAMPLES", "64"))
sc.cycles.max_bounces = 18
sc.cycles.transmission_bounces = 16
sc.cycles.transparent_max_bounces = 18
sc.cycles.use_denoising = True
sc.cycles.sample_clamp_indirect = 4
prefs = bpy.context.preferences.addons["cycles"].preferences
if sys.platform == "darwin" and not os.getenv("CPU"):
    prefs.compute_device_type = "METAL"
    for dev in prefs.get_devices_for_type("METAL"):
        dev.use = dev.type == "METAL"
        if dev.use:
            sc.cycles.device = "GPU"
sc.world = bpy.data.worlds.new("Studio")
sc.world.use_nodes = True
sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.70, 0.75, 0.86, 1)
sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.37


def surface(name, rgb, rough, metal=0, clear=0, texture=0.08):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*rgb, 1)
    tree = m.node_tree
    b = tree.nodes["Principled BSDF"].inputs
    b["Base Color"].default_value = (*rgb, 1)
    b["Roughness"].default_value = rough
    b["Metallic"].default_value = metal
    b["Transmission Weight"].default_value = clear
    b["IOR"].default_value = 1.50 if clear else 1.47
    painted = name in ("Warm beige", "Slider", "White resin", "White slider")
    if painted:
        b["Coat Weight"].default_value = 0.17
        b["Coat Roughness"].default_value = 0.31
        b["Subsurface Weight"].default_value = 0.028
        b["Subsurface Scale"].default_value = 0.18
    if metal:
        b["Anisotropic"].default_value = 0.24
    if texture:
        coord = tree.nodes.new("ShaderNodeTexCoord")
        grain = tree.nodes.new("ShaderNodeTexNoise")
        grain.inputs["Scale"].default_value = 5.4 if painted else 12
        grain.inputs["Detail"].default_value = 3
        grain.inputs["Roughness"].default_value = 0.61
        point = coord.outputs["Object"]
        if metal:
            scale = tree.nodes.new("ShaderNodeVectorMath")
            scale.operation = "MULTIPLY"
            scale.inputs[1].default_value = (0.12, 2.6, 1.5)
            tree.links.new(point, scale.inputs[0])
            point = scale.outputs[0]
        tree.links.new(point, grain.inputs["Vector"])
        bump = tree.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = texture
        bump.inputs["Distance"].default_value = 0.021 if painted else 0.01
        tree.links.new(grain.outputs["Fac"], bump.inputs["Height"])
        tree.links.new(bump.outputs["Normal"], b["Normal"])
        spread = tree.nodes.new("ShaderNodeMapRange")
        variance = 0.04 if clear else 0.15 if metal else 0.11
        spread.inputs["To Min"].default_value = max(0.01, rough - variance)
        spread.inputs["To Max"].default_value = rough + variance
        tree.links.new(grain.outputs["Fac"], spread.inputs[0])
        tree.links.new(spread.outputs[0], b["Roughness"])
    if clear:
        out = tree.nodes["Material Output"]
        light = tree.nodes.new("ShaderNodeLightPath")
        transparent = tree.nodes.new("ShaderNodeBsdfTransparent")
        transparent.inputs[0].default_value = (0.81, 0.84, 0.85, 1)
        mix = tree.nodes.new("ShaderNodeMixShader")
        tree.links.new(light.outputs["Is Shadow Ray"], mix.inputs[0])
        tree.links.new(tree.nodes["Principled BSDF"].outputs[0], mix.inputs[1])
        tree.links.new(transparent.outputs[0], mix.inputs[2])
        tree.links.new(mix.outputs[0], out.inputs["Surface"])
    return m


mats = dict(
    ivory=surface("Warm beige", (0.638, 0.505, 0.355), 0.385, texture=0.36),
    satin=surface("Slider", (0.74, 0.65, 0.51), 0.37),
    nickel=surface("Nickel", (0.70, 0.68, 0.61), 0.24, 0.94),
    steel=surface("Turned steel", (0.58, 0.62, 0.68), 0.26, 0.95),
    metal=surface("Connector shield", (0.55, 0.60, 0.62), 0.19, 0.92),
    gold=surface("Gold flash", (0.84, 0.47, 0.11), 0.19, 0.93),
    ic=surface("Package", (0.014, 0.017, 0.023), 0.43),
    print=surface("Orientation mark", (0.35, 0.37, 0.40), 0.46),
    rubber=surface("Elastomer", (0.048, 0.052, 0.062), 0.75),
    brown=surface("Whale tactile", (0.162, 0.053, 0.025), 0.32),
    deepblue=surface("Royal blue", (0.017, 0.075, 0.41), 0.33),
    clear=surface("Polycarbonate", (0.97, 0.985, 1), 0.085, clear=1, texture=0),
    substrate=surface("Module substrate", (0.036, 0.085, 0.063), 0.44),
    ceramic=surface("SiP", (0.044, 0.051, 0.065), 0.40),
    mask=surface("Green resist", (0.012, 0.122, 0.074), 0.31, 0.13, 0),
    fiber=surface("FR4 edge", (0.245, 0.24, 0.129), 0.48),
    cap=surface("Ceramic", (0.29, 0.152, 0.081), 0.34),
    copper=surface("Copper", (0.69, 0.28, 0.082), 0.32, 0.88),
    floor=surface("Sweep", (0.66, 0.675, 0.70), 0.73, texture=0),
)
mask = mats["mask"].node_tree
mix = mask.nodes.new("ShaderNodeMixShader")
mix.inputs[0].default_value = 0.38
transmission = mask.nodes.new("ShaderNodeBsdfTransparent")
transmission.inputs[0].default_value = (0.13, 0.75, 0.46, 1)
mask.links.new(mask.nodes["Principled BSDF"].outputs[0], mix.inputs[1])
mask.links.new(transmission.outputs[0], mix.inputs[2])
mask.links.new(mix.outputs[0], mask.nodes["Material Output"].inputs[0])
groups = {}
pieces = []


def link(obj, group, bevel):
    if review:
        obj["CAD name"] = obj.name
    if group not in groups:
        groups[group] = bpy.data.collections.new(group)
        sc.collection.children.link(groups[group])
    groups[group].objects.link(obj)
    if bevel:
        mod = obj.modifiers.new("Edge finish", "BEVEL")
        mod.width = bevel
        mod.segments = 3
        mod.limit_method = "ANGLE"
        mod.angle_limit = 0.43
        mod.harden_normals = True
    pieces.append((obj, group))
    for p in obj.data.polygons:
        p.use_smooth = True
    obj.data.set_sharp_from_angle(angle=0.5)
    obj.modifiers.new("Normals", "WEIGHTED_NORMAL").keep_sharp = True


bpy.ops.import_scene.gltf(filepath=str(src / "board.glb"))
bpy.context.view_layer.update()
raw = list(sc.objects)
for obj in raw:
    if obj.type != "MESH":
        continue
    name = obj.parent.name.split(".")[0]
    if name in ("J1", "U1", "SW1", "SW2"):
        continue
    mesh = obj.data.copy()
    board = name == "Node_0"
    matid = int(mesh.materials[0].name.split("_")[-1])
    if board:
        name = {
            18: "Copper and vias",
            19: "Pads",
            20: "Front mask",
            21: "Back mask",
            22: "Core",
        }[matid]
        transform = Matrix.Diagonal((1, -1, -2.4 / 2.41, 1))
        transform.translation = Vector((0, 0, -1.2 - 0.05 * 2.4 / 2.41))
    else:
        transform = Matrix.Diagonal((1, -1, -1, 1))
        transform.translation = Vector((0, 0, -1.205))
    mesh.transform(transform @ obj.matrix_world)
    for i, mat in enumerate(mesh.materials):
        idx = int(mat.name.split("_")[-1])
        key = {
            0: "nickel",
            1: "print",
            2: "ic",
            3: "ic",
            4: "nickel",
            5: "print",
            6: "ic",
            7: "rubber",
            8: "cap",
            9: "steel",
            10: "ic",
            11: "gold",
            17: "print",
            18: "copper",
            19: "gold",
            20: "mask",
            21: "mask",
            22: "fiber",
        }[idx]
        mesh.materials[i] = mats[key]
    if not board:
        obj.parent.name = "Source " + name
    part = bpy.data.objects.new(name, mesh)
    link(part, "Electronics", 0 if board else 0.012)
for obj in raw:
    bpy.data.objects.remove(obj, do_unlink=True)
with np.load(src / "mechanics.npz") as data:
    for key in data.files:
        name, color, group, axis = key.split("|")
        if axis != "v":
            continue
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(data[key].tolist(), [], data[key[:-1] + "f"].tolist())
        mesh.update()
        if name == "Cell insulation":
            color = "clear"
        mesh.materials.append(mats[color])
        obj = bpy.data.objects.new(name, mesh)
        link(
            obj,
            group,
            0
            if "spring" in name
            else 0.018
            if group in ("Electronics", "Screws", "Nuts")
            else 0.055,
        )


def measure():
    import csv

    boxes = {}
    for obj, group in pieces:
        xyz = np.asarray(
            [obj.matrix_world @ v.co for v in obj.data.vertices], dtype=float
        )
        boxes[obj.name] = np.stack([xyz.min(0), xyz.max(0)])

    def verify(label, names, expected):
        lo, hi = zip(*(boxes[name] for name in names))
        extent = np.max(hi, axis=0) - np.min(lo, axis=0)
        assert np.allclose(extent, expected, atol=0.01), (label, extent, expected)
        print(label, extent.round(3))

    verify("Closed with slider", boxes, [44, depth + 1.65, 20.8])
    verify("Body", [n for n in boxes if n != "Slider"], [44, depth, 20.8])
    verify("PCB", ["Front mask", "Core", "Back mask"], [37.6, depth - 5.58, 2.4])
    verify("Radio", ["ISP1807 substrate", "ISP1807 package"], [8, 8, 1])
    verify("USB with anchors", ["USB"], [8.94, 6.50, 4.06])
    verify("CR2032", [o.name for o, g in pieces if g == "Battery"], [20, 20, 3.2])
    for i, side in enumerate(["Left", "Right"]):
        verify(side, [side + " plateau"], [21.40, depth, 8.66])
        verify("Fastener", [f"M2 x 6 PH0 {i}"], [3.8, 3.8, 6])
        verify("Switch cover", [f"Switch cover {i}"], [15, 15, 4.71])
        center = boxes[f"Whale stem {i}"].mean(0)
        assert np.allclose(center[:2], [19.9 * (i - 0.5), 0], atol=0.001)
    assert np.isclose(boxes["Front mask"][0, 2], -3.6)
    assert np.isclose(boxes["Back mask"][0, 2], -1.2)
    with dimensions.open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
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
        for name, (lo, hi) in sorted(boxes.items()):
            w.writerow([name, *np.concatenate([hi - lo, lo, hi]).round(4)])


bpy.context.view_layer.update()
measure()


def at(obj, target):
    obj.rotation_euler = (
        (Vector(target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    )


def softbox(label, pos, width, height, power, color):
    source = bpy.data.lights.new(label, "AREA")
    source.energy = power
    source.shape = "RECTANGLE"
    source.size = width
    source.size_y = height
    source.color = color
    light = bpy.data.objects.new(label, source)
    sc.collection.objects.link(light)
    light.location = pos
    at(light, (0, 0, 0))


softbox("Silk", (-37, 30, 53), 45, 64, 51000, (1, 0.955, 0.89))
softbox("Rim", (26, -38, 37), 14, 58, 54000, (0.87, 0.92, 1))
softbox("Card", (42, 24, 14), 28, 8, 21000, (1, 0.96, 0.9))
softbox("Low edge", (-5, -20, -50), 44, 26, 30000, (0.94, 0.97, 1))
softbox("Thumb fill", (-32, 58, 10), 45, 20, 0, (1, 1, 1))
bpy.ops.mesh.primitive_plane_add(size=2400, location=(0, 0, -10.06))
floor = bpy.context.object
floor.name = "Backdrop"
floor.data.materials.append(mats["floor"])
camera = bpy.data.cameras.new("105 mm")
cam = bpy.data.objects.new("Camera", camera)
sc.collection.objects.link(cam)
sc.camera = cam
camera.lens = 105
camera.clip_end = 5000
camera.clip_start = 0.15


def save_assembly():
    bpy.context.preferences.filepaths.save_version = 0
    printed = [
        obj
        for obj, g in pieces
        if g in ("Housing", "Collar", "Plate", "Keycaps", "Slider")
        or obj.name == "Base"
    ]
    assert len(printed) == 7
    styles = {
        "clear": (
            surface("Polished resin", (0.98, 0.991, 1), 0.044, clear=1, texture=0.017),
            surface("Frosted slider", (0.955, 0.98, 1), 0.33, clear=0.91, texture=0.09),
        ),
        "white": (
            surface("White resin", (0.834, 0.844, 0.855), 0.46, texture=0.38),
            surface("White slider", (0.68, 0.69, 0.71), 0.47, texture=0.13),
        ),
        "beige": (mats["ivory"], mats["satin"]),
    }
    for variant, pair in styles.items():
        for obj in printed:
            obj.data.materials[0] = pair[int(obj.name == "Slider")]
        sc["finish"] = variant
        sc.render.filepath = "//views/assembled.png" if review else f"//media/{variant}.png"
        target = "page-turner" if variant == "beige" else variant
        bpy.ops.wm.save_as_mainfile(
            filepath=str(model / f"{target}.blend"), compress=True
        )


def shot(name, direction, span, center=(0, 0, 0), save=False):
    cam.location = (
        Vector(center) + Vector(direction).normalized() * span * camera.lens / 36
    )
    at(cam, center)
    if save and requested != ["measure"] and "views-only" not in requested:
        for space in [
            area.spaces.active
            for area in bpy.context.screen.areas
            if area.type == "VIEW_3D"
        ]:
            space.overlay.show_overlays = False
            space.region_3d.view_distance = 68
            space.region_3d.view_rotation = cam.rotation_euler.to_quaternion()
            space.shading.color_type = "MATERIAL"
        save_assembly()
    sc.render.filepath = str(dest / (name + ".png"))
    if not requested or "views-only" in requested or name in requested:
        bpy.ops.render.render(write_still=True)


requested = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
shot("assembled", (0.58, 1, 0.67), 74, save=True)
floor.hide_render = True
for obj, group in pieces:
    obj.hide_render = group != "Electronics" and not group.startswith("Switch")
shot("circuit", (-0.44, -0.72, -1.35), 65, (0, 0, -2))
if review:
    for obj, group in pieces:
        obj.hide_render = group != "Electronics" or obj.name == "Solder fillets"
    shot("switch-side", (-0.24, -0.50, 1.75), 62, (0, 0, -2))
    for obj, group in pieces:
        obj.hide_render = group in ("Base", "Screws", "Battery")
    shot("contacts", (-0.27, -0.56, -1.38), 72, (0, 0, -1))
for obj, group in pieces:
    obj.hide_render = False
shot("underside", (0.4, -0.75, -1.45), 74, (0, 0, -1))
for obj, group in pieces:
    obj.hide_render = group in ("Base", "Screws")
shot("battery", (-0.27, -0.56, -1.38), 72, (0, 0, -1))
for obj, group in pieces:
    obj.hide_render = group != "Switch 0"
    if group == "Switch 0":
        obj.location.z = {
            "Whale base": -5,
            "Switch pins": -4,
            "Switch cover": 5.4,
            "Whale stem": 11,
            "Return spring": 0.75,
            "Damper": -2,
        }[obj.name[:-2]]
shot("switch", (0.86, 0.55, 0.45), 49, (-9.95, 0, 3.8))
for obj, group in pieces:
    obj.hide_render = False
    obj.location.z = {
        "Keycaps": 22,
        "Switch 0": 12,
        "Switch 1": 12,
        "Plate": 8,
        "Sleeve": 3,
        "Housing": 4,
        "Nuts": 4,
        "Collar": -6,
        "Slider": -6,
        "Insulation": -6,
        "Battery": -11,
        "Base": -17,
        "Screws": -19 if review else -25,
    }.get(group, 0)
shot("exploded", (0.75, 1.25, 0.74), 127)
if not requested or "views-only" in requested or "exploded" in requested:
    sc.render.filepath = "//views/exploded.png" if review else "//../pcb/views/exploded.png"
    bpy.ops.wm.save_as_mainfile(
        filepath=str(model / "exploded.blend"), compress=True
    )
for obj, group in pieces:
    obj.location.z = 0
    obj.hide_render = group not in ("Screws", "Nuts") and not obj.name.startswith("Retainer ")
    if group == "Nuts":
        obj.location.z = 3
shot("fastener", (0.37, 1, -0.5), 16, (-13.3, 10.85, -5.5))
floor.hide_render = False
floor.location.z = -0.015
for obj, group in pieces:
    obj.hide_render = group != "Keycaps"
    if group == "Keycaps":
        if obj.name == "Left plateau":
            obj.rotation_euler.x = math.pi
            obj.location.z = 10.75
        else:
            obj.location.z = -2.09
        obj.location.x = 3 if obj.name == "Right plateau" else -3
shot("keycaps", (0.34, 1, 1.85), 75, (0, 0, 3.8))
