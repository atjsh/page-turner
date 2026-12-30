"""Battery bays, rear modules and their fastenings. Run via case.py or check.py."""

import math

import manifold3d as m
from outlet import BOTTOM, FRONT, LEFT, REAR, SWITCH, TOP
from geometry import C, F, POCKET, S, axis, box, btm, cyl, floor, from_floor, loft, rr, union
from common.components import wire

cells = ((17.61, 88.1), (60.0, 149.0775))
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


def pad(x, w, y, Y, z, Z, r):
    ring = rr(x - w / 2, x + w / 2, y, Y, r)
    return loft([(ring, z), (ring, Z)])


def recess(x):
    """Room in the deck for a holder. The front and rear edges and the edge at its positive shelf keep it in
    place, the roof holds it down. Leads cross its back and go down behind the arc of the negative side."""
    s = -1 if x == cells[0][0] else 1

    def room(a, b, y, Y, top):
        return box(*sorted((x + s * a, x + s * b)), y, Y, -2, top)

    q = room(-11.50, 13.30, 5.10, 21.50, 7.17) + room(-12, 0, 11.55, 21.50, 7.17)
    q += room(-12.36, 15.20, 11.55, 15.05, 8.05) + room(-12.36, -9, 11.06, 15.54, 8.05)
    q += room(-5, 5, 2.50, 6, 6.06) + cyl(x, 13.30, 10.35, -2, 6.06)
    return btm(q)


def bay(x, W):
    pos = -1 if x == cells[0][0] else 1
    end = x in (cells[0][0], cells[1][1])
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
    d = pad(x, 23.20, 2.22, 24.60, -POCKET, 1.0, 1.3) + cyl(sx, sy, 3.32, -POCKET, 2.60)
    d -= cyl(sx, sy, 2.30, -POCKET - 0.1, DOOR_HEAD) + cyl(sx, DOOR_AXIS, 1.04, -0.1, 3.0)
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
    cheek = box(-2.80, 2.80, -3.20, 1.10, 3.94, 7.50)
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
    rear = box(0.52, 1.62, 4.15, 5.90, 0.52, 2.60)
    rear += box(-0.10, 1.62, 4.12, 5.90, 1.36, 4.00)
    rear += box(0.50, 1.62, 4.15, 5.35, 2.60, 5.72)
    rear += box(0.30, 1.62, 2.72, 5.32, 2.60, 5.72)
    rear += box(-0.52 if end else -1.31, 1.62, 2.65, 3.76, 2.60, 5.72)
    notch = at(box(-3.14, 3.14, -3.54, -1.20, 3.65, 8.00))
    holeD = cyl(sx, sy, 3.67, 0, 3.16)
    holeD += at(box(-4.07, 4.07, -4.1, 1.13, 2.40, 3.95))
    holeD += at(box(-1.65, 1.97, 2.30, 6.54, 2.30, 6.12))

    nut_pocket = cyl(sx, DOOR_AXIS, 1, 2.40, 7.20)
    # Open the wall behind the bore up to the roof. At the ends take out the narrow
    # walls beside Option as well.
    if end:
        nut_pocket += at(
            box(-1, 1.78, -1.03, 2.35, 6.04, 7.20)
            + box(1.70, 2.10, -1.03, 2.35, 6.25, 7.20)
            + box(0, 2.10, 2.30, 6.54, 2.30, 7.10) - foot
        )
    else:
        nut_pocket += at(box(-1, 1, 0, 1.10, 6.04, 7.20))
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
    return {
        "door": btm(d),
        "opening": btm(hole),
        "ledge": btm(at(ledge)),
        "notch": btm(notch),
        "rear": btm(at(rear)),
        "stand": btm(stops + at(ledge + rear)),
        "post": btm(at(anchor)),
        "nut_pocket": btm(nut_pocket),
        "socketcut": btm(holeD),
        "screw": btm(screwD),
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
        "inboard": from_floor(loft([(outline, v) for v in (1.12, 2.72)])),
        "inshield": from_floor(box(x - 6.3, x + 6.3, F - 19.06, F - 8.46, 2.72, 4.72)),
    }


