import json
import math
import struct
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from board import out, passives, pitch, switches, vias

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
bpy.context.preferences.filepaths.save_version = 0
sc.unit_settings.system = "METRIC"
sc.unit_settings.scale_length = 0.001


def xyz(x, y, z=0):
    return Vector((x / pitch, -y / pitch, z / pitch))


def mat(title, rgb, rough=0.4, metal=0, grain=0.001, size=22):
    m = bpy.data.materials.new(title)
    m.use_nodes = True
    m.diffuse_color = (*rgb, 1)
    t = m.node_tree
    p = t.nodes["Principled BSDF"]
    for key, val in {
        "Base Color": (*rgb, 1),
        "Metallic": metal,
        "Roughness": rough,
    }.items():
        p.inputs[key].default_value = val

    def node(kind, xy):
        n = t.nodes.new("ShaderNode" + kind)
        n.location = xy
        return n

    c = node("TexCoord", (-1000, 0))
    n = node("TexNoise", (-800, 0))
    n.inputs["Scale"].default_value = size
    n.inputs["Detail"].default_value = 2
    t.links.new(c.outputs["Object"], n.inputs["Vector"])
    b = node("Bump", (-350, -200))
    b.inputs["Distance"].default_value = grain
    t.links.new(n.outputs["Fac"], b.inputs["Height"])
    t.links.new(b.outputs[0], p.inputs["Normal"])
    if title in ("SO8 compound", "SOT compound", "Connector", "Ink"):
        v = node("MixRGB", (-1450, 230))
        v.location = (-340, -535)
        v.inputs[1].default_value = tuple(x * 0.03 for x in rgb) + (1,)
        v.inputs[2].default_value = tuple(x * 1.97 for x in rgb) + (1,)
        t.links.new(n.outputs["Fac"], v.inputs[0])
        t.links.new(v.outputs[0], p.inputs["Base Color"])
    r = node("MapRange", (-425, 200))
    r.inputs["To Min"].default_value = rough * 0.65
    r.inputs["To Max"].default_value = rough * 1.35
    t.links.new(n.outputs["Fac"], r.inputs[0])
    t.links.new(r.outputs[0], p.inputs["Roughness"])
    return m


mask = mat("Midnight solder mask", (0.008, 0.014, 0.021), 0.237, grain=0.002)
mask.node_tree.nodes["Principled BSDF"].inputs["IOR"].default_value = 1.25
package = mat("SO8 compound", (0.041, 0.051, 0.05), 0.565, grain=0.013, size=5.5)
epoxy = mat("SOT compound", (0.016, 0.024, 0.024), 0.48, grain=0.003)
silver = mat("Tin", (0.63, 0.64, 0.62), 0.213, 0.96, 0.002, 13)
solder = mat("Solder", (0.64, 0.645, 0.64), 0.19, 0.91, 0.012, 4)
silk = mat("Ink", (0.53, 0.69, 0.71), 0.46, 0)
ceramic = mat("Ceramic", (0.5, 0.39, 0.22), 0.36)
ceramic2 = mat("Alumina", (0.31, 0.32, 0.34), 0.47)
black = mat("Resistive film", (0.018, 0.018, 0.017), 0.44)
mark = mat("Laser", (0.052, 0.056, 0.059), 0.51)
core = mat("Laminate", (0.033, 0.025, 0.017), 0.69)
plated = mat("Plate", (0.31, 0.32, 0.33), 0.30, 0.96)
rubber = mat("Connector", (0.009, 0.012, 0.016), 0.45)


def obj(name, mesh, m):
    ob = bpy.data.objects.new(name, mesh)
    sc.collection.objects.link(ob)
    ob.data.materials.append(m)
    return ob


def geom(name, points, faces, m):
    data = bpy.data.meshes.new(name)
    data.from_pydata(points, [], faces)
    data.update()
    return obj(name, data, m)


