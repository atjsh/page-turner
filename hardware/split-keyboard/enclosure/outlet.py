"""USB-C outlet and level shared board in the floor frame, mm. Run via check.py or web_model.py."""

import math

import manifold3d as m
from geometry import HERE, F, box, union

# isort: split
# geometry places the shared hardware directory on the search path.
from common.cad import Board
from common import components

PCB = Board(HERE.parents[1] / "keyboard", "board", (39, 172.9))
REAR = max(y for x, y in PCB.edge)
FRONT = min(y for x, y in PCB.edge if x == max(PCB.edge)[0])
SWITCH = PCB.parts["SW1"]
# The arm with the power switch: left and right edge, and its rear edge behind the lever.
ARM = min(x for x, y in PCB.edge)
ARM_REAR = max(y for x, y in PCB.edge if x == ARM)
ARM = ARM, max(x for x, y in PCB.edge if y == ARM_REAR)
LEFT = 5.8
BOTTOM = 1.60
TOP = BOTTOM + PCB.thickness
X = 10.85


def wire_joint(p):
    # The stripped 1.5 mm end stays inside the plated hole. Solder goes on the front.
    return m.Manifold.cylinder(0.30, p.w / 2 - 0.08, 0.45, 32).translate((p.x, p.y, TOP))


def power_switch():
    """Alps SSSS811101 on its lands, lever at ON, with the solder. Its pegs stand in the holes of the board."""
    body = box(-3.35, 3.35, -1.63, 0.97, TOP, TOP + 1.40) + box(-3.85, 3.85, -1.63, 0.97, TOP, TOP + 0.20)
    body += union([m.Manifold.cylinder(0.50, 0.40).translate((x, -0.33, TOP - 0.50)) for x in (-1.5, 1.5)])
    body += union([box(p.u - p.w / 2, p.u + p.w / 2, p.v - p.d / 2, p.v + p.d / 2, TOP, TOP + 0.40)
                   for p in SWITCH.pads if not p.drill])
    lever = box(0.10, 1.40, -3.13, -1.63, TOP + 0.10, TOP + 1.20)
    return SWITCH.place(body), SWITCH.place(lever)


def power_part(ref, deep):
    """Bent leads and horizontal bodies. Q1 flat down, C1 over the edge."""
    f = PCB.parts[ref]
    (bounds,) = f.fab
    x, X, y, Y = bounds
    middle = (y + Y) / 2
    if ref == "Q1":
        z = TOP + 1.30
        body = components.to92().transform(((0, 0, -1, X), (-1, 0, 0, middle), (0, 1, 0, z)))
        targets = [(X - 0.1, middle + 1.27 * i, z) for i in (1, 0, -1)]
    elif ref == "C2":
        z = TOP + 1.60
        body = components.pillow().translate(((x + X) / 2, middle, z))
        targets = [(x + 0.85, p.v, z) for p in f.pads]
    else:
        assert ref == "C1"
        z = 4.08
        body = components.can((x, middle, z - (Y - y) / 2), (1, 0, 0), Y - y, X - x)
        targets = [(x + 0.1, p.v, z) for p in f.pads]
    leads = union([
        components.wire([(p.u, p.v, TOP - deep), (p.u, p.v, z), end], 0.5)
        for p, end in zip(f.pads, targets, strict=True)
    ])
    return f.place(body), f.place(leads)


def used(ref, p, right):
    if ref == "J4":
        return not right or p.number in ("3", "4")
    return ref == "J3" or right or PCB.parts[ref].props["Fit"] == "Both"


def carrier(right):
    """Return the fitted board, part envelopes and solder in the floor frame."""
    bodies, tails = {}, []
    for ref, f in PCB.parts.items():
        assert f.side == "F.Cu", ref
        if ref == "SW1":
            continue
        if not any(used(ref, p, right) for p in f.pads):
            continue
        for p in f.pads:
            assert len(p.drill) == 1 and p.w == p.d, ref
            if ref.startswith("J"):
                if used(ref, p, right):
                    tails.append(wire_joint(p))
            else:
                tail = m.Manifold.cylinder(0.30, p.w / 2, quality=12)
                tails.append(tail.translate((p.x, p.y, BOTTOM - 0.30)))
        if ref.startswith("J"):
            continue
        if ref in ("Q1", "C1", "C2"):
            bodies[ref], legs = power_part(ref, PCB.thickness)
            tails.append(legs)
            continue
        (bounds,) = f.fab
        bodies[ref] = f.place(box(*bounds, TOP, TOP + float(f.props["Height"])))
        if ref == "F1":
            a, b = f.pads
            tails.append(f.place(box(a.u - 0.4, bounds[0], a.v - 0.4, b.v + 0.4, TOP, TOP + 2.30)))
        elif ref.startswith(("D", "R")):
            for p in f.pads:
                edge = min(bounds[:2], key=lambda x: abs(x - p.u))
                z = TOP + float(f.props["Height"]) / 2
                tails.append(f.place(components.wire([(p.u, p.v, TOP), (p.u, p.v, z), (edge, p.v, z)], 0.55)))
    assert len(bodies) == (12 if right else 6)
    offset = (0 if right else LEFT, 0, 0)
    return (PCB.solid(BOTTOM, 12).translate(offset),
            {n: q.translate(offset) for n, q in bodies.items()}, union(tails).translate(offset))


def can(width, ht, r, d0, d1, x=X):
    return m.Manifold.hull_points(
        [
            (
                x + sx * (width / 2 - r + r * math.cos(j * math.pi / 48)),
                F - d,
                4.325 + sz * (ht / 2 - r + r * math.sin(j * math.pi / 48)),
            )
            for sx in (-1, 1)
            for sz in (-1, 1)
            for j in range(25)
            for d in (d0, d1)
        ]
    )


def breakout():
    def bx(a, b, c, d, h, z):
        return box(X + a, X + b, F - d, F - c, h, z)

    # B face up. Full-height shoulder to 10.25, shaped rear tails and anchors beyond.
    can1 = can(9.0, 3.20, 1.35, 0, 10.25)
    wings = bx(-7.8, 7.8, 2.0, 17.0, 3.525, 5.125) - bx(-5.1, 5.1, 1.9, 11.5, 3.0, 5.6)
    metal = (
        bx(-3.50, 3.50, 10.25, 12.40, 2.95, 5.70)
        + bx(-5.26, -3.50, 8.50, 12.85, 2.95, 5.70)
        + bx(3.50, 5.26, 8.50, 12.85, 2.95, 5.70)
    ) - can1
    # Leads tack to inner ends of lands: A5 and V below, B5 and G above.
    # Stay inside x16.62 at G to leave the stop clear.
    wirepads = union(
        [
            bx(a, b, 15.12, 17.0, h, j)
            for a, b, h, j in [
                (-1.0, -0.22, 2.83, 3.525),
                (-3.0, -1.4, 2.83, 3.525),
                (0.38, 1.28, 5.125, 5.55),
                (4.77, 5.77, 5.125, 5.55),
            ]
        ]
    )
    return {"shell": can1, "wings": wings - metal, "anchors": metal, "lands": wirepads}
