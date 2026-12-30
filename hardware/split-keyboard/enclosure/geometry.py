"""Shared Split Keyboard shapes in millimetres. Run via case.py or caps.py."""

import csv
import math
import sys
from itertools import pairwise
from math import hypot
from pathlib import Path

import manifold3d as m
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from common import switch
from common.cad import box, read, union, write  # noqa: F401

U = 19.05
TOP = 2.20
D, Y = 95.25, 94.525
C, S = math.cos(math.pi / 60), math.sin(math.pi / 60)


def floor(y):
    return -4.92 - (y + 1.2) * math.tan(math.pi / 60)


H = -floor(0) * C
F = Y / C + (H - 4.325) * S / C


def world(q):
    """Key frame to desk frame. Rear windows are level, keys slope three degrees."""
    return q.rotate((3, 0, 0)).translate((0, 0, H))


def local(q):
    return q.translate((0, 0, -H)).rotate((-3, 0, 0))


def btm(q):
    return local(q.translate((0, H * S / C, 0)))


with (HERE / "keys.csv").open() as table:
    KEYS = list(csv.DictReader(table))


def rows(right):
    return (k for k in KEYS if k["side"] == "LR"[right])


def cyl(x, y, r, z, Z):
    return m.Manifold.cylinder(Z - z, r, r, 32).translate((x, y, z))


