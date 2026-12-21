import json
import sys
from math import radians
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

out = Path(__file__).resolve().parents[2] / "out/review/dvd"
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
sc = bpy.context.scene
sc.unit_settings.system = "METRIC"
sc.unit_settings.scale_length = 0.001
sc.render.engine = "CYCLES"
sc.render.resolution_x = 448
sc.render.resolution_y = 384
sc.render.resolution_percentage = 100
sc.cycles.use_denoising = False
sc.cycles.max_bounces = 7
sc.cycles.sample_clamp_indirect = 3
sc.cycles.samples = 32
sc.cycles.adaptive_threshold = 0.018
sc.view_settings.view_transform = "Standard"
sc.render.image_settings.file_format = "PNG"
sc.render.image_settings.color_mode = "RGB"
sc.world = bpy.data.worlds.new("Studio surround")
sc.world.use_nodes = True
sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.15, 0.185, 0.235, 1)
sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.29
if sys.platform == "darwin":
    pref = bpy.context.preferences.addons["cycles"].preferences
    pref.compute_device_type = "METAL"
    devices = pref.get_devices_for_type("METAL")
    for device in devices:
        device.use = device.type == "METAL"
    if any(device.use for device in devices):
        sc.cycles.device = "GPU"
cam = bpy.data.cameras.new("55 mm crop")
cam.lens = 55
cam.sensor_fit = "HORIZONTAL"
cam.sensor_width = 22.3 * 448 / 4605
cam.shift_x = (2020 + 224 - 2302.5) / 448
cam.shift_y = (1727 - 1870 - 192) / 448
cam.clip_start = 0.05
cam.clip_end = 900
sc.camera = bpy.data.objects.new("Camera", cam)
sc.collection.objects.link(sc.camera)
sc.camera.location = (
    -cam.shift_x * 448 / 26.6,
    -cam.shift_y * 448 / 26.6,
    55 / cam.sensor_width * 448 / 26.6,
)


def area(label, location, power, x, y, color):
    l = bpy.data.lights.new(label, "AREA")
    l.shape = "RECTANGLE"
    l.energy = power
    l.size = x
    l.size_y = y
    l.color = color
    ob = bpy.data.objects.new(label, l)
    sc.collection.objects.link(ob)
    ob.location = location
    ob.rotation_euler = (-Vector(location)).to_track_quat("-Z", "Y").to_euler()


area("Large silk", (-12, 20, 34), 10150, 48, 33, (1, 0.954, 0.88))
area("Broad fill", (26, -16, 38), 5030, 30, 22, (0.88, 0.953, 1))
area("Low reflection", (-39, -10, 18), 2520, 25, 11, (0.908, 0.943, 1))
area("Strip", (12, 0, 41), 1460, 6, 34, (1, 0.94, 0.89))
area("Catch", (-24, 10, 12), 535, 13, 4, (0.877, 0.975, 1))
area("Narrow", (-3.5, 5, 38), 414, 4.8, 21, (1, 0.92, 0.78))


