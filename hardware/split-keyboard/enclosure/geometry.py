"""Shared Split Keyboard shapes in millimetres. Run via case.py or caps.py."""

import csv
import math
import sys
from itertools import pairwise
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
DEPTH = 6.22  # from the switch plane at the front down to the floor frame, sets the height of the case
POCKET = 0.50  # deep, for a magnet ring in the bottom. The base is thicker by the same amount
C, S = math.cos(math.pi / 60), math.sin(math.pi / 60)


def floor(y):
    return -DEPTH - (y + 1.2) * math.tan(math.pi / 60)


H = -floor(0) * C
F = Y / C + (H - 4.325) * S / C


def to_floor(q):
    """Key frame to floor frame, in which everything on the floor of the base is placed. It is level, z = 1 is the
    top of the floor. Rear windows are level too, the keys slope three degrees."""
    return q.rotate((3, 0, 0)).translate((0, 0, H))


def from_floor(q):
    return q.translate((0, 0, -H)).rotate((-3, 0, 0))


def world(q):
    """Key frame to desk frame, z = 0 is the desk."""
    return to_floor(q).translate((0, 0, POCKET))


def local(q):
    return from_floor(q.translate((0, 0, -POCKET)))


def btm(q):
    return from_floor(q.translate((0, H * S / C, 0)))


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


def facing(row):
    """+1 with the wire of the stabiliser to the rear. The cap of Enter lies turned, so its wire is in front."""
    return -1 if row["cap_turn"] == "180" else 1


def stems(row):
    """Both stems of the stabiliser of a wide key, none for the others."""
    return tuple(map(float, row["stems"].split()))


# Kailh Choc V1 stabiliser from the maker's drawings BSPG1350-WD002 (stem),
# -WD003 (housing) and BWPG1350-07002 and -07003 (wires of 76.00 and 24.00).
# It is pushed into the deck from below until the flange meets a 1.20 lid. The
# wire lies between lid and housing. The stems stand behind the switch, so
# that the wire clears its catch.
BEHIND = 0.50
LID = TOP - 1.20


def _placed(q, y, side):
    return (q if side > 0 else q.mirror((0, 1, 0))).translate((0, y, 0))


def stab(at, y, side=1, parts=False):
    """Housings, stems and wire of a wide key. y is the line of the switch, side +1 has the wire to the rear."""
    c, top = BEHIND + 0.45, TOP + 0.80
    axis_y, axis_z = c + 7.31, top - 2.47
    pin = top + 5.0
    housings, crosses, wire = [], [], []
    for x in at:
        body = box(x - 3.15, x + 3.15, c - 3.30, c + 3.30, top - 3, top)
        body += box(x - 3.65, x + 3.65, c - 3.80, c + 3.80, top - 3, top - 2)
        body -= box(x - 2.25, x + 2.25, c - 2.40, c + 2.40, top - 4, top + 1)
        for s in (-1, 1):
            body += box(*sorted((x + s * 3.0, x + s * 3.35)), c - 0.75, c + 0.75, top - 0.75, top - 0.15)
        tongue = box(x - 1.6, x + 1.6, c + 3.2, c + 6.76, top - 3, top)
        tongue += box(x - 1.6, x + 1.6, c + 5.29, c + 8.32, top - 4.3, top - 1.9)
        tongue += box(x - 1.6, x + 1.6, c + 7.8, c + 9.01, top - 3, top - 1.9)
        tongue -= box(x - 3, x + 3, c + 6.76, c + 7.86, top - 2.45, top)
        tongue -= box(x - 0.8, x + 0.8, c + 3, c + 7.3, top - 2.4, top + 1)
        tongue -= m.Manifold.cylinder(9, 0.55, 0.55, 24, True).rotate((0, 90, 0)).translate((x, axis_y, top - 2.45))
        housings.append(body + tongue)
        slider = box(x - 2, x + 2, c - 2.15, c + 2.15, pin - 6.7, pin - 2.2)
        slider -= box(x - 0.7, x + 0.7, c - 3, c + 3, pin - 5.4, pin - 2.6)
        slider += box(x - 2.1, x + 2.1, BEHIND - 0.5, BEHIND + 0.5, pin - 2.2, pin)
        crosses.append(slider + box(x - 0.5, x + 0.5, BEHIND - 2, BEHIND + 2, pin - 2.2, pin))
        angle = math.degrees(math.atan2(pin - 3.73 - axis_z, axis_y - BEHIND))
        leg = m.Manifold.cylinder(9.5, 0.5, 0.5, 24).rotate((90 - angle, 0, 0))
        wire.append(leg.translate((x, axis_y, axis_z)))
    bar = m.Manifold.cylinder(at[1] - at[0] + 1, 0.5, 0.5, 24)
    wire.append(bar.rotate((0, 90, 0)).translate((at[0] - 0.5, axis_y, axis_z)))
    out = [_placed(union(q), y, side) for q in (housings, crosses, wire)]
    return out if parts else union(out)


def stab_cut(at, y, side=1):
    """Opening in the deck. Only the housings and the legs of the wire pass the lid."""
    c = BEHIND + 0.45
    q = [box(at[0] - 0.8, at[1] + 0.8, c + 6.51, c + 8.11, -9, LID + 0.10)]
    for x in at:
        q.append(box(x - 3.25, x + 3.25, c - 3.45, c + 3.45, -9, 9))
        q.append(box(x - 1.8, x + 1.8, c + 3, c + 8, -9, 9))
        q.append(box(x - 3.80, x + 3.80, c - 3.95, c + 3.95, -9, LID))
        q.append(box(x - 1.8, x + 1.8, c, c + 9.16, -9, LID + 0.15))
    return _placed(union(q), y, side)


def stab_feet(at, y, side=1):
    """Supports on the base, 0.15 below the flanges. The bottom of the stroke rests on them."""
    c = BEHIND + 0.45
    q = [box(a, a + 1.05, c - 3.10, c + 3.20, floor(y) + 0.4, LID - 1.15) for x in at for a in (x - 3.40, x + 2.35)]
    return _placed(union(q), y, side)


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
    return from_floor(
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
