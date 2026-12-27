"""Printed case for the two boards. `python case.py` writes the STL files to stl/.

Millimetres. The origin lies midway between the keys, +y points to the USB side
and +z to the keys. This file draws the case mirrored, with the power slider at +x;
`real` turns a part round to the finished keyboard, which has the slider on the left.
"""

import sys

sys.dont_write_bytecode = True

from math import cos, pi, sin, sqrt
from pathlib import Path

import manifold3d as m
import numpy as np

HERE = Path(__file__).resolve().parent
M, C = m.Manifold, m.CrossSection

# Outside: 44 x 42.5 mm.
HALF = 21.25  # half the depth
CORNER, POWER = 7.55, 2.8  # superellipse corners
WALL = 1.02  # thinnest wall of the frame; the printer asks for 1.0

# Heights. The board lies with its parts toward the floor.
BOARD, BOARD_TOP = -3.60, -2.0
DECK = 1.95  # plate over the board that carries the keys
FLOOR = -9.91  # inside of the base, and the seam
UNDER = FLOOR - 1.60
CAPS = HALF - 18.75  # the caps were drawn for a case 37.5 deep

USB_X = -10.26
USB_Z = (-8.845, -4.625)  # opening
KNOB = -2.02  # shift of the power slider from its first place
SCREW_X, SCREW_Z = 1.60, -6.75  # rear screw, between USB port and slider
SLIDE = 1.2  # the base closes with this last movement to the rear
# Three sliders differ in the toe of the battery lock only; notches in the lower edge tell
# them apart. Use the first of 1, 2, 3 with which the base comes off at OFF.
TOES = {"slider-1": 2.30, "slider-2": 2.00, "slider-3": 1.70}
CELL, CELL_TURN = (-7.0, -9.64), 345  # seen on the finished keyboard
HOOKS = ((-11.8, 0.0), (-0.75, 0.5))  # y, and how much lower to pass the XIAO
# Hooks at the slider's side: y, half width, reach. The first stands in the round corner.
LEFT = ((-15.5, 1.1, 19.95), (0.4, 1.7, 20.35), (10.0, 1.7, 20.35))

# Wider spots inside the frame, open from below: side, y from, y to, reach.
HOLDER = (1, -12.32115, -4.085997, 20.721086)
XIAO = (-1, -4.432, HALF - 1.058, 19.65)
# The boards differ beside the XIAO's outer pads. The order of the recesses changes only
# how the STL surface is cut into triangles.
BOARDS = {
    "prod2-sm": [(-1, 4.682, 15.562, 20.5), HOLDER],
    "prod2-th": [HOLDER, (-1, 4.682, 15.562, 20.8)],
}
# Holes in the deck above the switch pins and pegs: x, y, diameter.
PINS = [
    *((9.95, 0, 5.8), (9.95, -5.5, 2.5), (9.95, 5.5, 2.5)),
    *((4.8, -5, 2.6), (13.75, 5, 2.1), (15.85, 0, 2.1)),
    *((-9.95, 0, 5.8), (-15.45, 0, 2.5), (-4.45, 0, 2.5)),
    *((-14.95, 5.15, 2.6), (-4.95, -3.8, 2.1), (-9.95, -5.9, 2.1)),
]


def union(parts):
    return M.batch_boolean(parts, m.OpType.Add)


def rect(w, d, x=0, y=0, r=0):
    a = C.square((w - 2 * r, d - 2 * r), True)
    return (a.offset(r, quality=48) if r else a).translate((x, y))


def prism(a, z, top):
    return M.extrude(a, top - z).translate((0, 0, z))


def box(x, X, y, Y, z, Z):
    return M.cube([X - x, Y - y, Z - z]).translate((x, y, z))


def rod(x, y, d, z, Z):
    return M.cylinder(Z - z, d / 2, quality=72).translate((x, y, z))


def port(x, z, w, h, y, Y, r):
    """Rounded bar along y."""
    return prism(rect(w, h, x, z, r), -Y, -y).rotate((90, 0, 0))


