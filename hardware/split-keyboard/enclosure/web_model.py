"""Split Keyboard web assembly. In this directory run
python web_model.py > model.npz
blender -b -P web_model.py -- model.npz [output-directory]
The first pass needs manifold3d. Blender only reads vertex and triangle arrays.
"""

import sys

sys.dont_write_bytecode = True
import csv
import json
import math
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
PUBLIC = HERE.parents[2] / "apps/website/public"
NYLON = "White nylon"
STEEL = "Steel"


def prepare():
    import caps
    import case
    import covers
    import fittings
    import outlet
    from geometry import (
        C,
        D,
        F,
        H,
        S,
        U,
        axis,
        box,
        cyl,
        post,
        rects,
        rows,
        stab,
        union,
        world,
    )

    # Keep transforms on instances. Local z follows the key normal or the desk normal.
    pitch = np.array([[1, 0, 0], [0, C, -S], [0, S, C]])
    nodes = []
    geometry = {}
    layout = {}
    dimensions = []

    def add(name, tag, shape, solids, origin=(0, 0, 0), turn=0, tilt=True, **fields):
        if shape not in layout:
            layout[shape] = []
            for mat, q in solids.items():
                mesh = q.to_mesh()
                ident = str(len(geometry))
                geometry[ident + "v"] = mesh.vert_properties[:, :3]
                geometry[ident + "t"] = mesh.tri_verts
                layout[shape].append((ident, mat))
        points = np.vstack([geometry[n + "v"] for n, _ in layout[shape]]).astype(float)
        a = math.radians(turn)
        c, s = math.cos(a), math.sin(a)
        frame = pitch if tilt else np.eye(3)
        rotation = frame @ np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
        pos = frame @ origin + [dx, -D * C / 2, H if tilt else 0]
        placed = points @ rotation.T + pos
        size = np.ptp(points, axis=0).round(6).tolist()
        part = dict(id=tag, name=name, half=side, size=size, **fields)
        nodes.append((part, shape, rotation.tolist(), pos.tolist()))
        dimensions.append(
            [tag, *size, *placed.min(0).round(6), *placed.max(0).round(6)]
        )

    def usb(x, body):
        void = world(axis(x, 8.48, 2.72, -4.0, 1.0, 1.28))
        back = axis(x, 8.48, 2.72, -4.10, -3.90, 1.28)
        tongue = axis(x, 6.55, 0.68, -3.90, -0.65, 0.32)
        # Twelve contacts on each face of the tongue.
        contacts = union(
            [axis(x + i / 2 - 2.75, 0.25, 0.74, -3.90, -1.0, 0) for i in range(12)]
        )
        return {
            "Connector shield": body - void,
            "Package": world(back + tongue),
            "Gold flash": world(contacts - tongue),
        }

    # Switch pins belong to the removable switch. Only the two pads travel with the socket.
    pins = union(
        [cyl(x, y, 0.45, -3, 0).simplify(0.05) for x, y in ((-5.9, 0), (-3.8, 5))]
    )
    centre = post(0, 0).simplify(0.08)
    stem = (
        cyl(0, 0, 3.16, 4.6, 6.1)
        + box(-2, 2, -0.57, 0.57, 6, 8.62)
        + box(-0.57, 0.57, -2, 2, 6, 8.62)
    )
    housing = caps.islet().simplify(0.065)
    switch = {
        "Switch housing": housing + centre,
        "Switch stem": stem.simplify(0.05),
        "Gold flash": pins,
    }
    sk = rects(0)
    sock = union(
        [box(*b, -3.4, -1.60) for b in sk[:2]]
        + [
            cyl(x, y, 1.45, -1.7, -0.35) - cyl(x, y, 0.5, -3.5, 0)
            for x, y in ((-5.9, 0), (-3.8, 5))
        ]
    ).simplify(0.15)
    socket = {
        "Switch housing": sock,
        "Gold flash": union([box(*b, -2.50, -2.20) for b in sk[2:]]),
    }
    fixed, stems, wire = stab(0, 0, parts=True)
    guide = {
        "Switch housing": fixed,
        "Polycarbonate": stems,
        STEEL: wire.simplify(0.04),
    }
    # The case screws go in from above, the door screws from below.
    screw = {STEEL: fittings.screw(0, 0, 0).simplify(0.055)}
    bolt = {STEEL: screw[STEEL].rotate((180, 0, 0))}
    nut = {STEEL: fittings.nut().simplify(0.02)}
    # The positive shoulder and contacts of the holder face +x. The holder opens down.
    height = 6.86
    centre_y = 13.30 + H * S / C
    holder = fittings.rawholder(0, 5.50) - cyl(0, 13.3, 10.15, 1.15, 7.0)
    tabs = fittings.rawtabs(0)

    def invert(q):
        return q.translate((0, -13.30, 0)).rotate((180, 0, 0))

    cradle = {"Brown PPA": invert(holder - tabs).simplify(0.05), "Nickel": invert(tabs)}
    cell = {"Nickel": cyl(0, 0, 10.0, 0, 3.20)}
    blanks = caps.parts(light=True)
    gap = 6
    left = -(16 * U - 2.10 + gap) / 2 - 0.525
    for r, side in enumerate("LR"):
        dx = left + (7.25 * U - 1.05 + gap if r else 0)
        a, bays = case.assemble(r)
        add("Deck", "deck-" + side, "deck-" + side, {NYLON: a["deck"].simplify(0.035)})
        add(
            "Base",
            "base-" + side,
            "base-" + side,
            {NYLON: world(a["base"]).simplify(0.04)},
            tilt=False,
        )
        for k in rows(r):
            key = k["id"]
            if k["key"] == "cover":
                u, v = covers.axes(k)[1]
                add(
                    "Cover",
                    "cover-" + key,
                    "cover-" + key,
                    {NYLON: covers.lid(k).simplify(0.025)},
                    out=[-covers.SLIDE * u, -covers.SLIDE * v, 0],
                )
                continue
            add(
                "Keycap",
                "keycap-" + key,
                caps.print_name(k),
                {NYLON: blanks[caps.print_name(k)]},
                (float(k["cap_x"]), float(k["cap_y"]), 0),
                turn=caps.rotation(k),
                key=key,
            )
            x, y, t = float(k["stem_x"]), float(k["stem_y"]), int(k["turn"])
            add("Switch", "switch-" + key, "switch", switch, (x, y, 0), t, key=key)
            add(
                "Socket",
                "socket-" + key,
                "socket",
                socket,
                (x, y, case.lift(r, k["key"])),
                t,
            )
            if float(k["span_u"]) in (1.75, 2.25):
                add(
                    "Stabiliser",
                    "stabiliser-" + key,
                    "guide",
                    guide,
                    (x, y, case.lowseat(r, k["key"]) - 2.2),
                )
        for i, (x, y) in enumerate(case.BOSSES[r]):
            z = fittings.head(y)
            turn = fittings.TURNS[r][i]
            add("Screw", f"screw-{side}{i}", "bolt", bolt, (x, y, z))
            add("Nut", f"nut-{side}{i}", "nut", nut, (x, y, z - 3.80), turn)
        for i, b in enumerate(bays):
            x = fittings.cells[r][i]
            tag = f"{side}{i}"
            add(
                "Battery holder",
                "holder-" + tag,
                "holder",
                cradle,
                (x, centre_y, height),
                180 if x == 17.61 else 0,
                False,
            )
            add(
                "Battery",
                "cell-" + tag,
                "battery",
                cell,
                (x, centre_y, height - 4.35),
                tilt=False,
            )
            door = world(b["door"]).translate((-x, 0, 0))
            add(
                "Battery door",
                "door-" + tag,
                "door-" + (side if x in (17.61, 149.0775) else "inner"),
                {NYLON: door},
                (x, 0, 0),
                tilt=False,
            )
            sx, sy = b["xy"]
            sy += H * S / C
            add(
                "Door screw",
                "door-screw-" + tag,
                "screw",
                screw,
                (sx, sy, fittings.DOOR_HEAD),
                tilt=False,
            )
            add(
                "Door nut",
                "door-nut-" + tag,
                "nut",
                nut,
                (sx, sy, fittings.DOOR_NUT),
                30,
                False,
            )
        port = 8.75 * U - 10.85 if r else 10.85
        board = world(a["inboard"])
        pads = union(
            [
                box(
                    port + sign * 8 - 0.70,
                    port + sign * 8 + 0.70,
                    F - 20.25 + i * 2.54,
                    F - 18.75 + i * 2.54,
                    2.72,
                    2.78,
                )
                for i in range(7)
                for sign in (-1, 1)
            ]
        )
        module = usb(port, world(a["inshell"]))
        module.update(
            {
                "XIAO black": board,
                "Shield steel": world(a["inshield"]),
                "Gold flash": module["Gold flash"] + pads,
            }
        )
        add(
            "Controller",
            "controller-" + side,
            "controller",
            {n: q.translate((-port, 0, 0)) for n, q in module.items()},
            (port, 0, 0),
            tilt=False,
        )
        x = 8.75 * U - 36.32 if r else 36.32
        add(
            "Power knob",
            "knob-" + side,
            "knob",
            {NYLON: a["button"].translate((-x, 0, 0))},
            (x, 0, 0),
        )
        add(
            "Power switch",
            "power-switch-" + side,
            "power-switch-" + side,
            {"Nickel": a["eg"], "Package": a["lever"]},
        )
    board, chips, tails = outlet.carrier()
    pcb = {"Green resist": board, "Solder finish": tails}
    for ref, q in chips.items():
        mat = "Elastomer" if ref[0] == "R" else "Package"
        pcb[mat] = pcb[mat] + q if mat in pcb else q
    add("Power board", "power-board-R", "board", pcb, tilt=False)
    port = outlet.breakout()
    sub = usb(outlet.X, port["shell"])
    sub.update(
        {
            "Green resist": port["wings"] - port["shell"],
            STEEL: port["anchors"],
            "Solder finish": port["lands"],
        }
    )
    add("USB-C outlet", "outlet-R", "outlet", sub, tilt=False)
    assert len(nodes) == sum([62, 10, 62, 6, 2, 62, 4, 4, 4, 9, 9, 2, 1, 1, 2, 2, 2])
    np.savez_compressed(
        sys.stdout.buffer, data=json.dumps([nodes, layout, dimensions]), **geometry
    )


