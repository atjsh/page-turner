"""Copies the bought parts out of page-turner-air.blend for the assembly guide and the website. From the repository root:

  blender -b -P hardware/page-turner-air/manual/bought.py
  cargo run --release -p page-turner-air-cad -- guide

The second command adds the hand-soldered board, the prints and the tools, and writes the models in var/manual
which figures.toml draws from.
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

from pathlib import Path

import bpy
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from common import glb

bpy.ops.wm.open_mainfile(filepath=str(HERE.parent / "enclosure/page-turner-air.blend"), load_ui=False)
graph, parts = bpy.context.evaluated_depsgraph_get(), {}
for ob in bpy.context.scene.objects:
    if ob.type != "MESH" or " switch " in ob.name:
        continue
    mesh = bpy.data.meshes.new_from_object(ob.evaluated_get(graph), depsgraph=graph)
    mesh.transform(ob.matrix_world)
    mesh.calc_loop_triangles()
    points = np.empty(len(mesh.vertices) * 3, "f4")
    mesh.vertices.foreach_get("co", points)
    corners = np.empty(len(mesh.loop_triangles) * 3, "i4")
    mesh.loop_triangles.foreach_get("vertices", corners)
    parts[ob.name] = points.reshape(-1, 3), corners.reshape(-1, 3)
glb.write(HERE.parents[2] / "var/manual/page-turner-air-blend.glb", parts)
