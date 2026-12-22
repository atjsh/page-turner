"""View both assemblies at rest and each bottom stop using identical lenses and lights."""

import sys
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "cad/review"))
from parts import spring

TARGET = ROOT / "var/cr2032/media/profiles"
TARGET.mkdir(parents=True, exist_ok=True)
for name, directory in (("C", ROOT / "cad"), ("H4", HERE)):
    for state, index in (("rest", None), ("left", 0), ("right", 1)):
        bpy.ops.wm.open_mainfile(
            filepath=str(directory / "page-turner.blend"), load_ui=False
        )
        scene = bpy.context.scene
        if index is not None:
            key = ("Left plateau", "Right plateau")[index]
            scene.objects[key].location.z -= 2.8
            scene.objects[f"Whale stem {index}"].location.z -= 2.8
            spring(scene.objects[f"Return spring {index}"], 2.8)
        scene.cycles.device = "CPU"
        scene.cycles.samples = 20
        scene.render.resolution_x = 640
        scene.render.resolution_y = 420
        scene.render.resolution_percentage = 100
        camera = scene.camera
        for view, vec, width in (
            ("corner", (-0.74, -1, 0.55), 65),
            ("side", (0, -1, 0.035), 54),
        ):
            camera.location = Vector(vec).normalized() * width * camera.data.lens / 36
            camera.rotation_euler = (
                (-camera.location).to_track_quat("-Z", "Y").to_euler()
            )
            scene.render.filepath = str(TARGET / f"{name}-{state}-{view}.png")
            bpy.ops.render.render(write_still=True)