def resin(name, rgb, roughness, metal, grain, scale=9):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (*rgb, 1)
    m.use_nodes = True
    t = m.node_tree
    bs = t.nodes["Principled BSDF"]
    for title, val in [
        ("Metallic", metal),
        ("Base Color", (*rgb, 1)),
        ("Roughness", roughness),
        ("IOR", 1.45),
    ]:
        bs.inputs[title].default_value = val
    if name in ("Dark mask", "Copper through mask"):
        bs.inputs["Specular IOR Level"].default_value = 0.015

    def node(kind, x, y):
        n = t.nodes.new("ShaderNode" + kind)
        n.location = (x, y)
        return n

    tc = node("TexCoord", -900, 150)
    n = node("TexNoise", -630, 150)
    n.inputs["Scale"].default_value = scale
    n.inputs["Detail"].default_value = 2
    t.links.new(tc.outputs["Object"], n.inputs[0])
    bump = node("Bump", -267, -45)
    bump.inputs["Distance"].default_value = grain
    bump.inputs["Strength"].default_value = 0.68
    t.links.new(n.outputs[0], bump.inputs["Height"])
    t.links.new(bump.outputs[0], bs.inputs["Normal"])
    range_ = node("MapRange", -297, 270)
    range_.inputs["To Min"].default_value = roughness - 0.085
    range_.inputs["To Max"].default_value = roughness + 0.085
    t.links.new(n.outputs[0], range_.inputs[0])
    t.links.new(range_.outputs[0], bs.inputs["Roughness"])
    if name == "Moulded package":
        variation = node("MixRGB", -20, -480)
        variation.inputs[1].default_value = (0.000, 0.000, 0.000, 1)
        variation.inputs[2].default_value = (0.053, 0.049, 0.079, 1)
        levels = node("MapRange", -297, -410)
        levels.inputs["From Min"].default_value = 0.434
        levels.inputs["From Max"].default_value = 0.566
        t.links.new(n.outputs[0], levels.inputs[0])
        t.links.new(levels.outputs[0], variation.inputs[0])
        axis = node("SeparateXYZ", -800, -830)
        t.links.new(tc.outputs["Object"], axis.inputs[0])
        stroke = node("MapRange", -560, -830)
        stroke.inputs["From Min"].default_value = 6.33
        stroke.inputs["From Max"].default_value = 6.88
        stroke.inputs["To Min"].default_value = 0
        stroke.inputs["To Max"].default_value = 1.0
        t.links.new(axis.outputs["Y"], stroke.inputs[0])
        feather = node("MapRange", -330, -830)
        feather.inputs["From Min"].default_value = 7.32
        feather.inputs["From Max"].default_value = 6.6
        t.links.new(axis.outputs["Y"], feather.inputs[0])
        profile = node("Math", -80, -830)
        profile.operation = "MULTIPLY"
        t.links.new(stroke.outputs[0], profile.inputs[0])
        t.links.new(feather.outputs[0], profile.inputs[1])
        marker = node("MixRGB", 160, -640)
        marker.inputs[2].default_value = (0.047, 0.0, 0.0, 1)
        t.links.new(profile.outputs[0], marker.inputs[0])
        t.links.new(variation.outputs[0], marker.inputs[1])
        t.links.new(marker.outputs[0], bs.inputs["Base Color"])
    if name in ("Dark mask", "Copper through mask"):
        pigment = node("MixRGB", -23, -530)
        pigment.inputs[1].default_value = (*(x * 0.02 for x in rgb), 1)
        pigment.inputs[2].default_value = (*(x * 1.98 for x in rgb), 1)
        density = node("MapRange", -355, -585)
        density.inputs["From Min"].default_value = (
            0.25 if name == "Dark mask" else -0.29
        )
        density.inputs["From Max"].default_value = 0.75 if name == "Dark mask" else 1.29
        t.links.new(n.outputs[0], density.inputs[0])
        t.links.new(density.outputs[0], pigment.inputs[0])
        t.links.new(pigment.outputs[0], bs.inputs["Base Color"])
    return m


mats = {
    "mask": resin("Dark mask", (0, 0.056, 0.013), 0.42, 0, 0.00087),
    "trace": resin("Copper through mask", (0, 0.345, 0.035), 0.42, 0, 0.0018),
    "epoxy": resin("Moulded package", (0.036, 0.033, 0.042), 0.51, 0, 0.019, 9.1),
    "ink": resin("Silk", (0.98, 0.984, 0.903), 0.63, 0, 0.0031),
    "print": resin("Chip marking", (0.79, 0.765, 0.697), 0.54, 0, 0.004),
    "tin": resin("Tinned", (0.416, 0.444, 0.466), 0.33, 0.97, 0.011),
    "wall": resin("Barrel", (0.06, 0.06, 0.047), 0.59, 0.3, 0.007),
    "solder": resin("Solder", (0.689, 0.659, 0.62), 0.217, 0.981, 0.011, 4.7),
    "lead": resin("Gull wing", (0.659, 0.615, 0.531), 0.194, 0.985, 0.003),
    "nickel": resin("Terminations", (0.65, 0.65, 0.694), 0.29, 0.97, 0.02),
    "carbon": resin("Resistor coating", (0.027, 0.024, 0.029), 0.44, 0, 0.0028),
    "alumina": resin("Alumina", (0.54, 0.539, 0.49), 0.5, 0, 0.0034),
    "dark": resin("Dark capacitor", (0.13, 0.11, 0.081), 0.52, 0, 0.0058),
    "ceramic": resin("Ceramic", (0.766, 0.556, 0.173), 0.51, 0, 0.003),
}
mats["notch"] = resin("Shiny injection mark", (0.181, 0.191, 0.204), 0.127, 0.94, 0.001)
mats["dome"] = resin(
    "Tarnished through solder", (0.493, 0.501, 0.53), 0.34, 0.978, 0.012, 4.8
)
mats["heel"] = resin(
    "Lead base • uncoated", (0.549, 0.519, 0.496), 0.229, 0.953, 0.0091
)
raw = np.load(out / "solids.npz")
units = np.array([1, -1, 1]) / 26.6
groups = {}
for k in raw.files:
    if not k.endswith("|v"):
        continue
    name, mat, width, _ = k.split("|")
    data = bpy.data.meshes.new(name)
    data.from_pydata((raw[k] - [224, 192, 0]) * units, [], raw[k[:-1] + "f"][:, ::-1])
    data.update()
    ob = bpy.data.objects.new(name, data)
    if mat not in groups:
        groups[mat] = bpy.data.collections.new(mats[mat].name)
        sc.collection.children.link(groups[mat])
    groups[mat].objects.link(ob)
    ob.data.materials.append(mats[mat])
    if mat == "epoxy":
        ob.data.materials.append(mats["notch"])
        for f in ob.data.polygons:
            if (f.center[0] + 54.2 / 26.6) ** 2 + (
                f.center[1] - 127 / 26.6
            ) ** 2 < 0.41**2 and f.center[2] > 1.05:
                f.material_index = 1
    amount = float(width)
    if mat == "lead":
        ob.data.materials.append(mats["heel"])
        for f in ob.data.polygons:
            if f.center[2] > 0.68:
                f.material_index = 1
    if amount:
        bevel = ob.modifiers.new("Forming radius", "BEVEL")
        bevel.width = amount / 26.6
        bevel.segments = 3
        bevel.use_clamp_overlap = False
        bevel.angle_limit = 0.517
        bevel.harden_normals = True
        if mat in ("tin", "trace", "ink", "mask"):
            bevel.use_clamp_overlap = True
    ob.modifiers.new("Normals", "WEIGHTED_NORMAL")