def board():
    raw = (out / "board.glb").read_bytes()
    length = struct.unpack("<I", raw[12:16])[0]
    doc = json.loads(raw[20 : 20 + length])
    buf = raw[28 + length :]

    def read(i):
        a = doc["accessors"][i]
        v = doc["bufferViews"][a["bufferView"]]
        d = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(
            buf,
            {5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]],
            (3 if a["type"] == "VEC3" else 1) * a["count"],
            d,
        ).reshape(-1, 3)

    for mesh in doc["meshes"]:
        layer = mesh["name"].split("_")[-1]
        m = {
            "PCB": core,
            "copper": plated,
            "pad": plated,
            "via": plated,
            "soldermask": mask,
            "silkscreen": silk,
        }[layer]
        pts = []
        faces = []
        for p in mesh["primitives"]:
            q = read(p["attributes"]["POSITION"])[:, [0, 2, 1]] * [
                1000,
                -1000,
                1000,
            ] - [0, 0, 1.56]
            faces.extend(read(p["indices"]).astype(int) + len(pts))
            pts.extend(q)
        geom("KiCad " + layer, pts, faces, m)


board()


def bevel(ob, r):
    b = ob.modifiers.new("Rolled edge", "BEVEL")
    b.width = r / pitch
    b.segments = 4
    b.harden_normals = True
    ob.modifiers.new("Normals", "WEIGHTED_NORMAL")
    return ob


def box(name, x, y, z, w, h, d, m, r=0):
    bpy.ops.mesh.primitive_cube_add(size=1, location=xyz(x, y, z + d / 2))
    ob = bpy.context.object
    ob.name = name
    ob.scale = Vector((w / pitch, h / pitch, d / pitch))
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    ob.data.materials.append(m)
    if r:
        bevel(ob, r)
    return ob


def text(name, txt, x, y, z, w, h, m, turn=0):
    font = bpy.data.curves.new(name, "FONT")
    font.body = txt
    font.align_x = "CENTER"
    font.align_y = "CENTER"
    ob = obj(name, font, m)
    ob.location = xyz(x, y, z)
    bpy.context.view_layer.update()
    ob.dimensions.x = w / pitch
    ob.dimensions.y = h / pitch
    ob.rotation_euler.z = turn * math.pi / 2


def wet(n, x, y, w, h, dx, dy, high):
    v = []
    f = []
    count = 40
    for t, g in [
        (0, 0),
        (0.08, 0.01),
        (0.21, 0.06),
        (0.38, 0.18),
        (0.68, 0.58),
        (0.9, 0.84),
        (0.98, 0.92),
        (1, 1),
    ]:
        for i in range(count):
            a = math.tau * i / count
            e = 0.42 + 0.4 * t
            xx = (
                w
                / 2
                * math.copysign(abs(math.cos(a)) ** e, math.cos(a))
                * (1 - g * (0.45 if dx else 0.35))
            )
            yy = (
                h
                / 2
                * math.copysign(abs(math.sin(a)) ** e, math.sin(a))
                * (1 - g * (0.45 if dy else 0.35))
            )
            ripple = math.sin(4 * a + x) * 0.52 + math.cos(3 * a - y) * 0.28
            rim = t * (1.3 - t)
            v.append(
                xyz(
                    x + xx + dx * g + 2 * rim * ripple,
                    y + yy + dy * g,
                    high * t - 0.29 + 1.9 * rim * ripple,
                )
            )
    for j in range(7):
        for k in range(count):
            a = j * count + k
            b = j * count + (k + 1) % count
            f.append((a, a + count, b + count, b))
    f.extend([tuple(range(count)), tuple(reversed(range(7 * count, 8 * count)))])
    o = geom(n + " meniscus", v, f, solder)
    for p in o.data.polygons:
        p.use_smooth = True


def toe(n, x, y, angle, length, width, height):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=24, ring_count=16, location=xyz(x, y, 1.7)
    )
    ob = bpy.context.object
    ob.name = n + " solder toe"
    for v in ob.data.vertices:
        a, b, c = v.co
        v.co.x = (a * length + 1.25 * b * c) / pitch
        v.co.y = b * width / pitch
        v.co.z = (
            (c * height + 0.75 * math.sin(a * 3 + x) * b) / pitch
            if c >= 0
            else c * 1.7 / pitch
        )
    ob.rotation_euler.z = angle
    ob.data.materials.append(solder)
    for f in ob.data.polygons:
        f.use_smooth = True


