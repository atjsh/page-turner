"""Battery bays, rear modules and their fastenings. Run via case.py or check.py."""

import math
from itertools import pairwise

import manifold3d as m
from outlet import BOTTOM, FRONT, LEFT, REAR, TOP
from geometry import C, F, S, Y, axis, box, btm, cyl, floor, local, loft, rr, union

cells = ((17.61, 89.3), (77.80, 149.0775))
CARRIER_LANDS = ((105.0, False), (78.0, True))
REAR_STOPS = tuple(x for x, rear in CARRIER_LANDS if rear)
# Inverted BS-08-B2AA016. Include both contact tails and maximum stock height.
YC = 13.30


def rawtabs(xc):
    return box(xc - 11.85, xc - 8.0, YC - 0.90, YC + 0.90, 0, 0.2) + box(
        xc + 11.0, xc + 14.25, YC - 1.40, YC + 1.40, 0, 0.2
    )


def rawholder(xc, h=5.30):
    # MY-CP-0076. PPA outline bounded by r11.15 arc and 15.70 stock depth,
    # merging into the positive shoulder and its 13.00-wide contact shelf.
    arc = m.Manifold.cylinder(h, 11.15, 11.15, 128).translate((xc, YC, 0))
    middle = arc ^ box(xc - 12, xc + 12, YC - 7.85, YC + 7.85, -1, h + 1)
    # The positive tab has a 9.20 mm shoulder at full 15.70 depth.
    middle += box(xc, xc + 9.20, YC - 7.85, YC + 7.85, 0, h)
    shelf = box(xc, xc + 12.95, YC - 6.5, YC + 6.5, 0, h)
    return middle + shelf + rawtabs(xc)


DOOR_HEAD = 1.60
DOOR_NUT = 4.39
DOOR_AXIS = 5.28
ACROSS = 3.56
TURNS = ((225, 0, 90), (315, 18))


def screw(x, y, h=DOOR_HEAD):
    """M1.6 × 5 pan head. h is the bearing surface."""
    return cyl(x, y, 0.8, h - 0.10, h + 5.0) + (
        cyl(x, y, 1.6, h - 1.30, h)
        - box(x - 1.1, x + 1.1, y - 0.20, y + 0.20, h - 1.40, h - 0.82)
        - box(x - 0.20, x + 0.20, y - 1.1, y + 1.1, h - 1.40, h - 0.82)
    )


def nut(width=3.2, height=1.30):
    return m.Manifold.cylinder(height, width / math.sqrt(3), quality=6) - cyl(
        0, 0, 0.82, -0.1, height + 0.1
    )


def head(y):
    """Height of the bearing face. Follow the floor to hide each head."""
    return round(1.94 - y * S / C, 3)


def bolt(x, y):
    return screw(0, 0, 0).rotate((180, 0, 0)).translate((x, y, head(y)))


def saddle(x, y, turn):
    """Return the case post and its nut. The slot opens toward local +x."""
    z = head(y)
    low, top = floor(y) + 0.55, z - 1.30
    post = cyl(0, 0, 3.12, low, top) ^ box(-3.1, 2.3, -2.8, 2.8, low, top)
    step = ACROSS / (2 * math.sqrt(3))
    slot = box(-step, 4, -ACROSS / 2, ACROSS / 2, z - 4.15, z - 2.50)
    slot += nut(ACROSS, 1.65).hull().translate((0, 0, z - 4.15))
    post -= slot + cyl(0, 0, 1, low - 1, top + 1)
    thread = nut().translate((0, 0, z - 3.80))
    return [q.rotate((0, 0, turn)).translate((x, y, 0)) for q in (post, thread)]


def hook(x):
    """Toe on the deck and matching rear ledge in the base, key frame."""
    def rib(points):
        return m.Manifold.hull_points(
            [(u, y, z) for u in (x - 2.5, x + 2.5) for y, z in points]
        )

    toe = box(x - 2.5, x + 2.5, 89.05, 90.51, -5.58, -1.16)
    toe += box(x - 2.5, x + 2.5, 89.05, 92.94, -5.58, -4.30)
    toe += rib([(90.33, -3.48), (90.33, -4.44), (91.31, -4.44)])
    ledge = rib([
        (90.92, -1.96), (90.92, -3.04), (91.95, -3.775),
        (93.69, -3.775), (93.69, -1.96),
    ])
    return toe, ledge


