import csv
import json
import math
from pathlib import Path

import bmesh
import bpy
import numpy as np
from finishes import library

root = Path(__file__).resolve().parents[2]
out = root / "cad/out/review"
work = out / "work"


def vertices(obj):
    return np.array([x.co[:] for x in obj.data.vertices])


def envelope(obj):
    v = vertices(obj)
    return np.r_[np.ptp(v, axis=0), v.min(0), v.max(0)]


def mesh(name, coords, faces, mat, group):
    geo = bpy.data.meshes.new(name)
    geo.from_pydata(coords, [], faces)
    geo.update()
    ob = bpy.data.objects.new(name, geo)
    group.objects.link(ob)
    geo.materials.append(mat)
    for f in geo.polygons:
        f.use_smooth = True
    return ob


def lathe(obj, sections, ring=False):
    count = 192
    vertices = []
    faces = []
    for r, z in sections:
        for i in range(count):
            a = math.tau * i / count
            vertices.append((r * math.cos(a), r * math.sin(a), z))
    for j in range(len(sections) - 1):
        for i in range(count):
            a = j * count + i
            b = j * count + (i + 1) % count
            faces.append((a, b, b + count, a + count))
    if ring:
        last = len(vertices) - count
        for i in range(count):
            j = (i + 1) % count
            faces.append((last + i, last + j, j, i))
    else:
        faces.append(tuple(reversed(range(count))))
        faces.append(tuple(range(len(vertices) - count, len(vertices))))
    obj.modifiers.clear()
    geo = bpy.data.meshes.new(obj.name + " • formed edge")
    geo.from_pydata(vertices, [], faces)
    geo.update()
    obj.data = geo
    for f in geo.polygons:
        f.use_smooth = True


def solder(parts, bank, layout):
    coords, faces = [], []
    for name, x, y, w, d, *angles in layout["paste"]:
        if name == "U1":
            continue
        turn = math.radians(-angles[0]) if angles else 0
        cx = sum(v[0] for v in parts[name if name != "J1" else "USB"].bound_box) / 8
        sign = 1 if x > cx else -1
        dx = dy = 0.0
        height = 0.14
        sx = 0.62
        sy = 0.57
        if name[0] in "RC":
            height = 0.62 if w > 1 else 0.351 if name[0] == "C" else 0.282
            sx = 0.31
            sy = 0.73
            dx = -sign * (w * 0.22 + 0.008)
        elif name == "J1":
            sx = min(0.73, 0.22 / w)
            sy = 0.45
            dy = 0.196
            height = 0.104
        elif name.startswith("BT"):
            height = 0.113
            sx, sy = 0.82, 0.83
        elif name == "SW3":
            height = 0.16
            dy = 0.24 if d > 1 else 0
        elif name in ("D3", "D4"):
            height = 0.086
        else:
            dx = -sign * w * 0.16
            sy = 0.43
            height = 0.19
        count = 32
        start = len(coords)
        for t, g in [
            (0, 0),
            (0.074, 0.04),
            (0.18, 0.16),
            (0.33, 0.44),
            (0.52, 0.69),
            (0.77, 0.865),
            (0.92, 0.945),
            (1, 1),
        ]:
            rx = w * 0.486 * (1 - g * (1 - sx))
            ry = d * 0.485 * (1 - g * (1 - sy))
            for k in range(count):
                a = math.tau * k / count
                q = 0.31 + 0.22 * t
                u = math.copysign(abs(math.cos(a)) ** q, math.cos(a)) * rx + dx * g
                v = math.copysign(abs(math.sin(a)) ** q, math.sin(a)) * ry + dy * g
                wobble = 0.017 * math.sin(3 * a + x * 2) + 0.012 * math.sin(4 * a + y)
                z = -3.5896 - height * t * (1 + wobble)
                coords.append(
                    (
                        x + math.cos(turn) * u - math.sin(turn) * v,
                        y + math.sin(turn) * u + math.cos(turn) * v,
                        z,
                    )
                )
        for j in range(7):
            for k in range(count):
                a = start + j * count + k
                b = start + j * count + (k + 1) % count
                faces.append((a, a + count, b + count, b))
        faces.append(tuple(range(start, start + count)))
        faces.append(tuple(reversed(range(start + 7 * count, start + 8 * count))))
    assert len(coords) == 86 * count * 8
    for x in (-4.32, 4.32):
        for y, run in ((10.63, 0.4), (14.63, 0.6)):
            start = len(coords)
            rings = [
                (0.285, -1.244),
                (0.285, -3.579),
                (0.476, -3.593),
                (0.464, -3.62),
                (0.37, -3.677),
                (0.27, -3.736),
                (0.151, -3.87),
            ]
            for radius, z in rings:
                for i in range(count):
                    a = math.tau * (i + 0.5) / count
                    coords.append(
                        (
                            x + radius * math.cos(a),
                            y + radius * math.sin(a) + math.copysign(run, math.sin(a)),
                            z,
                        )
                    )
            for j in range(len(rings) - 1):
                for k in range(count):
                    a = start + j * count + k
                    b = start + j * count + (k + 1) % count
                    faces.append((a, a + count, b + count, b))
            faces.append(tuple(range(start, start + count)))
            faces.append(tuple(reversed(range(start + 6 * count, start + 7 * count))))
    ob = mesh(
        "Solder • 86 reflow sites and 4 anchors",
        coords,
        faces,
        bank["solder"],
        parts["Pads"].users_collection[0],
    )
    ob["role"] = "Visual estimate from F.Paste positions. Hidden module pads excluded."
    return ob


