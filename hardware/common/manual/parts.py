"""Tools and parts with leads for the lists in the assembly guides of both products. From the repository root:

  python hardware/common/manual/parts.py

writes var/manual/common.glb, which figures.toml draws from. Needs the packages of
../../page-turner/enclosure/requirements.txt. Millimetres; all lie on top of each other, as each figure shows one.
The tools are a little shorter and thicker than real ones, so that they can be told apart in a small picture.
"""

import sys

sys.dont_write_bytecode = True

import math
from pathlib import Path

import manifold3d as m
import numpy as np

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "hardware"))
from common import glb
from common.cad import C, M, box, prism, rect, union
from common.components import between, can, pillow, to92, tube

parts = {}


def put(name, q):
    if isinstance(q, M):
        mesh = q.to_mesh()
        q = np.array(mesh.vert_properties[:, :3], float), np.array(mesh.tri_verts)
    parts[name] = q


def lathe(*profile, sides=48):
    """A round body along x from (x, radius) pairs."""
    return M.revolve(C([[(profile[0][0] * 0, profile[0][0]), *((r, x) for x, r in profile), (0, profile[-1][0])]]), sides).rotate((0, 90, 0))


def curve(*points):
    """A smooth way through the points."""
    p = np.array(points, float)
    p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, 1, 16, endpoint=False)[:, None]
    out = [
        0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
        for a, b, c, d in zip(p, p[1:], p[2:], p[3:])
    ]
    return np.vstack([*out, p[-2]])


def ring(R, r, z, Z):
    return M.cylinder(Z - z, R, R, 96).translate((0, 0, z)) - M.cylinder(Z - z + 2, r, r, 96).translate((0, 0, z - 1))


def stroke(points, z):
    """A flat bar along the points, each (x, y, half width)."""
    discs = [C.circle(r, 24).translate((x, y)) for x, y, r in points]
    return M.extrude(C.batch_boolean([C.batch_hull([a, b]) for a, b in zip(discs, discs[1:])], m.OpType.Add), 2 * z).translate((0, 0, -z))


def iron():
    put("Iron/Tip", lathe((0, 0.3), (12, 2.4)))
    put("Iron/Barrel", lathe((12, 3.2), (46, 3.2)))
    put("Iron/Collar", lathe((46, 5.5), (52, 5.5)))
    put("Iron/Handle", lathe((52, 6), (58, 8.5), (64, 8.5), (74, 6.5), (120, 8), (126, 6)))
    put("Iron/Cord", tube(curve((126, 0, 0), (140, 0, 0), (152, 8, -2), (150, 24, -4), (132, 30, -4)), 3.4))


def reel():
    """Solder on its reel."""
    put("Solder/Flanges", ring(26, 7, 0, 2.5) + ring(26, 7, 21.5, 24))
    put("Solder/Core", ring(8, 7, 2, 22))
    for i in range(6):
        put(f"Solder/Turn {i}", M.revolve(C.circle(1.7, 20).translate((19, 0)), 96).translate((0, 0, 4.2 + 3.1 * i)))
    put("Solder/End", tube(curve((0, -20.5, 16), (14, -21, 17), (30, -24, 14), (44, -18, 8)), 1.7))


def coil():
    """Wire in a ring."""
    for i, (R, z) in enumerate(((25, 1), (27.5, 2.4), (25.5, 4.6), (28, 5.6))):
        put(f"Wire/Turn {i}", M.revolve(C.circle(1.1, 16).translate((R, 0)), 96).translate((0, 0, z)))
    for i, a in enumerate((70, 250)):
        x, y = 26.5 * math.cos(math.radians(a)), 26.5 * math.sin(math.radians(a))
        put(f"Wire/Tie {i}", box(-4, 4, -1.5, 1.5, -1, 8).rotate((0, 0, a)).translate((x, y, 0)))
    put("Wire/End", tube(curve((0, -28, 5.6), (14, -27, 6), (30, -28, 4), (42, -20, 2)), 2.2))


