"""The white studio: the keyboard on its own, and the laptop whose picture turns."""

import array
import random
from math import cos, exp, pi, sin, sqrt

import bpy
import kit
from kit import (
    add,
    at,
    box,
    emit,
    feed,
    finish,
    glow,
    join,
    keys,
    lamp,
    material,
    mm,
    node,
    pigment,
    ramp,
    surface,
    surfaced,
    surroundings,
    threads,
    world,
)
from motion import clamp, ease, moment
from product import leaf, place, track
from timing import frames, mark

DUNES = (
    ("91313a", "e77032", "ffad49"),
    ("772334", "c34720", "ff8632"),
    ("972634", "ea5a21", "ffa43b"),
    ("a53325", "f38127", "ffc754"),
    ("721227", "c43819", "ff7734"),
    ("421326", "7c1825", "dd3920"),
    ("1d1122", "501228", "872335"),
    ("0d1021", "21132b", "441730"),
)
TIDES = (
    ("244260", "396e88", "6092a1"),
    ("1e334c", "375b78", "639aae"),
    ("122943", "285076", "5097af"),
    ("173a5d", "5097af", "a6c7c5"),
    ("276482", "79b7bd", "b6d4cd"),
    ("194160", "287a93", "57a3a8"),
    ("102a45", "12506d", "2985a0"),
    ("071629", "10233c", "24637f"),
)
KEYS = (
    [1] * 15,
    [1] * 13 + [2],
    [1.5] + [1] * 12 + [1.5],
    [1.83] + [1] * 11 + [2.17],
    [2.22] + [1] * 10 + [2.78],
    [1, 1, 1.2, 1.15, 5.35, 1.15, 1.15, 1, 1, 1],
)


def crest(i, u):
    x = u - 0.5
    return (
        10 + 7 * cos(u * 11 - 0.2) + 6 * sin(16 * u + 0.7) + 16 * x,
        4 + 15 * cos(u * 6.3 - 0.55) + 6 * sin(15 * u - 0.62) + 13 * x,
        -12 - 15 * sin(4.2 * u + 0.32) + 19 * u + 8 * cos(16 * u + 1.3),
        -5 + 25 * cos(u * 5 + 1.25) + 9 * sin(u * 14 - 0.7) + 15 * x,
        -20 + 20 * cos(u * 6.8 - 0.65) - 5 * sin(15 * u) + 8 * x,
        -29 + 21 * cos(7 * u + 1.39) + 10 * sin(11 * u + 0.9) + 8 * x,
        -38 + 17 * sin(u * 8 + 1.35) + 10 * sin(u * 13 - 1.2) - 9 * x,
        -60 + 15 * cos(u * 6 - 0.66) - 6 * sin(16 * u + 0.3) + 12 * x,
    )[i]


