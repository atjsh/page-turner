"""Split Keyboard keycaps. Run python caps.py to write the standard, tight and wide STLs.

Centred at the cap in the switch plane, millimetres. Translate to cap_x, cap_y
before applying the enclosure's desk transform. Only switches rotate with turn.
Fit the caps whose cap_turn is 180 back to front.
"""

import sys
from collections import defaultdict
from functools import cache
from math import cos, radians, sin
from typing import NamedTuple

sys.dont_write_bytecode = True

import manifold3d as m

from case import lowseat
from covers import prism
from geometry import HALF, HERE, KEYS, U, box, cyl, loft, rr, union, write

M = m.Manifold
SKIRT, SHOULDER, SEAT = 4.30, 9.20, 8.62
# Only the switch grip varies. The neck and stabiliser posts keep their original slots.
SLOTS = {"": 1.20, "-tight": 1.10, "-wide": 1.30}
GRIP, RELIEF = SLOTS[""] / 2, 0.17
CAPS = [row for row in KEYS if row["key"] != "cover"]


class Shape(NamedTuple):
    units: float
    edges: str
    dx: float
    dy: float
    top: str
    step: float | None

    @property
    def half(self):
        return self.units * U / 2 - 0.525


def shape(row):
    key = row["key"]
    units = float(row["span_u"])
    top = "flat" if key == "Space" else "bar" if key in ("F", "J") else "dish"
    step = lowseat(row["side"] == "R", key) if units == 1.75 else None
    return Shape(
        units,
        "".join(sorted(row["edge"])),
        float(row["dx"]),
        float(row["dy"]),
        top,
        step,
    )


def rotation(row):
    """In-plane rotation of the printed blank into its installed orientation."""
    return int(row["cap_turn"])


def blank(row):
    k = shape(row)
    if rotation(row):
        # Dish and switch seat look the same after half a turn.
        return k._replace(
            edges=k.edges.translate(str.maketrans("fblr", "bfrl")), dx=-k.dx, dy=-k.dy
        )
    return k


def _groups():
    groups = defaultdict(list)
    for row in CAPS:
        groups[blank(row)].append(row["id"])
    return groups


GROUPS = _groups()


def print_name(row):
    """STL stem. The first matching ID identifies the blank, xN its quantity."""
    ids = GROUPS[blank(row)]
    return f"cap-{ids[0].lower()}-x{len(ids)}"


def name(row):
    """Web mesh key. Different installed orientations have separate instances."""
    return print_name(row) + ("-180" if rotation(row) else "")


def _round(radius, z, top):
    return M.cylinder(top - z, radius, radius, 64).translate((0, 0, z))


def _square(half, radius):
    return rr(-half, half, -half, half, radius)


@cache
def islet(turn=0):
    """Stationary Islet housing envelope centred at the switch stem."""
    outline = _square(7.5, 1.05)
    flange = loft([(outline, 2.2), (outline, 3.06)])
    cuts = []
    for s in (-1, 1):
        cuts += [
            box(*sorted((s * 6.9, s * 8)), -2.5, 2.5, 2, 4),
            box(-5, 5, *sorted((s * 6.9, s * 8)), 2, 4),
        ]
    shell = loft(
        [
            (_square(6.975, 0.95), 0),
            (_square(6.975, 0.95), 2.2),
            (_square(6.90, 0.85), 2.21),
            (_square(6.90, 0.85), 3.80),
            (_square(6.23, 0.40), 5.30),
        ]
    )
    body = shell + (flange - union(cuts)) + _round(4.1, 5.2, 5.7)
    return (body - _round(3.4, -1, 8)).rotate((0, 0, turn))


