"""Load the measured assembly into an empty studio without bringing in its lights."""

import csv
from pathlib import Path

import bpy

MODEL = Path(__file__).resolve().parents[2] / "hardware/enclosure"
with (MODEL / "dimensions.csv").open() as f:
    ROWS = list(csv.DictReader(f))
FLOOR = min(float(row["Min Z"]) for row in ROWS)
FINISHED = {"Left keycap", "Right keycap", "Frame", "Base"}


def bind(scene):
    assert not any("CAD name" in ob for ob in scene.objects)
    with bpy.data.libraries.load(str(MODEL / "page-turner.blend")) as (src, dst):
        dst.objects = sorted(src.objects)
    inventory = {obj.name for obj in dst.objects}
    for obj in dst.objects:
        assert obj["CAD name"] == obj.name
        if obj.name in FINISHED or obj.name == "Slider":
            role = "slider" if obj.name == "Slider" else "finish"
            obj.data.materials[0] = bpy.data.materials[scene[role + " material"]]
        scene.collection.objects.link(obj)
    scene.objects["Backdrop"].location.z = FLOOR - 0.01
    assert {ob.name for ob in scene.objects if ob.type == "MESH"} == inventory | {
        "Backdrop"
    }
