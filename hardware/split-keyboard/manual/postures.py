"""The three postures in the user guide, each from the front and from the side. From the repository root:

  python3 hardware/split-keyboard/manual/postures.py

writes apps/website/src/manual/split-keyboard/posture-*.svg. Needs only Python.

Millimetres, up from the surface on which the stands are. From the front x runs to the right from the middle of the body,
from the side it runs forward from the shoulder. The person is of middle height between a small woman and a tall man. All
places come from a calculation of the arms, with the upper arms hanging, the elbows a little over 90 degrees, straight
wrists and the fingertips on the home rows.
"""

from math import cos, radians, sin
from pathlib import Path

OUT = Path(__file__).resolve().parents[3] / "apps/website/src/manual/split-keyboard"
BLACK, WHITE = "#000", "#fff"
WIDTHS = (136.66, 165.24)  # of the halves
WEDGE = 3  # degrees by which the keys rise to the rear
RINGS = ((67, 56), (79, 57))  # from the outer side and from the front

# Angles in degrees: the inner side up, the rear down. `head` is the height of the stand under the keyboard, `home` that of
# the home rows left and right, `rest` that of the arm rests. `tip` and `wrist` are places of the right hand from the middle
# of the body, forward from the shoulder and up.
POSTURES = {
    "desk": dict(tent=10, rear=0, home=(41.2, 44.1), rest=(47.7, 49.1), tip=(157.2, 325.4), wrist=(221.4, 65.8),
                 shoulder=384.5, elbow=77.5, seat=-208, floor=-630),
    "back": dict(tent=20, rear=5, home=(65.6, 71.4), rest=(77.6, 80.5), tip=(150.6, 322.8), wrist=(221.6, 100.7),
                 shoulder=412.5, elbow=105.5, seat=-159.8, floor=-600),
    "standing": dict(tent=30, rear=6, home=(124.8, 133.2), rest=(140.3, 144.6), tip=(144.9, 321.5), wrist=(221.4, 161.7),
                     shoulder=480, elbow=172.5, floor=-905),
}


class Drawing:
    """Shapes on top of each other, each white with a black line, or black."""

    def __init__(self, box, width):
        self.x0, self.y0, x1, y1 = box
        self.scale = width / (x1 - self.x0)
        self.size = width, (y1 - self.y0) * self.scale
        self.shapes = []

    def at(self, p):
        x, y = (p[0] - self.x0) * self.scale, self.size[1] - (p[1] - self.y0) * self.scale
        return f"{x:.1f} {y:.1f}"

    def add(self, d, fill=WHITE, line=1.0):
        self.shapes.append(f'<path fill="{fill}" stroke-width="{line}" d="{d}"/>')

    def curve(self, *steps, **style):
        """The start, then a point for a straight line or three for a curve."""
        (start,), *rest = [[self.at(s[i : i + 2]) for i in range(0, len(s), 2)] for s in steps]
        self.add(f"M{start}" + "".join(("C" if len(s) == 3 else "L") + " ".join(s) for s in rest), **style)

    def area(self, *points, **style):
        self.add("M" + "L".join(map(self.at, points)) + "Z", **style)

    def line(self, *points, line=1.0):
        self.add("M" + "L".join(map(self.at, points)), "none", line)

    def bar(self, x, y, w, h, r=0, **style):
        r = min(r, w / 2, h / 2)
        k = 0.45 * r
        self.curve((x + r, y), (x + w - r, y), (x + w - k, y, x + w, y + k, x + w, y + r), (x + w, y + h - r),
                   (x + w, y + h - k, x + w - k, y + h, x + w - r, y + h), (x + r, y + h),
                   (x + k, y + h, x, y + h - k, x, y + h - r), (x, y + r), (x, y + k, x + k, y, x + r, y), **style)

    def dot(self, x, y, r, fill=WHITE, line=1.0):
        cx, cy = self.at((x, y)).split()
        self.shapes.append(f'<circle fill="{fill}" stroke-width="{line}" cx="{cx}" cy="{cy}" r="{r * self.scale:.1f}"/>')

    def save(self, name):
        w, h = (round(v) for v in self.size)
        body = "".join(self.shapes)
        (OUT / f"posture-{name}.svg").write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
            f'<g stroke="{BLACK}" stroke-linecap="round" stroke-linejoin="round">{body}</g></svg>\n')


