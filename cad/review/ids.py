import sys
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
from parts import build, work

sc, parts, bank, joints = build(0)
dest = work / "ids"
dest.mkdir(exist_ok=True)
cam = sc.camera
cam.location = (0, 0, 30)
cam.rotation_euler = (0, 0, 0)
cam.data.type = "ORTHO"
cam.data.sensor_fit = "HORIZONTAL"
cam.data.ortho_scale = 40
cam.data.clip_start = 0.01
cam.data.clip_end = 100
cam.data.dof.use_dof = False
sc.render.engine = "CYCLES"
sc.render.resolution_x = 4000
sc.render.resolution_y = 3400
sc.render.resolution_percentage = 100
sc.render.film_transparent = False
sc.render.image_settings.file_format = "PNG"
sc.render.image_settings.color_mode = "BW"
sc.render.image_settings.color_depth = "8"
sc.render.dither_intensity = 0
sc.render.use_persistent_data = True
sc.cycles.samples = 1
sc.cycles.use_denoising = False
sc.cycles.use_adaptive_sampling = False
sc.cycles.max_bounces = 0
sc.cycles.filter_width = 0.02
sc.view_settings.look = "None"
sc.view_settings.view_transform = "Raw"
sc.view_settings.exposure = 0
sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0
if sys.platform == "darwin":
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    for device in prefs.get_devices_for_type("METAL"):
        device.use = device.type == "METAL"
        if device.use:
            sc.cycles.device = "GPU"
white = bpy.data.materials.new("ID")
white.use_nodes = True
tree = white.node_tree
tree.links.new(
    tree.nodes.new("ShaderNodeEmission").outputs[0],
    tree.nodes["Material Output"].inputs[0],
)
bpy.context.view_layer.material_override = white
for ob in sc.objects:
    if ob != cam:
        ob.hide_render = True


def layer(name, obs, side=None):
    cam.data.clip_start = 32.4 if side == 0 else 0.01
    cam.data.clip_end = 32.4 if side == 1 else 100
    for obj in obs:
        obj.hide_render = False
    sc.render.filepath = str(dest / (name + ".png"))
    bpy.ops.render.render(write_still=True)
    for obj in obs:
        obj.hide_render = True


layer("core", [parts["Core"]])
for i, prefix in enumerate(("Front", "Back")):
    layer(f"mask{i}", [parts[prefix + " mask"]])
    layer(f"pads{i}", [parts["Pads"]], i)
    layer(
        f"copper{i}",
        [parts["Pads"], parts["Copper and vias"], parts["Copper and vias.001"]],
        i,
    )
mesh = bpy.data.meshes.new("Reflow only")
mesh.from_pydata(
    [v.co[:] for v in joints.data.vertices][: 86 * 256],
    [],
    [list(p.vertices) for p in joints.data.polygons if max(p.vertices) < 86 * 256],
)
mesh.materials.append(white)
paste = bpy.data.objects.new("Paste", mesh)
sc.collection.objects.link(paste)
layer("paste", [paste])
