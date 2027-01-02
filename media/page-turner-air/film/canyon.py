"""The canyon of paper behind the reader's picture."""

import random
from math import cos, exp, pi, sin

import bpy
from kit import (
    at,
    box,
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
    point_at,
    show,
    surface,
    surroundings,
    threads,
    world,
)
from mathutils import Vector
from motion import clamp, course, ease, mix
from product import follow, leaf, moving_lamps, place, track
from timing import frames

SUN = Vector((-54, 2103, 235))


def papers():
    oxide = [(0, "361932"), (0.34, "6e2430"), (0.73, "bd4821"), (0.91, "e77634")]
    hemlock = [(0, "24142b"), (0.3, "641b22"), (0.62, "842527"), (0.91, "cc4c21")]
    saffron = [(0, "772329"), (0.46, "c3451d"), (0.8, "fa792e"), (0.96, "ffbb63")]
    biscuit = [(0, "8b3920"), (0.36, "ef9241"), (0.74, "e69656"), (0.97, "ffc17e")]
    return (
        pigment("Oxide", [*oxide, (1, "ffce84")], 0.065, paper=True),
        pigment("Hemlock", [*hemlock, (1, "ffbe62")], 0.056, paper=True),
        pigment("Saffron", [*saffron, (1, "ffdfab")], 0.12, paper=True),
        pigment("Biscuit", [*biscuit, (1, "fff1be")], 0.15, paper=True),
        finish("Paper cut", "ffe2a2", 0.75, 0, (0.29, 0.019), 0.2, 0.51),
        finish("Foil line", "fc8c36", 0.7, 0, (0.19, 0.016), 0.18, 0.28),
    )


def far_walls(side, oxide, hemlock, saffron, biscuit, cut, foil):
    for i in range(47):
        d = 1460 + 40 * i + side * 10

        def sheet(u, v):
            z = -230 + v * 955 + 750 * max(0, (v - 0.65) / 0.35) ** 2
            y = d + u * 74 + 48 * sin(v * 6 + d * 0.003 + side)
            w = 240 + 38 * sin(d * 0.0052 + side)
            w += 72 * sin(v * 6.45 + d * 0.004 + side * 0.89)
            w += 46 * sin(10 * v - d * 0.0037) + 78 * v + u * 179
            x = course(y) + side * (w + 10 * sin(v * pi) ** 2)
            opening = exp(-(((z - 225) / 220) ** 2)) * exp(-(((d - 2160) / 440) ** 2))
            x += side * 88 * opening
            bulge = max(0, 150 * sin(clamp((d - 1540) / 730) * pi * 0.66) - 33)
            x += side * bulge * exp(-(((z - 131) / 278) ** 2))
            if side > 0:
                near = clamp((d - 1910) / 550)
                x -= near * 134 * exp(-(((z - 151) / 176) ** 2))
            light = 0.93 * exp(-u * 7) + 0.065
            light += 0.105 * sin(v * 7 + i * 0.2 + side) + 0.04 * cos(v * 12 + i * 0.67)
            return x, y, z, light

        paper = (
            hemlock if i < 3 else oxide if i < 10 else saffron if i < 18 else biscuit
        )
        name = f"Leaf {side} {i}"
        surface(name, 18, 54, lambda u, v: sheet(u * u, v), paper, thickness=0.12)
        if i < 34:
            edge = [
                (*sheet(0, j / 80)[:3], 1 + 0.23 * sin(j * 0.91)) for j in range(81)
            ]
            threads(
                "Lip " + name,
                [edge],
                0.37 if i < 10 else 0.6,
                cut if i % 4 == 2 else foil,
            )


def near_walls(side, oxide, hemlock, saffron, _, cut, foil):
    for j in range(26):
        d = 356 + j * 31 + side * 9

        def sheet(u, v):
            z = v * 1060 - 276
            y = d + u * 86 + 28 * sin(v * 8 + side + d * 0.0034)
            w = 201 + 31 * cos(0.007 * d + side) + 45 * sin(v * 7 + d * 0.003 + side)
            w += 20 * sin(v * 13 + d * 0.0064) + max(0, d - 827) * 0.4
            x = course(y) + side * (w + u * (312 if j else 970))
            if side > 0:
                x = max(213 + u * 176, x)
            light = 0.072 + 0.84 * exp(-u * 8) + 0.14 * cos(v * 8 + d * 0.005)
            return x, y, z, light

        paper = hemlock if j % 10 < 4 else oxide if j < 17 else saffron
        name = f"Approach {side} {j}"
        surface(name, 20, 46, lambda u, v: sheet(u * u, v), paper, thickness=0.12)
        edge = [sheet(0, v / 80)[:3] for v in range(81)]
        threads("Lip " + name, [edge], 0.52, foil if j % 5 else cut)