def dunes(screen):
    """The first picture, a lit relief behind the glass."""
    root = add("Dunes", parent=screen, at=(0, 0.576, 95))
    root.scale.y = 0.47
    dusk = [(0, "ffba50"), (0.25, "fc7932"), (0.52, "d23e26"), (0.8, "761e33")]

    def sky(u, v):
        far = sqrt(((u - 0.362) * 1.15) ** 2 + ((v - 0.47) * 1.52) ** 2)
        return (u - 0.5) * 298, 1.10, (v - 0.5) * 168, min(1, 0.14 + far)

    def sun(u, v):
        a, b = u * 2 - 1, v * 2 - 1
        x, z = a * sqrt(1 - 0.5 * b * b), b * sqrt(1 - 0.5 * a * a)
        return -36 + 37.83 * x, 1.025, 23 + 37.83 * z, 0.5 + 0.5 * z

    paper = pigment("Dusk", [*dusk, (1, "371c37")], 1.06)
    surface("Dusk", 120, 46, sky, paper, root)
    disc = [(0, "ff8f2f"), (0.46, "ffdb6e"), (1, "fff3c5")]
    paper = pigment("Setting sun", disc, 1.52)
    surface("Setting sun", 70, 70, sun, paper, root, 0.08)
    gilt, copper = glow("Gilt", "ffca74", 1.23), glow("Copper line", "d57241", 0.79)
    rng = random.Random(214)
    flecks = []
    for _ in range(160):
        x, z = rng.uniform(-147, 147), rng.uniform(-3, 81)
        if (x + 36) ** 2 + (z - 23) ** 2 < 40**2:
            continue
        d = 0.01 + 0.22 * rng.random() ** 3
        flecks.append([(x, 0.97, z), (x + d, 0.97, z + d, 0.5)])
    threads("Flecks", flecks, 0.15, gilt, root)
    for i, (low, middle, high) in enumerate(DUNES):
        edge = "ffd077" if i < 5 else "c27a45"
        stops = [(0, low), (0.62, middle), (0.94, high), (1, edge)]

        def ridge(u, v):
            h = crest(i, u)
            fall = (h + 84.1) * v**1.66
            y = 0.81 - i * 0.282 + 0.021 * sin(12 * u + 1.75 * i + v * 4)
            light = 0.97 * exp(-fall / (13 + 4 * sin(u * 14 + i)))
            light += 0.065 * cos(14 * u + i + v * 3)
            return 298 * u - 149, y, h - fall, light

        paper = pigment(f"Dune {i}", stops, 1.05)
        surface(f"Dune {i}", 224, 36, ridge, paper, root, 0.048)
        lines = []
        for k in range(6):
            line = []
            for j in range(201):
                u = j / 200
                x, y, h, _ = ridge(u, 0)
                below = k**1.28 * (0.48 + 0.27 * sin(u * 12 + i + 0.3 * k))
                width = 0.32 + 0.31 * cos(u * 17 + i + 0.1 * k) if k else 1
                line.append((x, y - 0.037, h - below, width))
            lines.append(line)
        threads(f"Dune edge {i}", lines[:1], 0.158 if i < 6 else 0.13, gilt, root)
        threads(f"Dune lines {i}", lines[1:], 0.095, copper if i > 3 else gilt, root)


SLANT = 9 / 83  # how far the turning edge leans


def tides(screen):
    """The second picture. The left key turns it over the first one."""
    root = add("Tides", parent=screen, at=(0, -0.657, 95))
    root.scale.y = 0.378
    turn = {n: moment(mark(n)).art for n in frames(362.8, 382.3)}

    def edge(n):
        return -162 + 342 * turn[n]

    def contour(i, x):
        if i < 0:
            return 84.08
        u = x / 298 + 0.5
        z = 15 - 11 * i + 31 * cos(6 * u + i * 0.22)
        z += 12 * sin(11 * (u - 0.5) + i * 0.94) + 21 * abs(u - 0.5) - 16
        return max(-78, min(78, z))

    def lifted(x, z, e):
        return 0.57 * clamp((x - e - SLANT * z + 22) / 22) ** 2

    def page(i, u, v, e):
        # The page ends at the moving edge, and the outline is taken again there.
        x = u * 298 - 149
        for _ in range(4):
            z = contour(i, x)
            z -= (z + 84.08) * v**1.96
            x = -149 + u * max(0.04, min(298, 149 + e + SLANT * z))
        y = 0.81 - i * 0.282 + 0.021 * sin(x * 0.041 + 1.75 * i + v * 4)
        light = 1 - v if i < 0 else exp(-v * v * 5.3)
        return x, (1.1 if i < 0 else y) - lifted(x, z, e), z, light

    def sun(u, v, e):
        r, s = 43, sqrt(1 + SLANT**2)
        limit = min(r, max(-r + 0.0001, (e - 46 + SLANT * 36) / s))
        a = -r + (limit + r) * (0.5 - 0.5 * cos(u * pi))
        b = (2 * v - 1) * sqrt(max(0.00001, r * r - a * a))
        x, z = 46 + (a + SLANT * b) / s, 36 + (-SLANT * a + b) / s
        return x, 0.978 - lifted(x, z, e), z, 0.5 + 0.5 * b / r

    def lip(u, v, e):
        z = (v - 0.5) * 168
        x = max(-149, min(149, e + z * SLANT - 13 * u)) - 0.001 * u
        return x, -1.91 + 0.035 * cos(pi * u), z, (1 - u) ** 3

    def turning(name, columns, rows, shape, paper):
        """One shape for every frame of the turn. The basis is the finished page."""
        o = surface(name, columns, rows, lambda u, v: shape(u, v, 180), paper, root)
        o.shape_key_add(name="Basis")
        for n in turn:
            key = o.shape_key_add(name=str(n), from_mix=False)
            points = array.array("f")
            for j in range(rows + 1):
                for i in range(columns + 1):
                    points.extend(mm(shape(i / columns, j / rows, edge(n))[:3]))
            key.data.foreach_set("co", points)
            for near in (n - 1, n, n + 1):
                key.value = float(near == n)
                keys(key, near, "value")
        first, last = min(turn), max(turn)
        for n in range(first, last + 1):
            o.hide_render = turn[n] == 0
            if name == "Tide sun":
                reach = 46 - SLANT * 36 - 43 * sqrt(1 + SLANT**2)
                o.hide_render = edge(n) < reach
            keys(o, n, "hide_render")

    deep = [(0, "d6ebcf"), (0.34, "79b4ba"), (0.6, "37668b"), (0.85, "213856")]
    paper = pigment("Ultramarine", [*deep, (1, "122137")], 1.13)
    turning("Tide sky", 54, 34, lambda u, v, e: page(-1, u, v, e), paper)
    disc = [(0, "c32921"), (0.4, "ff4721"), (0.87, "ff7927"), (1, "ffb950")]
    turning("Tide sun", 96, 20, sun, pigment("Tangerine", disc, 1.49))
    for i, (low, middle, high) in enumerate(TIDES):
        stops = [(0, low), (0.56, middle), (0.945, high), (0.992, high), (1, "ffefc5")]
        paper = pigment(f"Tide {i}", stops, 1.06)
        turning(f"Tide {i}", 146, 26, lambda u, v, e: page(i, u, v, e), paper)
    m = material("Page edge")
    amount = ramp(m, kit.wash(m), [(0, "000000"), (0.64, "4d4d4d"), (1, "acacac")])
    clear = node(m, "BsdfTransparent").outputs[0]
    surfaced(m, kit.blend_shaders(m, amount, clear, emit(m, "c1eaed", 0.88)))
    turning("Page edge", 22, 24, lip, m)
    return [o for o in root.children]


