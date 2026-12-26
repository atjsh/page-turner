"""Load the measured assembly into an empty studio without bringing in its lights."""

import csv
from pathlib import Path

import bpy

MODEL = Path(__file__).resolve().parents[2] / "hardware/enclosure"
with (MODEL / "dimensions.csv").open() as f:
    INVENTORY = {row["Part"] for row in csv.DictReader(f)}
FINISHED = {"Left plateau", "Right plateau", "Sleeve", "Collar", "Switch plate", "Base"}


def source(finish):
    return MODEL / (("page-turner" if finish == "beige" else finish) + ".blend")


def bind(scene, finish):
    assert not any("CAD name" in ob for ob in scene.objects)
    with bpy.data.libraries.load(str(source(finish))) as (_src, dst):
        dst.objects = sorted(INVENTORY)
    for obj in dst.objects:
        assert obj["CAD name"] == obj.name
        if obj.name in FINISHED or obj.name == "Slider":
            role = "slider" if obj.name == "Slider" else "finish"
            obj.data.materials[0] = bpy.data.materials[scene[role + " material"]]
        scene.collection.objects.link(obj)
    assert {ob.name for ob in scene.objects if ob.type == "MESH"} == INVENTORY | {
        "Backdrop"
    }
