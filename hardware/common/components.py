"""Leaded parts and wires for the drawings of the assembly guides. Millimetres; bodies lie on z = 0."""

import math
import sys

sys.dont_write_bytecode = True

import manifold3d as m
import numpy as np

from common.cad import box, prism, union

M = m.Manifold
XIAO = ("XIAO board", "XIAO shield", "XIAO pads", "XIAO antenna", "XIAO small parts",
        "USB-C", "USB-C tongue", "USB-C contacts")


def centre(mesh):
    points, _ = mesh
    return (points.min(0) + points.max(0)) / 2


def between(a, b, d, end=None, segments=20):
    """A rod from point to point. `end` is its diameter at b."""
    a, b = np.array(a, float), np.array(b, float)
    length = float(np.linalg.norm(b - a))
    z = (b - a) / length
    x = np.cross((0, 1, 0) if abs(z[1]) < 0.9 else (1, 0, 0), z)
    x /= np.linalg.norm(x)
    rod = M.cylinder(length, d / 2, (end or d) / 2, segments)
    return rod.transform(np.column_stack([x, np.cross(z, x), z, a]))


def wire(points, d=0.55, segments=12):
    """A round wire through the points, with round corners as wide as itself."""
    pieces = [between(a, b, d, segments=segments) for a, b in zip(points, points[1:])]
    balls = [M.sphere(d / 2, segments).translate(p) for p in points[1:-1]]
    return union(pieces + balls)


def axial(a, b, body, d, lead=0.55, ring=None, deep=1.6):
    """A resistor or diode between two holes, given as points on the board. Leads go `deep` mm into it.
    `body` is its length and `ring` the distance of the cathode ring from the end near a.
    Returns the leads, the body and the ring."""
    a, b = np.array(a, float), np.array(b, float)
    up, way = np.array([0, 0, d / 2]), (b - a) / np.linalg.norm(b - a)
    middle = (a + b) / 2 + up
    leads = wire([a - (0, 0, deep), a + up, b + up, b - (0, 0, deep)], lead)
    case = between(middle - way * body / 2, middle + way * body / 2, d, segments=32)
    if ring is None:
        return leads, case, None
    at = middle - way * (body / 2 - ring)
    band = between(at, at + way * 0.45, d + 0.04, segments=32)
    return leads, case - band, band


def can(base, way, d, length):
    """An electrolytic capacitor that lies on the board: middle of its lead side, and direction to its top."""
    way = np.array(way, float) / np.linalg.norm(way)
    foot = np.array(base, float) + (0, 0, d / 2)
    neck = [
        between(foot, foot + way * 0.9, d, segments=48),
        between(foot + way * 0.9, foot + way * 1.5, d - 0.5, segments=48),
        between(foot + way * 1.5, foot + way * length, d, segments=48),
    ]
    return union(neck)


def to92(width=4.6, depth=3.6, height=4.6):
    """The body of a TO-92 standing on z = 0 with its flat side at -y."""
    round_ = m.CrossSection.circle(width / 2, 48)
    flat = m.CrossSection.square((width + 1, depth), True).translate((0, width / 2 - depth / 2))
    return M.extrude(round_ ^ flat, height)


