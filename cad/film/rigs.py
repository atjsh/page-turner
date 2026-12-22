"""One-time extraction of the original film rigs. Keep lights and finishes only."""

from pathlib import Path

import bpy

HERE = Path(__file__).resolve().parent
source = HERE.parent / "out/lighting/scenes"
dest = HERE / "rigs"
dest.mkdir(exist_ok=True)
for title in ("white-pick", "clear-pick", "beige-pick", "clear-soft"):
    bpy.ops.wm.open_mainfile(filepath=str(source / f"{title}.blend"), load_ui=False)
    sc = bpy.context.scene
    bpy.context.preferences.filepaths.save_version = 0
    for obj in list(sc.objects):
        if obj.type != "MESH" or obj.name == "Backdrop":
            continue
        if obj.name in ("Left plateau", "Slider"):
            role = "slider" if obj.name == "Slider" else "finish"
            mat = obj.data.materials[0]
            mat.use_fake_user = True
            sc[role + " material"] = mat.name
        bpy.data.objects.remove(obj, do_unlink=True)
    assert [o.name for o in sc.objects if o.type == "MESH"] == ["Backdrop"]
    bpy.data.orphans_purge(do_recursive=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(dest / f"{title}.blend"), compress=True)
