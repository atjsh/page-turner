"""Split Keyboard. Run python case.py to write the case STLs to stl/.

Install the packages pinned in ../../page-turner/enclosure/requirements.txt.
In each half the origin is the front left pitch corner, y points to the USB
ports, z is normal to the keys. The desk frame puts the flat base at z = 0.
Dimensions in mm. Key rows are numbered from the back. Turn is counterclockwise
from pins on the left. Matrix columns 0–5 are left, 6–11 right.
"""

import sys

sys.dont_write_bytecode = True
import math

import covers
import manifold3d as m
import numpy as np
from fittings import (
    REAR_STOPS, TURNS, bay, bolt, cells, head, hook, power, rear, saddle, supports, tray,
)
from geometry import (
    HERE,
    C,
    D,
    H,
    S,
    U,
    Y,
    axis,
    box,
    cross,
    cut,
    cyl,
    floor,
    loft,
    post,
    rot,
    rows,
    rr,
    socket,
    stab,
    union,
    world,
    write,
)


def outer(W):
    # Upper station controls the silhouette. 0.6 degree inward draft below.
    def ring(h, s):
        pts = []
        for x, y in rr(0.725 + s, W - 0.725 - s, 0.725 + s, Y - s, 2.2 - s):
            z = (h - H - y * S) / C
            d = (0.42 - z) * math.tan(math.radians(0.6))
            yy = y + d * (1 - 2 * (y - 0.725) / (D - 1.45))
            pts.append(
                (x + d * (1 - 2 * (x - 0.725) / (W - 1.45)), yy, (h - H - yy * S) / C)
            )
        return pts

    pts = [(x, y, 0.42) for x, y in rr(0.725, W - 0.725, 0.725, Y, 2.20)]
    for a in np.linspace(0, np.pi / 2, 21):
        pts += ring(0.72 * (1 - np.cos(a)), 0.72 * (1 - np.sin(a)))
    return m.Manifold.hull_points(pts)


def pan(W, r):
    a = outer(W)
    void = m.Manifold.hull_points(
        [
            (x, y, z)
            for i in range(2)
            for x, y in rr(
                1.83 + 0.055 * i,
                W - 1.83 - 0.055 * i,
                1.83 + 0.055 * i,
                D - 1.83 - 0.055 * i,
                1.05,
            )
            for z in ((1 - H - y * S) / C if i else 2.0,)
        ]
    )
    p = a - void
    for x in [10.85, W - 10.85] if r else [10.85]:
        p -= axis(x, 10.36, 4.22, -4, 2, 1.72)
    p -= axis(W - 37.57 if r else 37.57, 8.40, 3.0, -4, 2, 1.0)
    return p


def lowseat(r, k):
    return {
        (False, "Space"): 0.40,
        (False, "Control"): 0.29,
        (True, "Shift"): 0.85,
    }.get((r, k), 2.20)


def lift(r, k):
    if r and k == "7":
        return 0.25
    if k == "Esc":
        return 0.12
    if not r and k == "Space":
        return -0.34
    return 0.0


def stepcut(x, y, h):
    shift = h - 2.2
    # The standard clip lip and hook passage move with the complete flange. The switch stays on the main plane.
    void = cut(x, y).translate((0, 0, shift))
    for s in (-1, 1):
        u = x + 12 * s
        void += box(
            u - 3.25, u + 3.25, y - (7.47 if x < 25 else 7.55), y + 8.84, h, 4.0
        )
        void += box(u - 3.125, u + 3.125, y - 5.67, y + 7.38, -4.0, 4.0)
    void += box(x - 9.15, x + 9.15, y + 5.60, y + 7.28, -4.0, h - 1.10)
    void += box(x - 9.15, x + 9.15, y + 3.50, y + 5.70, -1.6, h - 1.10)
    # Merge narrow returns into the adjacent through-openings. Keep the central switch clip shelves.
    void += box(x - 7.13, x + 7.13, y + 3.5, y + 7.50, -4.0, 0.01)
    # Reinforce the centre bore. Bevel only the underside at Shift for its lead.
    if x > 125:
        void -= m.Manifold.cylinder(1.6, 3.50, 4.10, 32).translate((x, y, -1.6))
    else:
        void -= cyl(x, y, 3.73, -2, 0)
    for s in [-1, 1]:
        a, b = sorted((x + s * 6.85, x + s * 9.13))
        void += box(a, b, y + 3.5, y + 6.95, -4.0, 4.0)
    if x < 25:
        void += box(0.8, 4.1, y - 7.47, y + 10.07, -3.0, 0.42)
        void += box(3.05, 4.1, y - 7.47, y + 8.84, h, 4.0)
    if y < 15:
        void += box(x - 15.25, x - 8.75, 4.10, 4.45, -4.0, -0.70) + box(
            x + 8.75, x + 15.25, 4.10, 4.45, -4.0, -0.70
        )
        for u in (x - 12, x + 12):
            void += box(u - 3.125, u + 3.125, 4.45, 5.18, -4, h - 1.10)
        void += box(134.3, 137.0, 1.8, 22.00, -3.0, 0.42)
        void += box(134.3, 135.0625, y - 7.55, y + 8.84, h, 4.0)
        void += (
            box(102.2, 104.5, 3.05, y + 9.22, -3.0, 4.0)
            + box(102.0, 110.75, 1.85, 4.10, -4.0, 0.42)
            + box(128.25, 137.0, 1.8, 4.10, -4.0, 0.42)
        )
    if x > 125:
        void += box(138.5, 147.0, 21.0, 23.95, -3.0, -0.25)
        void += box(143.25, 146.40, 21.95, 23.95, -3.0, 4.0)
    return void