font = "/System/Library/Fonts/Supplemental/Arial Narrow Bold.ttf"
letter = bpy.data.fonts.load(font) if Path(font).is_file() else bpy.data.fonts[0]
for word, x, y, w, h, angle, z, kind in json.loads((out / "print.json").read_text()):
    txt = bpy.data.curves.new(word, "FONT")
    txt.body = word
    txt.font = letter
    txt.align_x = "CENTER"
    txt.align_y = "CENTER"
    txt.extrude = 0.0061
    txt.bevel_depth = 0.0047
    obj = bpy.data.objects.new(word, txt)
    groups["ink"].objects.link(obj)
    obj.data.materials.append(mats[kind])
    bpy.context.view_layer.update()
    obj.scale.x = w / 26.6 / obj.dimensions.x
    obj.scale.y = h / 26.6 / obj.dimensions.y
    obj.rotation_euler.z = radians(angle)
    obj.location = (np.array([x, y, z]) - [224, 192, 0]) * units
    bpy.context.view_layer.update()
    mid = sum((obj.matrix_world @ Vector(b) for b in obj.bound_box), Vector()) / 8
    obj.location.x += obj.location.x - mid.x
    obj.location.y += obj.location.y - mid.y
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    bpy.ops.object.convert(target="MESH")
    obj.select_set(False)


def optics():
    g = bpy.data.node_groups.new("Optical spread", "CompositorNodeTree")
    g.interface.new_socket(name="Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    sc.compositing_node_group = g
    rl = g.nodes.new("CompositorNodeRLayers")
    rl.location = (-400, 0)
    blur = g.nodes.new("CompositorNodeBlur")
    blur.location = (-120, 0)
    blur.inputs["Size"].default_value = (2.20, 2.20)
    outnode = g.nodes.new("NodeGroupOutput")
    outnode.location = (170, 0)
    g.links.new(rl.outputs[0], blur.inputs[0])
    separate = g.nodes.new("CompositorNodeSeparateColor")
    combine = g.nodes.new("CompositorNodeCombineColor")
    separate.location = (110, 0)
    combine.location = (700, 0)
    outnode.location = (1020, 0)
    g.links.new(blur.outputs[0], separate.inputs[0])
    for i, (x, y) in enumerate([(0.38, 0.53), (0, 0.08), (-1.03, -0.78)]):
        ch = g.nodes.new("CompositorNodeTranslate")
        ch.location = (370, 200 - 325 * i)
        ch.inputs["X"].default_value = x
        ch.inputs["Y"].default_value = y
        g.links.new(separate.outputs[i], ch.inputs[0])
        g.links.new(ch.outputs[0], combine.inputs[i])
    g.links.new(combine.outputs[0], outnode.inputs[0])


optics()


def render(file, exr=False):
    sc.render.filepath = str(out / (file + (".exr" if exr else ".png")))
    sc.render.image_settings.file_format = "OPEN_EXR" if exr else "PNG"
    sc.render.image_settings.color_depth = "16" if exr else "8"
    bpy.ops.render.render(write_still=True)


mode = sys.argv[sys.argv.index("--") + 1]
if mode != "final":
    render(mode)
else:
    sc.cycles.samples = 112
    sc.render.filepath = "//render.png"
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.region_3d.view_perspective = "CAMERA"
            space.shading.color_type = "MATERIAL"
    bpy.ops.wm.save_as_mainfile(
        filepath=str(out / "study.blend"), compress=True, relative_remap=False
    )
    render("render")
    render("render", True)
    for o in sc.objects:
        if o.type == "LIGHT":
            o.location.xy = (-o.location.y, o.location.x)
            o.rotation_euler = (-o.location).to_track_quat("-Z", "Y").to_euler()
    sc.cycles.samples = 48
    render("relit")
    sc.cycles.samples = 4
    sc.compositing_node_group = None
    import colorsys

    for i, m in enumerate(mats.values()):
        nt = m.node_tree
        emission = nt.nodes.new("ShaderNodeEmission")
        emission.inputs[0].default_value = (
            *colorsys.hsv_to_rgb((i * 0.619) % 1, 0.65, 0.6),
            1,
        )
        nt.links.new(emission.outputs[0], nt.nodes["Material Output"].inputs[0])
    render("flat")