@cache
def _outside(half, edges, flat):
    def ring(inset, radius, z):
        x, y = half - inset, 9 - inset
        return rr(-x, x, -y, y, radius), z

    def corners(small, large):
        return tuple(
            large if set(pair) <= set(edges) else small
            for pair in ("rb", "lb", "lf", "rf")
        )

    skirt = loft(
        [
            ring(0.10, corners(0.50, 2.20), SKIRT),
            ring(0, corners(0.60, 2.30), 4.42),
            ring(0, corners(0.60, 2.30), 8.90),
            ring(0.09, corners(0.60, 2.20), 9.11),
            ring(0.30, corners(0.60, 2.00), SHOULDER),
        ]
    )
    crown = loft(
        [
            ring(1.4, 2.6, 9.19),
            ring(1.7, 2.3, 9.29),
            ring(1.91, 2.09, 9.50),
            ring(2, 2, 9.8),
            ring(2.12, 1.88, 11.25),
            ring(2.2, 1.8, 11.5),
            ring(2.42, 1.58, 11.65),
            ring(2.7, 1.3, 11.70),
        ]
    )
    # Trim the crown to the taper. Retain the curved foot around the shoulder.
    taper = (
        box(-half + 2, half - 2, -7, 7, 9.19, 9.192)
        + box(-half + 2.15, half - 2.15, -6.85, 6.85, 11.698, 11.70)
    ).hull()
    if not flat:
        # A cylindrical dish with 0.80 sag across the top of each width.
        r = (half - 2.15) ** 2 / 1.6 + 0.4
        taper -= (
            M.cylinder(60, r, r, 256).rotate((90, 0, 0)).translate((0, 30, 10.9 + r))
        )
    foot = box(-half, half, -9, 9, 9.19, 9.80) - box(
        -half + 2.5, half - 2.5, -6.5, 6.5, 9, 12
    )
    return skirt + (crown ^ (taper + foot))


@cache
def _pocket():
    # Follow the sloped housing. The flat ceiling at 8.398 retains a 0.802 ledge.
    rings = [(_square(7.25, 1.2), 5), (_square(7.25, 1.2), 6.70)]
    for deg in (24, 35, 46, 57, 68, 79, 90):
        a = radians(deg)
        off = 0.045 + 0.298 * cos(a)
        rings.append((_square(6.23 + off, 0.40 + off), 8.10 + 0.298 * sin(a)))
    return loft(rings) + M.cylinder(1.345, 4.56, 4.43, 64).translate((0, 0, 7.88))


@cache
def _roots(seat, inner, outer):
    # Elliptic fillets on the two slot faces stay inside the relief above the grip.
    rings = []
    for deg in range(0, 91, 15):
        a = radians(deg)
        w = 0.12 * (1 - cos(a))
        points = [(x, y) for x in (inner - w, outer) for y in (GRIP + RELIEF - w, 1.815)]
        rings.append((points, seat - 0.30 * (1 - sin(a))))
    corner = loft(rings)
    return union([corner.scale((x, y, 1)) for x in (-1, 1) for y in (-1, 1)])


@cache
def _stem(slot):
    # Four square posts grip only at the ends. The disc bears on the switch ring.
    pieces = [_round(3.05, SEAT, 9.93), _roots(SEAT, GRIP + RELIEF, 1.815)]
    for x in (-1, 1):
        for y in (-1, 1):
            for a, z, end in ((slot / 2, 6.30, 7.10), (GRIP + RELIEF, 7.10, 8.65)):
                pieces.append(
                    box(
                        *sorted((a * x, 1.815 * x)), *sorted((a * y, 1.815 * y)), z, end
                    )
                )
    return union(pieces)


def _guard(q, half):
    """Keep a 1.01 mm return over each open side of the skirt."""
    low = box(-40, 40, -40, 40, 3, 8.098)
    inner = box(-half + 1.01, half - 1.01, -7.99, 7.99, 3, 13)
    return q ^ (low + inner)


def _rails(k):
    # Full skirt on visible faces. Omit hidden rails that would leave a fin.
    half, edges = k.half, k.edges
    keep = []
    for side, h, d in zip("lrfb", (half, half, 9, 9), (-k.dx, k.dx, -k.dy, k.dy)):
        visible = side in edges
        if not visible and (h - d < 8.998 or (k.units == 2.25 and side in "fb")):
            continue
        vertical = side in "lr"
        cross = 9 if vertical else half
        first, last = "fb" if vertical else "lr"
        lo = -cross + (3.10 if first in edges and not visible else 0)
        hi = cross - (3.10 if last in edges and not visible else 0)
        # Extra relief above the positive terminal clip on the Command caps.
        command = k.units == 1.5 and "f" in edges and vertical
        z = SKIRT if visible else (6.75 if command else 6.32)
        s = -1 if side in "lf" else 1
        thick = 1.01 if visible else 1.02
        p = sorted((s * (h - thick), s * h))
        keep.append(box(*p, lo, hi, z, 8.21) if vertical else box(lo, hi, *p, z, 8.21))
    for sx, sy, pair in [(-1, -1, "lf"), (1, -1, "rf"), (-1, 1, "lb"), (1, 1, "rb")]:
        if set(pair) <= set(edges):
            x, y = sx * (half - 2.30), sy * 6.70
            corner = box(*sorted((x, sx * half)), *sorted((y, sy * 9)), SKIRT, 8.21)
            keep.append(corner - _round(1.29, 3, 9).translate((x, y, 0)))
    cut = _guard(box(-half - 1, half + 1, -10, 10, 7.95, 8.192), half)
    ends = box(-half, half, -9, 9, 8.098, 8.205) - cut
    return union(keep + [box(-half, half, -9, 9, 8.19, 12) + ends])