def deck(r, W):
    deck = box(2.05, W - 2.05, 2.05, D - 2.05, -1.6, 2.2)
    holes = []
    sw = []
    ribs = []
    sb = []
    blanks = []
    trim = []
    for row in rows(r):
        k, e = row["key"], row["edge"]
        j, i = int(row["row"]), int(row["index"])
        span, x, cy = map(float, (row["span_u"], row["x_start"], row["cap_y"]))
        if k == "cover":
            y = cy - U / 2
            if "f" in e:
                blanks.append(
                    box(
                        max(x, 2.05),
                        min(W - 2.05, x + span * U),
                        2.05,
                        3.05,
                        0.42,
                        4.25,
                    )
                )
            if "r" in e:
                blanks.append(
                    box(
                        W - 3.05,
                        W - 2.05,
                        max(y, 2.05),
                        min(y + U, D - 2.05),
                        0.42,
                        4.25,
                    )
                )
            if "l" in e:
                blanks.append(
                    box(2.05, 3.05, max(y, 2.05), min(y + U, D - 2.05), 0.42, 4.25)
                )
            if "b" in e:
                blanks.append(
                    box(
                        max(x, 2.05),
                        min(x + span * U, W - 2.05),
                        D - 3.05,
                        D - 2.05,
                        0.42,
                        4.25,
                    )
                )
            continue
        mx, my, d = float(row["stem_x"]), float(row["stem_y"]), int(row["turn"])
        z = lift(r, k)
        back = 7.41 if k == "Space" and not r else 7.5  # 1 mm to the groove of V
        holes.extend(
            [
                box(
                    max(3.008, mx - 7.125),
                    min(W - 3.008, mx + 7.125),
                    max(3.008, my - 7.125),
                    min(D - 3.008, my + 7.125),
                    0,
                    5,
                ),
                box(mx - 7.5, mx + 7.5, my - 3.5, my + 3.5, 0, 1.1),
                box(mx - 3.5, mx + 3.5, my - 7.5, my + back, 0, 1.1),
                cyl(mx, my, 2.70, -2, 0),
            ]
        )
        # Open the throat inward below the butt seat, leaving the neck face solid.
        if "l" in e and mx < 11:
            holes.append(box(1.0, 3.80, my - 7.135, my + 7.135, 0.0, 0.42))
        if "r" in e and W - mx < 11:
            holes.append(box(W - 3.80, W - 1, my - 7.135, my + 7.135, 0.0, 0.42))
        if "b" in e:
            holes.append(box(mx - 7.135, mx + 7.135, D - 3.80, D - 1.0, 0.0, 0.42))
        if "f" in e and my < 15:
            holes.append(box(mx - 7.135, mx + 7.135, 1.0, 3.80, 0.0, 0.42))
        for p in [(-5.9, 0), (-3.8, 5)]:
            a, b = rot(p, d)
            holes.append(cyl(mx + a, my + b, 1.70, -2, 0))
        if k == "Esc":
            # Open the rear pin bore to the tray edge instead of a 0.33 mm fin.
            holes.append(box(mx - 1.70, mx + 1.70, my + 5.9, D, -2, 0))
        if z < 0:
            deck += box(mx - 8.62, mx + 7.30, my - 6.6, my + 7.65, -1.6 + z, -1.59)
        if z > 0:
            holes.append(box(mx - 9.2, mx + 9.2, my - 9.2, my + 9.2, -2, -1.6 + z))
        # Solder pads already hang .60 off the tray. No shallow closed lead wells.
        if span == 1.75:
            hs = lowseat(r, k)
            holes.append(stepcut(mx, my, hs))
            sb.append(stab(mx, my).translate((0, 0, hs - 2.20)))
        if span == 2.25:
            holes.extend(
                [
                    cut(mx, my),
                    box(mx - 9.15, mx + 9.15, my + 5.60, my + 7.28, -3.0, 1.10),
                    box(mx - 9.15, mx + 9.15, my + 3.50, my + 5.70, 0.0, 1.10),
                ]
            )
            if k == "Shift":
                # Match the 6.25 opening all the way to the battery recess.
                for u in (mx - 12, mx + 12):
                    holes.append(box(u - 3.125, u + 3.125, 22.88, 23.55, -2, 1.10))
            sb.append(stab(mx, my))
        sw.append(socket(mx, my, d, z))
        trim.append(post(mx, my))
        if k in ("Esc", "Del"):
            continue
        X, Y0 = cross(mx, my, d)
        if r and j == 0 and 1 <= i <= 5:
            X, Y0 = [21.75, 40.3625, 59.4125, 78.4625, 97.5125][i - 1], 80.325
        zz = floor(Y0) + 0.50
        rib = box(X - 2.4, X + 2.4, Y0 - 0.6, Y0 + 0.6, zz, -3.77 + z) + box(
            X - 0.6, X + 0.6, Y0 - 1.7, Y0 + 1.7, zz, -3.77 + z
        )
        ribs.append(rib)
    # Keep trunk channels only where the harness approaches the underside.
    channels = (
        [(19.05, 4.6, 103.0), (38.1, 129, W - 4.6)],
        [(19.05, 52, W - 4.6), (38.1, 4.6, 12), (38.1, 74, 113), (57.15, 108, W - 38)],
    )
    for y, start, end in [*channels[r], (76.2, 4.6, W - 4.6)]:
        q = box(start, end, y - 1.05, y + 1.05, -2, 0.0)
        if y < 70:
            # Leave room for the wires as they rise into the power wells.
            q -= box(0, W, y + 0.05, y + 2, -0.12, 1)
            if r:
                q -= box(62 if y == 19.05 else 0, W, y + 0.05, y + 2, -0.70, 1)
            elif y == 19.05:
                q -= box(33, 74.8, y + 0.05, y + 2, -0.4, 1)
        # Keep the Option pin beside the wire channel.
        if r and y == 19.05:
            q -= cyl(124.7875, 15.715, 2.73, -2, 1)
        holes.append(q)
    # Keep a continuous 1 mm seat on the low cover edges.
    for x in cells[r]:
        lo = max(3.05, x - 13.35)
        hi = min(W - 3.05, x + 13.35)
        if x == 17.61:
            hi = 31.0
            holes.append(box(6.20, 31.20, 21.90, 22.88, -4, 1.10))
        if x == 149.0775:
            lo = W - 31.0
            holes.append(box(W - 6.0, W - 2.92, 20.0, 23.6, -3.0, 0.0))
        end = 22.80 if x in (89.3, 77.80) else 22.12
        holes.extend(
            [
                box(lo, hi, 3.05, 20.38, -5, 3.0),
                box(
                    x - 5.8275 if x == 149.0775 else x - 8,
                    x + 8,
                    20.0,
                    23.95,
                    -4.0,
                    0.0,
                ),
                box(lo, hi, 19.8, end, -4, 1.185),
                box(lo, hi, 1.50, end, -3.0, 0.42),
            ]
        )
    if r:
        holes.extend(
            [
                box(43.90, 64.50, 3.05, 17.75, -4.0, 4.0),
                box(43.9, 65.0, 1.0, 19.0, -3.0, 0.42),
            ]
        )
    holes += [
        box(1.0, W - 1.0, 1.0, D - 1.0, -4.0, 0.42)
        ^ box(*([1.0, 4.7] if not r else [W - 4.7, W - 1.0]), 1.5, 22.12, -4.0, 1.0)
    ]

    # Remove isolated ends of the under-seat cut at the two rear corners.
    holes.append(box(1.0, 3.8, D - 3.8, D - 1.0, 0.0, 0.42))
    if r:
        holes.append(box(W - 3.8, W - 1.0, D - 3.8, D - 1.0, 0.0, 0.42))
        # Heat clearance at the free solder tab of 7.
        holes.append(box(13.40, 14.70, 78.90, 82.55, -2, -1.35))
    plate = (deck - union(holes)) + union(blanks)
    ring = rr(2.05, W - 2.05, 2.05, D - 2.05, 0.95)
    plate ^= loft([(ring, -2.0), (ring, 6.0)])
    # Rebate behind the lip. Flush seat under neck, clear the inner walls below.
    inner = rr(2.30, W - 2.30, 2.30, D - 2.30, 0.9)
    plate -= box(1.0, W - 1.0, 1.0, D - 1.0, -3, 0.42) - loft(
        [(inner, -4.0), (inner, 1.0)]
    )
    return plate, union(sw), union(trim), union(sb), union(ribs)


