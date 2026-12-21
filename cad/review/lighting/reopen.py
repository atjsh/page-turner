import hashlib
import json
import struct
from pathlib import Path

import bpy
import numpy as np

here = Path(__file__).resolve().parent
out = here.parents[1] / "out/lighting"
choices = json.loads((here / "choices.json").read_text())
reference = {}


def load(path):
    bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False)
    bpy.context.view_layer.update()
    return bpy.context.scene


def geometry(scene):
    results = {}
    for o in scene.objects:
        if "CAD name" not in o:
            continue
        mesh = o.data
        digest = hashlib.sha256()
        for items, key, size, dtype in [
            (mesh.vertices, "co", 3, np.float32),
            (mesh.loops, "vertex_index", 1, np.int32),
            (mesh.polygons, "loop_total", 1, np.int32),
        ]:
            data = np.empty(len(items) * size, dtype)
            items.foreach_get(key, data)
            digest.update(data)
        digest.update(np.ascontiguousarray(o.matrix_world, np.float32))
        results[o["CAD name"]] = (digest.hexdigest(), o.hide_render)
    assert len(results) == 76
    return results


def check(path):
    subject, variant = path.stem.split("-", 1)
    name = "board" if subject == "macro" else subject
    if name not in reference:
        original = load(out.parent / "review/scenes" / (name + ".blend"))
        reference[name] = geometry(original)
    scene = load(path)
    assert geometry(scene) == reference[name], path
    assert (
        scene.render.engine == "CYCLES"
        and abs(scene.unit_settings.scale_length - 0.001) < 1e-7
    )
    image = Path(bpy.path.abspath(scene.render.filepath)).resolve()
    target = (
        out / ("final" if variant == "pick" else "tests") / subject / (variant + ".png")
    )
    assert image == target, (image, target)
    with image.open("rb") as f:
        header = f.read(24)
        assert header[:8] == b"\x89PNG\r\n\x1a\n"
        size = struct.unpack(">II", header[16:])
    info = json.loads(image.with_suffix(".json").read_text())
    assert (
        size
        == (scene.render.resolution_x, scene.render.resolution_y)
        == tuple(info["size"])
    )
    if variant == "pick":
        assert info["options"] == choices[subject]
    assert info["view"] == scene.view_settings.view_transform == "AgX"
    assert (
        info["look"] == scene.view_settings.look
        and info["exposure"] == scene.view_settings.exposure
    )
    assert scene.cycles.samples == info["samples"] and scene.cycles.seed == info["seed"]
    assert (
        scene.cycles.use_denoising == info["denoise"]
        and not scene.cycles.use_adaptive_sampling
    )
    assert scene.camera.data.dof.use_dof == info["dof"]
    np.testing.assert_allclose(
        info["camera"], np.array(scene.camera.matrix_world), atol=0.00001
    )
    for img in bpy.data.images:
        if img.source == "FILE" and img.users and img.filepath:
            assert img.packed_file, img.name
    if subject == "clear":
        for part in (
            "Left plateau",
            "Right plateau",
            "Base",
            "Slider",
            "Collar",
            "Switch plate",
            "Sleeve",
        ):
            for m in scene.objects[part].data.materials:
                nodes = m.node_tree.nodes
                assert (
                    nodes["Principled BSDF"].inputs["Transmission Weight"].default_value
                    > 0.95
                )
                if part == "Slider":
                    assert "Diffuse slider" in m.name
    return {
        "scene": path.name,
        "image": image.relative_to(out).as_posix(),
        "size": size,
        "parts": 76,
    }


results = [check(p) for p in sorted((out / "scenes").glob("*.blend"))]
assert {row["scene"] for row in results} >= {s + "-pick.blend" for s in choices}
(out / "checks/reopened.json").write_text(json.dumps(results, indent=2) + "\n")
print(len(results), "scenes matched their original meshes and transforms")