def laptop():
    alloy = finish("Anodised silver", "d5d8de", 0.36, 0.81, (0.045, 0.0013))
    cut = finish("Diamond cut", "e5e5e6", 0.2, 0.92)
    seal = finish("Display seal", "161821", 0.42, 0.22)
    well = finish("Laptop recess", "1c1d24", 0.58, 0.42)
    cap = finish("Laptop key", "474a53", 0.48, 0.04, (0.14, 0.003))
    hinge = finish("Hinge", "82838a", 0.31, 0.89)
    pad = finish("Glass pad", "b9babe", 0.42, 0.55, (0.06, 0.001))
    root = add("Laptop")
    for name, size, place_at, m, radius, steps in (
        ("Undercut", (306, 199, 2.4), (0, -101, 1.53), hinge, 1.18, 8),
        ("Deck", (310, 202, 3.9), (0, -101, 3.12), alloy, 1.45, 8),
        ("Chamfer", (309, 200.95, 0.34), (0, -101, 4.98), cut, 0.156, 4),
        ("Palmrest", (308.66, 200.6, 0.31), (0, -101, 5.06), alloy, 0.15, 4),
        ("Key well", (271, 105, 0.31), (0, -70, 5.21), well, 0.14, 4),
        ("Pad cutout", (125, 69, 0.36), (0, -161, 5.21), hinge, 0.14, 4),
        ("Pad bevel", (124.2, 68.2, 0.27), (0, -161, 5.27), cut, 0.09, 4),
        ("Trackpad", (123.6, 67.7, 0.32), (0, -161, 5.3), pad, 0.12, 4),
        ("Thumb relief", (64, 1.5, 1.18), (0, -201.7, 3.81), hinge, 0.53, 4),
        ("Spine", (188, 5, 4.7), (0, -8, 5.17), seal, 2.3, 4),
    ):
        box(name, size, place_at, m, root, radius, steps)
    for x in (-1, 1):
        box("Barrel", (36, 6.5, 6.3), (x * 111, -8, 5.4), hinge, root, 3.04, 12)
        for y in (-13, -189):
            box("Foot", (44, 4, 0.63), (x * 110, y, 0.315), well, root, 0.29)
    for i, row in enumerate(KEYS):
        x = -134
        for j, units in enumerate(row):
            span = units * 268 / sum(row)
            x += span / 2
            deep = 15.48 if i else 10.95
            y = -41.12 - 17.94 * (i - 1) if i else -24.85
            arrows = i == 5 and j == 8
            for z in (-4.48, 4.48) if arrows else (0,):
                size = span - 2.24, 7.5 if arrows else deep, 1.83
                box("Laptop key", size, (x, y + z, 6.11), cap, root, 0.89, 5)
            x += span / 2
    holes = []
    for side in (-1, 1):
        for i in range(8):
            for j in range(80):
                x, y = side * (139 + i * 1.19), -24 - j * 1.15 + 0.54 * (i % 2)
                holes.append([(x, y, 5.219), (x + 0.024, y, 5.221)])
    threads("Speaker holes", holes, 0.23, well, root)
    lid = add("Display", parent=root, at=(0, -6, 5))
    lid.rotation_euler.x = -0.13
    box("Lid", (310, 2, 183), (0, 2.23, 93), alloy, lid, 0.95, 8)
    box("Mask", (308.5, 0.56, 181.6), (0, 1.39, 93), seal, lid, 0.26)
    for x in (-151.9, 151.9):
        box("Gasket", (5.78, 2.9, 181.5), (x, -0.21, 93), seal, lid, 0.35)
    for high, z in ((4.71, 181.355), (10.5, 5.75)):
        box("Gasket", (298.3, 2.9, high), (0, -0.21, z), seal, lid, 0.34)
    dunes(lid)
    pages = tides(lid)
    glass = material("Low reflectance glass")
    clear = node(glass, "BsdfGlass")
    surfaced(glass, join(glass, clear, Color="ffffff", IOR=1.47, Roughness=0.006))
    box("Glass", (298.2, 0.4, 168), (0, -1.61, 95), glass, lid, 0.07)
    return root, pages


