"""USB-C outlet and level right-port assembly in desk mm. Run via check.py or web_model.py."""

import math

import manifold3d as m
from geometry import HERE, F, box, union

# isort: split
# geometry places the shared hardware directory on the search path.
from common.cad import find, numbers, tree

BOTTOM, TOP = 1.60, 2.40
X = 10.85


def carrier():
    """KiCad footprint heights bound the bodies. Reserve the full solder diameter below."""
    board = tree((HERE.parent / "pcb/right-port/right-port.kicad_pcb").read_text())
    assert (
        abs(numbers(find(board, "general")[0], "thickness")[0] - (TOP - BOTTOM)) < 1e-6
    )
    edge = [g for g in find(board, "gr_line") if find(g, "layer")[0][1] == "Edge.Cuts"]
    corners = {tuple(numbers(g, "start")) for g in edge}
    assert len(edge) == 4 and corners == {
        (60, 80),
        (155, 80),
        (155, 89.9),
        (60, 89.9),
    }, "Port board outline moved"
    bodies = {}
    tails = []
    holes = []
    legs = []
    for f in find(board, "footprint"):
        props = {p[1]: p[2] for p in find(f, "property")}
        ref = props["Reference"]
        fx, fy, *angle = numbers(f, "at")
        assert not any(angle) and find(f, "layer")[0][1] == "F.Cu", ref

        def point(x, y, fx=fx, fy=fy):
            return fx + x - 39, 172.9 - fy - y

        pads = []
        for pad in find(f, "pad"):
            x, y = point(*numbers(pad, "at")[:2])
            pads.append((x, y))
            holes.append(
                m.Manifold.cylinder(1, numbers(pad, "drill")[0] / 2, quality=12)
            )
            holes[-1] = holes[-1].translate((x, y, BOTTOM - 0.1))
            tails.append(
                m.Manifold.cylinder(
                    0.26, numbers(pad, "size")[0] / 2, quality=12
                ).translate((x, y, BOTTOM - 0.26))
            )
        if ref[0] == "J":
            continue
        (fab,) = [g for g in find(f, "fp_rect") if find(g, "layer")[0][1] == "F.Fab"]
        x, Y = point(*numbers(fab, "start"))
        X, y = point(*numbers(fab, "end"))
        bodies[ref] = box(x, X, y, Y, TOP, TOP + float(props["Height"]))
        if ref[0] == "F":
            # Leads bend down from the middle of the lying fuse.
            a, b = pads[0]
            legs.append(box(a - 0.4, x, b - 0.4, b + 5.4, TOP, TOP + 2.30))
    assert len(bodies) == 6 and len(holes) == 23
    return (
        box(21, 116, 83, 92.9, BOTTOM, TOP)
        - m.Manifold.batch_boolean(holes, m.OpType.Add),
        bodies,
        union(legs + tails),
    )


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
