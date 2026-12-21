import json
from pathlib import Path

import bpy

out = Path(__file__).resolve().parents[3] / "cad/out/review/verify"
out.mkdir(exist_ok=True, parents=True)
records = {}
for name, w, h in [("dvd", 448, 384), ("smd", 320, 224)]:
    folder = out.parent / name
    bpy.ops.wm.open_mainfile(filepath=str(folder / "study.blend"), load_ui=False)
    sc = bpy.context.scene
    assert (sc.render.resolution_x, sc.render.resolution_y) == (
        w,
        h,
    ) and sc.render.resolution_percentage == 100
    assert sc.render.engine == "CYCLES"
    assert not sc.cycles.use_denoising
    assert not [
        im.name for im in bpy.data.images if im.source == "FILE" and im.users > 0
    ]
    if sc.compositing_node_group:
        assert not [
            node for node in sc.compositing_node_group.nodes if node.type == "IMAGE"
        ]
    exr = bpy.data.images.load(str(folder / "render.exr"))
    assert exr.is_float and tuple(exr.size) == (w, h)
    records[name] = {
        "meshes": sum(item.type == "MESH" for item in sc.objects),
        "samples": sc.cycles.samples,
        "camera": sc.camera.data.type,
        "denoising": sc.cycles.use_denoising,
        "EXR linear": exr.colorspace_settings.name,
    }
    print(name, records[name], flush=True)
    sc.cycles.device = "CPU"
    sc.cycles.use_denoising = True
    sc.render.filepath = str(out / (name + "-denoised.png"))
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_depth = "8"
    bpy.ops.render.render(write_still=True)
(out / "scene-check.json").write_text(json.dumps(records, indent=2))