def _end_relief(k):
    # Relieve only the open ends of the front skirt on Command and left Space.
    cuts = []
    for side, h, t in (("f", 9, k.half), ("r", k.half, 9)):
        if side not in k.edges:
            continue
        i = "frbl".index(side)
        for s in (-1, 1):
            if "frbl"[(i + s) % 4] in k.edges:
                continue
            tool = M.hull_points(
                [
                    (s * (t - a), b, z)
                    for a in (-0.04, 0.35)
                    for b in (-h + 1.405, -h + 3.1)
                    for z in (8.05, 8.305 - 0.16 * a)
                ]
            )
            x, end = sorted((s * (t - 1.38), s * t))
            tool += box(x, end, -h + 1.405, -h + 3.1, 8.05, 8.249)
            cuts.append(tool.rotate((0, 0, 90 * i)))
    return union(cuts)


def _guide_posts(x, y, z, seat, half, *, recessed=False):
    """The recessed seats grip both axes. The wide caps leave extra lateral play."""
    yield _roots(seat, GRIP + RELIEF if recessed else 0.80, 2).translate((x, y, 0))
    for sx in (-1, 1):
        for sy in (-1, 1):
            for a, start, end in (
                (GRIP, z, z + 0.8),
                (GRIP + RELIEF, z + (0.78 if recessed else 0.75), seat + 0.15),
            ):
                inner = a if recessed else 0.80
                lo, hi = sorted((x + sx * inner, x + sx * 2))
                ys = sorted((y + sy * a, y + sy * 1.815))
                yield box(max(lo, -half + 0.16), min(hi, half - 0.16), *ys, start, end)


def _wide_guides(q, k):
    # The 2.25u seats are on the main deck. Ease the rear pockets over the frames.
    pads = []
    for x in (-HALF, HALF):
        pads.append(cyl(x, 0, 2.75, 9.85, 10.7))
        # Join the seat to the sides across the shallow powder recess.
        pads.append(box(x - 3.45, x + 3.45, -1.0, 1.0, 9.85, 10.1))
        pads.extend(_guide_posts(x, 0, 7.0, 9.85, k.half))

        def ring(limit, z, x=x):
            return rr(
                k.dx + x - 3.45, k.dx + x + 3.45, k.dy - 4.60, k.dy + 4.54 + limit, 0.15
            ), z

        q -= loft(
            [
                ring(0.33, 7.9),
                ring(0.33, 9.50),
                ring(0.27, 9.67),
                ring(0.15, 9.79),
                ring(-0.13, 9.86),
                ring(-0.35, 9.90),
            ]
        )
    return q + union(pads).translate((k.dx, k.dy, 0))


