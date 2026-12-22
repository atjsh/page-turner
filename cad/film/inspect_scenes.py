import hashlib
import json
import sys
from pathlib import Path

import bpy
import numpy as np

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
from assembly import INVENTORY, MANIFEST, source
from timing import photos, views

root = here.parent / "out"
out = root / "cr2032-launch"
reference = {}
taps = {240: 0, 293: 1, 341: 0, 363: 1}
parts = ("Left plateau", "Right plateau")


def load(path):
    bpy.ops.wm.open_mainfile(filepath=str(path), load_ui=False)
    bpy.context.view_layer.update()
    return bpy.context.scene


def coords(mesh):
    data = np.empty(len(mesh.vertices) * 3, np.float32)
    mesh.vertices.foreach_get("co", data)
    return data.reshape(-1, 3)


def assembly(scene):
    meshes = {}
    for ob in scene.objects:
        if "CAD name" not in ob:
            continue
        m = ob.data
        checksum = hashlib.sha256(coords(m))
        for block, attr in ((m.loops, "vertex_index"), (m.polygons, "loop_total")):
            data = np.empty(len(block), np.int32)
            block.foreach_get(attr, data)
            checksum.update(data)
        meshes[ob.name] = (
            checksum.hexdigest(),
            ob.hide_render,
            np.array(ob.matrix_world),
        )
    assert meshes.keys() == INVENTORY
    assert scene["board_digest"] == MANIFEST["board_digest"]
    return meshes


def depth(f, j):
    return next(
        (
            k
            for t, i in taps.items()
            if i == j
            for g, k in enumerate((1.4, 2.8, 2.8, 1.4), t - 1)
            if f == g
        ),
        0,
    )


def check(title, v, photo=False):
    if v.finish not in reference:
        reference[v.finish] = assembly(load(source(v.finish)))
    ref = reference[v.finish]
    scene = load(out / "scenes" / (title + ".blend"))
    scene.frame_set(v.start)
    objs = scene.objects
    meshes = assembly(scene)
    assert meshes.keys() == ref.keys()
    for key, data in meshes.items():
        assert data[:2] == ref[key][:2], (title, key)
    assert (scene.frame_start, scene.frame_end) == (v.start, v.end)
    assert scene.render.engine == "CYCLES" and scene.render.fps == 24
    assert (
        abs(scene.unit_settings.scale_length - 0.001) < 1e-7
        and not scene.render.use_motion_blur
    )
    assert (
        scene.view_settings.view_transform == "AgX"
        and abs(scene.view_settings.exposure + 0.05) < 1e-5
    )
    assert scene.view_settings.look == "AgX - Medium High Contrast"
    assert (scene.render.resolution_x, scene.render.resolution_y) == (
        (1920, 1280) if photo else (1280, 720)
    )
    assert (
        scene.camera.data.lens == 94
        and scene.camera.data.sensor_width == 36
        and not scene.camera.data.dof.use_dof
    )
    lights = [o for o in objs if o.type == "LIGHT"]
    assert len(lights) == 5 and all(o.location.length > 50 for o in lights)
    files = [im for im in bpy.data.images if im.source == "FILE"]
    assert files and all(im.packed_file for im in files), title
    assert not bpy.data.libraries
    error = 0
    strokes = []
    for f in range(v.start, v.end + 1):
        scene.frame_set(f)
        graph = bpy.context.evaluated_depsgraph_get()
        camera = scene.camera.matrix_world
        loc, aim = v.camera(f)
        direction = np.subtract(aim, loc)
        np.testing.assert_allclose(camera.translation, loc, atol=0.0002)
        np.testing.assert_allclose(
            np.array(camera)[:3, 2],
            -direction / np.linalg.norm(direction),
            atol=0.00001,
        )
        assert abs(camera[2][0]) < 1e-5
        for key, (_, _, matrix) in ref.items():
            desired = matrix.copy()
            for j in range(2):
                if key in (parts[j], f"Whale stem {j}"):
                    desired[2, 3] -= depth(f, j)
            assert np.allclose(objs[key].matrix_world, desired, atol=0.00001), (
                title,
                key,
                f,
            )
        for j in (0, 1):
            coil = objs[f"Return spring {j}"]
            if not coil.data.shape_keys:
                continue
            rest = coords(coil.data).astype(float)
            expected = rest.copy()
            p = rest[:, 0] + (9.95 if j == 0 else -9.95)
            a = np.arctan2(rest[:, 1], p) / (2 * np.pi) - j * 0.5
            turns = a + np.rint((rest[:, 2] + 0.68) * 7 / 4.16 - a)
            assert abs(turns.min()) < 1e-4 and abs(turns.max() - 7) < 1e-4
            expected[:, 2] -= depth(f, j) * turns / 7
            measured = coords(coil.evaluated_get(graph).data)
            error = max(error, float(abs(measured - expected).max()))
            assert error < 1e-5, (title, f, j, error)
        if f in taps:
            strokes.append(f)
    return {
        "name": title,
        "frames": v.end - v.start + 1,
        "finish": v.finish,
        "parts": len(meshes),
        "packed_files": [i.name for i in files],
        "bottom_frames": strokes,
        "spring_max_mm": error,
        "samples": scene.cycles.samples,
    }


def main():
    results = [check(f"shot-{j:02}", v) for j, v in enumerate(views, 1)]
    assert sum(r["frames"] for r in results) == 480
    assert [f for r in results for f in r["bottom_frames"]] == list(taps)
    bounds = {
        i: np.array(
            json.loads((out / f"work/geometry/shot-{i:02}.json").read_text())[
                "silhouette"
            ]
        )
        for i in range(1, 15)
    }
    for i in (3, 4, 5, 6, 7, 8, 9, 10, 13, 14):
        assert abs(bounds[i][::2].mean() - 640) < 1
    for i, j in ((4, 5), (5, 6), (3, 13), (2, 11)):
        assert abs(bounds[i] - bounds[j]).max() <= 1
    delta = abs(np.diff(bounds[7][::2]) - np.diff(bounds[8][::2])).item()
    assert delta <= 2
    assert np.max(abs(bounds[14][:2] + bounds[14][2:] - [1280, 720])) <= 2
    if "--film-only" not in sys.argv:
        results.extend(check(name, v, True) for name, v in photos.items())
        (out / "checks").mkdir(exist_ok=True)
        (out / "checks/geometry.json").write_text(
            json.dumps({"width_delta_px": delta, "scenes": results}, indent=2) + "\n"
        )
    print(
        f"{len(results)} packed scenes, {len(INVENTORY)} parts, 480 frames, four taps, width change {delta:.3f} px"
    )


if __name__ == "__main__":
    main()