def floor():
    """White ground with a soft shadow that lets go of the keyboard as it lifts."""
    m = material("Studio floor")
    ao = node(m, "AmbientOcclusion")
    ao.samples = 6
    feed(m, ao, "Distance", 0.026)
    stops = [
        (0, "787577"),
        (0.36, "999899"),
        (0.8, "f3f3f3"),
        (0.94, "fbfbfb"),
        (0.999, (1.45, 1.45, 1.45, 1)),
    ]
    around = ramp(m, ao.outputs["AO"], stops)
    print_ = add("Footprint")
    where = node(m, "TexCoord", object=print_).outputs["Object"]
    length = node(m, "VectorMath", operation="LENGTH")
    feed(m, length, 0, where)
    stops = [
        (0, "9c9996"),
        (0.40, "afaca9"),
        (0.62, "cbc8c5"),
        (0.78, "eeecea"),
        (0.94, "fefefe"),
        (1, (1.08, 1.08, 1.08, 1)),
    ]
    under = ramp(m, length.outputs["Value"], stops)
    amount, alone = (node(m, "Value").outputs[0] for _ in range(2))
    for start, stop in ((0, 47), (279, 480)):
        for n, now in track(start, stop):
            x, high, z = now.body
            rise = ease(0, 14, high)
            print_.location = mm((x + 0.06 * high, -z, 0))
            print_.scale = mm((34 - 9 * rise, 27 - 8 * rise, 1))
            keys(print_, n, "location", "scale")
            amount.default_value = (1 - 0.616 * rise) * (1 - ease(13, 32, high))
            alone.default_value = 1 if start == 0 else ease(424, 430, now.f)
            keys(amount, n, "default_value")
            keys(alone, n, "default_value")
    contact = kit.blend(m, amount, (1.022, 1.022, 1.022, 1), under)
    surfaced(m, emit(m, kit.blend(m, alone, around, contact), 1.003))
    o = box("Studio floor", (2700, 2900, 0.3), (0, 0, -0.15), m)
    o.visible_glossy = o.visible_diffuse = o.visible_shadow = False


# The canyon's light on the keyboard, as red, green and blue factors of the studio's.
CANYON = {
    "World": (0, 0, 0),
    "Window": (0.82, 0.81, 0.81),
    "Right edge": (0.94, 0.56, 0.38),
    "Overhead": (0, 0, 0),
    "Key softbox": (1.12, 1.08, 1.16),
    "Key rim": (7.0, 6.5, 7.2),
}