# Each half starts under a key and ends under a cover with a sliding shoe.
BOSSES = (
    [(24.95, 70.82), (128, 69.78), (131.3625, 42.50)],
    [(141.90, 69.84), (6.75, 42.50)],
)
HOOKS = ([57.15, 95.25, 114.30], [30, 65, 85.725])


def ring(W, inset, z, Z, r):
    q = rr(inset, W - inset, inset, D - inset, r)
    return loft([(q, z), (q, Z)])


def meet(r, W, P, d, bays):
    # Butt seat is .47 wide. Positive location from short lands under the seat.
    lip = ring(W, 1.41, -0.66, 0.42, 1.51) - ring(W, 2.52, -1.0, 1.0, 0.40)
    # local back of the neck relieved below the seat
    rel = ring(W, 1.1, -4, 0.42, 1.7) - ring(W, 2.92, -5.0, 0.75, 0.42)
    # Keep both sides of the nut arch tied to the front wall.
    for b in bays:
        rel -= b["post"]
    d -= rel
    # Clear the rear sockets on the left and the carrier stops on the right.
    if not r:
        lip -= box(7.8, 14.20, 92.73, 93.02, -1.0, 0.44)
    else:
        for x in REAR_STOPS:
            lip -= box(x - 0.55, x + 2.55, 92.73, 93.02, -1.0, 0.44)
    P += lip
    # Lands align with stock remaining below the seat. Opposite stops allow 0.8 float.
    for yy in (32.5, 51.25):
        for x in (1.5, W - 2.52):
            P += box(x, x + 1.02, yy - 1.8, yy + 1.8, -2.90, 0.42)
    for xx in (61.0, 98.0) if r else (52.0, 105.0):
        for a in (1.50, D - 2.52):
            P += box(xx - 2.0, xx + 2.0, a, a + 1.02, -2.9, 0.42)
    for b in bays:
        P -= b["notch"]
    bolts, nuts = [], []
    for position, turn in zip(BOSSES[r], TURNS[r], strict=True):
        x, y = position
        z = head(y)
        post, nut = saddle(x, y, turn)
        P += post
        # A guard around the head blocks oblique views through the key gaps.
        height = 2.75 if position == BOSSES[r][0] else 4.70
        guard = cyl(0, 0, 2.835, 1.50, height)
        if position == BOSSES[r][-1]:
            # Leave the quadrant swept by the cover shoe clear above the rim.
            near = box(0, 4, 0, 4, 2.90, 5)
            guard -= near.mirror((1, 0, 0)) if r else near
        d += guard.translate((x, y, 0))
        if z - 1.30 < -1.60:
            d += cyl(x, y, 2.25, z - 1.30, -1.45)
        d -= cyl(x, y, 1.815, z, 6) + cyl(x, y, 1.04, z - 1.40, z + 0.10)
        d -= cyl(x, y, 3.44, -3.80, z - 1.30)
        bolts.append(bolt(x, y))
        nuts.append(nut)
    for x in HOOKS[r]:
        toe, ledge = hook(x)
        P += ledge
        d += toe
    return P, d, union(bolts), union(nuts)