def tray():
    """R41 shelf parallel to the desk with a slot for the positive holder lead."""
    def slab(X, wall):
        points = []
        for x in (42.6, X):
            for y in (4.50 if wall else 2.95, 15.85):
                top = -2.668 - y * S / C
                points.append((x, y, top - 1.01 / C))
                points.append((x, y, -1.28 if wall else top))
        return m.Manifold.hull_points(points)

    lead = [(46.65, 8.95), (50.2, 12.50), (52.55, 12.50)]
    holes = [cyl(x, y, 0.90, -6, 0) for x, y in lead]
    back = box(42.6, 55.25, 15.50, 18.50, -4.20, -3.08)
    back += box(42.6, 55.25, 17.20, 18.50, -4.20, 1.30)
    back += box(54.90, 61.10, 15.40, 18.50, -4.30, -3.20)
    back += box(59.32, 60.56, 17.16, 18.50, -4.30, 1.30)
    front = box(58.10, 61.10, 2.96, 4.56, -3.82, 1.60)
    floor = slab(61.10, False) + slab(43.90, True) + back + front
    # Spread bending loads out from the three uprights and along the front.
    hull = m.Manifold.hull_points
    floor += hull(
        [(x, y, -2.668 - y * S / C + h) for y in (4.50, 15.85)
         for x, h in ((43.75, -0.16), (44.57, -0.16), (43.75, 0.82), (44.57, 0))]
    )
    floor += hull(
        [(x, y, z) for x in (59.32, 60.56)
         for y, z in ((16.48, -3.4), (17.33, -3.4), (17.33, -2.35), (16.48, -3.2))]
    )
    floor += hull(
        [(x, y, -2.668 - y * S / C + h) for x in (42.60, 58.25)
         for y, h in ((2.95, -0.10), (4.08, -0.10), (4.08, 0), (2.95, 0.93))]
    )
    floor += hull(
        [(x, y, z) for y in (2.96, 4.56)
         for x, z in ((57.26, -2.92), (58.23, -2.92), (58.23, -1.84), (57.26, -2.80))]
    )
    return floor - union([m.Manifold.batch_hull(pair) for pair in pairwise(holes)])


def pad(x, w, y, Y, z, Z, r):
    ring = rr(x - w / 2, x + w / 2, y, Y, r)
    return loft([(ring, z), (ring, Z)])


