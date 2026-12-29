"""Battery bays, rear modules and their fastenings. Run via case.py or check.py."""

import math

import manifold3d as m
from geometry import C, F, Y, axis, box, btm, cyl, floor, local, loft, rr, union

cells = ((17.61, 89.3), (77.80, 149.0775))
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


def power(r):
    return union(
        [
            box(*v)
            for v in (
                [
                    (45.6, 61.6, 3.5, 9.5, 2.25, 7.85),
                    (45.6, 55.1, 10.1, 15.5, 3.65, 7.85),
                    (45.6, 54.5, 10.1, 16.1, -2.6, 1.4),
                    (45.6, 56.6, 3.50, 6.10, -2.60, -0.10),
                    (59.0, 61.2, 5.60, 15.60, -2.6, -0.9),
                ]
                if r
                else [
                    (4.0, 20.0, 4.0, 10.0, 2.60, 8.20),
                    (4.0, 13.5, 11.6, 17.0, 3.80, 8.0),
                    (14.5, 23.4, 11.6, 17.6, 4.0, 8.0),
                    (79.0, 101.0, 4.0, 11.6, 5.35, 7.85),
                ]
            )
        ]
    )


def screw(x, y, h=1.80):
    return cyl(x, y, 1.0, h - 0.10, h + 5.0) + (
        cyl(x, y, 2.0, h - 1.60, h)
        - box(x - 1.4, x + 1.4, y - 0.26, y + 0.26, h - 1.70, h - 1.02)
        - box(x - 0.26, x + 0.26, y - 1.4, y + 1.4, h - 1.70, h - 1.02)
    )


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
    # 1 mm plate, 1.02 mm screw seat, two fixed toes
    d = pad(x, 23.20, 2.22, 24.60, 0, 1.0, 1.3) + cyl(sx, sy, 3.32, 0.0, 2.82)
    d -= cyl(sx, sy, 2.30, -0.1, 1.80) + cyl(sx, sy, 1.20, -0.1, 3.0)
    if end:
        # Full lower ring and screw seat. Open the two knife edges where the
        # holder flat grazes the counterbore between the ring and the seat.
        a = math.degrees(math.atan2(13.3 - sy, x - sx))
        flat = box(2.22, 6.0, -4.0, 4.0, 1.0, 3.0)
        flat += box(0, 3.32, -2, 2, 1.0, 1.80)
        d -= flat.rotate((0, 0, a)).translate((sx, sy, 0))
    d += union(
        [
            box(x + a - 1.8, x + a + 1.8, 23.55, 26.50, 1.36, 2.36)
            + box(x + a - 1.8, x + a + 1.8, 23.48, 24.60, 0.5, 2.36)
            for a in (-7, 7)
        ]
    )
    hole = pad(x, 23.90, 1.87, 24.95, -2.0, 1.3, 1.65) + cyl(sx, sy, 3.67, -1.0, 3.20)
    anchor = cyl(sx, sy, 1.90 if end else 2.20, 2.82, 7.29)
    # Front tie to perimeter neck, behind the butt seat.
    tie = box(sx - 1.88, sx + 1.88, 2.18, sy, 5.80, 7.25)
    holeD = cyl(sx, sy, 3.67, 0, 3.16)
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
    pilot = cyl(sx, sy, 0.85, 2.7, 8.5)
    screwD = screw(sx, sy)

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
        "stand": btm(stops),
        "post": btm(anchor + tie),
        "pilot": btm(pilot),
        "socketcut": btm(holeD + relief),
        "screw": btm(screwD),
        "clip": btm(clips),
        "holder": holder,
        "high": hmax,
        "wire": leads,
        "coin": coin,
        "xy": (sx, sy),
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

        def down(a, b, c, d, h, x=x, bx=bx):
            return bx(a, b, c, d, h, 9.30) ^ box(x - 10, x + 10, 68, 95, -10, -0.42)

        stop = []
        feet = []
        if aux:
            for s in (-1, 1):

                def ab(u, v, s=s):
                    return sorted((u * s, v * s))

                feet += [
                    bx(*ab(5.70, 8.25), -13.1, -3.0, 0.42, 3.525),
                    bx(*ab(8.15, 9.16), -11.0, -4.0, 0.42, 4.8),
                    bx(*ab(5.55, 7.60), -1.65, -0.70, 0.50, 4.86),
                ]
                stop += [down(*ab(5.32, 7.32), -4.65, -2.65, 5.47)]
            # Keep the ground wire clear on the inboard side.
            stop += [
                down(-7.55, -5.55, -19.35, -17.35, 3.68),
                down(6.15, 7.55, -18.51, -17.35, 3.68),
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
                    down(*ab(5.12, 6.38), -7.93, -6.86, 3.06)
                    if r or s < 0
                    else down(6.96, 8.19, -3.80, -2.50, 3.06),
                ]
            sg = -1 if r else 1
            feet.append(bx(*sorted((sg * 9.24, sg * 10.36)), -17, -7, 0.4, 2.6))
        P += union(feet)
        DD += union(stop)
    return P, DD, parts


# Landing pads in desk coordinates. The PCB is level under the sloping deck.
LANDS = ((29.8, 83.0), (24.8, 91.6), (105.0, 83.0), (78.0, 91.6))


def supports(P, d):
    for x0, y0 in LANDS:
        x1, y1 = x0 + 2.0, y0 + 1.30
        rear = y0 > 90.0
        # Bridge the narrow cleft behind each PCB stop from the fixed side.
        P += local(box(x0, x1, y0, 93.35 if rear else y1, 0.48, 1.60))
        d += local(box(x0, x1, y0 if rear else y0 - 0.46, min(y1, 92.61), 2.75, 8.16))
        if rear:
            d += local(box(x0, x1, 89.9, 92.61, 6.92, 9.34))
            P += local(box(x0, x1, 93.25, 94.28, 0.44, 2.80))
        else:
            d += local(box(x0, x1, y0 - 1.46, y0 - 0.36, 1.53, 8.16))
    return P, d