def bar(d, y, Y, D=None):
    """Round bar or cone along the rear screw."""
    q = M.cylinder(Y - y, d / 2, (D or d) / 2, quality=72).rotate((-90, 0, 0))
    return q.translate((SCREW_X, y, SCREW_Z))


def nut(y, Y, across):
    """Hexagon on the rear screw with two sides upright."""
    r = across / sqrt(3)
    c = C([[(r * sin(t * pi / 3), -r * cos(t * pi / 3)) for t in range(6)]])
    return prism(c, -Y, -y).rotate((90, 0, 0)).translate((SCREW_X, 0, SCREW_Z))


def along_y(points, y, Y):
    return prism(C([points]), -Y, -y).rotate((90, 0, 0))


def along_x(points, x, X):
    return prism(C([points]), x, X).rotate((90, 0, 90))


def real(q):
    return q.mirror([1, 0, 0])


def at_cell(q):
    return real(q.rotate((0, 0, CELL_TURN)).translate((*CELL, 0)))


def holder_plan():
    """Outline of the MYOUNG BS-08-B2AA016 cell holder, + contact toward +x."""
    a = C.circle(11.15, 96) ^ rect(12, 15.7, -6, 0)
    return a + rect(9.2, 15.7, 4.6, 0) + rect(12.95, 13.0, 6.475, 0)


def corner(t):
    a, b = cos(t * pi / 2), sin(t * pi / 2)
    f = (a**POWER + b**POWER) ** (-1 / POWER)
    return a * f, b * f


def solid(points, faces):
    points = np.ascontiguousarray(points, dtype="f")
    return M(m.Mesh(points, np.ascontiguousarray(faces, dtype="I")))


def neck(w, d, r):
    v = []
    for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
        for t in np.linspace(0, 1, 24):
            a, b = corner(t) if sx == sy else corner(t)[::-1]
            v.append((sx * (w / 2 - r + r * a), sy * (d / 2 - r + r * b)))
    return C([v])


def skin(rings, wall=True):
    """Outer skin through rings of (z, inset in x, inset in y).

    The walls stay flat behind the USB port and the hooks. The base bulges to meet them.
    """
    points = []
    for z, dx, dy in rings:
        X, Y, r = 22 - dx, HALF - dy, CORNER - max(dx, dy)
        for sx, sy in ((1, 1), (-1, 1), (-1, -1), (1, -1)):
            for t in np.linspace(0, 1, 19):
                a, b = corner(t) if sx == sy else corner(t)[::-1]
                x, y = sx * (X - r + r * a), sy * (Y - r + r * b)
                if not wall:
                    y += sy * 0.49 * max(0, 1 - (0.52 - dy) ** 2 / 18)
                elif z < -4.15:
                    y += sy * max(0, HALF - Y - 0.02)
                    if sx < 0:
                        lean = 0.57 * max(0, (-z - 7.36) / (9.91 - 7.36)) ** 2
                        x -= max(0, 22 - X) - lean
                points.append((x, y, z))
    n, k = 4 * 19, len(points)
    faces = []
    for i in range(1, n - 1):
        faces += [(0, i + 1, i), (k - n, k - n + i, k - n + i + 1)]
    for j in range(0, k - n, n):
        for i in range(n):
            a, b = j + i, j + (i + 1) % n
            faces += [(a, b, b + n), (a, b + n, a + n)]
    return solid(points, faces)