def first_folds(oxide, hemlock, _, __, cut, foil):
    for d, side, reach in (
        (415, -1, 91),
        (675, 1, 235),
        (1010, 1, 275),
        (1150, -1, 144),
    ):
        for j in range(5):

            def sheet(u, v):
                z = -139 + v * 694 + 1100 * max(0, (v - 0.70) / 0.30) ** 2
                bend = 36 * sin(v * 6.5 + d * 0.003 + 0.065 * j)
                x = reach + bend + 74 * (v - 0.3) ** 2 + u * 355 + 12 * j
                x = course(d) + side * x
                if side > 0:
                    x = max(215 + u * 201 + 9 * j, x)
                y = d + 100 * (u - 0.45) ** 2 + sin(v * 6.3) * 42 + u * 93 - j * 18
                light = 0.02 + 0.87 * exp(-u * 12) + 0.12 * sin(v * 9 + d * 0.0035)
                return x, y, z, light

            name = f"First fold {d} {j}"
            paper = hemlock if j else oxide
            surface(name, 24, 60, lambda u, v: sheet(u * u, v), paper, thickness=0.12)
            edge = [sheet(0, i / 80)[:3] for i in range(81)]
            threads("Edge " + name, [edge], 0.52, foil if j else cut)


def folds(rng, oxide, hemlock, saffron, _, cut, foil):
    fibre = finish("Raw threads", "ffce8c", 0.84, 0, None, 0.32, 0.32)
    for d, side, reach, height, count in (
        (1455, 1, 184, 290, 5),
        (1690, -1, 105, 320, 7),
        (2065, -1, 241, 350, 6),
        (1530, -1, 126, 321, 3),
    ):
        for j in range(count):
            turn = j / (count - 1)

            def sheet(u, v):
                z = -139 + v * 694 + 980 * max(0, (v - 0.68) / 0.32) ** 2
                bend = sin(v * 6.5 + d * 0.003 + 0.37 * turn)
                x = reach + 36 * bend + 74 * (v - 0.3) ** 2 + u * height + turn * 39
                x = course(d) + side * x
                y = d + 100 * (u - 0.45) ** 2 + sin(v * 6.3) * 42 + u * 93 - turn * 76
                if d == 1455:
                    x += 2120 * max(0, u - 0.17) ** 2
                if d == 1530 and j == count - 1:
                    # This sheet reaches past the left edge of the moving picture.
                    x -= 760 * max(0, u - 0.15) ** 2
                    t = clamp((u - 0.01) / 0.265)
                    y -= max(0, u - 0.126) ** 2 * 132 + 189 * t * t * (3 - 2 * t)
                x += 0.55 * sin(v * 41 + turn * 0.8 + d * 0.011)
                x += 0.35 * cos(v * 53 + d * 0.012)
                light = 0.044 + 0.76 * exp(-u * 10) + 0.18 * bend
                return x, y, z, light + 0.15 * exp(-u * 100) - 0.15 * turn

            name = f"Fold {d} {j}"
            paper = saffron if d >= 2000 else oxide if j < 2 else hemlock
            surface(name, 36, 74, lambda u, v: sheet(u * u, v), paper, thickness=0.12)
            edge = [
                (*sheet(0, i / 100)[:3], 0.7 + 0.23 * cos(i * 0.16)) for i in range(101)
            ]
            threads("Rim " + name, [edge], 0.29 if j else 0.56, foil if j else cut)
            if j == 0:
                threads("Torn " + name, torn(rng, sheet, 1200), 0.025, fibre)
            if j < 2:
                lines = [
                    [
                        (
                            *sheet(
                                k * 0.006 + 0.00085 * sin(q * 0.19 + k * 0.77), q / 110
                            )[:3],
                            0.28 + 0.21 * sin(q * 0.12 + k * 0.3),
                        )
                        for q in range(111)
                    ]
                    for k in range(1, 12)
                ]
                threads("Plies " + name, lines, 0.29, foil)


def torn(rng, sheet, count):
    """Loose fibres along a cut edge."""
    paths = []
    for _ in range(count):
        t = rng.random()
        p = Vector(sheet(0, t)[:3])
        along = (Vector(sheet(0, t + 0.0001)[:3]) - p).normalized()
        v = along * rng.uniform(-0.92, 0.92)
        w = Vector((rng.uniform(-0.65, 0.65), rng.uniform(-0.6, 0.2), 0))
        middle, end = p + 0.45 * v + 0.7 * w, p + v + w
        paths.append([tuple(p), (*middle, 0.7), (*end, 0.09)])
    return paths


