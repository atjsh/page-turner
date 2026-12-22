"""Blender 5.3 Cycles, orthographic comparison plates, 4 views × 3 poses."""

import csv
import os
import sys
import time
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[2] / "var/architecture/shape"
RES = int(os.environ.get("SHAPE_PX", "7"))
SX, SY = 94, 76
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.render.resolution_x = 4 * SX * RES
scene.render.resolution_y = 3 * SY * RES
scene.render.resolution_percentage = 100
scene.render.film_transparent = True
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.image_settings.compression = 15
scene.unit_settings.system = "METRIC"
scene.unit_settings.scale_length = 0.001
scene.cycles.samples = int(os.environ.get("SHAPE_SAMPLES", "12"))
scene.cycles.use_denoising = True
scene.cycles.max_bounces = 4
scene.cycles.diffuse_bounces = 2
scene.cycles.glossy_bounces = 2
scene.cycles.sample_clamp_indirect = 4
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - Medium High Contrast"
if sys.platform == "darwin" and not os.environ.get("CPU"):
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "METAL"
    for device in prefs.get_devices_for_type("METAL"):
        device.use = device.type == "METAL"
        if device.use:
            scene.cycles.device = "GPU"

scene.world = bpy.data.worlds.new("Cool studio")
scene.world.use_nodes = True
background = scene.world.node_tree.nodes["Background"].inputs
background[0].default_value = (0.74, 0.83, 1, 1)
background[1].default_value = 0.58


def sunlight(name, origin, color, watts, angle):
    lamp = bpy.data.lights.new(name, "SUN")
    lamp.energy = watts
    lamp.angle = angle
    lamp.color = color
    obj = bpy.data.objects.new(name, lamp)
    scene.collection.objects.link(obj)
    obj.rotation_euler = Vector(origin).to_track_quat("Z", "Y").to_euler()


sunlight("Window", (-0.72, 1, 1.05), (1, 0.965, 0.91), 3.65, 0.56)
sunlight("Bounce", (0.7, 0.2, 1), (0.89, 0.95, 1), 0.61, 0.7)
sunlight("Edge", (0.9, 0.5, -0.15), (1, 0.89, 0.77), 1.2, 0.4)
camera = bpy.data.cameras.new("Orthographic")
camera.type = "ORTHO"
camera.ortho_scale = SX * 4
scene.camera = bpy.data.objects.new("Camera", camera)
scene.collection.objects.link(scene.camera)
scene.camera.location = (0, 0, 350)


def material(name, rgb, rough, metal=0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.diffuse_color = (*rgb, 1)
    p = mat.node_tree.nodes["Principled BSDF"].inputs
    p["Base Color"].default_value = (*rgb, 1)
    p["Roughness"].default_value = rough
    p["Metallic"].default_value = metal
    if name in ("Ivory", "Slider"):
        p["Coat Weight"].default_value = 0.18
        p["Coat Roughness"].default_value = 0.29
    return mat


materials = {
    "ivory": material("Ivory", (0.638, 0.505, 0.355), 0.38),
    "satin": material("Slider", (0.74, 0.65, 0.51), 0.34),
    "rubber": material("Feet", (0.055, 0.06, 0.07), 0.74),
    "metal": material("Shield", (0.58, 0.61, 0.63), 0.26, 0.94),
    "gold": material("Pins", (0.84, 0.48, 0.15), 0.31, 0.93),
    "black": material("Tongue", (0.012, 0.015, 0.023), 0.51),
    "lid": material("Switch housing", (0.54, 0.56, 0.59), 0.43),
    "blue": material("Switch base", (0.023, 0.091, 0.45), 0.38),
    "stem": material("Switch stem", (0.17, 0.055, 0.03), 0.33),
}


def orientation(origin, right):
    z = Vector(origin).normalized()
    x = Vector(right).normalized()
    return Matrix([x, z.cross(x), z]).to_4x4()


views = [
    orientation((0, 0, 1), (-1, 0, 0)),
    orientation((0, 1, 0), (-1, 0, 0)),
    orientation((1, 0, 0), (0, 1, 0)),
    orientation((0.63, 1, 0.73), (-1, 0.63, 0)),
]


def plate(path):
    start = time.time()
    print("Rendering", path.stem, flush=True)
    for ob in list(scene.objects):
        if ob.type == "MESH":
            bpy.data.objects.remove(ob, do_unlink=True)
    for mesh in list(bpy.data.meshes):
        bpy.data.meshes.remove(mesh)
    with np.load(path) as data:
        for key in data.files:
            name, color, kind = key.split("|")
            if kind != "v":
                continue
            mesh = bpy.data.meshes.new(name)
            mesh.from_pydata(data[key].tolist(), [], data[key[:-1] + "f"].tolist())
            mesh.update()
            mesh.materials.append(materials[color])
            mesh.shade_smooth()
            mesh.set_sharp_from_angle(angle=0.50)
            for row, pressed in enumerate((None, "1", "0")):
                dz = (
                    -3.05
                    if pressed
                    and name in (f"Cap {pressed}", f"Brown plunger {pressed}")
                    else 0.0
                )
                for col, rot in enumerate(views):
                    part = bpy.data.objects.new(name, mesh)
                    scene.collection.objects.link(part)
                    part.matrix_world = (
                        Matrix.Translation(((col - 1.5) * SX, (1 - row) * SY, 0))
                        @ rot
                        @ Matrix.Translation((0, 0, dz))
                    )
                    part.modifiers.new("Normals", "WEIGHTED_NORMAL").keep_sharp = True
    scene.render.filepath = str(path.with_suffix(".png"))
    bpy.ops.render.render(write_still=True)
    print("Finished", path.stem, round(time.time() - start, 1), flush=True)


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if not args:
        with (HERE / "results.csv").open() as source:
            args = [row["case"] for row in csv.DictReader(source)]
    for item in args:
        plate(WORK / (item + ".npz"))
