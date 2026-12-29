"""Parts of Prod2-TH for the drawings of the assembly guide. Two runs, from the repository root:

  blender -b -P hardware/page-turner/manual/parts.py    copies the bought parts out of page-turner.blend
  python hardware/page-turner/manual/parts.py           adds the hand-soldered board and the printed parts

The result is var/manual/page-turner.glb, which figures.toml draws from. The second run needs the
packages of ../enclosure/requirements.txt and kicad-cli.

Everything on the loose board is called "Board/...", with "Board/fine/..." for small detail.
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

import re
import shutil
import subprocess
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE.parents[1]), str(HERE.parent / "enclosure")]
from common import glb

OUT = ROOT / "var/manual"
BOUGHT = OUT / "page-turner-blend.glb"


def copy():
    import bpy

    bpy.ops.wm.open_mainfile(
        filepath=str(HERE.parent / "enclosure/page-turner.blend"), load_ui=False
    )
    graph, parts = bpy.context.evaluated_depsgraph_get(), {}
    for ob in bpy.context.scene.objects:
        if ob.type != "MESH":
            continue
        mesh = bpy.data.meshes.new_from_object(ob.evaluated_get(graph), depsgraph=graph)
        mesh.transform(ob.matrix_world)
        mesh.calc_loop_triangles()
        points = np.empty(len(mesh.vertices) * 3, "f4")
        mesh.vertices.foreach_get("co", points)
        corners = np.empty(len(mesh.loop_triangles) * 3, "i4")
        mesh.loop_triangles.foreach_get("vertices", corners)
        parts[ob.name] = points.reshape(-1, 3), corners.reshape(-1, 3)
    glb.write(BOUGHT, parts)


def build():
    import check
    from case import BOARD, BOARD_TOP, C, NUT_FACE, NUT_SLOT, SCREW_X, box, prism, rod, union
    from common import components as leaded
    from common.cad import rect

    M = check.M
    board, footprints = check.load("prod2-th")
    pads = {
        ref: {p[0]: p[2:] for p in f[4] if p[1] != "np_thru_hole"}
        for ref, f in footprints.items()
    }
    solids = {"Board/PCB": board}

    def under(q):
        """From a part that stands on z = 0 to one below the board."""
        return q.mirror((0, 0, 1)).translate((0, 0, BOARD))

    def plate(x, y, w, d, turn, h=0.03, r=0.12):
        return prism(rect(w, d, r=min(r, min(w, d) / 2 - 0.01)), 0, h).rotate((0, 0, turn)).translate((x, y, 0))

    def drop(x, y, w, d, turn, h):
        """Solder on a flat pad."""
        low, high = plate(x, y, w, d, turn, 0.02), plate(x, y, w * 0.55, d * 0.55, turn, 0.02)
        return (low + high.translate((0, 0, h))).hull()

    def cone(x, y, d, wire, h):
        """Solder round a lead in a hole."""
        return M.cylinder(h, d / 2, wire / 2 + 0.12, 40).translate((x, y, 0))

    # Copper and joints. A joint is called by its part and pad, as on the board.
    for ref, f in footprints.items():
        for number, kind, x, y, w, d, turn in f[4]:
            if kind == "np_thru_hole":
                continue
            name = f"{ref} {number}" if number else f"{ref} tab {x:.0f} {y:.0f}"
            joint = "Key joint" if ref in ("SW2", "SW3") else "Board/Joint"
            if kind == "thru_hole":
                hole = {"R1": 0.9}.get(ref, 1.3)
                ring = M.cylinder(0.03, w / 2, quality=40) - M.cylinder(1, hole / 2, quality=40).translate((0, 0, -0.5))
                ring = ring.translate((x, y, 0))
                solids[f"Board/fine/Pad {name}"] = under(ring) + ring.translate((0, 0, BOARD_TOP))
                wire = 0.6 if ref == "R1" else 0.9
                solids[f"{joint} {name}"] = under(cone(x, y, w, wire, 0.9 if ref == "R1" else 1.0))
            else:
                solids[f"Board/fine/Pad {name}"] = under(plate(x, y, w, d, turn))
                if ref == "A1":
                    side = np.sign(x - f[1])
                    a, b = f[1] + side * 8.89, x + side * w / 2
                    wedge = [(a, 0), (b, 0), (b, 0.05), (a, 1.1)][:: int(side)]
                    wedge = check.along_y(wedge, y - 0.85, y + 0.85)
                    solids[f"{joint} {name}"] = under(wedge)
                elif not ref.startswith(("TP", "BT")):
                    high = 0.75
                    if ref == "SW1":
                        w, d, high = w * 0.9, d * 0.9, 0.35
                    solids[f"{joint} {name}"] = under(drop(x, y, w, d, turn, high))

    # Resistor: its leads are cut first and end inside the board.
    a, b = ((*pads["R1"][n][:2], 0) for n in "12")
    leads, body, _ = leaded.axial(a, b, 6.3, 2.4, deep=1.0)
    solids["Board/R1 leads"], solids["Board/R1 body"] = under(leads), under(body)
    bands = [leaded.between((x, a[1], 1.2), (x + 0.5, a[1], 1.2), 2.44, segments=32) for x in (10.9, 11.8, 12.7, 13.6, 14.8)]
    solids["Board/fine/R1 bands"] = under(union(bands))

    # Large capacitor, with the pale stripe of its minus side.
    x, y = footprints["C1"][1] - 6.0, footprints["C1"][2]
    can = leaded.can((x, y, 0), (1, 0, 0), 5.0, 11.0)
    side = np.sign(pads["C1"]["2"][1] - y)
    stripe = leaded.can((x, y, 0), (1, 0, 0), 5.06, 11.0) - leaded.between((x - 1, y, 2.5), (x + 12, y, 2.5), 5.0, segments=48)
    stripe ^= box(x + 1.7, x + 10.8, *sorted((y + side * 1.3, y + side * 4)), 2.0, 4.6)
    solids["Board/C1 body"], solids["Board/C1 stripe"] = under(can), under(stripe)
    legs = []
    for n, s in (("1", -side), ("2", side)):
        px, py, w, *_ = pads["C1"][n]
        legs.append(leaded.wire([(x + 0.3, y + s, 2.5), (x - 0.9, y + s, 2.5), (px + w / 2 - 0.2, py, 0.27), (px - w / 2 + 0.3, py, 0.27)], 0.5))
    solids["Board/C1 leads"] = under(union(legs))

    # Small capacitor, lying on its face.
    x, y = footprints["C2"][1:3]
    lens = M.sphere(1, 48).scale((2.45, 2.75, 1.5)) ^ box(-3, 3, -3, 3, -1.25, 1.25)
    solids["Board/C2 body"] = under(lens.translate((x - 0.2, y, 1.25)))
    legs = []
    for n in "12":
        px, py, w, *_ = pads["C2"][n]
        s = np.sign(py - y)
        legs.append(leaded.wire([(x + 1.6, y + s * 1.0, 1.25), (x + 2.9, y + s * 1.1, 1.25), (px - w / 2 - 0.2, py, 1.0), (px - w / 2 + 0.5, py, 0.27), (px + w / 2 - 0.3, py, 0.27)], 0.5))
    solids["Board/C2 leads"] = under(union(legs))

    # Transistor on its round back, legs bent down to the pads.
    x, y = footprints["Q1"][1:3]
    solids["Board/Q1 body"] = under(leaded.to92().rotate((-90, 0, 0)).translate((x, y - 2.4, 2.3)))
    legs = []
    for px, py, w, d, _ in pads["Q1"].values():
        at = x + (px - x) / 2
        legs.append(leaded.wire([(at, y - 2.2, 2.2), (at, y - 3.1, 2.2), (px, py + d / 2 - 0.1, 0.27), (px, py - d / 2 + 0.3, 0.27)], 0.48))
    solids["Board/Q1 leads"] = under(union(legs))

    # Battery holder, its wide + tab on pad 1, with solder over the ends of the tabs that stand out of the housing.
    x, y, turn = footprints["BT1"][1:4]
    holder = dict(zip(("Holder", "fine/Holder contacts"), leaded.cell_holder()))
    holder |= {"Joint BT1 1": drop(13.95, 0, 3.3, 3.5, 0, 0.5), "Joint BT1 2": drop(-12.05, 0, 1.7, 2.5, 0, 0.5)}
    for name, q in holder.items():
        solids[f"Board/{name}"] = under(q.rotate((0, 0, turn)).translate((x, y, 0)))

    # The bought parts, by their names in the .blend.
    names = {
        "XIAO board": "Board/XIAO board",
        "XIAO shield": "Board/XIAO shield",
        "XIAO pads": "Board/fine/XIAO pads",
        "XIAO antenna": "Board/fine/XIAO antenna",
        "XIAO small parts": "Board/fine/XIAO small parts",
        "USB-C": "Board/XIAO USB-C",
        "USB-C tongue": "Board/fine/XIAO USB-C tongue",
        "USB-C contacts": "Board/fine/XIAO USB-C contacts",
        "SW1": "Board/fine/SW1",
        "SW1 lever": "Board/fine/SW1 lever",
        "M1.6 nut": "Nut",
        "M1.6 x 6 screw": "Screw",
    }
    kept = ("CR2032 ", "Left ", "Right ")
    bought = glb.read(BOUGHT)
    if lost := [name for name in names if name not in bought]:
        sys.exit(f"page-turner.blend has no {', '.join(lost)}")
    parts = {
        names.get(name, name): part
        for name, part in bought.items()
        if name in names or name.startswith(kept)
    }
    for name, stl in {"Frame": "prod2-th-frame", "Base": "base", "Slider 1": "slider-1", "Slider 2": "slider-2", "Slider 3": "slider-3"}.items():
        solids[name] = check.stl(stl)
    for name, q in solids.items():
        mesh = q.to_mesh()
        parts[name] = np.array(mesh.vert_properties[:, :3]), np.array(mesh.tri_verts)

    # The nut and the screw where the case has them.
    fitted = check.assemble("prod2-th", 1.25)
    for name in ("Nut", "Screw"):
        points, faces = parts[name]
        shift = fitted[name].bounding_box()[4] - points[:, 1].max()
        parts[name] = points + (0, shift, 0), faces

    # The opening of the slot for the nut, which the drawing fills with grey.
    x, X, y, Y = -SCREW_X - NUT_SLOT / 2, -SCREW_X + NUT_SLOT / 2, NUT_FACE - 1.90, NUT_FACE
    parts["Slot"] = np.array([(x, y, -5.72), (X, y, -5.72), (X, Y, -5.72), (x, Y, -5.72)]), np.array([(0, 1, 2), (0, 2, 3)])

    # The letters on the underside, from KiCad.
    kicad = shutil.which("kicad-cli") or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
    text = OUT / "text.stl"
    command = [kicad, "pcb", "export", "stl", "--no-components", "--no-board-body", "--include-silkscreen", "-f", "-o", text]
    subprocess.run([*command, HERE.parent / "pcb/prod2-th/prod2-th.kicad_pcb"], check=True, capture_output=True)
    points = np.array(re.findall(r"vertex +(\S+) +(\S+) +(\S+)", text.read_text()), float).reshape(-1, 3, 3)
    text.unlink()
    points = points[points[:, 0, 2] < 0.5] * (1, 1, 0) + (-120, 90, BOARD - 0.02)
    parts["Board/fine/Letters"] = points.reshape(-1, 3), np.arange(len(points) * 3).reshape(-1, 3)
    glb.write(OUT / "page-turner.glb", parts)
    for name, (points, _) in parts.items():
        print(f"{name:28}", points.min(0).round(2), points.max(0).round(2))


if __name__ == "__main__":
    copy() if "bpy" in sys.modules else build()