def assign(obj, *materials):
    previous = (
        [p.material_index for p in obj.data.polygons] if len(materials) > 1 else None
    )
    obj.data.materials.clear()
    for m in materials:
        obj.data.materials.append(m)
    if previous:
        for i, f in zip(previous, obj.data.polygons):
            f.material_index = i


def finish(parts, bank, style):
    for name in (
        "Left plateau",
        "Right plateau",
        "Switch plate",
        "Collar",
        "Base",
        "Sleeve",
        "Slider",
    ):
        ob = parts[name]
        if style == "clear" and name not in ("Slider", "Switch plate"):
            assign(ob, bank[style])
            ob.data.materials.append(bank["inside"])
            for f in ob.data.polygons:
                x, y, z = f.center
                inner = (
                    (name.endswith("plateau") and z < 8.94 and f.normal.z < -0.7)
                    or (name == "Base" and z > -8.62 and f.normal.z > 0.72)
                    or (name == "Sleeve" and abs(x) < 18.2 and abs(y) < 15.2)
                )
                f.material_index = int(inner)
        else:
            assign(
                ob, bank["frost" if style == "clear" and name == "Slider" else style]
            )


def spring(obj, drop):
    center = np.array([-9.95 if obj.name.endswith("0") else 9.95, 0, 0])
    co = vertices(obj) - center
    a = np.arctan2(co[:, 1], co[:, 0]) / (math.tau) - (0.5 if center[0] > 0 else 0)
    u = a + np.rint((co[:, 2] + 0.68) / 4.16 * 7 - a)
    assert abs(u.min()) < 1e-4 and abs(u.max() - 7) < 1e-4
    r = np.hypot(co[:, 0], co[:, 1]) - 1.88
    z = co[:, 2] + 0.68 - 4.16 * u / 7
    assert np.max(np.abs(np.hypot(r, z) - 0.07)) < 0.0001
    co[:, 2] -= drop * u / 7
    for v, p in zip(obj.data.vertices, co + center):
        v.co = p
    obj.data.update()