def keyboard(d, name, p, right, front):
    """One half on its stand, seen from the front or from the side."""
    s = 1 if right else -1
    slope = radians(-s * p["tent"] if front else -p["rear"])
    width = WIDTHS[right] if front else 93
    outer, depth = RINGS[right]
    # Along the face of the stand from its middle to the fingers, and what the keys are above it there.
    across = (outer - 79.5 if right else 68.5 - outer) if front else 47.6 - depth
    rise = 21.3 if front else 21.3 + 47.6 * sin(radians(WEDGE)) - 2.5
    tip = p["tip"][0] * s if front else p["tip"][1]
    x0 = tip - across * cos(slope) + rise * sin(slope)
    z0 = p["home"][right] - across * sin(slope) - rise * cos(slope)

    def on(x, z):
        return x0 + x * cos(slope) - z * sin(slope), z0 + x * sin(slope) + z * cos(slope)

    if name == "desk":
        d.bar(x0 - 21, 0, 42, 9, 3, fill=BLACK)
        d.dot(x0, 10, 6, fill=BLACK)
    if name == "back" and front:
        d.bar(x0 - 9, -33, 18, z0 + 30, 5, fill=BLACK)
    if name == "back" and not front:
        d.line((x0 + 72, -10), (x0 + 14, -27), (x0, 11), on(0, -6), line=3.2)
        d.dot(x0 + 14, -27, 10)
        d.dot(x0, 11, 10)
        d.bar(x0 + 61, -1, 34, 7, 2, fill=BLACK)
        d.line((x0 + 78, -22), (x0 + 78, -34), line=2)
        d.bar(x0 + 64, -38, 28, 6, 3, fill=BLACK)
    if name == "standing":
        foot = on(0, -52)[0]
        for way in (-1, 1):
            far = foot + way * ((120 if way == s else 60) if front else 105)
            d.area((foot - 6, 40), (foot + 6, 40), (far + 9, 2), (far - 7, 2), fill=BLACK)
        d.bar(foot - 18, 26, 36, 39, 5)
        d.line((foot, 61), on(0, -8), line=3.2)
        d.dot(foot, 61, 12, fill=BLACK)
        d.dot(foot, 61, 4)
    d.area(on(-29, 0), on(29, 0), on(29, -8), on(-29, -8), fill=BLACK)
    start = (outer - width if right else -outer) if front else -depth
    lift = (lambda x: 0) if front else (lambda x: x * sin(radians(WEDGE)))
    d.area(on(start, 0), on(start + width, 0), on(start + width, 12.8 + lift(width)), on(start, 12.8 + lift(0)))
    n = round(width / 19)
    for i in range(n):
        a, b = width * i / n, width * (i + 1) / n
        d.area(on(start + a + 1, 12.8 + lift(a)), on(start + b - 1, 12.8 + lift(b)), on(start + b - 2, 20.8 + lift(b)), on(start + a + 2, 20.8 + lift(a)), line=0.6)


def hand(d, p, right):
    """The fingers of one hand on the keys, from the front."""
    a, x0, z0 = radians(-p["tent"] if right else p["tent"]), p["tip"][0] * (1 if right else -1), p["home"][right]

    def on(*v):
        out = []
        for x, z in zip(v[::2], v[1::2]):
            out += [x0 + x * cos(a) - z * sin(a), z0 + x * sin(a) + z * cos(a)]
        return out

    d.curve(on(-39, 19), on(-37, 52, -23, 69, 0, 66), on(34, 67, 38, 45, 39, 19), on(31, 10), on(-32, 9), on(-39, 19))
    for i in range(4):
        u = (i - 1.5) * 19
        d.curve(on(u - 8, 27), on(u - 9, 15, u - 8, 7, u - 5, 4), on(u - 2, 0.4, u + 5, 0.8, u + 7, 5), on(u + 9, 12, u + 8, 20, u + 8, 26), line=0.8)


