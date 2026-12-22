"""Detailed Stacked rib comparison. Run in validation Python with Blender available."""

import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[2] / "var/architecture/shape"
sys.path.insert(0, str(HERE))
# Projected center of the first trial’s exposed switch pixels in mm.
CX, CY = 10.675, 2.2
TRIALS = ["first", "extended"]


def render():
    import numpy as np
    import render as r
    from mathutils import Matrix

    r.scene.cycles.samples = 20
    r.scene.render.resolution_x = 930
    r.scene.render.resolution_y = 600
    amber = r.material("Exposed switch", (1.0, 0.09, 0.004), 0.4)
    # A camera-ray material makes the switch legible in shadow without
    # illuminating nearby surfaces or changing the geometry.
    nodes = amber.node_tree.nodes
    links = amber.node_tree.links
    light = nodes.new("ShaderNodeLightPath")
    glow = nodes.new("ShaderNodeEmission")
    glow.inputs[0].default_value = (1.0, 0.09, 0.004, 1.0)
    glow.inputs[1].default_value = 2.0
    blend = nodes.new("ShaderNodeMixShader")
    links.new(light.outputs["Is Camera Ray"], blend.inputs[0])
    links.new(nodes["Principled BSDF"].outputs[0], blend.inputs[1])
    links.new(glow.outputs[0], blend.inputs[2])
    links.new(blend.outputs[0], nodes["Material Output"].inputs[0])
    teal = r.material("Plate", (0.035, 0.32, 0.33), 0.4)
    for trial in TRIALS + ["wide"]:
        for ob in list(r.scene.objects):
            if ob.type == "MESH":
                r.bpy.data.objects.remove(ob, do_unlink=True)
        with np.load(WORK / f"shield-{trial}.npz") as data:
            for key in data.files:
                name, color, kind = key.split("|")
                if kind != "v":
                    continue
                mesh = r.bpy.data.meshes.new(name)
                mesh.from_pydata(data[key].tolist(), [], data[key[:-1] + "f"].tolist())
                mesh.update()
                mat = (
                    amber
                    if color in ("blue", "lid", "stem")
                    else teal
                    if name == "Plate"
                    else r.materials[color]
                )
                mesh.materials.append(mat)
                mesh.shade_smooth()
                mesh.set_sharp_from_angle(angle=0.5)
                obj = r.bpy.data.objects.new(name, mesh)
                r.scene.collection.objects.link(obj)
                obj.modifiers.new("Normals", "WEIGHTED_NORMAL").keep_sharp = True
        frames = [("body", 73, 0, -2.4), ("seam", 9, CX, CY), ("plate", 46, 0, 1.6)]
        if trial == "wide":
            frames = [("body", 75, 0, -0.75), ("lip", 53, 0, 0)]
        for tag, w, x, y in frames:
            plate = tag == "plate"
            rot = (
                r.orientation((0.46, 1, 0.51), (-1, 0.46, 0))
                if plate
                else r.orientation((1, 1, 0.55), (-1, 1, 0))
            )
            if tag == "lip":
                rot = r.orientation((1, 0.38, -0.80), (-0.38, 1, 0))
            for ob in r.scene.objects:
                if ob.type != "MESH":
                    continue
                ob.hide_render = plate and ob.name != "Plate"
                if tag == "lip":
                    ob.hide_render = ob.name != "Cap 0"
                    ob.matrix_world = rot @ Matrix.Translation((15, 0, -6.0))
                    continue
                dz = -3.05 if ob.name in ["Cap 1", "Brown plunger 1"] else 0.0
                ob.matrix_world = (
                    Matrix.Translation((-x, -y, 0))
                    @ rot
                    @ Matrix.Translation((0, 0, dz))
                )
            r.camera.ortho_scale = w
            r.scene.render.filepath = str(WORK / f"shield-{trial}-{tag}.png")
            r.bpy.ops.render.render(write_still=True)


def build():
    from types import SimpleNamespace

    import study as t
    from angles import extended

    WORK.mkdir(exist_ok=True, parents=True)
    c = next(c for c in t.variants() if c.body == "stacked")
    parts = t.model(c)
    for trial, objects in zip(TRIALS, [parts, extended(parts)], strict=True):
        t.meshes(SimpleNamespace(id="shield-" + trial), objects)
    wide = next(c for c in t.variants() if c.id == "wide-tall-half")
    t.meshes(SimpleNamespace(id="shield-wide"), extended(t.model(wide)))
    exe = os.getenv(
        "BLENDER",
        "/Applications/Blender.app/Contents/MacOS/Blender"
        if sys.platform == "darwin"
        else "blender",
    )
    subprocess.run(
        [
            exe,
            "-b",
            "--factory-startup",
            "--python-exit-code",
            "1",
            "-P",
            str(Path(__file__).resolve()),
            "--",
            "--render",
        ],
        check=True,
    )