def endcaps(ob):
    source = ob.data
    mat = list(source.materials)
    assembly = bmesh.new()
    for idx in range(len(mat)):
        points = np.array(
            [
                source.vertices[i].co[:]
                for f in source.polygons
                if f.material_index == idx
                for i in f.vertices
            ]
        )
        zones = [points]
        if idx == 0:
            mid = (points[:, 0].min() + points[:, 0].max()) / 2
            zones = [points[points[:, 0] < mid], points[points[:, 0] > mid]]
        for cloud in zones:
            low = cloud.min(0)
            high = cloud.max(0)
            if idx == 1:
                low[0] -= 0.011
                high[0] += 0.011
            dims = high - low
            half = dims / 2
            center = low + half
            mesh = bmesh.new()
            bmesh.ops.create_cube(mesh, size=2)
            for vert in mesh.verts:
                vert.co = vert.co[:] * half + center
            radius = min(dims.min() * 0.30, dims[1] * (0.108 if idx == 0 else 0.095))
            bmesh.ops.bevel(
                mesh,
                geom=mesh.edges[:],
                offset=radius,
                segments=6,
                profile=0.5,
                affect="EDGES",
            )
            tbl = {v: assembly.verts.new(v.co) for v in mesh.verts}
            for f in mesh.faces:
                face = assembly.faces.new([tbl[v] for v in f.verts])
                face.material_index = idx
                face.smooth = True
            mesh.free()
    ob.modifiers.clear()
    ob.data = bpy.data.meshes.new(ob.name + " • termination")
    for m in mat:
        ob.data.materials.append(m)
    assembly.to_mesh(ob.data)
    assembly.free()
    ob.data.update()
    ob.modifiers.new("Planar normals", "WEIGHTED_NORMAL")