def front(name, p):
    top = p["shoulder"]
    d = Drawing((-320, -45, 320, top + 40), 330)
    for s in (-1, 1):  # without a line across the neck
        d.curve((0, -9), (s * 151, -9), (s * 139, top - 89), (s * 180, top - 24, s * 180, top - 14, s * 140, top - 2), (s * 65, top + 12, s * 53, top + 18, s * 48, top + 36),
                fill="none")
    d.curve((-85, top + 9), (-40, top - 48, 40, top - 48, 85, top + 9), fill="none", line=0.8)
    for s in (-1, 1):
        x, e, rest = s * 189.5, p["elbow"], p["rest"][s > 0]
        d.curve((s * 140, top - 2), (s * 194, top - 12, s * 223, top - 13, s * 228, top - 67), (s * 237, top - 149), (s * 151, top - 158), (s * 143, top - 71))
        d.curve((s * 155, top - 157), (s * 155, e + 80, s * 155, e + 46, s * 149, e + 14), (s * 139, e - 42, s * 221, e - 58, s * 226, e - 6),
                (s * 233, e + 60, s * 225, e + 122, s * 224, top - 150))
        low = -11 if name == "back" else 0
        d.bar(x - 40, low, 80, rest - low, 6)
        d.bar(x - 46, rest - 14, 92, 13, 6, fill=BLACK)
    d.bar(-304, -19, 608, 19, 2)
    for right in (False, True):
        keyboard(d, name, p, right, True)
        hand(d, p, right)
    d.save(f"{name}-front")