SET = 2.05
INNER = 3.05
WALL_TOP = 4.50


def wall(W):
    cut = rr(SET, W - SET, SET, D - SET, 0.95)
    return loft([(cut, 0.42), (cut, WALL_TOP)]) - box(
        INNER, W - INNER, INNER, D - INNER, 0.0, 6.0
    )


# Thin strips between a skirt groove and the opening beside it, removed together with the groove.
STRIPS = (
    [(28.5, 34.0, 56.3, 57.5), (33.3325, 33.8, 39.9, 40.3)],
    [
        (115.0, 124.0, 37.9, 38.4),
        (130.1, 136.5, 57.19, 57.4),
        (32.43125, 34.43125, 18.99, 19.3),
    ],
)


def grooves(r):
    """Room in the plate for the long skirts of the keys away from the case edge."""
    air, z = 0.35, 0.90
    q = [box(*b, z, 5) for b in STRIPS[r]]
    for k in rows(r):
        if k["key"] == "cover" or float(k["span_u"]) not in (1, 1.5):
            continue
        x, y = float(k["cap_x"]), float(k["cap_y"])
        h = float(k["span_u"]) * U / 2 - 0.525
        side = (x - h - 0.53, x + h + 0.53)
        for e in k["edge"]:
            s = 1 if e in "rb" else -1
            if e in "lr":
                a, b = sorted((x + s * (h - 1.01 - air), x + s * (h + air)))
                q.append(box(a, b, y - 9 - air, y + 9 + air, z, 5))
            else:
                out = 0.305 if k["id"] == "L34" else air  # 1 mm to the left Space
                a, b = sorted((y + s * (7.99 - air), y + s * (9 + out)))
                q.append(box(*side, a, b, z, 5))
        if k["edge"] == "f":
            # A press at the back edge swings the skirt inwards.
            q.append(box(*side, y - 8.5, y - 7.35, z if y < 30 else 1.5, 5))
    return union(q)