def bank(oxide, hemlock, saffron, _, cut, foil):
    """The red page that winds along the floor, on a stack of others."""

    def ridge(u, v):
        d = 1280 + v * 2230
        x = course(d) - 44 + 88 * cos(d * 0.008 + 0.5) + u * 59 - 30
        x += 44 * exp(-(((d - 1050) / 184) ** 2))
        z = 4 + 37 * sin(d * 0.0074 + u * 0.7) + 15 * sin(0.014 * d) + u * 17
        z -= 94 * (1 - ease(205, 390, d))
        dip = 1 - exp(-((min(0, v) * 23) ** 2))
        return x, d, z - 97 * dip * exp(-((min(0, v + 0.052) * 15) ** 2))

    def crest(u, v):
        v = (v * 520 - 200) / 320
        return *ridge(u, v), 0.03 + 0.84 * u + 0.15 * sin(v * 29 + u * 3)

    red = [(0, "b7200c"), (0.34, "f43a0a"), (0.76, "ff6a0a"), (1, "ffae30")]
    accent = pigment("Cadmium red", red, 0.28, paper=True)
    surface("Crest", 36, 520, crest, accent, thickness=0.17)
    for side in (0, 1):
        for j in range(30):

            def layer(u, v):
                x, y, z = ridge(side, v)
                out = 1.65 * (j + u) + u**2 * 2.1
                light = 0.18 + 0.32 * (1 - u) + 0.4 * exp(-u * 8)
                light += 0.13 * sin(v * 38 + j * 0.19)
                return x + (out if side else -out), y, z - 6.8 * (j + u), light

            paper = saffron if j < 4 else oxide if j < 10 else hemlock

            def longer(u, v):
                return layer(u, (v * 439 - 169) / 270)

            surface(f"Stratum {side} {j}", 6, 439, longer, paper)
            if j < 14:
                edge = [layer(0, i / 320)[:3] for i in range(-200, 321)]
                width = 0.41 if j else 0.81
                threads(f"Page edge {side} {j}", [edge], width, foil if j else cut)

    def valley(u, v):
        z = -125 + 21 * cos(v * 18 - 2 * u) + 21 * sin(u * 18 + v * 14)
        light = 0.35 + 0.17 * sin(v * 27 + u * 11)
        return -980 + 1960 * u, 1290 + v * 2350, z, light

    def approach(u, v):
        z = -125 + 21 * cos(-0.5 + v * 0.5 - 2 * u) + 21 * sin(u * 18 + v * 14 - 14)
        light = 0.35 + 0.17 * sin(v * 27 + u * 11)
        return -980 + 1960 * u, -200 + v * 1490, z, light

    surface("Valley", 80, 133, valley, oxide)
    surface("Approach floor", 54, 80, approach, oxide)


def dust(rng):
    m = glow("Dust", "ffe498", 1.28)

    def cloud(name, count, depth, size, width, keep_out, rise):
        specks = []
        for _ in range(count):
            x, y, z = rng.uniform(-330, 320), rng.uniform(*depth), rng.uniform(-70, 441)
            if keep_out(x, y, z):
                continue
            r = rng.uniform(*size)
            specks.append([(x, y, z, r), (x + r * 0.45, y, z + r, r * 0.4)])
        o = threads(name, specks, width, m)
        full = o.data.bevel_depth
        for mark, k in ((153, 0.001), (rise, 1), (256, 1), (265, 0.001)):
            o.data.bevel_depth = k * full
            keys(o.data, at(mark), "bevel_depth")
        inside = frames(155, 265)
        show(o, inside[0], inside[-1])

    def in_view(x, y, z):
        middle = y < 1510 and -38 < x < 54
        return middle or (x + 83) ** 2 + (z - 235) ** 2 < 80**2

    def on_path(x, y, z):
        return -23 < x < 204 and 56 < z < 198

    cloud("Far dust", 700, (1340, 2100), (0.075, 0.72), 0.63, in_view, 162)
    cloud("Near dust", 660, (115, 1290), (0.14, 0.71), 0.57, on_path, 160)