def _low_guides(q, k):
    # The 1.75u frame ends lie under the shoulder. Open only the hidden side.
    half, y, plane = k.half, k.dy, k.step
    cuts, pads = [], []
    for s in (-1, 1):
        x = k.dx + s * HALF
        left = max(x - 3.52, -half + 1.01) if "l" in k.edges else x - 3.52
        right = min(x + 3.52, half - 1.01) if "r" in k.edges else x + 3.52
        opened = ("l" if s < 0 else "r") not in k.edges
        if opened:
            if s < 0:
                left = -half - 0.1
            else:
                right = half + 0.1
        high = plane > 0.6  # right Shift clears the cell door
        stop = 8.19 if high else 8.294
        cuts.append(box(left, right, y - 4.86, y + 5.09, 3, stop))
        if opened:
            cuts.append(
                M.hull_points(
                    [
                        (s * (half - a), b, t)
                        for a in (-0.03, 0.28)
                        for b in (y - 4.86, y + 5.09)
                        for t in (6, stop + 0.078 - 0.29 * a)
                    ]
                )
            )
        z = 8.294 if abs(x) > 12.5 else min(8.66, plane + 8.08)
        if high:
            # Keep full travel over the frame and clear the slider cross.
            root = GRIP + RELIEF
            cuts.append(
                M.hull_points(
                    [
                        (s * a, b, t)
                        for a, v in [(8.48, 8.294), (15.22, 8.294), (15.55, 8.19)]
                        for b in (y - 4.86, y + 5.09)
                        for t in (7.85, v)
                    ]
                )
            )
            cuts.append(
                box(
                    left if s > 0 else -half + 1.09,
                    right if s < 0 else half - 1.09,
                    y - 4.72,
                    y + 5.04,
                    7.85,
                    8.395,
                )
            )
            cuts.append(
                M.hull_points(
                    [
                        (s * a, b, t)
                        for a, v in [(9.35, z), (13.82, z), (14.33, 8.396)]
                        for b in (y - root, y + root)
                        for t in (7.85, v)
                    ]
                )
            )
            cuts.append(box(x - root, x + root, y - 2.3, y + 2.3, 7.85, z))
            pads.append(box(x - 1, x + 1, y - 2.7, y + 2.7, z, 10.0))
        else:
            # Close the slit between the inner pad and the wall of the dish.
            if abs(x) < 12.5:
                a, b = sorted((x, x + 3 * s))
                pads.append(box(a, b, y - 2.27, y + 2.27, z, 10.0))
                a, b = sorted((x + 2 * s, x + 3 * s))
                pads.append(box(a, b, y - 2.27, y + 2.27, 8.294, 10.0))
            cuts.append(box(x - 2.34, x + 2.34, y - 2.27, y + 2.27, 6, z))
        pads.append(
            cyl(x, y, 2.66, z, 10.25) ^ box(-half + 0.20, half - 0.20, -6, 6, 4, 11)
        )
        pads.extend(_guide_posts(x, y, plane + 4.8, z, half, recessed=True))
    return (q - union(cuts)) + (union(pads) ^ _outside(half, k.edges, k.top == "flat"))


# First key in each print group, then x from the cap centre and dot count.
MARKS = {
    "L00": (-3.88, 1),
    "R08": (3.88, 2),
    "L35": (3.88, 3),
    "R30": (-3.88, 4),
    "L42": (-8.50, 1),
    "L20": (-5.70, 1),
    "R36": (7.70, 2),
}


def dots(k):
    """Low relief on the 9.80 ceiling. The tapered tip clears the switch collar."""
    mark = MARKS.get(GROUPS[k][0])
    if mark is None:
        return M()
    x, count = mark
    dot = M.cylinder(0.60, 0.50, 0.80, 64)
    dot += M.cylinder(0.40, 0.80, 0.80, 64).translate((0, 0, 0.60))
    return union(
        [dot.translate((x, (i - (count - 1) / 2) * 2.50, 9.00)) for i in range(count)]
    )


def _lip(z, radius=0.60):
    # The inside of a lip above an offset switch follows the housing taper.
    arc = [
        (-8.15 - radius + radius * sin(radians(a)), z + radius * (1 - cos(radians(a))))
        for a in range(0, 91, 15)
    ]
    if z + radius < 7.30:
        arc.append((-8.15, 7.30))
    return [(-9.16, z), *arc, (-7.94, 8.45), (-7.94, 8.89), (-9, 8.89), (-9.16, 7.91)]


def _wall(lo, hi, z, half=9, reach=0.16):
    # Straight wall on the left, in the frame of the printed blank.
    edge = -half - reach
    inside = -half + 1.02
    return prism(
        [(edge, z), (inside, z), (inside, 8.40), (-half, 8.89), (edge, 7.91)],
        lo, hi,
    )