def bay(x, W):
    pos = -1 if x == 17.61 else 1
    end = x in (17.61, 149.0775)
    sx = (29.00 if pos < 0 else W - 29.00) if end else x - 12.76
    sy = 5.60

    def inv(q):
        q = q.translate((-x, -13.30, 0)).rotate((180, 0, 0))
        if pos < 0:
            q = q.rotate((0, 0, 180))
        return btm(q.translate((x, 13.30, 6.86)))

    hmax = inv(rawholder(x, 5.5))
    leads = inv(
        box(x - 11.85, x - 10.0, 12.9, 13.7, -0.85, 0.01)
        + box(x + 12.95, x + 14.25, 12.9, 13.7, -0.85, 0.01)
    )
    coin = inv(cyl(x, 13.3, 10.0, 1.15, 4.35))
    holder = hmax - inv(cyl(x, 13.3, 10.15, 1.15, 7.0))
    # The smaller screw sits 0.32 forward in the original head recess.
    d = pad(x, 23.20, 2.22, 24.60, 0, 1.0, 1.3) + cyl(sx, sy, 3.32, 0.0, 2.60)
    d -= cyl(sx, sy, 2.30, -0.1, DOOR_HEAD) + cyl(sx, DOOR_AXIS, 1.04, -0.1, 3.0)
    if end:
        # Full lower ring and screw seat. Open the two knife edges where the
        # holder flat grazes the counterbore between the ring and the seat.
        a = math.degrees(math.atan2(13.3 - sy, x - sx))
        flat = box(2.22, 6.0, -4.0, 4.0, 1.0, 3.0)
        flat += box(0, 3.32, -2, 2, 1.0, DOOR_HEAD)
        d -= flat.rotate((0, 0, a)).translate((sx, sy, 0))
    d += union(
        [
            box(x + a - 1.8, x + a + 1.8, 23.55, 26.50, 1.36, 2.36)
            + box(x + a - 1.8, x + a + 1.8, 23.48, 24.60, 0.5, 2.36)
            for a in (-7, 7)
        ]
    )
    hole = pad(x, 23.90, 1.87, 24.95, -2.0, 1.3, 1.65) + cyl(sx, sy, 3.67, -1.0, 3.20)

    def at(q):
        if pos > 0:
            q = q.mirror((1, 0, 0))
        return q.translate((sx, DOOR_AXIS, 0))

    # Slide the nut in from the rear before fitting the holder and wires.
    foot = cyl(0, 0, 2.31, 2.90, DOOR_NUT)
    cheek = box(-2.80, 2.80, -3.20, 1.10, 3.94, 7.04)
    if end:
        # Clear Option at the outside doors and follow the holder arc.
        cheek -= box(1.78, 4, -2.19, 3, 4.95, 8)
        # Square off the thin end of the chamfer beside the nut.
        cheek -= box(-3, -1.78, 0.43, 2, 3.94, 6.04)
        cheek -= m.Manifold.hull_points([
            (u, v, h) for h in (3.94, 7.2)
            for u, v in ((-2.88, 0.35), (-1.75, 1.48), (-2.88, 1.48))
        ])
    anchor = foot + cheek

    # The door rim bears against the base on both sides of the screw axis.
    # The post stays 0.30 clear. The rear bearing also traps the nut.
    ledge = box(-3.73, 3.73, -3.70, 0.79, 2.60, 3.62) - cyl(0, 0, 2.64, 2, 4)
    ledge -= m.Manifold.hull_points([
        (u, v, h) for h in (2, 4)
        for u, v in ((-4, -0.80), (-1.8, 1.40), (-4, 1.40))
    ])
    if x == 77.80:
        # Keep a 1.02 wide wing beside the power tray.
        ledge -= box(3.52, 5, -5, 2, 2, 5)
        ledge += box(2.5, 3.52, -1.12, 0.79, 2.60, 3.62)
        anchor -= box(2.17, 3, -1.5, 1, 2.6, 3.94)
    rear = box(0.52, 1.62, 4.15, 5.90, 0.52, 2.60)
    rear += box(-0.10, 1.62, 4.12, 5.90, 1.36, 4.00)
    rear += box(0.50, 1.62, 4.15, 5.35, 2.60, 5.72)
    rear += box(0.30, 1.62, 2.72, 5.32, 2.60, 5.72)
    rear += box(-0.52 if end else -1.31, 1.62, 2.65, 3.76, 2.60, 5.72)
    notch = at(box(-3.14, 3.14, -3.54, -1.20, 3.65, 6.50))
    holeD = cyl(sx, sy, 3.67, 0, 3.16)
    holeD += at(box(-4.07, 4.07, -4.1, 1.13, 2.40, 3.95))
    holeD += at(box(-1.65, 1.97, 2.30, 6.54, 2.30, 6.12))

    relief = box(
        x - 12.3 if pos > 0 else x - 14.56,
        x + 14.56 if pos > 0 else x + 12.3,
        11.55,
        15.05,
        -1.0,
        8.1,
    )
    # terminal tips sit below the lip, local wire dressing is above the tray
    if end:
        relief = box(
            x - 14.56 if pos < 0 else x - 12.3,
            x + 14.56 if pos > 0 else x + 12.3,
            11.55,
            15.05,
            -1.0,
            8.5,
        )
    nut_pocket = cyl(sx, DOOR_AXIS, 1, 2.40, 8.5)
    # Open the roof behind the bore. At the ends take out the narrow
    # tongue beside Option as well, back to the start of the nut flat.
    if end:
        nut_pocket += at(box(-1, 1.78, -1.03, 1.10, 6.04, 7.04))
    else:
        nut_pocket += at(box(-1, 1, 0, 1.10, 6.04, 8.50))
    nut_pocket += at(box(-1.78, 1.78, -1.03, 6.55, DOOR_NUT, 6.04))
    nut_pocket += at(box(-1.78, 1.78, 1.10, 6.55, 2.4, DOOR_NUT) - foot)
    nut_pocket += at(nut(ACROSS, 1.65).rotate((0, 0, 30)).translate((0, 0, DOOR_NUT)))
    screwD = screw(sx, DOOR_AXIS)

    # two stops by the positive shelf, lower capture on the uncut floor.
    def side(a, b, y, Y, h, H):
        return box(*sorted((x + pos * a, x + pos * b)), y, Y, h, H)

    stops = union(
        [
            side(12.03, 13.46, y, y + 2, 0.40, 1.36)
            + side(13.36, 14.39, y, y + 2, 0.40, 2.80)
            for y in (7.1, 17.5)
        ]
    )
    # Upper capture attached to deck. No beam across the terminals.
    clips = union(
        [
            side(10.6, 14.85, y, y + 1.1, 7.19, 8.22)
            + side(13.35, 14.65, y, y + 1.1, 6.23, 8.2)
            for y in ((17.50,) if pos < 0 else (7.4, 17.50))
        ]
    )
    if x == 89.3:
        clips += side(13.45, 14.85, 2.21, 8.50, 7.19, 8.22)
        # Round the groove of the key above.
        clips += side(13.35, 14.65, 17.50, 22.2, 5.65, 6.72)
        clips += side(9.6, 14.65, 20.9, 22.2, 5.65, 6.72)
        clips += side(9.6, 12.6, 20.9, 23.8, 5.65, 6.72)
    # Opposite flank and fore/aft stops on the deck. Terminal is clear.
    clips += side(-14.45, -11.35, 15.80, 17.25, 3.70, 6.83)
    if x == 77.80:
        clips += side(-14.45, -13.36, 17.0, 19.80, 4.35, 6.83)
    clips += side(6.53, 7.87, 4.00, 5.10, 3.55, 6.66) + side(
        6.53, 7.87, 2.15, 5.10, 5.95, 7.03
    )
    # Beside the switch above, not in it.
    a = {17.61: 6.53, 89.3: -7.70, 77.80: -2.60, 149.0775: -2.47}[x]
    clips += side(a, a + 1.34, 21.50, 22.60, 3.05 if x in (17.61, 89.3) else 5.95, 7.61)
    return {
        "door": btm(d),
        "opening": btm(hole),
        "ledge": btm(at(ledge)),
        "notch": btm(notch),
        "rear": btm(at(rear)),
        "stand": btm(stops + at(ledge + rear)),
        "post": btm(at(anchor)),
        "nut_pocket": btm(nut_pocket),
        "socketcut": btm(holeD + relief),
        "screw": btm(screwD),
        "clip": btm(clips),
        "holder": holder,
        "high": hmax,
        "wire": leads,
        "coin": coin,
        "nut": btm(at(nut().rotate((0, 0, 30)).translate((0, 0, DOOR_NUT)))),
        "xy": (sx, DOOR_AXIS),
    }


