"""Split Keyboard web assembly. Build the guide with ../manual/parts.py and the Page Turner web palette first.
In this directory run
python web_model.py > model.npz
blender -b -P web_model.py -- model.npz [output-directory]
The first pass needs manifold3d. Blender only reads vertex and triangle arrays.
"""

import sys

sys.dont_write_bytecode = True
import csv
import json
import math
from collections import defaultdict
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
    import manifold3d as m
    from geometry import (
        C,
        D,
        F,
        H,
        POCKET,
        S,
        U,
        axis,
        box,
        cyl,
        facing,
        rects,
        rows,
        stab,
        stems,
        to_floor,
        union,
    )

    sys.path.insert(0, str(HERE.parent))
    from manual import parts as guide
    from common import switch as islet
    from common.cad import solid
    from common.components import between, centre

    # The guide has already placed the components, bent their leads and lettered the boards.
    source = guide.glb.read(guide.OUT / "split-keyboard.glb")

    # Keep transforms on instances. Local z follows the key normal or, without tilt, the floor frame. The desk is z = 0.
    pitch = np.array([[1, 0, 0], [0, C, -S], [0, S, C]])
    nodes = []
    geometry = {}
    layout = {}
    dimensions = []

    def add(name, tag, shape, solids, origin=(0, 0, 0), turn=0, tilt=True, bare=(), **fields):
        if shape not in layout:
            layout[shape] = []
            for mat, q in solids.items():
                v, t = q if isinstance(q, tuple) else guide.arrays(q)
                ident = str(len(geometry))
                geometry[ident + "v"] = v.astype("f")
                geometry[ident + "t"] = t.astype("I")
                layout[shape].append((ident, mat))
        points = np.vstack([geometry[n + "v"] for n, _ in layout[shape]]).astype(float)
        a = math.radians(turn)
        c, s = math.cos(a), math.sin(a)
        frame = pitch if tilt else np.eye(3)
        rotation = frame @ np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
        pos = frame @ origin + [dx, -D * C / 2, POCKET + (H if tilt else 0)]
        placed = points @ rotation.T + pos
        size = np.ptp(points, axis=0).round(6).tolist()
        part = dict(id=tag, name=name, half=side, size=size, **fields)
        # The parts list describes loose hardware, the CAD table the fitted assembly.
        if bare:
            body = np.vstack([geometry[n + "v"] for n, mat in layout[shape] if mat in bare])
            span = np.ptp(body.astype(float), axis=0).round(3)
            if not np.array_equal(span, np.round(size, 3)):
                part["bare"] = span.tolist()
        nodes.append((part, shape, rotation.tolist(), pos.tolist()))
        dimensions.append(
            [tag, *size, *placed.min(0).round(6), *placed.max(0).round(6)]
        )

    def usb(x, body):
        void = to_floor(axis(x, 8.48, 2.72, -4.0, 1.0, 1.28))
        back = axis(x, 8.48, 2.72, -4.10, -3.90, 1.28)
        tongue = axis(x, 6.55, 0.68, -3.90, -0.65, 0.32)
        # Twelve contacts on each face of the tongue.
        contacts = union(
            [axis(x + i / 2 - 2.75, 0.25, 0.74, -3.90, -1.0, 0) for i in range(12)]
        )
        return {
            "Connector shield": body - void,
            "Package": to_floor(back + tongue),
            "Gold flash": to_floor(contacts - tongue),
        }

    def floor_mesh(name):
        p, t = source[name]
        return p.astype(float) - (guide.RIGHT if r else 0, 0, 0), t

    def painted(group):
        """Board meshes in the floor frame. Cut the projecting leads as in the soldering step."""
        pieces = defaultdict(list)
        colours = {
            "Q1": "Package", "C1": "Capacitor sleeve", "C2": "Ceramic",
            "F1": "Fuse", "K1": "Package", "R1": "Metal film",
            "R2": "Metal film", "R3": "Ceramic",
        }
        bands = {
            "R1": ["Orange", "Orange", "Package", "Package", "Brown band"],
            "R2": ["Brown band", "Package", "Package", "Red band", "Brown band"],
            "R3": ["Orange", "Orange", "Package", "Package", "Gold flash"],
        }
        seen = set()
        for name in source:
            if not name.startswith(group + "/"):
                continue
            _, ref, *tags = name.split("/")
            if ref in ("Wire", "Stub", "End", "SW1"):
                continue
            v, faces = floor_mesh(name)
            if ref == "Board":
                pieces["Green resist"].append((v, faces))
            elif ref == "fine":
                if tags[0].startswith("Letters"):
                    front = tags[0].endswith("front")
                    pieces["Silkscreen"].append(flat(v, faces, front, 0.026))
                else:
                    # Only the two outer lands show. Keep the square at pin 1.
                    for front, z in [(False, v[:, 2].min()), (True, v[:, 2].max())]:
                        skin = faces[(v[faces, 2] == z).all(1)]
                        pieces["Solder finish"].append(flat(v, skin, front, 0.05))
            elif tags[0] == "Ring" and ref in bands:
                order = np.argsort(v[faces, 0].mean(1))
                for mat, indices in zip(bands[ref], np.split(order, 5), strict=True):
                    ring = v[np.unique(faces[indices])]
                    pieces[mat].append(guide.arrays(bar(ring)))
            else:
                if ref == "Joint" or tags[0] == "Leads":
                    mat = "Solder finish"
                    if tags[0] == "Leads":
                        v[:, 2] = np.maximum(v[:, 2], outlet.BOTTOM - 0.25)
                elif tags[0] == "Body":
                    mat = "Glass" if ref.startswith("D") else colours[ref]
                    seen.add(ref)
                else:
                    assert tags[0] == "Ring"
                    mat = "Package" if ref.startswith("D") else "Silkscreen"
                if (ref in bands or ref.startswith("D")) and tags[0] != "Leads":
                    mesh = guide.arrays(bar(v))
                elif ref in ("F1", "Joint") or tags[0] == "Leads":
                    p, t = guide.arrays(solid(v, faces).simplify(0.06))
                    mesh = np.clip(p, v.min(0), v.max(0)), t
                else:
                    mesh = v, faces
                pieces[mat].append(mesh)
        assert seen == set(outlet.carrier(r)[1]), (side, seen)
        return {mat: guide.joined(meshes) for mat, meshes in pieces.items()}

    def flat(v, faces, front, tolerance):
        """Keep the strokes and holes, dropping subpixel roundings on the KiCad facets."""
        xy = v[faces if front else faces[:, ::-1], :2]
        loops = m.CrossSection(list(xy)).simplify(tolerance).to_polygons()
        triangles = m.triangulate(loops)
        p = np.vstack(loops)
        points = np.column_stack((p, np.full(len(p), v[faces[0, 0], 2])))
        return points, triangles if front else triangles[:, ::-1]

    def bar(v):
        mid = (v.min(0) + v.max(0)) / 2
        a = np.ptp(v, axis=0) * [0.5, 0, 0]
        return between(mid - a, mid + a, np.ptp(v[:, 1]), segments=16)

    # Switch pins leave with the removable switch. The diode and joint stay on the socket.
    switch = {
        "Switch base": islet.parts()["Base"],
        "Polycarbonate": islet.parts()["Cover"],
        "Switch stem": islet.parts()["Stem"],
        "Gold flash": islet.parts()["Pins"],
    }
    sk = rects(0)
    sock = union(
        [box(*b, -3.4, -1.60) for b in sk[:2]]
        + [
            cyl(x, y, 1.45, -1.7, -0.35) - cyl(x, y, 0.5, -3.5, 0)
            for x, y in islet.PINS
        ]
    ).simplify(0.15)
    socket = {
        "Socket plastic": sock,
        "Gold flash": union([box(*b, -2.50, -2.20) for b in sk[2:]]),
    }
    sockets = {}
    joints = defaultdict(list)
    with (guide.HERE / "wires.csv").open() as f:
        for row in csv.DictReader(f):
            net = row["wire"]
            if len(net) == 2 and net[0] in "SC" and net[1].isdigit():
                joints[row["half"], row["to"]].append(f"{row['half']}/Joint/{net}/{row['step']}")

    def bead(p, radius=0.55):
        return m.Manifold.sphere(radius, 8).scale((1, 1, 0.7)).translate(p)

    def contacts(prefix):
        points = [centre(floor_mesh(k)) for k in source if k.startswith(f"{side}/Joint/{prefix}/")]
        return union([bead(p) for p in points])

    def socket_with_diode(key, x, y, turn, lift):
        # Reuse identical assemblies, including cases with a bent lead on the other tab.
        base = f"{side}/Diode/{key}/"
        a = math.radians(turn)
        c, s = math.cos(a), math.sin(a)

        def local(name):
            v, t = floor_mesh(name)
            p = guide.level(v)
            return (p - (x, y, lift)) @ [[c, -s, 0], [s, c, 0], [0, 0, 1]], t

        body, ring = (centre(local(base + n)) for n in ("Body", "Ring"))
        ends = [centre(local(n)) for n in [f"{side}/Joint/D/{key}", *joints[side, key]]]
        assert len(ends) == 3, key
        # Wire ends in the cutting table are rounded independently to 0.01 mm.
        signature = tuple(np.rint(np.concatenate((body, ring, *ends)) * 20))
        shape = sockets.setdefault(signature, "socket-" + str(len(sockets)))
        if shape in layout:
            return shape, {}
        way = (ring - body) / np.linalg.norm(ring - body)
        leads = [solid(*local(base + tag)).simplify(0.08) for tag in ("Lead", "Ring lead")]
        solder = [bead(p, 0.65) for p in ends]
        return shape, {
            **socket,
            "Glass": between(body - way * 1.95, body + way * 1.95, 1.95, segments=12),
            "Package": between(ring - way * 0.25, ring + way * 0.25, 2, segments=12),
            "Solder finish": guide.joined([guide.arrays(q) for q in [*leads, *solder]]),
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
            {NYLON: to_floor(a["base"]).simplify(0.04)},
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
            lift = case.lift(r, k["key"])
            shape, pieces = socket_with_diode(k["key"], x, y, t, lift)
            add("Socket", "socket-" + key, shape, pieces, (x, y, lift), t, bare=socket)
            if at := stems(k):
                half = (at[1] - at[0]) / 2
                frame, crosses, wire = stab((-half, half), 0, parts=True)
                add(
                    "Stabiliser",
                    "stabiliser-" + key,
                    f"stabiliser-{2 * half:g}",
                    {"Socket plastic": frame, "Polycarbonate": crosses, STEEL: wire.simplify(0.04)},
                    (at[0] + half, y, 0),
                    0 if facing(k) > 0 else 180,
                )
        for i, (x, y) in enumerate(case.BOSSES[r]):
            z = fittings.head(y)
            turn = fittings.TURNS[r][i]
            add("Screw", f"screw-{side}{i}", "bolt", bolt, (x, y, z))
            add("Nut", f"nut-{side}{i}", "nut", nut, (x, y, z - 3.80), turn)
        for i, b in enumerate(bays):
            x = fittings.cells[r][i]
            tag = f"{side}{i}"
            turn = 180 if x == fittings.cells[0][0] else 0
            # The guide marks the wire above the tab. Seat its solder on the metal.
            ends = [centre(floor_mesh(f"{side}/Joint/holder/{i + 1} {sign}")) for sign in "+-"]
            solder = union([bead((u - x, v - centre_y, 0)) for u, v, _ in ends])
            solder = solder.rotate((0, 0, -turn))
            add(
                "Battery holder",
                "holder-" + tag,
                "holder-" + tag,
                {**cradle, "Solder finish": solder},
                (x, centre_y, height),
                turn,
                False,
                bare=cradle,
            )
            add(
                "Battery",
                "cell-" + tag,
                "battery",
                cell,
                (x, centre_y, height - 4.35),
                tilt=False,
            )
            door = to_floor(b["door"]).translate((-x, 0, 0))
            add(
                "Battery door",
                "door-" + tag,
                "door-" + (side if i == r else "inner"),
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
        board = to_floor(a["inboard"])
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
        if r:
            pads += solid(*floor_mesh("R/XIAO/fine/Edge pads"))
        module = usb(port, to_floor(a["inshell"]))
        module.update(
            {
                "Solder finish": contacts("XIAO"),
                "XIAO black": board,
                "Shield steel": to_floor(a["inshield"]),
                "Gold flash": module["Gold flash"] + pads,
            }
        )
        add(
            "Controller",
            "controller-" + side,
            "controller-" + side,
            {n: q.translate((-port, 0, 0)) for n, q in module.items()},
            (port, 0, 0),
            tilt=False,
            bare=("XIAO black", "Shield steel", "Connector shield", "Package"),
        )
        # The power switch sits on the board, the same way round on both halves.
        group = "Port" if r else "Power"
        x = outlet.SWITCH[1].x + (0 if r else outlet.LEFT)
        add(
            "Power knob",
            "knob-" + side,
            "knob",
            {NYLON: a["button"].translate((-x, 0, 0))},
            (x, 0, 0),
        )
        body, pins, lever = (
            solid(*floor_mesh(f"{group}/SW1/{part}")).translate((-x, 0, 0)) for part in ("Body", "Pins", "Lever")
        )
        add(
            "Power switch",
            "power-switch-" + side,
            "power-switch",
            {"Nickel": body + pins.simplify(0.05), "Package": lever},
            (x, 0, 0),
            tilt=False,
        )
        pcb = painted(group)
        add("Power board", "power-board-" + side, "board-" + side, pcb, tilt=False)
    # The separate USB board has lands on both sides, including the four soldered ones.
    sub = {
        "Connector shield": floor_mesh("Outlet/Shell"),
        "Package": floor_mesh("Outlet/Tongue"),
        "Gold flash": usb(outlet.X, outlet.breakout()["shell"])["Gold flash"],
        "Green resist": floor_mesh("Outlet/Wings"),
        STEEL: floor_mesh("Outlet/Anchors"),
        "Solder finish": guide.joined(
            [floor_mesh(k) for k in source if k.startswith(("Outlet/fine/", "Outlet/Joint/"))]
        ),
    }
    add("USB-C outlet", "outlet-R", "outlet", sub, tilt=False)
    assert len(nodes) == sum([62, 8, 62, 4, 2, 62, 4, 4, 4, 9, 9, 2, 2, 1, 2, 2, 2])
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
    palette = dest / "page-turner.glb"
    if not palette.is_file():
        palette = PUBLIC / "page-turner.glb"
    with palette.open("rb") as f:
        f.seek(12)
        n = int.from_bytes(f.read(4), "little")
        f.read(4)
        source = json.loads(f.read(n))
    for name, tint in {
        "Socket plastic": [0.022, 0.023, 0.026],
        "Orange": [0.96, 0.19, 0.015],
        "Glass": [0.49, 0.064, 0.012],
        "Fuse": [0.82, 0.47, 0.018],
    }.items():
        colour = dict(
            baseColorFactor=np.array([*tint, 1], dtype="f").tolist(),
            metallicFactor=0,
            roughnessFactor=float(np.float32(0.42)),
        )
        source["materials"].append(dict(name=name, pbrMetallicRoughness=colour))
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
    assert triangles <= 280000 and path.stat().st_size <= 4400000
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