@cache
def lips(k):
    h = k.half
    if k.units == 1 and not k.dx:
        # One blank turns round after the number row. End the side extensions
        # before the cover catches beside G and H.
        side = _wall(-8.40, 2.50, 6.00, reach=0.18)
        z = 6.90 if k.top == "bar" else 6.18
        front = prism(_lip(z), -8.40, 8.40).rotate((0, 0, 90))
        q = front + side + side.mirror((1, 0, 0))
        return q if "b" in k.edges else q.rotate((0, 0, 180))

    if k.edges in ("bl", "br"):
        # Esc and Del wrap their two inner sides, clear of the neck.
        profile = _lip(6.85, 0.50)
        side = prism(profile, -7.50, 5.90)
        corner = m.CrossSection([[(-x - 7.50, z) for x, z in profile]]).revolve(64, 90)
        corner = corner.rotate((0, 0, 180)).translate((-7.50, -7.50, 0))
        pair = side + side.mirror((1, -1, 0)) + corner
        return pair if k.dx < 0 else pair.mirror((1, 0, 0))

    # Cross the front of the blank, leaving 3.10 mm at the case neck.
    lo = -h + (3.10 if "l" in k.edges else 0.65)
    hi = h - (3.10 if "r" in k.edges else 0.65)
    front = _wall(-hi, -lo, 6.32 if k.units == 1.5 else 6.05).rotate((0, 0, 90))
    if k.units == 1:  # B and Fn
        side = prism(_lip(6.60), -8.40, 8.40)
        if k.dx > 0:
            rear = prism(_lip(6.90), lo, hi).rotate((0, 0, -90))
            return front + rear + side.mirror((1, 0, 0))
        rear = _wall(lo, hi, 6.55).rotate((0, 0, -90))
        return front + rear + side

    if k.step is not None:
        # Leave the ends of the recessed stabilisers open.
        sides = []
        start = -5.90 if "f" in k.edges else -8.35
        for sign, name in [(-1, "l"), (1, "r")]:
            if name in k.edges:
                continue
            wall = _wall(start, k.dy - 4.86, 6.00, h) + _wall(
                k.dy + 5.09, 8.35, 6.00, h
            )
            sides.append(wall if sign < 0 else wall.mirror((1, 0, 0)))
        if "f" not in k.edges:
            sides.append(front)
        if not k.edges:  # Right Shift
            sides.append(_wall(lo, hi, 6.65).rotate((0, 0, -90)))
        return union(sides)

    # Raise the sides over the screw heads and the Command terminal clip.
    start = -5.90 if "f" in k.edges else -8.35
    side = _wall(start, 8.35, 6.75 if k.units == 1.5 else 6.00, h)
    right = side.mirror((1, 0, 0))
    if "f" in k.edges:
        return right if "l" in k.edges else side + right
    # Tab / Backspace and Shift / Enter face opposite ways. On Enter the
    # front lip has to pass over the stabiliser flange.
    rear = _wall(lo, hi, 6.32 if k.units == 1.5 else 6.85).rotate((0, 0, -90))
    return front + rear + right


@cache
def _build(k, slot=SLOTS[""]):
    half = k.half
    q = _outside(half, k.edges, k.top == "flat") ^ _rails(k)

    def hollow(shrink, z):
        x = half - 3.37 - shrink
        return rr(-x, x, -5.63 + shrink, 5.63 - shrink, 1.30), z

    q -= loft([hollow(-0.08, 7.8), hollow(0, 8.8), hollow(0.12, 9.80)])
    q -= _guard(_pocket().translate((k.dx, k.dy, 0)), half)
    if "f" in k.edges and k.units in (1.5, 1.75):
        q -= _end_relief(k)
    if k.units == 2.25:
        q = _wide_guides(q, k)
    q += _stem(slot).translate((k.dx, k.dy, 0))
    if k.top == "bar":
        q += box(-2.45, 2.45, -5, -4.35, 10.8, 11.32)
    q = q.simplify(0.00001)
    if k.step is not None:
        q = _low_guides(q, k).simplify(0.00001)
    if GROUPS[k][0] in MARKS:
        q += dots(k)
    return (q + lips(k)).simplify(0.00001)


@cache
def _light(k):
    return _build(k).simplify(0.10)


def cap(row, light=False):
    """Return a moving cap at the origin, optionally simplified for the web."""
    build = _light if light else _build
    return build(blank(row)).rotate((0, 0, rotation(row)))


def parts(light=False):
    """One local solid per distinct printable shape, keyed by filename stem."""
    if light:
        return {print_name(row): _light(blank(row)) for row in CAPS}
    return {
        print_name(row) + suffix: _build(blank(row), slot)
        for row in CAPS
        for suffix, slot in SLOTS.items()
    }


if __name__ == "__main__":
    out = HERE / "stl"
    out.mkdir(exist_ok=True)
    for part, q in parts().items():
        if q.status() != m.Error.NoError or len(q.decompose()) != 1:
            raise ValueError(f"{part} is not one closed solid")
        write(out / f"{part}.stl", q)
        ids = [
            row["id"] + (" (180°)" if rotation(row) else "")
            for row in CAPS
            if part.startswith(print_name(row) + "-") or part == print_name(row)
        ]
        print(f"{part:16} {q.volume():8.2f} mm³  {', '.join(ids)}")
