"""USB-C outlet and level right-port assembly in desk mm. Run via check.py or web_model.py."""

import math

import manifold3d as m
from geometry import HERE, F, box, union

# isort: split
# geometry places the shared hardware directory on the search path.
from common.cad import Board

PCB = Board(HERE, "right-port", (39, 172.9))
FRONT, REAR = min(y for x, y in PCB.edge), max(y for x, y in PCB.edge)
BOTTOM = 1.60
TOP = BOTTOM + PCB.thickness
X = 10.85


def wire_joint(p):
    # The stripped 1.5 mm end stays inside the plated hole. Solder goes on the front.
    return m.Manifold.cylinder(0.30, p.w / 2 - 0.08, 0.45, 32).translate((p.x, p.y, TOP))


def carrier():
    """KiCad footprint heights bound the bodies. Allow full pad width under the cut leads."""
    bodies, tails = {}, []
    for ref, f in PCB.parts.items():
        assert f.side == "F.Cu", ref
        for p in f.pads:
            assert len(p.drill) == 1 and p.w == p.d, ref
            if ref.startswith("J"):
                tails.append(wire_joint(p))
            else:
                tail = m.Manifold.cylinder(0.30, p.w / 2, quality=12)
                tails.append(tail.translate((p.x, p.y, BOTTOM - 0.30)))
        if ref.startswith("J"):
            continue
        (bounds,) = f.fab
        bodies[ref] = f.place(box(*bounds, TOP, TOP + float(f.props["Height"])))
        if ref == "F1":
            # Leads bend towards the fuse from its two through holes.
            a, b = f.pads
            tails.append(f.place(box(a.u - 0.4, bounds[0], a.v - 0.4, b.v + 0.4, TOP, TOP + 2.30)))
    assert len(bodies) == 6 and sum(len(f.pads) for f in PCB.parts.values()) == 23
    return PCB.solid(BOTTOM, 12), bodies, union(tails)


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
