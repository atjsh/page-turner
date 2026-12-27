"""Building blocks for the sets: materials, paper, lamps, keyframes. In millimetres."""

import sys

import bpy
from mathutils import Matrix, Vector
from motion import mix
from timing import FPS, MARKS

# The motion is written with Y up, Blender has Z up.
UPRIGHT = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))
CREASE = 0.66


def metal():
    """Switch the graphics chip of a Mac on. Returns the device for Cycles."""
    prefs = bpy.context.preferences.addons["cycles"].preferences
    if sys.platform != "darwin":
        return "CPU"
    prefs.compute_device_type = "METAL"
    prefs.refresh_devices()
    for device in prefs.devices:
        device.use = device.type == "METAL"
    return "GPU"


def mm(v):
    return Vector([float(c) for c in v]) * 0.001


def world(v):
    """A point of the motion, in Blender's axes and metres."""
    return UPRIGHT @ mm(v)


def colour(tint):
    if not isinstance(tint, str):
        return tint

    def linear(v):
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4

    return tuple(linear(int(tint[i : i + 2], 16) / 255) for i in (0, 2, 4)) + (1,)


# Materials


def node(m, kind, **options):
    n = m.node_tree.nodes.new("ShaderNode" + kind)
    for key, value in options.items():
        setattr(n, key, value)
    return n


def feed(m, n, socket, value):
    if isinstance(value, bpy.types.NodeSocket):
        m.node_tree.links.new(value, n.inputs[socket])
    else:
        n.inputs[socket].default_value = colour(value)


def join(m, n, **inputs):
    for key, value in inputs.items():
        feed(m, n, key.replace("_", " "), value)
    return n.outputs[0]


def material(name):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.node_tree.nodes.clear()
    node(m, "OutputMaterial")
    return m


def surfaced(m, shader):
    feed(m, m.node_tree.nodes["Material Output"], "Surface", shader)
    return m


def blend(m, amount, a, b, how="MIX"):
    n = node(m, "MixRGB", blend_type=how)
    for i, value in enumerate((amount, a, b)):
        feed(m, n, i, value)
    return n.outputs[0]


def blend_shaders(m, amount, a, b):
    n = node(m, "MixShader")
    for i, value in enumerate((amount, a, b)):
        feed(m, n, i, value)
    return n.outputs[0]


def grain(m, period):
    where = node(m, "TexCoord").outputs["Object"]
    n = node(m, "TexNoise")
    return join(m, n, Vector=where, Scale=1000 / period, Detail=2.4, Roughness=0.58)


def ramp(m, value, stops):
    n = node(m, "ValToRGB")
    bar = n.color_ramp
    bar.elements.remove(bar.elements[1])
    for i, (x, tint) in enumerate(stops):
        stop = bar.elements.new(x) if i else bar.elements[0]
        stop.position, stop.color = x, colour(tint)
    feed(m, n, "Fac", value)
    return n.outputs["Color"]


def wash(m):
    """The brightness that surface() stored at every point."""
    return node(m, "Attribute", attribute_name="wash").outputs["Fac"]


def emit(m, tint, strength):
    return join(m, node(m, "Emission"), Color=tint, Strength=strength)


def glow(name, tint, strength=1):
    m = material(name)
    return surfaced(m, emit(m, tint, strength))


def finish(name, tint, rough=0.5, metal=0, texture=None, through=0, light=0):
    m = material(name)
    shader = node(m, "BsdfPrincipled")
    if texture:
        period, depth = texture
        g = grain(m, period)
        bump = node(m, "Bump")
        bump = join(m, bump, Height=g, Distance=depth * 0.001, Strength=0.32)
        feed(m, shader, "Normal", bump)
        shade = blend(m, g, "999999", "ffffff")
        tint = blend(m, 0.12, tint, shade, "MULTIPLY")
    s = join(m, shader, Base_Color=tint, Metallic=metal, Roughness=rough, IOR=1.46)
    if light:
        join(m, shader, Emission_Color=tint, Emission_Strength=light)
    if through:
        s = blend_shaders(
            m, through, s, join(m, node(m, "BsdfTranslucent"), Color=tint)
        )
    return surfaced(m, s)


def pigment(name, palette, power, rough=0.72, paper=False):
    """Coloured paper. The palette runs along the stored brightness."""
    m = material(name)
    tint = ramp(m, wash(m), palette)
    g = grain(m, 0.32 if paper else 0.51)
    shade = blend(m, g, "635457", "ffffff")
    tint = blend(m, 0.31 if paper else 0.14, tint, shade, "MULTIPLY")
    bump = join(m, node(m, "Bump"), Height=g, Distance=0.00002, Strength=0.48)
    if not paper:
        s = node(m, "BsdfDiffuse")
        s = join(m, s, Color=tint, Roughness=rough, Normal=bump)
        return surfaced(m, blend_shaders(m, 0.86, s, emit(m, tint, power)))
    s = join(
        m,
        node(m, "BsdfPrincipled"),
        Base_Color=tint,
        Roughness=rough,
        Normal=bump,
        Emission_Color=tint,
        Emission_Strength=power,
    )
    back = join(m, node(m, "BsdfTranslucent"), Color=tint)
    return surfaced(m, blend_shaders(m, 0.13, s, back))