def compose():
    import csv

    import plates as p
    from reportlab.lib.colors import HexColor

    with (HERE / "angles.csv").open() as f:
        areas = {
            (r["case"], r["shield"]): float(r["left_mm2"])
            for r in csv.DictReader(f)
            if float(r["x"]) == 1 and float(r["z"]) == 0.55
        }
    assert areas["wide-tall-half", "extended"] == 0
    path = WORK / "extended.pdf"
    p.height = h = 904
    p.pdf = pdf = p.canvas.Canvas(str(path), pagesize=(1040, h), invariant=1)
    pdf.setFillColor(HexColor(p.PAPER))
    pdf.rect(0, 0, 1040, h, stroke=0, fill=1)
    p.label(32, 29, "PAGE TURNER    /    SWITCH CONCEALMENT", 10, True, p.TEAL)
    p.label(1008, 29, "LEFT KEY DOWN    /    3.05 mm", 10, True, p.TEAL, "right")
    p.rule(42)
    p.label(30, 78, "How the stepped ribs hide the switch", 24, True)
    p.label(
        30,
        100,
        "Stacked body     44 × 36.5 × 26.6 mm      /      View from the slider corner at 21.25° elevation      /      Orange marks the exposed switch.",
        11.5,
        False,
        p.MUTED,
    )
    p.rule(115)
    xs = [187, 520, 851]

    def show(trial, tag, x, y, w=310):
        source = WORK / f"shield-{trial}-{tag}.png"
        wh = w * 600 / 930
        pdf.drawImage(str(source), x - w / 2, h - y - wh / 2, w, wh, mask="auto")

    def title(x, y, txt, color=p.INK):
        p.label(x, y, txt, 12.7, True, color, "mid")

    for i, trial in enumerate(TRIALS):
        cy = 248 + i * 240
        a = areas["stacked-original", trial]
        title(
            xs[0], cy - 107, ["First trial", "Extended trial"][i], [p.COPPER, p.TEAL][i]
        )
        title(
            xs[1],
            cy - 107,
            f"{a:.4f} mm² exposed" if a else "No switch pixels detected",
            [p.COPPER, p.TEAL][i],
        )
        title(xs[2], cy - 107, ["Four short ribs", "Four stepped ribs"][i])
        for x, tag in zip(xs, ["body", "seam", "plate"], strict=True):
            show(trial, tag, x, cy)
        pdf.setStrokeColor(HexColor(p.COPPER if i == 0 else p.TEAL))
        pdf.setLineWidth(1.2)
        x = xs[0] + CX * 310 / 73
        y = cy - (CY + 2.4) * 310 / 73
        pdf.rect(
            x - 4.5 * 310 / 73,
            h - y - 900 / 73,
            9 * 310 / 73,
            1800 / 73,
            stroke=1,
            fill=0,
        )
        p.rule(cy + 108)
    p.label(30, 625, "The same plate fits the wider keys", 16, True)
    p.label(
        30,
        646,
        "Wide + tall     59.06 × 36.5 × 23.2 mm      /      Half pad growth      /      Extended trial",
        11.5,
        False,
        p.MUTED,
    )
    show("wide", "body", xs[0], 746, 318.5)
    show("wide", "lip", xs[1], 750, 285)
    p.label(705, 689, "Under the keycap", 13, True, p.TEAL)
    for i, txt in enumerate(
        [
            "The inner lip moves with the key.",
            "It enters the slot between the switches",
            "while the four ribs stay on the plate.",
            "",
            "The wider keys keep the same inner",
            "edge and 19.9 mm switch spacing.",
        ]
    ):
        p.label(705, 716 + i * 17, txt, 11.8, False, p.INK)
    p.rule(851)
    p.label(
        30,
        875,
        "Assembled views share one scale. The close-ups show the boxed 9 mm width. Teal identifies the plate. Colors are for inspection.",
        11,
        False,
        p.MUTED,
    )
    p.label(
        30,
        892,
        "Projected areas use a 0.05 mm sampling grid. Other angles and tilted key presses still need physical checks.",
        10.5,
        False,
        p.MUTED,
    )
    pdf.showPage()
    pdf.save()
    subprocess.run(
        [
            "pdftoppm",
            "-scale-to-x",
            "2080",
            "-scale-to-y",
            "-1",
            "-singlefile",
            "-png",
            str(path),
            str(HERE / "extended"),
        ],
        check=True,
    )


if __name__ == "__main__":
    if "--render" in sys.argv:
        sys.dont_write_bytecode = True
        render()
    else:
        if "--compose" not in sys.argv:
            build()
        compose()