def pin(n, x, y, sign, short=False):
    pts = [
        (43, 20),
        (50, 20),
        (53, 19.1),
        (55, 17),
        (56, 14),
        (57, 9),
        (59, 7),
        (61, 7),
        (81, 5),
        (82, 1),
        (59, 1),
        (56, 1.8),
        (53, 4),
        (52, 6),
        (50, 13),
        (49, 14.5),
        (43, 14.5),
    ]

    def point(a, b, c):
        if short:
            return xyz(x + c, y + sign * ((a - 43) * 0.57 + 13), b * 0.63)
        return xyz(x + sign * a, y + c, b)

    v = [point(a, b, c) for c in [-5.45, 5.45] for a, b in pts]
    k = len(pts)
    f = [tuple(range(k)), tuple(reversed(range(k, k * 2)))]
    for i in range(k):
        j = (i + 1) % k
        f.append((j, i, k + i, k + j))
    if (short and sign > 0) or (not short and sign < 0):
        f = [tuple(reversed(t)) for t in f]
    o = geom(n + " lead", v, f, silver)
    bevel(o, 1.02)


for x, y in vias:
    bpy.ops.mesh.primitive_torus_add(
        major_radius=5.64 / pitch, minor_radius=1.02 / pitch, location=xyz(x, y, -0.45)
    )
    ob = bpy.context.object
    ob.name = "Via rim"
    ob.data.materials.append(plated)
    for f in ob.data.polygons:
        f.use_smooth = True
box("Platen", 0, 0, -43, 500, 500, 2, black)
box("U3", -0.2, -3, 3, 87, 108, 34, rubber, 2.3)
box("U3 mould", -0.55, -4.2, 32, 78, 102, 6, package, 2.8)
for s in [-1, 1]:
    for i in [-1.5, -0.5, 0.5, 1.5]:
        pin("U3", 0, i * 30.2, s)
        wet(
            "U3",
            s * 71,
            i * 30.2,
            37.3,
            15.2,
            -s * 2,
            0,
            6.7 + 0.65 * math.sin(i * 4 + s),
        )
        toe(
            "U3",
            s * 80.5,
            i * 30.2,
            0.26 * math.sin(7 * i + s),
            8.8,
            7.28,
            5 + math.sin(2 * i + s),
        )
        toe(
            "U3",
            s * (60 + i),
            i * 30.2 - 0.4,
            0.25 * math.cos(i + s),
            5.2,
            7.1,
            8 + math.cos(i * 3 + s),
        )
for n, x, y in switches:
    box(n, x, y, 2, 69, 32, 22, epoxy, 2.7)
    for dx, s in [(-22, -1), (22, -1), (0, 1)]:
        pin(n, x + dx, y, s, True)
        wet(n, x + dx, y + s * 26, 15, 28, 0, -s * 4, 6.3)
        toe(n, x + dx, y + s * 32, math.pi / 2, 7, 6.4, 6.3)
    text(n + " marking", "60", x, y, 24.01, 18, 10, mark, 2)
for n, x, y, rot in passives:
    c = n.startswith("C")
    w, h = (54, 24) if rot else (24, 54)
    box(n, x, y, 1, w, h, 17 if c else 10, ceramic if c else ceramic2, 1.7)
    if not c:
        box(n + " film", x, y, 10.5, w - 3, h - 11, 1.2, black, 0.5)
    for i in (-1, 1):
        u, v = (i, 0) if rot else (0, i)
        box(
            n + " terminal",
            x + u * 21,
            y + v * 21,
            0.3,
            13 if rot else 25,
            25 if rot else 13,
            18.1 if c else 11,
            plated,
            1.7,
        )
        wet(
            n,
            x + u * 23,
            y + v * 23,
            19 if rot else 23,
            23 if rot else 19,
            -u * 4,
            -v * 4,
            16 if c else 11.5,
        )
        toe(
            n,
            x + u * 26,
            y + v * 26,
            0 if rot else math.pi / 2,
            6.8,
            11.5,
            14.9 if c else 11.0,
        )
    if not c:
        text(n + " marking", "103", x, y, 11.73, 25, 9, mark, 2 if rot else 1)
