"""An e-reader whose cut-paper picture opens when the right key goes down."""

from math import copysign, cos, exp, pi, sin, sqrt

import kit
from kit import (
    add,
    box,
    colour,
    emit,
    feed,
    finish,
    glow,
    keys,
    lamp,
    material,
    node,
    pigment,
    ramp,
    show,
    surface,
    surfaced,
    surroundings,
)
from motion import ease, mix
from product import follow, leaf, moving_lamps, place, track
from timing import frames

PAPERS = (
    "ff8624",
    "f6601c",
    "e7361e",
    "be2332",
    "9b1a38",
    "5e1837",
    "362044",
    "133451",
    "124666",
    "0d273c",
)


def device():
    shell = finish("Reader shell", "303136", 0.38, 0.25, (0.085, 0.004))
    recess = finish("Reader recess", "161619", 0.53)
    page = finish("Ivory", "ece6d9", 0.73, 0, (0.12, 0.006), 0.05, 0.38)
    box("Reader", (116, 7.2, 154), (0, 0, 77), shell, radius=3.55, steps=10)
    box("Reader lip", (105, 0.38, 132), (0, -3.54, 80), recess, radius=0.18)
    box("Reader page", (103, 0.35, 130), (0, -3.66, 80), page, radius=0.16)


def picture():
    """Ten sheets of paper, each with a larger opening than the one behind it."""
    root = add("Relief", at=(0, -4.12, 80))
    warm = [(0, "ff9333"), (0.74, "ffdc6e"), (1, "ffea90")]
    core = pigment("Warm core", warm, 1.06)

    def back(u, v):
        return (u - 0.5) * 81, -0.08, (v - 0.5) * 101, v

    def sun(u, v):
        a, b = 2 * u - 1, 2 * v - 1
        x, z = a * sqrt(1 - b * b / 2), b * sqrt(1 - a * a / 2)
        return 3 + 8.4 * x, -0.21, 7 + 8.4 * z

    surface("Core", 4, 36, back, core, root)
    light = glow("Core light", "fff4bf", 1.08)
    surface("Paper sun", 48, 48, sun, light, root, 0.08, washed=False)
    sheets = []
    for i, tint in enumerate(PAPERS):
        t = i / 9
        dark = tuple(c * 0.32 for c in colour(tint)[:3]) + (1,)
        edge = "ffdd82" if i < 7 else "91d7e3"
        stops = [(0, dark), (0.67, tint), (0.94, tint), (1, edge)]
        paper = pigment(f"Vellum {i}", stops, 1.14)

        def sheet(u, v):
            a = 2 * pi * u
            dx, dz = cos(a), sin(a)
            limit = min(
                (48.4 - copysign(3, dx)) / max(0.00001, abs(dx)),
                (61.4 - copysign(7, dz)) / max(0.00001, abs(dz)),
            )
            radius = 13.3 + 40 * t + sin(a * 3 + i * 0.43) * (0.94 + t * 3.8)
            radius += cos(a * 2 - 0.8 * t) * t * 6.5 + dz * t * 5
            radius += sin(a * 5 + 0.2 * i) * t * 2
            inner = min(radius, limit - 0.35)
            r = mix(inner, limit, v**1.74)
            light = (0.57 + 0.43 * sin(a * 2 - 2 * t + 0.8)) * (1 - v**2)
            shade = 0.18 + 0.50 * light + 0.24 * exp(-(r - inner) * 0.29)
            y = -(0.45 + i * 0.32 + 0.096 * cos(a * 4 + v + i))
            return 3 + r * dx, y, 7 + r * dz, shade if v else 1

        sheets.append(surface(f"Window {i}", 400, 16, sheet, paper, root, 0.061))
    return root, sheets


def floor():
    m = material("Reader floor")
    ao = node(m, "AmbientOcclusion")
    ao.samples = 6
    feed(m, ao, "Distance", 0.017)
    stops = [
        (0, "898687"),
        (0.7, "eceaea"),
        (0.96, "ffffff"),
        (1, (1.48, 1.48, 1.48, 1)),
    ]
    surfaced(m, emit(m, ramp(m, ao.outputs["AO"], stops), 1.004))
    o = box("Reader floor", (3200, 3600, 0.2), (0, 0, -0.1), m)
    o.visible_diffuse = o.visible_shadow = o.visible_glossy = False
    return o


# The canyon's light on the keyboard, as red, green and blue factors of the reader's.
CANYON = {
    "World": (0.56, 0.34, 0.25),
    "Daylight": (0.64, 0.63, 0.57),
    "Edge": (0, 0.75, 0.71),
    "Moving key": (1.05, 1.04, 1.03),
    "Moving rim": (1.42, 1.72, 1.60),
}


def build(body):
    air = surroundings("f4f7ff", 0.30, bright=1.56)
    device()
    root, sheets = picture()
    inside = frames(47, 132)
    show(floor(), inside[0], inside[-1])
    lamps = [
        lamp("Daylight", (-286, -298, 411), (0, 0, 73), (434, 384), 3.25, "fffaf4"),
        lamp("Edge", (292, 41, 318), (0, 0, 73), (102, 267), 0.31, "fafcff"),
    ]
    watts = [o.data.energy for o in lamps]
    moving = moving_lamps()
    lights = kit.lit_by(air, lamps + [o for o, _, _ in moving])
    leaf("gold", 132, 153)
    for n, m in track(47, 153):
        place(body, n, m)
        u = m.unfold
        root.rotation_euler.y = -0.24 * u
        root.scale = (1 + 3.5 * u, 1 + 2 * u, 1 + 3.5 * u)
        keys(root, n, "rotation_euler", "scale")
        for i, sheet in enumerate(sheets):
            k = ease(0.035 * i, 0.62 + 0.035 * i, u)
            sheet.rotation_euler.y = -k * (0.088 * i - 0.4)
            sheet.location.y = -0.00064 * i * u
            keys(sheet, n, "location", "rotation_euler")
        kit.relight(lights, CANYON, ease(138, 152.6, m.f), n)
        for o, power in zip(lamps, watts):
            o.data.energy = power * (1 - 0.76 * ease(133, 151, m.f))
            keys(o.data, n, "energy")
        follow(moving, body, n, 0.79 + 0.83 * ease(133, 152, m.f))