def side(name, p):
    z, e, floor = p["shoulder"], p["elbow"], p["floor"]
    lean, standing = name == "back", name == "standing"
    tip, home = p["tip"][1], p["home"][1]
    end = 735 if lean else 635  # of the desk
    d = Drawing((-250, floor - 25, end + 15, z + 325), (end + 265) / 3.6)
    hip = 123 if lean else 0  # the back leans by 15 degrees
    belt = z - 438 if standing else p["seat"] + 151
    d.line((-240, floor), (end + 5, floor), line=0.8)
    if not standing:
        seat, foot = p["seat"], floor + (19 if lean else 0)
        d.line((hip - 70, seat - 16), (hip - 82, seat + 60), line=4)
        d.curve((hip - 104, seat + 50), (-116, z - 102, -155, z - 23, -124, z - 20), (-100, z - 20), (hip - 66, seat + 167, hip - 70, seat + 46), (hip - 104, seat + 50))
        d.bar(hip - 101, seat - 32, 395, 32, 12)
        d.bar(hip + 32, seat - 75, 78, 43, 9, fill=BLACK)
        d.bar(hip + 51, floor + 38, 39, seat - floor - 99, 4)
        d.line((hip - 99, floor + 39), (hip + 70, floor + 60), (hip + 218, floor + 39), line=3)
        for x in (hip - 98, hip + 218):
            d.dot(x, floor + 19, 17, fill=BLACK)
        if lean:
            d.bar(hip + 330, floor, 215, 19, 6, fill=BLACK)
        d.curve((hip - 78, belt + 11), (hip - 89, seat + 37, hip - 70, seat + 3, hip + 1, seat + 3), (hip + 266, seat + 4, hip + 320, seat + 26, hip + 340, seat + 51),
                (hip + 359, seat - 48, hip + 348, foot + 168, hip + 376, foot + 57), (hip + 431, foot + 57),
                (hip + 444, seat - 20, hip + 452, seat + 71, hip + 416, seat + 96), (hip + 406, seat + 106, hip + 265, seat + 101, hip + 83, belt - 18), (hip - 78, belt + 11))
        d.curve((hip + 375, foot + 61), (hip + 430, foot + 61), (hip + 467, foot + 41, hip + 531, foot + 39, hip + 531, foot + 7), (hip + 366, foot + 6), (hip + 366, foot + 34, hip + 375, foot + 61))
    else:
        for a in (56, -13):
            d.curve((a - 82, belt + 40), (a - 96, belt - 182, a - 45, floor + 589, a - 42, floor + 447), (a - 65, floor + 360, a - 44, floor + 215, a - 37, floor + 62),
                    (a + 28, floor + 62), (a + 65, floor + 372, a + 96, belt - 229, a + 71, belt + 30), (a - 82, belt + 40))
            d.curve((a - 38, floor + 66), (a + 28, floor + 66), (a + 70, floor + 30, a + 149, floor + 44, a + 149, floor + 5), (a - 45, floor + 5), (a - 45, floor + 45, a - 38, floor + 66))
    neck = -21 if lean else 5
    d.curve((-70, z - 4), (neck - 40, z + 60), (neck - 38, z + 123), (neck + 52, z + 106), (neck + 39, z + 41), (78, z - 23))
    h = neck + 8
    d.curve((h - 70, z + 119), (h - 145, z + 292, h + 52, z + 320, h + 82, z + 209), (h + 87, z + 181, h + 93, z + 104, h + 59, z + 76), (h + 30, z + 63, h - 41, z + 90, h - 70, z + 119))
    d.curve((-66, z + 12), (-137, z - 15, -115, z - 154, -90 + hip * 0.3, z - 259), (hip - 84, belt + 151, hip - 126, belt + 60, hip - 100, belt - 20), (hip + 82, belt - 27),
            (hip + 89, belt + 73, hip * 0.47 + 106, z - 224, hip * 0.23 + 102, z - 142), (107, z - 24, 81, z - 13, 49, z + 10), (-11, z - 21, -46, z + 8, -66, z + 12))
    edge = tip + (79 if lean else -205)  # of the desk, whose clamp holds the stand in front of it
    d.bar(edge, -19, end - edge, 19, 2)
    d.bar(end - 65, floor + (16 if standing else 0), 39, -19 - floor - (16 if standing else 0), 2)
    rest = p["rest"][1]
    if standing:
        d.bar(end - 155, floor, 165, 16, 5, fill=BLACK)
        d.bar(edge + 12, 0, 27, rest - 11, 3)
        d.bar(edge - 27, rest - 15, 103, 15, 7, fill=BLACK)
    elif lean:
        d.bar(70, p["seat"] - 18, 22, rest - p["seat"], 4)
        d.bar(-21, rest - 21, 194, 21, 9, fill=BLACK)
    else:
        d.bar(edge + 3, 0, 72, rest - 3, 6, fill=BLACK)
    keyboard(d, name, p, True, False)
    xw, zw = p["wrist"]
    d.curve((-33, z - 125), (-44, z - 196, -35, e + 75, -35, e + 25), (-37, e - 27, -19, e - 30, 18, e - 29), (103, e - 27, 142, zw - 17, xw, zw - 15),
            (xw + 36, zw - 13, xw + 57, home + 27, tip - 23, home + 21), (tip - 14, home + 18, tip - 12, home + 2, tip, home + 2),
            (tip + 13, home + 5, tip + 8, home + 30, tip - 9, home + 41), (tip - 43, home + 56, xw + 24, zw + 21, xw, zw + 14),
            (141, zw + 17, 112, e + 41, 35, e + 34), (45, z - 125), (-33, z - 125))
    d.curve((-68, z - 24), (-22, z + 25, 34, z + 2, 46, z - 60), (49, z - 162), (-50, z - 162), (-55, z - 85))
    d.curve((tip - 44, home + 22), (tip - 27, home + 25, tip - 25, home + 12, tip - 18, home + 8), fill="none", line=0.8)
    d.save(f"{name}-side")


for key, posture in POSTURES.items():
    front(key, posture)
    side(key, posture)
