import csv
import json
import math
import struct
from pathlib import Path

import bmesh
import bpy
import numpy as np

root = Path(__file__).resolve().parents[2]
out = root / "cad/out/review"
names = (
    "beige",
    "white",
    "clear",
    "beige-rear",
    "white-rear",
    "clear-rear",
    "board",
    "exploded",
    "controls",
    "caps",
    "battery",
    "fastener",
    "switch",
    "switch-pressed",
)
with (root / "pcb/dimensions.csv").open() as f:
    dims = {row[0]: np.array(row[1:4], float) for row in list(csv.reader(f))[1:]}


def size(path):
    with path.open("rb") as fp:
        header = fp.read(24)
        assert header[:8] == b"\x89PNG\r\n\x1a\n"
        return struct.unpack(">II", header[-8:])


def coords(mesh):
    return np.array([v.co[:] for v in mesh.vertices])


def coil(ob, drop):
    v = coords(ob.data)
    v[:, 0] += 9.95
    theta = np.arctan2(v[:, 1], v[:, 0]) / math.tau
    h = 4.16 - drop
    turns = theta + np.rint((v[:, 2] + 0.68) / h * 7 - theta)
    radial = np.hypot(v[:, 0], v[:, 1]) - 1.88
    vertical = v[:, 2] + 0.68 - turns * h / 7
    assert np.max(np.abs(np.hypot(radial, vertical) - 0.07)) < 0.0001
    assert abs(turns.min()) < 0.0001 and abs(turns.max() - 7) < 0.0001


def inspect(name):
    blend = out / "scenes" / (name + ".blend")
    bpy.ops.wm.open_mainfile(filepath=str(blend), load_ui=False)
    sc = bpy.context.scene
    assert (
        sc.camera
        and sc.render.engine == "CYCLES"
        and sc.view_settings.view_transform == "AgX"
    )
    assert abs(sc.unit_settings.scale_length - 0.001) < 1e-7
    target = out / "images" / (name + ".png")
    assert Path(bpy.path.abspath(sc.render.filepath)).resolve() == target
    assert (sc.render.resolution_x, sc.render.resolution_y) == size(target)
    objs = {ob["CAD name"]: ob for ob in sc.objects if "CAD name" in ob}
    assert len(objs) == 76 and set(objs) == set(dims)
    for k, ob in objs.items():
        if k == "Pads":
            continue
        if name == "exploded" and k == "BT2":
            assert abs(ob.dimensions.z - 1.7) < 0.0001
            continue
        if k == "Return spring 0" and name == "switch-pressed":
            continue
        np.testing.assert_allclose(
            np.ptp(coords(ob.data), axis=0), dims[k], atol=0.0001, rtol=0, err_msg=k
        )
    for k in ("Crimp", "Gasket"):
        ob = objs[k]
        mesh = bmesh.new()
        mesh.from_mesh(ob.data)
        assert all(e.is_manifold for e in mesh.edges)
        assert len(mesh.verts) - len(mesh.edges) + len(mesh.faces) == 0
        assert not ob.ray_cast((0, 0, -10), (0, 0, 1))[0]
        mesh.free()
    rim = objs["Crimp"]
    assert abs(rim.ray_cast((0, 0, -5.28), (1, 0, 0))[1].x - 9.25) < 0.001
    if name.startswith("clear"):
        for k in (
            "Left plateau",
            "Right plateau",
            "Slider",
            "Base",
            "Collar",
            "Switch plate",
            "Sleeve",
        ):
            for mat in objs[k].data.materials:
                node = mat.node_tree.nodes["Principled BSDF"]
                assert node.inputs["Transmission Weight"].default_value > 0.95
                if k == "Slider":
                    assert "Diffuse slider" in mat.name
    if name.split("-")[0] in ("beige", "white", "clear"):
        assert all(not o.hide_render for o in objs.values())
        for i in (0, 1):
            assert (
                abs(
                    sc.objects["Backdrop"].location.z
                    - min(p[2] for p in objs["Foot " + str(i)].bound_box)
                )
                < 0.0001
            )
    drop = 2.8 if name == "switch-pressed" else 0
    if name.startswith("switch"):
        assert abs(objs["Whale stem 0"].location.z + drop) < 0.0001
    coil(objs["Return spring 0"], drop)
    packed = [im for im in bpy.data.images if im.source == "FILE" and im.users]
    assert len(packed) == 2 and all(im.packed_file for im in packed)
    return {
        "pixels": size(target),
        "samples": sc.cycles.samples,
        "packed": len(packed),
        "visible": sum(not ob.hide_render for ob in objs.values()),
    }


assert {f.stem for f in (out / "images").glob("*.png")} == set(names)
assert {f.stem for f in (out / "scenes").glob("*.blend")} == set(names)
for i in range(76):
    assert size(out / f"tiles/part_{i:03}.png") == (360, 240)
results = {n: inspect(n) for n in names}
with bpy.data.libraries.load(str(out / "materials.blend")) as (src, dst):
    assert len(src.materials) >= 35
    print(len(src.materials), "materials in library")
(out / "verify").mkdir(exist_ok=True)
(out / "verify/assembly.json").write_text(json.dumps(results, indent=2))
print("All scenes, images, springs, cell rims and part tiles checked")