def frame(board):
    rings = [(FLOOR, 0.40, 0.50), (-9.68, 0.205, 0.42), (-9.38, 0.065, 0.34)]
    rings += [(-9.06, 0, 0.265), (-8.26, 0, 0.155), (-7.35, 0, 0.078)]
    rings += [(-6.25, 0, 0.025), (-5.0, 0, 0), (-1.41, 0, 0)]
    for t in np.linspace(0, 1, 19)[1:]:
        a, b = corner(t)
        rings.append((-1.41 + 0.86 * b, 0.86 * (1 - a), 0.35 * (1 - a)))
    outer = body = skin(rings)

    def slot(side, y, Y, reach):
        return rect(reach - 10, Y - y, side * (reach + 10) / 2, (y + Y) / 2)

    def inside(z):
        return outer.slice(z).offset(-WALL)

    plain = bore = rect(38.60, 2 * (HALF - 1.058), 0, 0, r=4.10)
    tabs = BOARDS[board]
    side, y, Y, reach = XIAO
    for r in tabs:
        bore = bore + slot(*r)
    # Beside the XIAO the lower part is 0.3 narrower, which leaves the hooks more hold.
    bore = bore + slot(side, y, Y, reach - 0.30) + slot(side, 1.68, Y, reach)
    limit = inside(-9.905)
    for z in (-9.0, -8.0, -6.5, -5.0, -3.0, -2.05):
        limit = limit ^ inside(z)
    body -= prism(bore ^ (limit + plain), FLOOR - 1, BOARD_TOP)
    for r in tabs:
        for z in (-8.85, -7.80):
            body -= prism(slot(*r) ^ inside(z), z, BOARD_TOP)
    body -= prism(slot(side, y, Y, reach) ^ limit, -6.0, BOARD_TOP)

    outside = neck(40.10, 34.26 + 2 * CAPS, CORNER - 1.95)
    body += prism(outside, BOARD_TOP, BOARD_TOP + DECK)
    body += prism(outside - neck(36.90, 31.06 + 2 * CAPS, CORNER - 3.55), -0.10, 3.03)

    # Rear wall, sill below the connector and its opening.
    low, high = USB_Z
    usb = box(USB_X - 5.6, USB_X + 5.6, HALF - 3, HALF - 1.058, FLOOR - 1, BOARD_TOP)
    body += box(-15, 16.40, HALF - 1.23, HALF - 0.95, FLOOR, BOARD_TOP) - usb
    sill = box(USB_X - 7.2, USB_X + 7.2, HALF - 2.05, HALF - 1.0, FLOOR, low - 0.02)
    body += sill ^ prism(rect(43, 2 * HALF - 1), FLOOR - 1, BOARD_TOP)
    mid, h = (low + high) / 2, high - low
    body -= port(USB_X, mid, 10.36, h, HALF - 4.1, HALF + 1.5, 1.72)

    body -= port(10.26, -7.04, 7.24, 3.00, HALF - 3.5, HALF + 3.5, 1.00)  # power slider
    for y, d in HOOKS:
        pocket = [(-20.95, -7.23 - d), (-20.63, -7.23 - d), (-19, -8.76 - d)]
        pocket = [*pocket, (-19, -4.42), (-20.95, -4.42)]
        body -= along_y(pocket, y - 2.43 - SLIDE, y + 2.43)
    for y, w, tip in LEFT:  # up through the channel, then to the rear over the ledge
        front, tip = y - w - 0.35 - SLIDE, tip + 0.4
        body -= box(18.0, tip, front, y + w + 0.35 - SLIDE, FLOOR - 1, -4.95)
        body -= box(18.0, tip, front, y + w + 0.45, -7.23, -4.95)

    a, b = SCREW_X - 2.3, SCREW_X + 2.3
    boss = box(a, b, HALF - 2.2, HALF - 1.0, FLOOR, -4.25)
    body += boss ^ prism(rect(43, 2 * HALF - 1), FLOOR - 1, BOARD_TOP)
    body -= bar(2.28, HALF - 3, HALF + 1)
    body -= bar(2.28, HALF - 0.72, HALF - 0.36, 3.00)
    body -= bar(3.44, HALF - 0.36, HALF + 1)
    for x, y, d in PINS:
        body -= rod(x, y, d, BOARD_TOP - 0.1, 1)
    return body