def rear(r, W, P, DD):
    # The switch and its actuator face the same way on both halves.
    shift = 0 if r else LEFT
    x = SWITCH[1].x + shift
    y, z = SWITCH[1].y + 1.80, TOP + 1.10
    body = box(x - 5.8, x + 5.8, y, y + 5.4, z - 2, z + 2)
    # Bend the 4.70 mm tails down on a 0.75 mm centre radius.
    for pad in SWITCH:
        pin = pad.x + shift
        bend = [(pin, y - 1.05 - 0.75 * math.sin(t), z - 0.75 + 0.75 * math.cos(t))
                for t in (i * math.pi / 16 for i in range(9))]
        lead = wire([(pin, y, z), *bend, (pin, pad.y, TOP - 0.4)], 0.78)
        body += lead.trim_by_plane((0, 0, 1), TOP)
    saddle = []
    for s in (-1, 1):
        # The switch body bears against these cheeks before the board hits its end stops.
        a, b = sorted((x + 6.15 * s, x + 7.30 * s))
        saddle.append(box(a, b, y, y + 5.9, 0.5, z + 0.35))
        a, b = sorted((x + 4.60 * s, x + 7.30 * s))
        saddle.append(box(a, b, y + 0.3, y + 5.9, 0.5, z - 2))
    P += from_floor(union(saddle))
    # A U-shaped fork receives the lever vertically as the board drops onto its lands.
    u = x - 1.25
    lever = box(u - 1, u + 1, y + 5.4, y + 7.4, z - 1, z + 1)
    shoe = box(u - 2.54, u + 2.54, y + 5.75, y + 8.80, z - 2.45, z + 2.65)
    shoe -= box(u - 1.33, u + 1.33, y + 5.3, y + 7.80, z - 1.35, z + 3)
    shoe += box(u - 2.20, u + 2.20, y + 7.80, F + 0.80, z - 0.93, z + 0.93)
    P -= axis(x, 8.90, 3.20, -3.0, 2, 0.60)
    # Guards above and below the slider take knocks in a bag.
    P += from_floor(union([box(x - 5.50, x + 5.50, F - 0.70, F + 1.15, h, h + 1.1)
                      for h in (1.62, 5.93)]))
    parts = {"eg": from_floor(body), "lever": from_floor(lever), "button": from_floor(shoe)}
    for aux in [False, True] if r else [False]:
        x = 10.85 if aux or not r else W - 10.85
        if not aux:
            parts.update(xiao(x))

        # The USB modules enter from above and slide into the rear wall. Backstop integral with deck, removable vertically.
        def bx(a, b, c, d, h, k, x=x):
            v = box(x + a, x + b, F + c, F + d, h, k)
            return from_floor(v)

        def down(a, b, c, d, h, top=-0.42, x=x, bx=bx):
            return bx(a, b, c, d, h, 11.0) ^ box(x - 10, x + 10, 68, 95, -10, top)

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
                - from_floor(roll.translate((x + 10.55, F - 15, 1.85)))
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
    posts = union([box(x - w / 2, x + w / 2, y - h / 2, y + h / 2, TOP + 0.35, 10.70)
                   for x, y, w, h in tips])
    return from_floor(posts).trim_by_plane((0, 0, -1), 0.42)


def board_seat(right):
    """Lands below, edge stops on all four sides. The back goes in first."""
    lands = [box(x - 1.35, x + 1.35, 69.3, 77, 0.8, BOTTOM) for x in (45.1, 69.8, 83.4)]
    lands.append(box(52, 55, 85, 90, 0.8, BOTTOM))
    if not right:
        lands.append(box(102, 105, 85, 90, 0.8, BOTTOM))
    lands += [box(x, x + 1.30, 86, 89, 0.50, 2.85) for x in (38.75, 107.95)]
    lands += [box(x, x + 3, 67.05, 68.35, 0.50, 2.50) for x in (60, 81)]
    lands += [box(x, x + 3, REAR + 0.35, 94.28, 0.50, 2.85) for x in (51, 103)]
    return from_floor(union(lands).translate((0 if right else LEFT, 0, 0)))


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
        P += from_floor(box(x0, x1, y0, REAR + 0.45 if rear else y1, 0.48, BOTTOM))
        d += from_floor(box(x0, x1, y0 if rear else y0 - 0.46, min(y1, REAR - 0.29), TOP + gap, 9.60))
        if rear:
            d += from_floor(box(x0, x1, REAR - 3, REAR - 0.29, 6.92, 10.64))
            P += from_floor(box(x0, x1, REAR + gap, 94.28, 0.44, 2.80))
        else:
            d += from_floor(box(x0, x1, y0 - 1.46, y0 - 0.36, BOTTOM - 0.07, 9.60))
    return P, d