def with_hooks(r, bare, lift, beam=covers.BEAMS["deck"]):
    return bare + union([covers.hook(rec, lift, beam) for rec in covers.blanks(r)])


def assemble(r, seated=True):
    """True for latched covers. Print the deck with unloaded spring catches."""
    W = (8.75 if r else 7.25) * U
    deck0, sk, pt, stabs, ribs = deck(r, W)
    a = pan(W, r)
    p = power(r)
    bays = [bay(x, W) for x in cells[r]]
    for ba in bays:
        a = (a - ba["opening"]) + ba["stand"]
        deck0 = (deck0 - ba["socketcut"] + ba["post"] + ba["clip"]) - ba["nut_pocket"]
    base, plate, modules = rear(r, W, a + ribs, deck0)
    base, plate, bolts, nuts = meet(r, W, base, plate, bays)
    if r:
        base, plate = supports(base, plate + tray())
    bare = plate - grooves(r) + wall(W)
    for k in rows(r):
        if k["key"] == "Option":
            # The battery clips would reach into this switch.
            x, y = float(k["stem_x"]), float(k["stem_y"])
            bare -= box(x - 7.125, x + 7.125, y - 7.125, y + 7.125, 0, 5)
    return dict(
        base=base,
        deck=with_hooks(r, bare, 0.2 if seated else 0.0),
        bare=bare,
        screw=bolts,
        nut=nuts,
        socket=sk,
        peg=pt,
        stab=stabs,
        power=p,
        **modules,
    ), bays


def printed(r, assembly, bays):
    """Separate printable pieces in their assembled positions, including both knobs."""
    side = "right" if r else "left"
    out = {
        side + "-base": assembly["base"],
        side + "-knob": assembly["button"],
    }
    for name, beam in covers.BEAMS.items():
        out[f"{side}-{name}"] = with_hooks(r, assembly["bare"], 0.0, beam)
    # The outer doors are handed. Both inner doors use the same print.
    out[f"{side}-door-{1 + r}"] = bays[int(r)]["door"]
    if not r:
        out["left-door-2-x2"] = bays[1]["door"]
    for rec in covers.blanks(r):
        out["cover-" + rec["id"]] = covers.lid(rec)
    return out


def parts():
    return {
        name: world(q)
        for r in (False, True)
        for name, q in printed(r, *assemble(r, False)).items()
    }


if __name__ == "__main__":
    directory = HERE / "stl"
    directory.mkdir(exist_ok=True)
    for name, q in parts().items():
        assert q.status().name == "NoError" and len(q.decompose()) == 1, name
        write(directory / (name + ".stl"), q)
        print(f"{name:18} {q.volume() / 1000:8.4f} cm3")
