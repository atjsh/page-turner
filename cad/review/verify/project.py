import json
from pathlib import Path

import bpy
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

out = Path(__file__).resolve().parents[3] / "cad/out/review/verify"
scene = bpy.context.scene
coords = json.loads((out / "tp.json").read_text())
for key, (x, y) in coords.items():
    u, v, z = world_to_camera_view(
        scene, scene.camera, Vector((x - 100, -y - 100, -3.59))
    )
    assert z > 0
    coords[key] = [u, 1 - v]
(out / "centres.json").write_text(json.dumps(coords))