def base():
    rings = []
    for f in np.linspace(0, 1, 24):  # rounded lower edge, a full wall up to the seam
        t = (1 - f) * pi / 2
        inset = 2.4 * (1 - cos(t) ** (2 / 2.2))
        z = FLOOR - 0.09 - 1.51 * sin(t) ** (2 / 2.2)
        rings.append((z, 0.56 + inset, 0.53 + inset))
    s = skin([*rings, (FLOOR - 0.03, 0.56, 0.53), (FLOOR, 0.60, 0.58)], wall=False)

    for y, d in HOOKS:
        y, Y = y - 1.9, y + 1.9
        top, tip = (-6.20, -20.45) if d else (-5.30, -20.50)
        hook = box(-17.0, -15.30, y, Y, FLOOR - 0.1, top)
        hook += box(tip, -15.30, y, Y, -6.95 - d, top)
        s += hook + box(tip, -18.50 if d else -15.3, y, Y, -6.95 - d, -5.30 - d)
    for y, w, tip in LEFT:  # cut back at the rear end to find the ledge
        s += box(17.10, min(19.0, tip - 1.35), y - w, y + w, FLOOR - 0.1, -5.30)
        side = [(y - w, -7.12), (y + w - 0.84, -7.12), (y + w, -6.72)]
        s += along_x([*side, (y + w, -5.30), (y - w, -5.30)], 17.10, tip)

    # Post between slider and XIAO. The nut drops in from above, the screw pulls the
    # post against the boss in the rear wall. Its higher part also holds up the board.
    Y = HALF - 2.2
    a, b, seat = SCREW_X - 2.55, SCREW_X + 2.55, Y - 1.85
    post = box(a, b, Y - 3.55, Y, FLOOR - 0.1, -5.40)
    post += box(SCREW_X - 1.15, SCREW_X + 1.90, seat, Y, -5.50, BOARD - 0.50)
    post -= box(SCREW_X - 1.70, SCREW_X + 1.70, 15, seat, SCREW_Z, -5)
    s += post - bar(2.12, 15, HALF) - nut(15, seat, 3.40)

    for x in (-16.13, 16.13):  # grooves for the feet
        s += prism(rect(3.20, 27.40, x, 0, 0.6), FLOOR - 0.16, -8.87)
        s -= prism(rect(1.90, 25.40, x, 0, 0.35), UNDER - 0.2, UNDER + 1.08)

    # Battery lock: this hook stands over the slider's toe until the power is off.
    y, Y, tip, low, high = HALF - 6.35, HALF - 3.80, 8.82, -6.9, -5.40
    lock = box(2.92, 5.42, y, Y, FLOOR - 0.1, high) + box(2.92, tip, y, Y, low, high)
    a, b = high + 1e-3, low - 1e-3  # both corners of its tip are cut back 0.5
    upper = [(tip, a - 0.5), (tip + 0.2, a - 0.7), (tip + 0.2, a), (tip - 0.5, a)]
    lower = [(tip - 0.5, b), (tip + 0.2, b), (tip + 0.2, b + 0.7), (tip, b + 0.5)]
    lock -= union([along_y(c, y - 1, HALF - 3) for c in (upper, lower)])
    low, high = FLOOR - 0.02, FLOOR + 0.6
    feet = along_y([(5.40, low), (6.02, low), (5.40, high)], y, Y)
    feet += along_y([(2.32, low), (2.94, low), (2.94, high)], y, Y)
    s += (lock + feet).translate((KNOB + 5.8, 0, 0))

    for y in (0, SLIDE):
        s -= at_cell(prism(holder_plan().offset(0.4), -9.23, 0)).translate((0, y, 0))
    # These hold up the board under the keys.
    for x, y in ((0, 1.0), (-6, -16.75), (15, 2.25), (-16, -4.25), (16, 15.75)):
        s += box(x - 0.8, x + 0.8, y - 0.8, y + 0.8, FLOOR - 0.1, BOARD - 0.50)
    return s


