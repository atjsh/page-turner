"""Prepare assembled underside views for the battery access sheet."""

import sys
from pathlib import Path

WORK = Path(__file__).resolve().parents[3] / "var/single-cell/fit"
NAMES = ("CR2032", "CR2450")
if "--render" in sys.argv:
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "architecture/shape"))
    import numpy as np
    import render as r
    from mathutils import Matrix

    r.materials.update(
        {
            "tab": r.material("Lift tab", (0.98, 0.36, 0.03), 0.42),
            "board": r.material("Board", (0.024, 0.22, 0.165), 0.45),
            "nickel": r.material("Cell", (0.62, 0.69, 0.74), 0.46, 0.74),
            "foil": r.material("Insulation", (0.47, 0.69, 0.58), 0.32),
        }
    )
    r.scene.render.resolution_x = 3 * 930
    r.scene.render.resolution_y = len(NAMES) * 930
    r.scene.cycles.samples = 18
    r.camera.ortho_scale = 3 * 65
    rot = r.orientation((0.24, 0.33, -1), (-1, 0, -0.24))

    def render(kind):
        for i, name in enumerate(NAMES):
            with np.load(WORK / (name + kind + ".npz")) as raw:
                for key in raw.files:
                    label, mat, axis = key.split("|")
                    if axis != "v":
                        continue
                    mesh = r.bpy.data.meshes.new(label)
                    mesh.from_pydata(
                        raw[key].tolist(), [], raw[key[:-1] + "f"].tolist()
                    )
                    mesh.update()
                    mesh.materials.append(r.materials[mat])
                    mesh.shade_smooth()
                    mesh.set_sharp_from_angle(angle=0.5)
                    for col in range(3):
                        if label.startswith("end") and label != f"end{col}":
                            continue
                        if (col > 0 and label.startswith("remove ")) or (
                            col == 2 and label == "cell"
                        ):
                            continue
                        ob = r.bpy.data.objects.new(label, mesh)
                        r.scene.collection.objects.link(ob)
                        ob.matrix_world = (
                            Matrix.Translation(((col - 1) * 65, (0.5 - i) * 65, 0))
                            @ rot
                        )
                        ob.modifiers.new("Normals", "WEIGHTED_NORMAL").keep_sharp = True
        r.scene.render.filepath = str(WORK / (kind + ".png"))
        r.bpy.ops.render.render(write_still=True)

    render("service")
    for ob in list(r.scene.objects):
        if ob.type == "MESH":
            r.bpy.data.objects.remove(ob, do_unlink=True)
    rot = r.orientation((-0.92, 0.48, -1), (-1, 0, 0.92))
    render("lift")
elif __name__ == "__main__":
    from types import SimpleNamespace

    import lift
    import service as x

    for name in NAMES:
        fixed, b, v, d = x.shape(name)

        def mat(n):
            if n.startswith(("BT", "USB contacts", "Switch pins")):
                return "gold"
            if n in ("Sleeve", "Base", "Plate", "Collar") or n.startswith("Cap"):
                return "ivory"
            if n.startswith(("USB", "Nut", "Radio", "Screw")):
                return "metal"
            if n == "Insulation":
                return "foil"
            if n == "Board":
                return "board"
            if n.startswith(("Foot", "Shim", "Pad")):
                return "rubber"
            if n.startswith(("C", "Slider")):
                return "satin"
            return "black"

        parts = {n: (o, mat(n)) for n, o in fixed.items()}
        parts.update({"remove " + n: (o, mat(n)) for n, o in (b | v).items()})
        # Positive stamp for the access illustration only.
        z = d.bounding_box()[2]
        plus = x.box(4.5, 0.6, z - 0.1, z + 0.08) + x.box(0.6, 4.5, z - 0.1, z + 0.08)
        parts["cell"] = (d - plus, "nickel")
        x.t.meshes(SimpleNamespace(id=name + "service"), parts)
        fixed, d, strap, ends = lift.model(name, render=True)
        parts = {n: (o, mat(n)) for n, o in fixed.items()}
        parts["strap"] = (strap, "tab")
        for i, end in enumerate(ends):
            parts[f"end{i}"] = (end, "tab")
        parts["gauge"] = (d - x.shift(plus, y=-4, z=-lift.THICK), "nickel")
        x.t.meshes(SimpleNamespace(id=name + "lift"), parts)