def cutters():
    half = [(-4, 6, 5), (-22, 10, 5), (-50, 17, 5), (-80, 15, 5), (-92, 12, 5)]
    jaw = C([[(-6, 0), (26, 0), (26, 1.6), (10, 10), (-6, 11)]])
    for side, up in (("1", 1), ("2", -1)):
        way = [(x, y * up, r) for x, y, r in half]
        put(f"Cutters/Grip {side}", stroke(way[1:], 5))
        put(f"Cutters/Jaw {side}", prism(jaw if up > 0 else jaw.mirror((0, 1)), -3.5, 3.5) + stroke([(x, y, 3.5) for x, y, _ in way[:2]], 3.5))
    put("Cutters/Pivot", M.cylinder(9, 6, 6, 48, True))


def knife():
    body = prism(rect(104, 17, r=5), -4, 4)
    put("Knife/Handle", body - box(-36, 40, -2.2, 2.2, 3, 5))
    put("Knife/Slider", box(8, 24, -3.6, 3.6, 3.2, 6.6))
    blade = prism(C([[(51, -5), (92, -5), (83, 5), (51, 5)]]), -0.5, 0.5)
    cuts = [box(-0.2, 0.2, -9, 9, 0.35, 1).rotate((0, 0, 42)).translate((x, 0, 0)) for x in (58, 67, 76)]
    put("Knife/Blade", blade - union(cuts))


def tweezers():
    for side, up in (("1", 1), ("2", -1)):
        way = [(-60, 0.8, 4.5), (-46, 1.6, 4.5), (-10, 7, 4.5), (18, 6.5, 3.6), (52, 1.3, 1)]
        slabs = [box(x - 0.1, x + 0.1, y * up - 0.7, y * up + 0.7, -h, h) for x, y, h in way]
        put(f"Tweezers/{side}", union([M.batch_hull([a, b]) for a, b in zip(slabs, slabs[1:])]))


def ruler():
    put("Ruler/Body", box(0, 104, 0, 24, 0, 2))
    marks = [box(x - 0.25, x + 0.25, 24 - (11 if i % 2 == 0 else 6), 24, 2, 2.1) for i, x in enumerate(np.arange(2, 103, 5))]
    put("Ruler/Marks", union(marks))


def meter():
    put("Meter/Body", M.hull(prism(rect(70, 112, r=8), 0, 18) + prism(rect(64, 106, r=6), 18, 22)))
    put("Meter/Display", box(-26, 26, 22, 46, 22, 22.4))
    put("Meter/Dial", M.cylinder(5, 17, 16, 64).translate((0, -4, 22)) - box(-1, 1, 0, 14, 26, 28))
    for i, x in enumerate((-20, 0, 20)):
        put(f"Meter/Socket {i}", ring(5, 3, 0, 1).translate((x, -40, 22)))
    for i, (x, X) in enumerate(((0, 62), (20, 82))):
        put(f"Meter/Plug {i}", M.cylinder(14, 4, 4, 32).translate((x, -40, 22)))
        put(f"Meter/Lead {i}", tube(curve((x, -40, 36), (x + 4, -46, 44), (x + 22, -58, 24), (X - 6, -62, 6), (X, -44, 4)), 3))
        way = lathe((0, 3), (4, 4.2), (44, 4.2), (47, 6), (50, 4), (58, 2.4)) + lathe((58, 1), (78, 0.8), (82, 0.2))
        put(f"Meter/Probe {i}", way.rotate((0, 0, 90)).translate((X, -44, 4)))


def driver():
    handle = lathe((0, 6), (3, 9), (44, 9), (52, 6.5), (58, 7.5), (62, 5))
    grooves = [M.cylinder(44, 2.4, 2.4, 24).rotate((0, 90, 0)).translate((-1, 10.2 * math.cos(a), 10.2 * math.sin(a))) for a in np.radians(range(0, 360, 60))]
    put("Driver/Handle", handle - union(grooves))
    tip = lathe((62, 2.6), (122, 2.6), (130, 0.8))
    corners = [box(121, 133, 0.55, 5, 0.55, 5).rotate((a, 0, 0)) for a in (0, 90, 180, 270)]
    put("Driver/Blade", tip - union(corners))


