"""USB-C outlet and level right-port assembly in desk mm. Run via check.py or web_model.py."""

import math

import manifold3d as m
import numpy as np
from geometry import HERE, F, box, union

# isort: split
# geometry places the shared hardware directory on the search path.
from common.cad import find, numbers, prism, rect, tree

BOTTOM, TOP = 1.60, 2.40
X = 10.85


def outline(board):
    """Trace the outside (including the open notch) and the four closed slots."""
    segments = []
    for kind in ("gr_line", "gr_arc"):
        for edge in find(board, kind):
            if find(edge, "layer")[0][1] != "Edge.Cuts":
                continue
            start, end = (np.array(numbers(edge, key)) for key in ("start", "end"))
            if kind == "gr_arc":
                # All rounded slot ends are quarter circles. Use the given arc midpoint.
                mid = np.array(numbers(edge, "mid"))
                centre = np.linalg.solve(
                    2 * np.array([start - mid, end - mid]),
                    [p @ p - mid @ mid for p in (start, end)],
                )
                a, b = start - centre, end - centre
                theta = math.atan2(a[0] * b[1] - a[1] * b[0], a @ b)
                assert abs(abs(theta) - math.pi / 2) < 0.001
                t = np.linspace(0, theta, 11)[1:-1, None]
                curve = centre + np.cos(t) * a + np.sin(t) * np.array([-a[1], a[0]])
                segments.append([start, *curve, end])
            else:
                segments.append([start, end])
    loops = []
    while segments:
        loop = segments.pop()
        while math.dist(loop[0], loop[-1]) > 0.0001:
            for i, s in enumerate(segments):
                if math.dist(loop[-1], s[-1]) < 0.0001:
                    s = s[::-1]
                if math.dist(loop[-1], s[0]) < 0.0001:
                    loop.extend(s[1:])
                    segments.pop(i)
                    break
            else:
                raise ValueError("Open Edge.Cuts")
        loops.append([(x - 39, 172.9 - y) for x, y in loop[:-1]])
    assert len(loops) == 5
    return m.CrossSection.even_odd(loops)


def carrier():
    """KiCad footprint heights bound the bodies. Reserve the full solder diameter below."""
    board = tree((HERE.parent / "pcb/right-port/right-port.kicad_pcb").read_text())
    assert (
        abs(numbers(find(board, "general")[0], "thickness")[0] - (TOP - BOTTOM)) < 1e-6
    )
    plan = outline(board)
    expected = rect(91, 19.4, 66.5, 83.2)
    for x in (21.75, 40.3625, 59.4125, 78.4625, 97.5125):
        expected -= rect(6.2, 4.8, x, 80.5755, 0.5)
    assert (expected - plan).area() + (plan - expected).area() < 0.05, (
        "Carrier slots moved"
    )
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
                m.CrossSection.circle(numbers(pad, "drill")[0] / 2, 12).translate(
                    (x, y)
                )
            )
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
        if ref[0] in "QF":
            a, b = pads[0]
            if ref[0] == "Q":
                legs.append(box(x, X, b - 0.4, y, TOP, TOP + 2.85))
            else:
                legs.append(box(a - 0.4, a + 5.5, b - 0.4, y, TOP, TOP + 2.30))
    assert len(bodies) == 21 and len(holes) == 64
    return (
        prism(plan - m.CrossSection.batch_boolean(holes, m.OpType.Add), BOTTOM, TOP),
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
    # Leads tack to inner ends of lands. Stay inside x16.62 at G to leave the stop clear.
    wirepads = union(
        [
            bx(a, b, 15.12, 17.0, h, j)
            for a, b, h, j in [
                (0.22, 1.0, 2.83, 3.525),
                (1.4, 3.0, 2.83, 3.525),
                (0.38, 1.28, 5.125, 5.55),
                (4.77, 5.77, 5.125, 5.55),
            ]
        ]
    )
    return {"shell": can1, "wings": wings - metal, "anchors": metal, "lands": wirepads}