def slider(name):
    """Shutter, knob, pocket for the switch lever, and the toe of the battery lock."""
    y = HALF - 1.56
    plan = [(6.60, HALF - 3.36), (9.25, HALF - 3.36), (10.28, HALF - 2.96)]
    cut = 1.40 / 1.49
    plan += [(14.30, HALF - 2.96), (16.30 - 0.70 * cut, HALF - 2.96 - cut)]
    plan += [(16.30, HALF - 2.96), (14.30, y), (9.17, y), (9.17, HALF - 2.30)]
    q = prism(C([[*plan, (6.60, HALF - 2.30)]]), -9.38, -5.12)
    left, right, low = 11.07 - 0.85, 11.07 + 0.85, -5.18
    q += box(left - 1.20, 13.10, HALF - 3.24, y, -6.62, -4.00)
    toe = box(8.82 - TOES[name], 8.97, HALF - 5.95, HALF - 2.30, -9.30, -7.40)
    q += toe.translate((5.8, 0, 0))
    q -= box(left, right, HALF - 3.5, HALF, low, -3.0)
    lead = [(HALF - 3.30, low - 0.30), (HALF - 2.63, low), (HALF - 3.30, low)]
    q -= along_x(lead, left, right)
    for x in (8.0, 9.8, 11.6)[: int(name[-1])]:
        notch = [(x - 0.4, -9.39), (x + 0.4, -9.39), (x + 0.2, -8.88), (x - 0.2, -8.88)]
        q -= along_y(notch, HALF - 4, HALF)
    q = q.translate((KNOB, 0, 0))

    def slab(a, z):
        return port(9.55, -7.04, 4.28 + 2 * a, 2.20 + 2 * a, z, z + 0.012, 0.65 + a)

    turn = np.linspace(0, pi / 2, 11)
    knob = [slab(0.25 * (1 - sin(t)), y - 0.006 + 0.25 * (1 - cos(t))) for t in turn]
    knob += [
        slab(-0.32 * (1 - cos(t)), HALF + 1.22 - 0.332 + 0.32 * sin(t)) for t in turn
    ]
    return q + union([(a + b).hull() for a, b in zip(knob, knob[1:])])