def xiao(x):
    """Seeed XIAO nRF52840, shield up, 1.60 mm board aligned to the level port."""
    outline = rr(x - 8.89, x + 8.89, F - 22.475, F - 1.525, 1.905)
    return {
        "inshell": axis(x, 9.0, 3.21, -7.365, 0.0, 1.425),
        "inboard": local(loft([(outline, v) for v in (1.12, 2.72)])),
        "inshield": local(box(x - 6.3, x + 6.3, F - 19.06, F - 8.46, 2.72, 4.72)),
    }


def rear(r, W, P, DD):
    # Make controller and EG parts as left-side assembly first
    def M(a):
        return a.mirror((1, 0, 0)).translate((W, 0, 0)) if r else a

    X = 37.57
    z = -5.85
    case = box(X - 5.8, X + 5.8, Y - 10.50, Y - 5.10, z - 2, z + 2)
    tails = union(
        [
            box(X + a - 0.55, X + a + 0.55, Y - 13.70, Y - 10.49, z - 0.5, z + 0.5)
            for a in (-2.5, 0, 2.5)
        ]
    )
    saddle = union(
        [box(x, x + 1.15, Y - 11.3, Y - 2.5, -9.10, -3.85) for x in (X - 7.3, X + 6.15)]
    )

    # Join the end stops and feet to each side wall of the cradle.
    for s in (-1, 1):
        a, b = sorted((X + s * 4.10, X + s * 6.25))
        saddle += box(a, b, Y - 11.95, Y - 10.85, -8.50, -3.85)
        saddle += box(a, b, Y - 4.75, Y - 1.0, -9.04, -3.85)
        saddle += box(a, b, Y - 11.0, Y - 3.9, -9.04, z - 2.0)
    # Downstand over the switch middle. Narrow enough to miss the crossing sockets.
    press = box(X - 1.30, X + 1.30, Y - 8.9, Y - 5.2, -3.51, 0.52)
    P += M(saddle)
    DD += M(press)

    def slider(offset):
        x = X + offset
        axisZ = floor(Y) + 4.325 / C
        stem = box(x - 1, x + 1, Y - 5.2, Y - 3.10, z - 1, z + 1)
        grip = axis(x, 4.78, 2.15, 0.24, 1.3, 0.67)
        # Flare the fork above the stops to make a 5 mm print in all axes.
        shoe = box(x - 2.35, x + 2.35, Y - 4.76, Y - 1.65, z - 2.36, z + 2.00)
        shoe += m.Manifold.hull_points(
            [
                (x + s * w, Y - d, z + h)
                for h, w, reach in ((2.00, 2.35, 4.76), (3.10, 2.58, 3.75))
                for s in (-1, 1)
                for d in (1.65, reach)
            ]
        )
        shoe -= box(x - 1.33, x + 1.33, Y - 5.4, Y - 2.77, z - 1.33, z + 3.20)
        shoe += box(x - 2.2, x + 2.2, Y - 2.78, Y + 0.60, axisZ - 0.68, axisZ + 0.68)
        return M(stem), M(shoe + grip)

    lever, knob = slider(-1.25)
    parts = {"eg": M(case + tails), "lever": lever, "button": knob}
    for aux in [False, True] if r else [False]:
        x = 10.85 if aux or not r else W - 10.85
        if not aux:
            parts.update(xiao(x))

        # The USB modules enter from above and slide into the rear wall. Backstop integral with deck, removable vertically.
        def bx(a, b, c, d, h, k, x=x):
            v = box(x + a, x + b, F + c, F + d, h, k)
            return local(v)

        def down(a, b, c, d, h, top=-0.42, x=x, bx=bx):
            return bx(a, b, c, d, h, 9.30) ^ box(x - 10, x + 10, 68, 95, -10, top)

        stop = []
        feet = []
        if aux:
            for s in (-1, 1):

                def ab(u, v, s=s):
                    return sorted((u * s, v * s))

                feet += [
                    bx(*ab(5.70, 8.25), -16.0, -3.0, 0.42, 3.525),
                    bx(*ab(8.15, 9.16 if s < 0 else 9.70), -15.0, -4.0, 0.42, 4.8),
                    bx(*ab(5.55, 7.60), -1.65, -0.70, 0.50, 4.86),
                ]
                stop += [down(*ab(5.32, 7.32), -4.65, -2.65, 5.47)]
            # The outer stop meets the side wall. Blend the inner one into the floor.
            roll = cyl(0, 0, 0.85, -1, 12).rotate((-90, 0, 0))
            feet.append(
                bx(9.70, 10.55, -15, -4, 0.8, 1.85)
                - local(roll.translate((x + 10.55, F - 15, 1.85)))
            )
            # Keep the ground wire clear on the inboard side.
            stop += [
                down(-7.55, -5.55, -19.35, -17.35, 3.68),
                # Join the root to the groove roof so the first layer of this stop has support.
                down(6.15, 7.55, -18.51, -17.35, 3.68, top=0.04),
            ]
        else:
            for s in (-1, 1):

                def ab(u, v, s=s):
                    return sorted((u * s, v * s))

                feet += [
                    bx(*ab(2.10, 3.20), -7.1, -2.6, 0.45, 1.12),
                    bx(*ab(4.6, 6.0), -21.58, -17.58, 0.45, 1.12),
                ]
                stop += [
                    down(-7.30, -4.30, -25.82, -22.82, 1.42)
                    if not r and s < 0
                    else down(*ab(5.10, 6.50), -24.05, -22.82, 1.42),
                ]
                if r or s < 0:
                    a, b = ab(5.12, 6.38)
                    # Step the foot behind the shield during rotation about the rear.
                    stop += [
                        down(a, b, -7.93, -6.86, 4.90),
                        bx(a, b, -7.93, -4.95, 4.90, 5.91),
                        bx(a, b, -6.02, -4.95, 3.06, 4.96),
                    ]
                else:
                    stop += [down(6.10, 7.33, -3.80, -2.50, 3.06)]
            sg = -1 if r else 1
            feet.append(bx(*sorted((sg * 9.24, sg * 10.36)), -17, -7, 0.4, 2.6))
        P += union(feet)
        DD += union(stop)
    return P, DD, parts