def scenery():
    surroundings("ffe0c8", 0.195, "ffb168", 1.16)
    rng = random.Random(508)
    sky = glow("Distant amber", "ffb36b", 1.03)

    def opening(u, v):
        return -2700 + 5400 * u, 4280, -2200 + 4900 * v

    surface("Opening", 2, 2, opening, sky, washed=False)
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=128, ring_count=64, radius=0.048, location=mm(SUN)
    )
    sun = bpy.context.object
    sun.data.materials.append(glow("Sun", "ffedbe", 2.03))
    paper = papers()
    for side in (-1, 1):
        far_walls(side, *paper)
    for side in (-1, 1):
        near_walls(side, *paper)
    first_folds(*paper)
    folds(rng, *paper)
    bank(*paper)
    dust(rng)
    haze = material("Amber haze")
    mist = node(haze, "VolumeScatter")
    mist = join(haze, mist, Color="ffd297", Density=0.73, Anisotropy=0.23)
    feed(haze, haze.node_tree.nodes["Material Output"], "Volume", mist)
    return sun, box("Haze", (2480, 2190, 1760), (0, 2642, 266), haze)


def build(body):
    sun, haze = scenery()
    aim = (4, 1466, 84)
    lamps = [
        lamp("Grazing", (-315, 1824, 573), aim, (315, 432), 8.1, "ffd090"),
        lamp("Skylight", (272, 1340, 336), aim, (320, 381), 1.65, "ffe9db"),
        lamp("Return", (-71, 1241, 159), aim, (179, 188), 0.46, "fff5f2"),
    ]
    watts = [o.data.energy for o in lamps]
    late = lamp(
        "Late sun", (-54, 2095, 334), (-22, 1612, 85), (290, 282), 8.25, "ffb156"
    )
    # Smaller copies of the reader's lamps travel with the keyboard.
    moving = []
    for (o, offset, power), near in zip(moving_lamps(), (0.20, 0.45)):
        o.data.size *= near
        o.data.size_y *= near
        moving.append((o, offset * near + Vector((0, 0, 0.011)), power * near**2))
    broad = lamp("Over the keys", (0, 0, 0), (1, 0, 0), (125, 115), 0, "fffbf5")
    moving.append((broad, Vector((0.031, -0.093, 0.128)), 0.066))
    # They are for the keyboard alone: no glow in the mist, no shadow of passing paper.
    parts = bpy.data.collections.new("Keyboard parts")
    for o in body.children_recursive:
        parts.objects.link(o)
    for o, _, _ in moving:
        o.light_linking.receiver_collection = parts
        o.light_linking.blocker_collection = parts
    copper = lamp(
        "Copper wash", (17, 1130, 423), (16, 853, 160), (331, 321), 5, "ffb262"
    )
    for mark, power in ((153, 5), (191, 7), (205, 0)):
        copper.data.energy = power
        keys(copper.data, at(mark), "energy")
    white = lamp("White page", (20, 0, 0), (0, 0, 0), (167, 122), 0, "edf6ff")

    # The golden page is nearer than the walls, so that none of them sticks out of it,
    # but still behind the keyboard.
    leaf(
        "gold",
        153,
        163,
        lambda m: m.cover[2] * mix(0.855, 0.9, ease(156.8, 158, m.f)),
    )
    leaf("white", 256, 279, lambda m: min(m.cover[2], m.depth + 54))
    for n, m in track(153, 279):
        place(body, n, m)
        f = m.f
        entry = 1 - ease(176, 208, f)
        stage = ease(257, 276, f)
        side = body.rotation_quaternion @ Vector((0.079, -0.13, 0.082))
        white.location = body.location + side
        point_at(white, body.location + Vector((0, 0, 0.010)))
        white.data.energy = 0.141 * ease(268, 281, f)
        keys(white, n, "location", "rotation_euler")
        keys(white.data, n, "energy")
        # The sun leads the way in, then keeps its place above the bend.
        leading = world(m.sun) + mm((-16, 0, 37))
        sun.location = mm(SUN).lerp(leading, entry)
        sun.location.y += 0.430 * ease(256, 278, f)
        keys(sun, n, "location")
        haze.location = mm((0, 2642 - 1130 * entry + 680 * ease(256, 278, f), 266))
        keys(haze, n, "location")
        late.location = sun.location + mm((0, -8, 99))
        late.data.energy = 8.25 * (1 - 0.7 * entry) * (1 - 0.85 * stage)
        keys(late, n, "location")
        keys(late.data, n, "energy")
        for o, power in zip(lamps, watts):
            o.data.energy = power * (1 - 0.91 * (1 - ease(190, 210, f)))
            o.data.energy *= 1 - 0.96 * stage
            keys(o.data, n, "energy")
        level = (1.54 - 0.20 * ease(153, 165, f)) * (1 - ease(197, 208, f))
        follow(moving, body, n, level + 1.26 * ease(255, 270, f))