box("Upper rail", 0, -141, 1, 500, 80, 25, rubber, 4)
box("Upper lip", 0, -113, 26, 500, 13, 8, epoxy, 3)
sc.render.engine = "CYCLES"
sc.render.resolution_x = 320
sc.render.resolution_y = 224
sc.render.resolution_percentage = 100
sc.view_settings.exposure = 1.03
sc.cycles.samples = 90
sc.cycles.use_denoising = False
sc.cycles.max_bounces = 7
sc.cycles.filter_width = 2.88
sc.render.image_settings.file_format = "PNG"
sc.render.image_settings.color_mode = "RGB"
sc.view_settings.view_transform = "Standard"
sc.world = bpy.data.worlds.new("Tent")
sc.world.use_nodes = True
sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.13, 0.157, 0.19, 1)
sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.22
cam = bpy.data.cameras.new("Lens")
camera = bpy.data.objects.new("Camera", cam)
sc.collection.objects.link(camera)
sc.camera = camera
cam.type = "ORTHO"
cam.ortho_scale = 320 / pitch
cam.clip_start = 0.001
angle = math.radians(46)
camera.rotation_euler.z = -angle
camera.location = Matrix.Rotation(-angle, 3, "Z") @ xyz(50, -5, 2000)


def light(n, x, y, z, p, w, h, c):
    l = bpy.data.lights.new(n, "AREA")
    l.energy = p
    l.shape = "RECTANGLE"
    l.size = w
    l.size_y = h
    l.color = c
    ob = bpy.data.objects.new(n, l)
    sc.collection.objects.link(ob)
    ob.location = Vector((x, y, z))
    ob.rotation_euler = (-ob.location).to_track_quat("-Z", "Y").to_euler()
    return ob


key = light("Tent", 18, 17, 33, 2650, 27, 23, (0.73, 0.905, 1))
warm = light("Strip", -14, -4, 22, 1420, 12, 17, (1, 0.79, 0.51))
fill = light("Bounce", 7, -19, 19, 750, 15, 10, (0.65, 0.825, 1))
glint = light("Footlight", -8, -4, 24, 350, 6, 10, (1, 0.83, 0.56))
rim = light("Sliver", 15, -3, 20, 825, 5, 19, (1, 0.989, 0.945))


def draw(name):
    sc.render.filepath = str(out / (name + ".png"))
    bpy.ops.render.render(write_still=True)


def export():
    sc.render.filepath = "//render.png"
    bpy.ops.object.select_all(action="DESELECT")
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            s = area.spaces.active
            s.overlay.show_overlays = False
            s.region_3d.view_perspective = "CAMERA"
            s.shading.color_type = "MATERIAL"
    bpy.ops.wm.save_as_mainfile(filepath=str(out / "study.blend"), compress=True)
    draw("render")
    sc.render.image_settings.file_format = "OPEN_EXR"
    sc.render.image_settings.color_depth = "16"
    bpy.data.images["Render Result"].save_render(str(out / "render.exr"), scene=sc)
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_depth = "8"
    sc.cycles.use_denoising = True
    draw("denoised")
    sc.cycles.use_denoising = False
    key.location = Vector((-33, 4, 10))
    key.rotation_euler = (-key.location).to_track_quat("-Z", "Y").to_euler()
    warm.data.energy = 0
    glint.data.energy = 0
    rim.data.energy = 0
    key.data.size_y = 8
    fill.data.energy = 550
    draw("relit")
    sc.cycles.samples = 4
    sc.view_settings.exposure = 0
    for m in bpy.data.materials:
        if not m.use_nodes:
            continue
        t = m.node_tree
        e = t.nodes.new("ShaderNodeEmission")
        idx = sorted(bpy.data.materials.keys()).index(m.name) + 1
        e.inputs["Color"].default_value = tuple(
            (idx * i % 17) / 17 for i in (3, 7, 11)
        ) + (1,)
        t.links.new(e.outputs[0], t.nodes["Material Output"].inputs[0])
    draw("flat")


export()