def build(shadow):
    bpy.ops.wm.open_mainfile(
        filepath=str(root / "cad/page-turner.blend"), load_ui=False
    )
    sc = bpy.context.scene
    assert abs(sc.unit_settings.scale_length - 0.001) < 0.000001
    with (root / "pcb/dimensions.csv").open() as f:
        dims = {row[0]: np.array(row[1:], float) for row in list(csv.reader(f))[1:]}
    parts = {n: sc.objects[n] for n in dims}
    layout = json.loads((work / "layout.json").read_text())
    assert len(parts) == 76
    for n, o in parts.items():
        np.testing.assert_allclose(envelope(o), dims[n], atol=0.0001, rtol=0)
        o["CAD name"] = n
    bank = library(work, shadow)
    lathe(
        parts["Positive case"],
        [
            (7.84, -8.225),
            (8.71, -8.225),
            (9.52, -8.225),
            (9.69, -8.203),
            (9.84, -8.13),
            (9.96, -7.995),
            (10, -7.82),
            (10, -5.59),
            (9.986, -5.455),
            (9.91, -5.372),
            (9.79, -5.34),
            (9.305, -5.34),
            (9.3, -5.61),
            (9.15, -5.635),
        ],
    )
    lathe(
        parts["Negative terminal"],
        [
            (8.52, -5.6),
            (8.66, -5.6),
            (8.7, -5.55),
            (8.7, -5.43),
            (8.54, -5.3),
            (8.39, -5.27),
            (8.12, -5.27),
            (7.92, -5.19),
            (7.77, -5.078),
            (7.61, -5.025),
            (7.4, -5.025),
        ],
    )
    lathe(
        parts["Crimp"],
        [
            (9.25, -5.34),
            (9.94, -5.34),
            (10, -5.307),
            (9.96, -5.265),
            (9.83, -5.22),
            (9.25, -5.22),
        ],
        ring=True,
    )
    for name, inside in (("Crimp", 9.25), ("Gasket", 8.70)):
        ob = parts[name]
        assert not ob.ray_cast((0, 0, -10), (0, 0, 1))[0]
        hit, point, *_ = ob.ray_cast((0, 0, -5.28), (1, 0, 0))
        assert hit and abs(point.x - inside) < 0.01, (name, point)
    replacement = {
        "Package": "chip",
        "Nickel": "nickel",
        "Ceramic": "ceramic",
        "Slider": "alumina",
        "Orientation mark": "print",
        "Elastomer": "rubber",
        "Gold flash": "gold",
        "Turned steel": "spring",
        "Polycarbonate": "cover",
        "Whale tactile": "stem",
        "Royal blue": "base",
        "Warm beige": "beige",
    }
    fixed = {
        "Pads": "pad",
        "Front mask": "mask0",
        "Back mask": "mask1",
        "Copper and vias": "copper",
        "Copper and vias.001": "copper",
        "Core": "glass",
        "Cell insulation": "insulator",
        "Pressure pad": "foam",
        "Crimp": "crimp",
        "Gasket": "gasket",
        "Positive case": "cell",
        "Negative terminal": "neg",
        "USB": "shell",
        "USB tongue": "plastic",
        "Solder fillets": "hand",
        "ISP1807 package": "radio",
        "ISP1807 substrate": "substrate",
        "Pin 1": "print",
    }
    for n, ob in parts.items():
        if n[0] in "CR" and n[1:].isdigit():
            endcaps(ob)
        elif ob.data.has_custom_normals and (
            n == "SW3" or (n[0] in "DQU" and n[1:].isdigit())
        ):
            part = bmesh.new()
            part.from_mesh(ob.data)
            bmesh.ops.remove_doubles(part, verts=part.verts[:], dist=0.00001)
            assert all(e.is_manifold for e in part.edges), n
            old = ob.data
            ob.data = bpy.data.meshes.new(n + " • folded edges")
            for mat in old.materials:
                ob.data.materials.append(mat)
            part.to_mesh(ob.data)
            part.free()
            ob.data.update()
            ob.data.set_sharp_from_angle(angle=0.50)
            for p in ob.data.polygons:
                p.use_smooth = True
        if n.startswith("M2 x"):
            fixed[n] = "screw" + n[-1]
        if n.startswith("M2 nut"):
            fixed[n] = "nut"
        if n.startswith("Damper"):
            fixed[n] = "silicone"
        if n.startswith("Return spring"):
            ob.modifiers.clear()
            spring(ob, 0)
        if n in fixed:
            assign(ob, bank[fixed[n]])
        else:
            keys = [replacement[m.name] for m in ob.data.materials]
            if n == "SW3":
                keys[0] = "toggle"
            if n.startswith("C") and n[1:].isdigit() and dims[n][0] > 2:
                keys[1] = "ceramic2"
            if n.startswith("R") and n[1:].isdigit():
                keys[2] = "resistor"
            assign(ob, *[bank[k] for k in keys])
        bevel = ob.modifiers.get("Edge finish")
        if bevel:
            bevel.segments = 5
            if n.startswith("M2"):
                bevel.width = 0.028
            if n == "USB":
                bevel.width = 0.044
            if n.startswith("ISP1807"):
                bevel.width = 0.034
            if n[0] in "QDU" and n[1:].isdigit():
                bevel.width = 0.019
            if n.startswith(("Whale", "Switch cover")):
                bevel.width = 0.033
        if n in (
            "Front mask",
            "Back mask",
            "Pads",
            "Core",
            "Copper and vias",
            "Copper and vias.001",
        ):
            ob.modifiers.clear()
            for face in ob.data.polygons:
                face.use_smooth = False
    offset = layout["offset"] * 2.4 / 2.41
    for v in parts["Pads"].data.vertices:
        if v.co.z < -3.58:
            v.co.z -= offset
        elif v.co.z > -1.22:
            v.co.z += offset
    parts["Pads"].data.update()
    for name, (x, y) in layout["testpoints"].items():
        hit, pt, *_ = parts["Pads"].ray_cast((x, y, -4), (0, 0, 1))
        assert hit and abs(pt.z + 3.59004) < 0.0002, (name, pt)
    for n, ob in parts.items():
        if n != "Pads":
            np.testing.assert_allclose(envelope(ob), dims[n], atol=0.0001, rtol=0)
    joints = solder(parts, bank, layout)
    bpy.context.view_layer.update()
    print("Verified 76 parts, 7 ENIG pads, 86 reflow sites", flush=True)
    return sc, parts, bank, joints