def tape():
    put("Tape/Roll", ring(30, 21, 0, 14))
    put("Tape/Core", ring(21, 18.5, 0, 14))
    way = curve((0, -30.3, 0), (16, -31, 0), (32, -35, 0), (46, -32, 0))
    low, high = way + (0, 0, 0.01), way + (0, 0, 13.99)
    n = len(way)
    i = np.arange(n - 1)
    faces = np.vstack([np.stack([i, i + 1, i + 1 + n], 1), np.stack([i, i + 1 + n, i + n], 1)])
    put("Tape/End", (np.vstack([low, high]), faces))


def tubing():
    for i, (x, y, long) in enumerate(((0, 0, 62), (8, 13, 52), (-4, 26, 62))):
        q = M.cylinder(long, 4, 4, 48) - M.cylinder(long + 2, 3.1, 3.1, 48).translate((0, 0, -1))
        put(f"Tubing/{i}", q.rotate((0, 90, 0)).translate((x, y, 0)))


def plug(name, kind, at, turn):
    """A plug whose cable leaves at `at`; it points along x before the turn."""
    if kind == "C":
        grip, metal = M.hull(prism(rect(6, 10, r=2), 0, 20) + prism(rect(5, 9, r=2), 0, 21)), prism(rect(2.6, 8.4, r=1.29), 21, 28)
        metal -= prism(rect(1.8, 7.6, r=0.89), 23, 29)
    else:
        grip, metal = prism(rect(8, 15.5, r=2), 0, 24), prism(rect(4.5, 12), 24, 37) - prism(rect(3.7, 11.2), 26, 38)
        metal += box(-1.6, 0, -5.4, 5.4, 25, 36.6)
    neck = M.cylinder(7, 2.2, 3, 32).translate((0, 0, -6))
    for part, q in (("Grip", grip + neck), ("Metal", metal)):
        put(f"{name}/{part}", q.rotate((0, 90, 0)).rotate((0, 0, turn)).translate(at))


def cables():
    for name, kind in (("Cable A-C", "A"), ("Cable C-C", "C")):
        way = [(26, 0, 0), (12, 0, 0), (-14, 2, 0), (-32, 18, 0), (-14, 34, 0), (10, 22, 1), (-6, 6, 4), (-34, 0, 4), (-52, 14, 1), (-44, 36, 0), (-14, 42, 0), (12, 40, 0), (26, 40, 0)]
        put(f"{name}/Cable", tube(curve(*way), 3.4))
        plug(f"{name}/C", "C", (30, 0, 0), 0)
        plug(f"{name}/Other", kind, (30, 40, 0), 0)


def epoxy():
    flat = box(-1, 0, -13, 13, -0.6, 0.6).translate((-40, 0, 0))
    tube = M.hull(flat + lathe((14, 9.5), (15, 9.5))) + lathe((15, 9.5), (18, 5), (22, 5))
    for i, y in enumerate((-15, 15)):
        for name, q in (("Tube", tube), ("Fold", box(-46, -40, -13, 13, -1.4, 1.4)), ("Cap", lathe((22, 6), (34, 5)))):
            put(f"Epoxy/{name} {i}", q.translate((0, y, 0)))


def nut():
    chamfer = lathe((-6.5, 14.4), (-4.7, 18.5), (4.7, 18.5), (6.5, 14.4), sides=96).rotate((0, 90, 0))
    put("Nut", (M.cylinder(13, 18.5, 18.5, 6, True) ^ chamfer) - M.cylinder(20, 7.4, 7.4, 64, True))


def sticks():
    for i, (y, a) in enumerate(((0, 4), (7, -3), (13, 2))):
        put(f"Toothpick/{i}", lathe((-33, 0.1), (-25, 1.1), (25, 1.1), (33, 0.1), sides=20).rotate((0, 0, a)).translate((0, y, 0)))