def rot(point, turn):
    x, y = point
    for _ in range(turn // 90):
        x, y = -y, x
    return x, y


def rr(x0, x1, y0, y1, r):
    """rounded rectangle; r = one radius or (right rear, left rear, left front, right front)."""
    r = (r,) * 4 if not isinstance(r, tuple) else r
    P = []
    for R, cx, cy, t in (
        (r[0], x1 - r[0], y1 - r[0], 0),
        (r[1], x0 + r[1], y1 - r[1], 90),
        (r[2], x0 + r[2], y0 + r[2], 180),
        (r[3], x1 - r[3], y0 + r[3], 270),
    ):
        P += [
            (
                cx + R * np.cos(np.radians(t + 90 * i / 8)),
                cy + R * np.sin(np.radians(t + 90 * i / 8)),
            )
            for i in range(9)
        ]
    return P


def loft(rings):
    """Hull each successive pair of (outline, z) rings."""
    return union(
        [
            m.Manifold.hull_points(
                [(x, y, z) for x, y in p] + [(x, y, Z) for x, y in q]
            )
            for (p, z), (q, Z) in pairwise(rings)
        ]
    )


HALF = 12.0  # stem to stem 24.00 +-0.15


def flip(q, s):
    return q if s > 0 else q.mirror((0, 1, 0))


def stab(x, y, side=1, down=0, parts=False):
    """Bought stabiliser standing on the plate top (TOP). side +1: wire to the rear. down = how far the stems are pressed."""
    P = TOP
    H = []
    S = []
    for k in (-1, 1):
        h = union(
            [
                box(-2.925, 2.925, -7.23, 7.93, P, P + 1.2)
                - box(-2.05, 2.05, -2.95, 3.25, P - 1, P + 2),  # flange 15.16 x 1.20
                box(-2.925, 2.925, -4.08, -2.95, P, P + 4.05),
                box(
                    -2.925, 2.925, 3.25, 4.54, P, P + 4.05
                ),  # end walls, 8.65 over all, 4.05 high
                m.Manifold.hull_points(
                    [
                        (i, j, P + k_)
                        for i in (-2.925, 2.925)
                        for j, k_ in (
                            (-5.46, 0),
                            (6.85, 0),
                            (-5.46, -2.0),
                            (-3.8, -4.45),
                            (4.5, -4.45),
                            (6.85, -3.3),
                        )
                    ]
                )
                - box(-2.05, 2.05, -2.95, 3.25, P - 3.6, P + 1)
                - box(-0.75, 0.75, 0, 9, P - 2.6, P + 1),  # body 12.40, 4.45 deep
                box(
                    -0.85, 0.85, -5.85, -5.4, P - 2.0, P - 1.25
                ),  # clip under the plate
                box(-2.925, 2.925, 6.8, 9.77, P - 3.3, P - 2.42),
            ]
        )  # hook that holds the wire
        st = union(
            [
                box(-1.95, 1.95, -2.7, 3.0, P + 1.5, P + 4.2),
                box(-1.95, 1.95, -0.625, 0.625, P + 4.2, P + 7.3),
                box(-0.54, 0.54, -1.95, 1.95, P + 4.2, P + 7.3),
            ]
        ).translate(
            (0, 0, -down)
        )  # cross 3.90 × 1.25 / 1.08 cross, seated 0.40 below 7.70 free height
        H.append(h.translate((k * HALF, 0, 0)))
        S.append(st.translate((k * HALF, 0, 0)))
    a = 7.97
    zt = P + 2.1 - down
    r = 0.5
    zc = P - 1.92
    wire = [
        m.Manifold.cylinder(2 * HALF, r, r, 24)
        .rotate((0, 90, 0))
        .translate((-HALF, a, zc))
    ]
    for k in (-1, 1):
        L = hypot(a + 1.9, zt - zc)
        ang = np.degrees(np.arctan2(zt - zc, a + 1.9))
        wire.append(
            m.Manifold.cylinder(L, r, r, 24)
            .rotate((90 - ang, 0, 0))
            .translate((k * HALF, a, zc))
        )
    out = [flip(union(q), side).translate((x, y, 0)) for q in (H, S, wire)]
    return out if parts else union(out)


LID = 1.1


def cut(x, y, side=1, c=0.30):
    """Recess, wire channel and passages for inserting the stabiliser from above."""
    q = []
    for k in (-1, 1):
        X = k * HALF
        q += [
            box(X - 3.125, X + 3.125, -5.55, 7.25, -9, 9),
            box(X - 0.85 - c / 2, X + 0.85 + c / 2, 6.9, 8.15, -9, 9),
            box(X - 2.95 - c / 2, X + 2.95 + c / 2, -6.4, 9.77 + c, -9, TOP - LID),
        ]
        q += [
            box(*sorted((k * 6.9, k * 9.1)), 4.1, 6.95, -9, 9),
            box(*sorted((k * 6.9, k * 9.1)), 6.8, 7.2, -0.8, TOP - LID),
        ]  # passage in the lid (the maker has it at 0.1 to 2.6; here nearer to the channel, so less tilt is needed), open to the channel under the lid
    q += [
        box(-HALF, HALF, 7.05, 9.05, -9, TOP - LID),
        box(-7.1, 7.1, 5.6, 7.2, -0.8, TOP - LID),
    ]
    return flip(union(q), side).translate((x, y, 0))


B1, B2 = (-2.325, 2.325), (-1.3, 1.3)


def rects(turn):
    """Rectangles of body and leads for the switch turned by 0, 90, 180, 270 deg; 0 = pins at the left (from above)."""
    p1, p2 = reversed(switch.PINS)
    R = [
        (p1[0] + B1[0], p1[0] + B1[1], p1[1] - 2.275, p1[1] + 2.5),
        (p2[0] + B1[0], p2[0] + B1[1], p2[1] - 2.5, p2[1] + 2.275),
        (p1[0] + B2[0], p1[0] + B2[1], p1[1] - 4.875, p1[1] - 2.275),
        (p2[0] + B2[0], p2[0] + B2[1], p2[1] + 2.275, p2[1] + 4.875),
    ]
    out = []
    for a, b, c, d in R:
        P = [(a, c), (b, d)]
        for _ in range(turn // 90):
            P = [(-y, x) for x, y in P]
        out.append(
            (
                min(P[0][0], P[1][0]),
                max(P[0][0], P[1][0]),
                min(P[0][1], P[1][1]),
                max(P[0][1], P[1][1]),
            )
        )
    return out  # two body halves, two pads


def axis(x, wid, h, ya, yb, rad):
    return local(
        m.Manifold.hull_points(
            [
                (i, j, z + 4.325)
                for i, z in rr(x - wid / 2, x + wid / 2, -h / 2, h / 2, rad)
                for j in (F + ya, F + yb)
            ]
        )
    )


def socket(x, y, d, h=0.0):
    parts = [
        box(
            x + a,
            x + A,
            y + b,
            y + B,
            (-3.4 if i < 2 else -2.5) + h,
            (-1.6 if i < 2 else -2.2) + h,
        )
        for i, (a, A, b, B) in enumerate(rects(d))
    ]
    for pos in switch.PINS:
        a, b = rot(pos, d)
        parts.extend(
            [
                cyl(x + a, y + b, 1.45, -1.7 + h, -0.35 + h),
                cyl(x + a, y + b, 0.45, -3.0, 0),
            ]
        )
    return union(parts)


def post(x, y):
    return switch.peg().translate((x, y, 0))


def cross(x, y, d):
    a = rects(d)[:2]
    return x + (min(p[0] for p in a) + max(p[1] for p in a)) / 2, y + (
        min(p[2] for p in a) + max(p[3] for p in a)
    ) / 2