def board_stops(right):
    """Clear the horizontal board by 0.35. Posts reach the bare laminate between parts."""
    tips = [(79.59 + (0 if right else LEFT), 72.45, 1.84, 1.50)]
    if right:
        tips.extend([(37, 70.72, 2, 1.40), (59.80, 88, 2, 1.40)])
    else:
        tips.extend([(60.50, 73.25, 1.26, 1.54), (56, 83.70, 2, 1.40), (112, 86.50, 2, 1.40)])
    posts = union([box(x - w / 2, x + w / 2, y - h / 2, y + h / 2, TOP + 0.35, 9.35)
                   for x, y, w, h in tips])
    return local(posts).trim_by_plane((0, 0, -1), 0.42)


def board_seat(right):
    """Lands below, edge stops on all four sides. The back goes in first."""
    lands = [box(x - 1.35, x + 1.35, 69.3, 77, 0.8, BOTTOM) for x in (45.1, 69.8, 83.4)]
    lands.append(box(52, 55, 85, 90, 0.8, BOTTOM))
    if not right:
        lands.append(box(102, 105, 85, 90, 0.8, BOTTOM))
    lands += [box(x, x + 1.30, 86, 89, 0.50, 2.85) for x in (38.85, 116.35)]
    lands += [box(x, x + 3, 67.05, 68.35, 0.50, 2.50) for x in (60, 81)]
    lands += [box(x, x + 3, REAR + 0.35, 94.28, 0.50, 2.85) for x in (51, 107)]
    return local(union(lands).translate((0 if right else LEFT, 0, 0)))


def supports(P, d, right):
    P += board_seat(right)
    d += board_stops(right)
    if not right:
        return P, d
    # Two existing stops also restrain the populated USB end.
    gap, land = 0.35, 1.30
    for x0, rear in CARRIER_LANDS:
        y0 = REAR - land if rear else FRONT
        x1, y1 = x0 + 2.0, y0 + land
        # Bridge the narrow cleft behind each PCB stop from the fixed side.
        P += local(box(x0, x1, y0, REAR + 0.45 if rear else y1, 0.48, BOTTOM))
        d += local(box(x0, x1, y0 if rear else y0 - 0.46, min(y1, REAR - 0.29), TOP + gap, 8.16))
        if rear:
            d += local(box(x0, x1, REAR - 3, REAR - 0.29, 6.92, 9.34))
            P += local(box(x0, x1, REAR + gap, 94.28, 0.44, 2.80))
        else:
            d += local(box(x0, x1, y0 - 1.46, y0 - 0.36, BOTTOM - 0.07, 8.16))
    return P, d
