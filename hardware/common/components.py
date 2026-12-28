"""Leaded parts and wires for the drawings of the assembly guides. Millimetres; bodies lie on z = 0."""

import sys

sys.dont_write_bytecode = True

import manifold3d as m
import numpy as np

from common.cad import union

M = m.Manifold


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