def pencil():
    rod = M.cylinder(96, 4.2, 4.2, 6).rotate((0, 90, 0))
    cone = lathe((-1, 4.6), (74, 4.6), (96, 0.1))
    put("Pencil/Wood", (rod ^ cone) - box(91, 99, -5, 5, -5, 5))
    put("Pencil/Lead", (rod ^ cone) ^ box(91, 99, -5, 5, -5, 5))
    put("Pencil/Band", lathe((-10, 4.3), (0, 4.3)))
    put("Pencil/Rubber", lathe((-19, 3.2), (-17, 4), (-10, 4)))


def pen():
    put("Pen/Barrel", lathe((-58, 4), (-56, 5), (14, 5), (18, 3.6), (22, 3.6)))
    put("Pen/Tip", lathe((22, 1.6), (28, 1.2)))
    put("Pen/Cap", lathe((36, 5.6), (62, 5.6), (64, 4.8)) + box(36, 58, -1.2, 1.2, 5, 7))


def grease():
    put("Grease/Pot", M.cylinder(15, 21, 22, 96))
    lid = M.cylinder(10, 24, 24, 96).translate((0, 0, 15))
    notches = [M.cylinder(12, 1, 1, 12).translate((24.4 * math.cos(a), 24.4 * math.sin(a), 14)) for a in np.radians(range(0, 360, 12))]
    put("Grease/Lid", lid - union(notches))


def axial():
    """Diodes and resistors: length and width of the body, places of the bands from its left end."""
    for name, size, d, bands in (
        ("1N4148", 3.9, 1.95, [0.35]), ("BAT85S", 4.1, 2.0, [0.5]),
        ("330", 6.3, 2.3, [0.6, 1.5, 2.4, 3.3, 4.9]), ("10k", 3.7, 2.1, [0.4, 0.95, 1.5, 2.05, 2.7]),
    ):  # fmt: skip
        put(f"{name}/Body", between((-size / 2, 0, 0), (size / 2, 0, 0), d, segments=32))
        put(f"{name}/Bands", union([between((v - size / 2, 0, 0), (v - size / 2 + 0.45, 0, 0), d + 0.06, segments=32) for v in bands]))
        put(f"{name}/Leads", union([between((s * size / 2, 0, 0), (s * 9, 0, 0), 0.5) for s in (-1, 1)]))


def radial():
    """Capacitors and the transistor."""

    def leads(name, *ends):
        put(f"{name}/Leads", union([between(a, b, 0.5) for a, b in ends]))

    body = can((0, 0, 0), (-1, 0, 0), 5.2, 11.2)
    stripe = (can((0, 0, 0), (-1, 0, 0), 5.26, 11.2) - body) ^ box(-10.6, -2, 0.9, 4, 2.6, 6)
    put("Can/Body", body)
    put("Can/Stripe", stripe)
    leads("Can", ((-0.3, -1, 2.6), (9, -1, 2.6)), ((-0.3, 1, 2.6), (7, 1, 2.6)))
    put("Pillow/Body", pillow())
    leads("Pillow", *(((1, y, 0), (10, y, 0)) for y in (-2.5, 2.5)))
    put("Lens/Body", M.sphere(1, 64).scale((2.75, 2.75, 1.25)))
    leads("Lens", *(((1, y, 0), (10, y, 0)) for y in (-1.27, 1.27)))
    put("TO-92/Body", to92().transform(((0, 0, -1, 0), (1, 0, 0, 0), (0, -1, 0, 0))))
    leads("TO-92", *(((-0.5, y, 0), (9, y, 0)) for y in (-1.27, 0, 1.27)))


if __name__ == "__main__":
    for tool in (iron, reel, coil, cutters, knife, tweezers, ruler, meter, driver, tape, tubing, cables, epoxy, nut, sticks, pencil, pen, grease, axial, radial):
        tool()
    glb.write(ROOT / "var/manual/common.glb", parts)
    print(len(parts), "parts")