def publish(bundle, dest):
    import bpy
    from mathutils import Matrix

    sys.path.insert(0, str(HERE.parents[1]))
    from common.web import export

    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.unit_settings.scale_length = 1
    nodes, layout, dimensions = json.loads(str(bundle["data"]))
    # Reuse the Page Turner palette without baking the other product's shadows.
    palette = PUBLIC / "page-turner.glb"
    with palette.open("rb") as f:
        f.seek(12)
        n = int.from_bytes(f.read(4), "little")
        f.read(4)
        source = json.loads(f.read(n))
    materials = {}
    for entry in source["materials"]:
        name = entry["name"]
        p = entry["pbrMetallicRoughness"]
        mat = bpy.data.materials.new(name)
        inputs = mat.node_tree.nodes["Principled BSDF"].inputs
        inputs["Base Color"].default_value = p["baseColorFactor"]
        inputs["Metallic"].default_value = p.get("metallicFactor", 1.0)
        inputs["Roughness"].default_value = p["roughnessFactor"]
        inputs["Alpha"].default_value = p["baseColorFactor"][3]
        if entry.get("alphaMode") == "BLEND":
            mat.surface_render_method = "BLENDED"
        materials[name] = mat
    meshes = {}
    for key, groups in layout.items():
        mesh = bpy.data.meshes.new(key)
        vertices = []
        faces = []
        indices = []
        for index, (label, mat) in enumerate(groups):
            t = bundle[label + "t"] + len(vertices)
            vertices.extend(bundle[label + "v"].tolist())
            faces.extend(t.tolist())
            indices.extend([index] * len(t))
            mesh.materials.append(materials[mat])
        mesh.from_pydata(vertices, [], faces)
        mesh.polygons.foreach_set("material_index", np.array(indices, dtype="i"))
        mesh.shade_smooth()
        mesh.set_sharp_from_angle(angle=math.radians(40))
        # Large faces keep their own normal, or the rounding beside them shades them in streaks.
        ob = bpy.data.objects.new(key, mesh)
        scene.collection.objects.link(ob)
        weigh = ob.modifiers.new("Flat", "WEIGHTED_NORMAL")
        weigh.keep_sharp = True
        weigh.weight = 100
        ready = ob.evaluated_get(bpy.context.evaluated_depsgraph_get())
        meshes[key] = bpy.data.meshes.new_from_object(ready)
        bpy.data.objects.remove(ob)
    for part, key, rotation, pos in nodes:
        ob = bpy.data.objects.new(part["id"], meshes[key])
        scene.collection.objects.link(ob)
        ob.location = [n * 0.001 for n in pos]
        ob.rotation_mode = "QUATERNION"
        ob.rotation_quaternion = Matrix(rotation).to_quaternion()
        ob.scale = (0.001,) * 3
        ob.select_set(True)
    dest.mkdir(parents=True, exist_ok=True)
    path = dest / "split-keyboard.glb"
    for part, *_ in nodes:
        part["size"] = [round(x, 3) for x in part["size"]]
        if "out" in part:
            part["out"] = [x or 0 for x in part["out"]]
    doc = export(path, [entry[0] for entry in nodes])
    palette = {entry["name"]: entry for entry in source["materials"]}
    for mat in doc["materials"]:
        expected = palette[mat["name"]]
        assert mat["pbrMetallicRoughness"] == expected["pbrMetallicRoughness"], mat
        assert mat.get("alphaMode") == expected.get("alphaMode"), mat
    assert len(doc["meshes"]) == len(layout)
    triangles = sum(len(meshes[key].polygons) for _, key, _, _ in nodes)
    print(len(layout), "distinct meshes,", triangles, "drawn triangles")
    assert triangles <= 250000 and path.stat().st_size <= 4400000
    # A trial export keeps its table to itself.
    table = HERE if dest.resolve() == PUBLIC.resolve() else dest
    with (table / "dimensions.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            [
                "Part",
                "Width mm",
                "Depth mm",
                "Height mm",
                "Min X",
                "Min Y",
                "Min Z",
                "Max X",
                "Max Y",
                "Max Z",
            ]
        )
        writer.writerows(dimensions)


if __name__ == "__main__":
    if "bpy" in sys.modules or "--" in sys.argv:
        path, *out = sys.argv[sys.argv.index("--") + 1 :]
        with np.load(path) as arrays:
            publish(arrays, Path(out[0]) if out else PUBLIC)
    else:
        prepare()
