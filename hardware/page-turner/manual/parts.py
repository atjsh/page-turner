"""Parts of Prod2-TH for the drawings of the assembly guide. Two runs, from the repository root:

  blender -b -P hardware/page-turner/manual/parts.py    copies the bought parts out of page-turner.blend
  python hardware/page-turner/manual/parts.py           adds the hand-soldered board and the printed parts

The result is var/manual/page-turner.glb, which figures.toml draws from. The second run needs the
packages of ../enclosure/requirements.txt and kicad-cli.

Everything on the loose board is called "Board/...", with "Board/fine/..." for small detail.
"""

import sys

sys.dont_write_bytecode = True  # new files inside Blender.app break its signature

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


def assembly(*, both_faces=False):
    """The fitted board, purchased parts and prints for both the guide and the product page."""
    import check
    from case import BOARD, BOARD_TOP, TH, box, prism, union
    from common import components as leaded
    from common.cad import rect

    M = check.M
    footprints = TH.parts
    pads = {ref: {p.number: p for p in f.pads} for ref, f in footprints.items()}
    solids = {"Board/PCB": TH.solid(BOARD)}

    def under(q):
        """From a part that stands on z = 0 to one below the board."""
        return q.mirror((0, 0, 1)).translate((0, 0, BOARD))

    def plate(x, y, w, d, turn, h=0.03, r=0.12):
        return prism(rect(w, d, r=min(r, min(w, d) / 2 - 0.01)), 0, h).rotate((0, 0, turn)).translate((x, y, 0))

    def drop(x, y, w, d, turn, h):
        """Solder on a flat pad."""
        low, high = plate(x, y, w, d, turn, 0.02), plate(x, y, w * 0.55, d * 0.55, turn, 0.02)
        return (low + high.translate((0, 0, h))).hull()

    # Copper and joints. A joint is called by its part and pad, as on the board.
    for ref, f in footprints.items():
        for number, kind, x, y, w, d, turn, drill, *_ in f.pads:
            if kind == "np_thru_hole":
                continue
            name = f"{ref} {number}" if number else f"{ref} tab {x:.0f} {y:.0f}"
            joint = "Key joint" if ref in ("SW2", "SW3") else "Board/Joint"
            if kind == "thru_hole":
                hole, = drill
                ring = M.cylinder(0.03, w / 2, quality=40) - M.cylinder(1, hole / 2, quality=40).translate((0, 0, -0.5))
                ring = ring.translate((x, y, 0))
                solids[f"Board/fine/Pad {name}"] = under(ring) + ring.translate((0, 0, BOARD_TOP))
                wire, h = (0.6, 0.9) if ref == "R1" else (0.9, 1.0)
                solids[f"{joint} {name}"] = under(M.cylinder(h, w / 2, wire / 2 + 0.12, 40).translate((x, y, 0)))
            else:
                solids[f"Board/fine/Pad {name}"] = under(plate(x, y, w, d, turn))
                if ref == "A1":
                    side = np.sign(x - f.x)
                    a, b = f.x + side * f.fab[0][1], x + side * w / 2
                    wedge = [(a, 0), (b, 0), (b, 0.05), (a, 1.1)][:: int(side)]
                    wedge = check.along_y(wedge, y - 0.85, y + 0.85)
                    solids[f"{joint} {name}"] = under(wedge)
                elif not ref.startswith(("TP", "BT")):
                    high = 0.75
                    if ref == "SW1":
                        w, d, high = w * 0.9, d * 0.9, 0.35
                    solids[f"{joint} {name}"] = under(drop(x, y, w, d, turn, high))

    # Resistor: its leads are cut first and end inside the board.
    a, b = ((p.u, p.v, 0) for p in footprints["R1"].pads)
    leads, body, _ = leaded.axial(a, b, 6.3, 2.4, deep=1.0)
    solids["Board/R1 leads"], solids["Board/R1 body"] = under(footprints["R1"].place(leads)), under(footprints["R1"].place(body))
    bands = [leaded.between((x, a[1], 1.2), (x + 0.5, a[1], 1.2), 2.44, segments=32) for x in (-1.95, -1.05, -0.15, 0.75, 1.95)]
    solids["Board/fine/R1 bands"] = under(footprints["R1"].place(union(bands)))

    # Large capacitor, with the pale stripe of its minus side.
    x, y = -6.0, 0
    can = leaded.can((x, y, 0), (1, 0, 0), 5.0, 11.0)
    side = np.sign(pads["C1"]["2"].v)
    stripe = leaded.can((x, y, 0), (1, 0, 0), 5.06, 11.0) - leaded.between((x - 1, y, 2.5), (x + 12, y, 2.5), 5.0, segments=48)
    stripe ^= box(x + 1.7, x + 10.8, *sorted((y + side * 1.3, y + side * 4)), 2.0, 4.6)
    solids["Board/C1 body"], solids["Board/C1 stripe"] = under(footprints["C1"].place(can)), under(footprints["C1"].place(stripe))
    legs = []
    for n, s in (("1", -side), ("2", side)):
        pad = pads["C1"][n]
        px, py, w = pad.u, pad.v, pad.w
        legs.append(leaded.wire([(x + 0.3, y + s, 2.5), (x - 0.9, y + s, 2.5), (px + w / 2 - 0.2, py, 0.27), (px - w / 2 + 0.3, py, 0.27)], 0.5))
    solids["Board/C1 leads"] = under(footprints["C1"].place(union(legs)))

    # Small capacitor, lying on its face.
    lens = M.sphere(1, 48).scale((2.45, 2.75, 1.5)) ^ box(-3, 3, -3, 3, -1.25, 1.25)
    solids["Board/C2 body"] = under(footprints["C2"].place(lens.translate((-0.2, 0, 1.25))))
    legs = []
    for pad in footprints["C2"].pads:
        px, py, w, s = pad.u, pad.v, pad.w, np.sign(pad.v)
        legs.append(leaded.wire([(1.6, s, 1.25), (2.9, s * 1.1, 1.25), (px - w / 2 - 0.2, py, 1.0), (px - w / 2 + 0.5, py, 0.27), (px + w / 2 - 0.3, py, 0.27)], 0.5))
    solids["Board/C2 leads"] = under(footprints["C2"].place(union(legs)))

    # Transistor on its round back, legs bent down to the pads.
    solids["Board/Q1 body"] = under(footprints["Q1"].place(leaded.to92().rotate((-90, 0, 0)).translate((0, -2.4, 2.3))))
    legs = []
    for pad in footprints["Q1"].pads:
        at, px, py, d = pad.u / 2, pad.u, pad.v, pad.d
        legs.append(leaded.wire([(at, -2.2, 2.2), (at, -3.1, 2.2), (px, py + d / 2 - 0.1, 0.27), (px, py - d / 2 + 0.3, 0.27)], 0.48))
    solids["Board/Q1 leads"] = under(footprints["Q1"].place(union(legs)))

    # Battery holder, its wide + tab on pad 1, with solder over the ends of the tabs that stand out of the housing.
    holder = dict(zip(("Holder", "fine/Holder contacts"), leaded.cell_holder()))
    for n, shift, width in (("1", 0.45, 3.3), ("2", -2.25, 1.7)):
        pad = pads["BT1"][n]
        holder["Joint BT1 " + n] = drop(pad.u + shift, pad.v, width, pad.d - 0.3, 0, 0.5)
    for name, q in holder.items():
        solids[f"Board/{name}"] = under(footprints["BT1"].place(q))

    # Register the Blender groups by their housings. The right switch mesh
    # already faces -90°, and SW1's body with tabs is 0.12 forward of the origin.
    bought = glb.read(BOUGHT)
    names = {"SW1": "Board/fine/SW1", "SW1 lever": "Board/fine/SW1 lever",
             "M1.6 nut": "Nut", "M1.6 x 6 screw": "Screw"}
    for name in leaded.XIAO:
        group = "Board/" if name in ("XIAO board", "XIAO shield", "USB-C") else "Board/fine/"
        names[name] = group + name.replace("USB-C", "XIAO USB-C")
    if lost := names.keys() - bought.keys():
        sys.exit(f"page-turner.blend has no {', '.join(lost)}")
    parts = {names.get(n, n): q for n, q in bought.items() if n in names or n.startswith(("CR2032 ", "Left ", "Right "))}
    for ref, prefix, anchor in (("A1", ("XIAO ", "USB-C"), "XIAO board"), ("SW1", "SW1", "SW1"),
                                ("BT1", "CR2032", "CR2032 positive case"), ("SW2", "Left switch", "Left switch housing"),
                                ("SW3", "Right switch", "Right switch housing")):
        f = footprints[ref]
        origin = leaded.centre(bought[anchor]) * (1, 1, 0)
        angle = np.deg2rad(f.turn + (90 if ref == "SW3" else 0)) if ref in ("SW2", "SW3") else 0
        c, s = np.cos(angle), np.sin(angle)
        for n, (points, faces) in bought.items():
            if n.startswith(prefix) and names.get(n, n) in parts:
                q = (points - origin) @ [[c, s, 0], [-s, c, 0], [0, 0, 1]]
                parts[names.get(n, n)] = q + (f.x, f.y - (0.12 if ref == "SW1" else 0), 0), faces
    for name, stl in {"Frame": "prod2-th-frame", "Base": "base", "Slider 1": "slider-1", "Slider 2": "slider-2", "Slider 3": "slider-3"}.items():
        solids[name] = check.stl(stl)
    # A toothpick at the gap between the nut and the wall of its slot.
    tip, way = np.array((0.1, 16.9, -5.2)), np.array((0.5, -0.35, 0.79))
    stick = leaded.between(tip, tip + way * 5, 0.3, 1.8, 24) + leaded.between(tip + way * 5, tip + way * 55, 1.8)
    solids["Toothpick"] = stick
    for name, q in solids.items():
        mesh = q.to_mesh()
        parts[name] = np.array(mesh.vert_properties[:, :3]), np.array(mesh.tri_verts)

    # The nut and the screw where the case has them.
    fitted = check.assemble("prod2-th", 1.25)
    for name in ("Nut", "Screw"):
        points, faces = parts[name]
        shift = fitted[name].bounding_box()[4] - points[:, 1].max()
        parts[name] = points + (0, shift, 0), faces

    # The guide draws the underside. The web viewer can turn the board over.
    top, parts["Board/fine/Letters"] = TH.letters(OUT / "text.stl", BOARD)
    if both_faces:
        parts["Board/Letters"] = top
    return parts


def build():
    parts = assembly()
    glb.write(OUT / "page-turner.glb", parts)
    for name, (points, _) in parts.items():
        print(f"{name:28}", points.min(0).round(2), points.max(0).round(2))


if __name__ == "__main__":
    copy() if "bpy" in sys.modules else build()