def tube(points, d=0.55, sides=12):
    """A wire as one skin, so that its bends draw no lines."""
    p = np.array(points, float)
    way = np.gradient(p, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    side = np.cross(way[0], (0, 0, 1) if abs(way[0][2]) < 0.9 else (1, 0, 0))
    turns = np.linspace(0, 2 * math.pi, sides, endpoint=False)
    skin = []
    for at, w in zip(p, way):
        side = side - w * side.dot(w)
        side /= np.linalg.norm(side)
        up = np.cross(w, side)
        skin.append(at + (np.outer(np.cos(turns), side) + np.outer(np.sin(turns), up)) * d / 2)
    n, i = len(p), np.arange(sides)
    j = (i + 1) % sides
    faces = [np.stack([[k * sides + i, k * sides + j, k * sides + sides + j], [k * sides + i, k * sides + sides + j, k * sides + sides + i]]).transpose(0, 2, 1).reshape(-1, 3) for k in range(n - 1)]
    faces += [np.stack([0 * i[1:-1], j[1:-1], i[1:-1]], 1), np.stack([0 * i[1:-1], i[1:-1], j[1:-1]], 1) + (n - 1) * sides]
    return np.vstack(skin), np.vstack(faces)


def pillow():
    """The dipped body of a small capacitor, lying."""
    turns = [(k, math.radians(90 * k + 90 * i / 8)) for k in range(4) for i in range(9)]
    rings = [
        [((w - 1.2) * (1, -1, -1, 1)[k] + 1.2 * math.cos(t), (w - 1.2) * (1, 1, -1, -1)[k] + 1.2 * math.sin(t), z) for k, t in turns]
        for w, z in ((2.3, -1.6), (2.75, -1.2), (2.75, 1.2), (2.3, 1.6))
    ]
    return union([M.hull_points(a + b) for a, b in zip(rings, rings[1:])])


def cell_holder():
    """The CR2032 holder MYOUNG BS-08-B2AA016 after its drawing MY-CP-0076. The middle of the cell is at x = y = 0, the
    solder side on z = 0, and the wide tab, which is +, points to +x. Returns the housing and the contacts."""

    def even(half):
        """An outline from its lower half, left to right."""
        return m.CrossSection([[*half, *((x, -y) for x, y in reversed(half))]])

    def bar(x, X, half, z, Z):
        return box(x, X, -half, half, z, Z)

    def sector(r, R, a, b):
        t = np.radians(np.linspace(a, b, 12))
        ring = np.stack([np.cos(t), np.sin(t)], 1)
        return m.CrossSection([np.vstack([ring * R, ring[::-1] * r])])

    # A floor between a wall round the minus end and a lower one round the plus end.
    round_ = m.CrossSection.circle(11.15, 128) ^ even([(-12, -7.85), (0.1, -7.85)])
    plan = round_ + even([(0, -7.85), (7.95, -7.85), (9.06, -6.5), (12.95, -6.5)])
    plan -= even([(10, -4.95), (12.17, -4.95), (12.17, -4.46), (13, -4.46)])
    lugs = sector(9.1, 10.3, 142, 161) + sector(9.1, 10.3, 199, 218)
    walls = prism(plan, 0, 5.3) ^ (box(-12, -6.4, -8, 8, 0, 5.3) + box(6.4, 13, -8, 8, 0, 4.7))
    body = prism(plan, 0, 1) + walls - M.cylinder(5, 10.15, 10.15, 128).translate((0, 0, 1))
    body += prism(lugs, 4.4, 5.3)
    body -= union([
        prism(lugs, -1, 1.1), bar(-2.1, 5.55, 4, 0.7, 2), bar(-5.4, -2, 3.8, 0.7, 2),
        bar(-9.5, -6.3, 1.35, -1, 2), bar(-12, -9.4, 0.95, -1, 0.22),
    ])  # fmt: skip
    # Minus: a tab, a step up through the floor and a spring like a frame.
    way = [(-7.45, 0.1), (-6.4, 0.86), (-2.4, 0.86), (-0.5, 0.95), (1, 1.2), (2.4, 1.7), (3.7, 2.4), (4.9, 3.3)]
    sheet = union([between((x, 0, z), (X, 0, Z), 0.2).scale((1, 40, 1)) for (x, z), (X, Z) in zip(way, way[1:])])
    outer = even([
        (-7.5, -0.9), (-6.4, -0.9), (-6.3, -2.2), (-5.3, -2.2), (-5.3, -3.7), (-2.95, -3.7), (-2.95, -2.2), (-1.7, -2.2),
        (-0.6, -3), (0.2, -3.55), (5, -3.55),
    ])  # fmt: skip
    frame = outer - even([(-5.3, -1.38), (-2.4, -1.38), (-1.1, -2.2), (0, -2.76), (4.1, -2.76)])
    minus = bar(-11.85, -7.4, 0.9, 0, 0.2) - M.cylinder(1, 0.35, 0.35, 24, True).translate((-8.9, 0, 0))
    minus += sheet ^ prism(frame, 0, 5)
    # Plus: a tab, a plate that stands in the housing and a leaf with a lip over the edge of the cell.
    tip = even([(12, -1.4), (13.35, -1.4), (13.9, -1.16), (14.17, -0.8), (14.25, -0.4)])
    end = bar(10, 13.2, 1.4, 0, 0.2) + prism(tip, 0, 0.2)
    plus = end - M.cylinder(1, 0.45, 0.45, 24, True).translate((13.16, 0, 0))
    plus += union([
        bar(11.95, 12.15, 4.9, 0, 4.6), bar(10, 12.1, 3, 0, 0.2), bar(10, 10.2, 3.9, 0.1, 4.4), bar(8.4, 10.2, 4, 4.25, 4.45),
    ])  # fmt: skip
    return body, minus + plus