def arrive(body, lights):
    """Behind the white page the canyon's light turns into the studio's."""
    west = lamp("Canyon side", (-300, 0, 40), (0, 0, 10), (260, 260), 1, "ffffff")
    west.parent, west.visible_glossy = body, False
    west.data.color = 1.0, 0.89, 0.86
    lift = frames(0, 47)[-1], moment(479)
    for n, m in (lift, *track(279, 286)):
        amount = 1 - ease(279, 285, m.f)
        kit.relight(lights, CANYON, amount, n)
        west.data.energy = amount
        keys(west.data, n, "energy")


def leave_mirrors(body):
    """The laptop's glass would show the rear of the case with its openings. So the case
    is clear to reflections from farther away than its own size."""
    for m in {
        slot.material for o in body.children_recursive for slot in o.material_slots
    }:
        path, output = node(m, "LightPath"), m.node_tree.nodes["Material Output"]
        far = node(m, "Math", operation="GREATER_THAN")
        far = join(m, far, Value=path.outputs["Ray Length"])
        far.node.inputs[1].default_value = 0.06
        both = node(m, "Math", operation="MULTIPLY")
        feed(m, both, 0, far)
        feed(m, both, 1, path.outputs["Is Glossy Ray"])
        seen = output.inputs["Surface"].links[0].from_socket
        clear = node(m, "BsdfTransparent").outputs[0]
        surfaced(m, kit.blend_shaders(m, both.outputs[0], seen, clear))
    # Enough to pass every part inside.
    bpy.context.scene.cycles.transparent_max_bounces = 128


def build(body):
    air = surroundings("f4f7ff", 0.27, bright=1.55)
    root, pages = laptop()
    leave_mirrors(body)
    inside = frames(285, 436)
    for o in root.children_recursive:
        if o in pages:
            o.hide_render = True
            keys(o, inside[-1] + 1, "hide_render")
        else:
            kit.show(o, inside[0], inside[-1])
    floor()
    screen_side = (0, -90, 84), (0, -37, 71), (0, -138, 5)
    soft = [
        lamp("Window", (-455, -353, 745), screen_side[0], (582, 423), 6.1, "fff8eb"),
        lamp("Right edge", (421, 180, 385), screen_side[1], (95, 470), 2.85, "f0f7ff"),
        lamp("Overhead", (-120, 40, 521), screen_side[2], (510, 188), 1.6, "fbfdff"),
    ]
    near = [
        lamp(
            "Key softbox",
            (-484, -1000, 291),
            (130, -726, 177),
            (232, 224),
            3.95,
            "fffcf9",
            False,
        ),
        lamp(
            "Key rim", (294, -596, 340), (127, -721, 170), (140, 220), 0.262, "fffcf5"
        ),
    ]
    base = [(o, o.location.copy(), o.data.energy) for o in soft + near]
    arrive(body, kit.lit_by(air, soft + near))
    # Nearer than the ground, which would cut off the lower end of the page.
    leaf("white", 279, 296, lambda m: min(m.cover[2], 932))
    pressed = world(moment(363).body)
    for start, stop in ((0, 47), (279, 480)):
        for n, m in track(start, stop):
            place(body, n, m)
            origin = world(m.origin)
            root.location = -origin
            keys(root, n, "location")
            # The soft lamps belong to the laptop. The near ones follow the keyboard
            # back and stand still again before it lands.
            alone = 1 if start == 0 else ease(383, 432, m.f)
            along = 1 if start == 0 else ease(380, 401, m.f)
            dock = 1 if start == 0 else ease(425, 448, m.f)
            for o, home, watts in base:
                if o in soft:
                    o.location = home - origin
                    o.data.energy = watts * (1 - alone)
                else:
                    o.location = home + (body.location * (1 - dock) - pressed) * along
                    more = 0.56 if o == near[0] else 0.74
                    o.data.energy = watts * (1 + more * alone)
                keys(o, n, "location")
                keys(o.data, n, "energy")
    high = lamp("High bounce", (-92, -29, 268), (0, 0, 12), (300, 205), 0, "fff9f0")
    for when, power in (
        (0, 1),
        (47, 1),
        (281, 0),
        (382, 0),
        (404, 0.02),
        (420, 0.05),
        (430, 0.18),
        (438, 0.91),
        (448, 1),
        (479, 1),
    ):
        high.data.energy = 0.51 * power
        keys(high.data, at(when), "energy")