def surroundings(tint, strength, seen="ffffff", bright=1.04):
    """Even light from everywhere, and what the camera sees behind the set."""
    w = bpy.context.scene.world
    w.use_nodes = True
    w.node_tree.nodes.clear()
    light = join(w, node(w, "Background"), Color=tint, Strength=strength)
    back = join(w, node(w, "Background"), Color=seen, Strength=bright)
    camera = node(w, "LightPath").outputs["Is Camera Ray"]
    shader = blend_shaders(w, camera, light, back)
    feed(w, node(w, "OutputWorld"), "Surface", shader)
    return light.node.inputs["Color"]


# Objects


def add(name, data=None, parent=None, at=(0, 0, 0)):
    o = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(o)
    o.parent, o.location = parent, mm(at)
    return o


def mesh(name, points, faces, m, parent=None, soft=False):
    data = bpy.data.meshes.new(name)
    data.from_pydata([mm(p) for p in points], [], faces)
    data.update()
    data.materials.append(m)
    if soft:
        data.shade_smooth()
        data.set_sharp_from_angle(angle=CREASE)
    return add(name, data, parent)


def box(name, size, at, m, parent=None, radius=0, steps=4):
    x, y, z = (v / 2 for v in size)
    ring = (-1, -1), (1, -1), (1, 1), (-1, 1)
    points = [(i * x, j * y, k * z) for k in (-1, 1) for i, j in ring]
    sides = [(i, (i + 1) % 4, 4 + (i + 1) % 4, 4 + i) for i in range(4)]
    o = mesh(name, points, [(3, 2, 1, 0), (4, 5, 6, 7), *sides], m, parent)
    o.location = mm(at)
    if radius:
        edge = o.modifiers.new("Radius", "BEVEL")
        edge.width, edge.segments = 0.001 * radius, steps
        edge.harden_normals = True
        o.modifiers.new("Flat faces", "WEIGHTED_NORMAL")
    return o


def surface(name, columns, rows, shape, m, parent=None, thickness=0, washed=True):
    """A sheet from shape(u, v), which gives x, y, z and the stored brightness."""
    points, faces, values = [], [], []
    for j in range(rows + 1):
        for i in range(columns + 1):
            p = shape(i / columns, j / rows)
            k = len(points)
            points.append(p[:3])
            if washed:
                values.append(p[3])
            if i and j:
                faces.append((k - columns - 2, k - columns - 1, k, k - 1))
    o = mesh(name, points, faces, m, parent, True)
    if thickness:
        cut = o.modifiers.new("Cut edge", "SOLIDIFY")
        cut.thickness, cut.offset = thickness * 0.001, 0
    if washed:
        store = o.data.attributes.new("wash", "FLOAT", "POINT")
        store.data.foreach_set("value", values)
    return o


def threads(name, paths, radius, m, parent=None):
    """Thin round lines. A fourth number in a point scales the radius there."""
    data = bpy.data.curves.new(name, "CURVE")
    data.dimensions, data.resolution_u = "3D", 1
    data.bevel_depth, data.bevel_resolution = 0.001 * radius, 1
    for path in paths:
        line = data.splines.new("POLY")
        line.points.add(len(path) - 1)
        for point, p in zip(line.points, path):
            point.co = (*mm(p[:3]), 1)
            if len(p) > 3:
                point.radius = max(0.01, p[3])
    data.materials.append(m)
    return add(name, data, parent)


def point_at(o, target):
    o.rotation_euler = (target - o.location).to_track_quat("-Z", "Y").to_euler()


def lamp(name, at, target, size, watts, tint, shiny=True):
    data = bpy.data.lights.new(name, "AREA")
    data.shape = "RECTANGLE"
    data.size, data.size_y = size[0] * 0.001, size[1] * 0.001
    data.energy, data.color = watts, colour(tint)[:3]
    o = add(name, data, at=at)
    point_at(o, mm(target))
    o.visible_glossy = shiny
    return o


def lit_by(air, lamps):
    """The colours of all light in a set, for relight()."""
    colours = [(o.data, "color", o.name) for o in lamps] + [
        (air, "default_value", "World")
    ]
    return [(o, path, tuple(getattr(o, path)), name) for o, path, name in colours]


def relight(lights, factors, amount, frame):
    """Bring the light towards another set's, so that a cut does not show."""
    for o, path, plain, name in lights:
        factor = (*factors[name], 1)
        setattr(o, path, [c * mix(1, k, amount) for c, k in zip(plain, factor)])
        keys(o, frame, path)


# Keyframes


def at(mark):
    return round(mark * FPS / MARKS, 3)


def keys(o, frame, *paths):
    for path in paths:
        o.keyframe_insert(data_path=path, frame=frame)


def show(o, first, last):
    """Visible from one frame to another, both included."""
    for frame, hidden in (
        (first - 1, True),
        (first, False),
        (last, False),
        (last + 1, True),
    ):
        o.hide_render = hidden
        keys(o, frame, "hide_render")


def straight():
    """Straight lines between all keys. The motion already has its own curves."""
    for action in bpy.data.actions:
        for layer in action.layers:
            for strip in layer.strips:
                for bag in strip.channelbags:
                    for curve in bag.fcurves:
                        for key in curve.keyframe_points:
                            key.interpolation = "LINEAR"
