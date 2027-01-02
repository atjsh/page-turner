"""Render the pictures of the Page Turner Pro SE in the light and with the lens of Page Turner Air's. The camera and the lamps of white.png
go into media/stills.json.

blender -b --factory-startup --python-exit-code 1 -P media/page-turner-pro-se/gallery/photo.py -- CABLE.obj
The cable is from apps/website/cable.ts.
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

from functools import partial
from math import radians
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix

here = Path(__file__).resolve().parent
root = here.parents[2]
sys.path.insert(0, str(root / "media/page-turner-air/film"))
import photo

DESK = -11.93
# The turn of the product, the camera, and whether it is plugged in. Both stand where Page Turner Air stands in its own.
PHOTOS = {"white": (180, photo.PHOTOS["white"], False), "tile": (90, photo.PHOTOS["tile"], True)}


def scene(s, turn, cable):
    known = set(bpy.data.materials)
    bpy.ops.import_scene.gltf(filepath=str(root / "apps/website/public/page-turner-pro-se.glb"), merge_vertices=True)
    parts = [o for o in bpy.context.selected_objects if o.type == "MESH"]
    photo.finish(s, parts, known)
    if cable:
        parts += photo.wires(Path(sys.argv[-1]))
    for o in parts:
        o.matrix_world = Matrix.Rotation(radians(turn), 4, "Z") @ o.matrix_world
    s.objects["Backdrop"].location.z = DESK - 0.01
    if turn != 90:
        s["angle"] = turn - 180
    photo.lights(s)
    bpy.context.view_layer.update()
    return 1


def fade(path, width):
    """The cable goes over into the paper along this part of the picture. Nothing else stands there."""
    image = bpy.data.images.load(str(path))
    across, up = image.size
    pixels = np.empty(across * up * 4, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    pixels = pixels.reshape(up, across, 4)
    shows = np.clip(np.arange(across) / across / width, 0, 1)
    shows = (shows * shows * (3 - 2 * shows))[None, :, None]
    pixels[..., :3] = pixels[..., :3] * shows + pixels[-1, 0, :3] * (1 - shows)
    image.pixels.foreach_set(pixels.ravel())
    image.save()


for name, (turn, view, cable) in PHOTOS.items():
    tile = name == "tile"
    photo.shoot(here / f"{name}.png", partial(scene, turn=turn, cable=cable), *view, reach=140 if cable else 36,
                product="page-turner-pro-se" if name == "white" else None, across=2880 if tile else 1920)
    if tile:
        fade(here / f"{name}.png", 0.16)