def cap(channel=1.12):
    """Right key cap. Four posts hold the 1.30 mm cross of a Choc V2 switch.

    `channel` is the slot at their free ends. Nearer the root it is wider, so a slot
    printed too narrow bends the posts gently. The disc over them rests on the ring
    round the cross, 5.7 to 6.5 across, and keeps the cap level.
    """
    turn = np.arange(16) * pi / 30
    x = [
        4.66 - 1.79 * np.cos(turn),
        np.linspace(4.66, 14.2, 21)[1:-1],
        14.2 + 5.21 * np.sin(turn),
    ]
    x = np.concatenate(x)
    z = 10.455 + (x - 11.14) ** 2 / 232
    xs = np.linspace(2.87, 19.41, 420)
    dish = np.interp(xs, x.astype("f"), z.astype("f")) + 0.25
    rings = []

    def level(a, b, y, inner, outer, z, dished=0):
        y += CAPS
        half = []
        for t in np.linspace(0, 1, 23):
            u, v = corner(t)
            half.append((a + inner * (1 - u), y - inner * (1 - v)))
        half += [(x, y) for x in np.linspace(a + inner, b - outer, 39)[1:-1]]
        for t in np.linspace(0, 1, 23):
            v, u = corner(t)
            half.append((b - outer * (1 - u), y - outer * (1 - v)))
        half = np.array(half)
        v = np.concatenate([half * (1, -1), half[::-1]])
        rings.append(np.c_[v, z + dished * (np.interp(v[:, 0], xs, dish) - 11)])

    for t in np.linspace(0, 1, 7)[::-1]:
        x, h = corner(t)
        d = 0.21 * (1 - x)
        level(0.45 + d, 22.0 - d, 18.75 - d, 1.15 - d, CORNER - d, 3.29 - 0.21 * h)
    for t in np.linspace(0, 1, 9):
        x, h = corner(t)
        d = 0.32 * (1 - x)
        level(0.45 + d, 22.0 - d, 18.75 - d, 1.15 - d, CORNER - d, 7.785 + 0.32 * h)
    for t in np.linspace(0, 1, 11):
        u, v = corner(t)
        d, r = 0.30 * v, 0.28 * u
        level(1.125 + d, 20.22 - d, 16.46 - d, 2.2 + r, 5.0 + r, 8.105 + 0.30 * (1 - u))
    for t in np.linspace(0.05, 1, 20):
        a, b, y = 1.425 + 0.59 * t, 19.92 - 0.135 * t, 16.16 - 0.14 * t
        level(a, b, y, 2.2 - 0.1 * t, 5.0 - 0.25 * t, 8.405 + 2.16 * t, t**2)
    for t in np.linspace(0.05, 1, 20):
        u, v = corner(t)
        u = 1 - u
        a, b, y = 2.015 + 0.855 * u, 19.785 - 0.375 * u, 16.02 - 0.45 * u
        level(a, b, y, 2.1 - 0.6 * u, 4.75 - 0.35 * u, 10.565 + 0.435 * v, 1)
    points, n, faces = np.vstack(rings), len(rings[0]), []
    for j in range(0, len(points) - n, n):
        for i in range(n):
            a, b = j + i, j + (i + 1) % n
            faces += [(a, b, b + n), (a, b + n, a + n)]
    for i in range(n // 2 - 1):
        for f in ((i, i + 1, n - 2 - i), (i, n - 2 - i, n - 1 - i)):
            faces += [f[::-1], tuple(k + len(points) - n for k in f)]
    q = solid(points, faces)

    inside = C([rings[6][:, :2]]).hull().offset(-1.25, quality=36)
    q -= prism(inside + rect(13.7, 32.8 + 2 * CAPS, 8.68, 0, 0.48), 1.0, 6.67)
    for side in (-1, 1):
        y, Y = sorted((side * (14.12 + CAPS), side * (17.60 + CAPS)))
        q -= box(-1, 4.30, y, Y, 1, 6.67)
    q -= box(0, 2.34, -14.15 - CAPS, 14.15 + CAPS, 1, 3.72)

    def seat(x, X, d, z):
        return prism(rect(X - x, d, (X + x) / 2, 0, 0.85), z, z + 0.015)

    room = seat(1.85, 18.65, 22.0, 6.49) + seat(2.33, 18.10, 19.80, 6.86)
    q -= (room + seat(3.065, 17.50, 17.20, 8.80)).hull()
    q -= prism(rect(11.15, 12.0, 9.95, 0, 1.9), 8.15, 9.32)
    q += rod(9.95, 0, 6.20, 8.55, 9.56)
    h = channel / 2
    for a, z, top in ((h, 6.30, 7.10), (h + 0.17, 7.05, 9.6)):
        for sx in (-1, 1):
            for sy in (-1, 1):
                at = 9.95 + sx * (1.815 + a) / 2, sy * (1.815 + a) / 2
                q += prism(rect(1.815 - a, 1.815 - a, *at, 0.105), z, top)
    return q


def parts():
    """Every printed part by its STL name, as on the finished keyboard."""
    out = {f"{b}-frame": frame(b) for b in BOARDS}
    out["base"] = base()
    out |= {name: slider(name) for name in TOES}
    for name, channel in (("", 1.12), ("-tight", 1.02), ("-wide", 1.22)):
        out["cap-left" + name] = cap(channel)
        out["cap-right" + name] = cap(channel).rotate((0, 0, 180))
    return {name: real(q) for name, q in out.items()}


def triangles(q):
    mesh = q.to_mesh()
    return np.array(mesh.vert_properties[:, :3], float)[mesh.tri_verts]


STL = np.dtype([("normal", "<f4", 3), ("points", "<f4", (3, 3)), ("extra", "<u2")])


def write(path, q):
    points = triangles(q)
    n = np.cross(points[:, 1] - points[:, 0], points[:, 2] - points[:, 1])
    data = np.zeros(len(points), STL)
    data["points"] = points
    data["normal"] = n / np.linalg.norm(n, axis=1, keepdims=True)
    path.write_bytes(bytes(80) + np.uint32(len(data)).tobytes() + data.tobytes())


def read(path):
    points = np.frombuffer(path.read_bytes(), STL, offset=84)["points"]
    points, faces = np.unique(points.reshape(-1, 3), axis=0, return_inverse=True)
    return solid(points, faces.reshape(-1, 3))


if __name__ == "__main__":
    for name, q in parts().items():
        write(HERE / "stl" / f"{name}.stl", q)
        x, y, z, X, Y, Z = q.bounding_box()
        size = " x ".join(f"{v:.2f}" for v in (X - x, Y - y, Z - z))
        print(f"{name:16} {size} mm  {q.volume() / 1000:.3f} cm3  {q.status().name}")
