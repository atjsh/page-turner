"""Slide-on covers and integral spring catches. Run via case.py or check.py."""

import manifold3d as m
from geometry import U, box, loft, rows, rr


def shell(span, edge):
    """Match the skirt and ledge of the surrounding keys at the pitch boundaries."""
    W = span * U
    x0, x1 = 0.525, W - 0.525
    y0, y1 = 0.525, U - 0.525

    def ring(u, r, R, z):
        radii = tuple(
            R if all(j in edge for j in corner) else r
            for corner in ("rb", "lb", "lf", "rf")
        )
        return rr(x0 + u, x1 - u, y0 + u, y1 - u, radii), z

    E = loft(
        [
            ring(0.10, 0.5, 2.2, 4.30),
            ring(0, 0.6, 2.3, 4.42),
            ring(0, 0.6, 2.3, 8.90),
            ring(0.09, 0.6, 2.2, 9.11),
            ring(0.30, 0.6, 2.0, 9.20),
        ]
    )
    # Along the exposed edges the lower skirt starts at 4.30. Inner edges at 5.80.
    under = rr(
        1.635 if "l" in edge else 0,
        W - 1.635 if "r" in edge else W,
        1.635 if "f" in edge else 0,
        U - 1.635 if "b" in edge else U,
        tuple(
            1.19 if all(j in edge for j in corner) else 0.05
            for corner in ("rb", "lb", "lf", "rf")
        ),
    )
    E -= loft([(under, 2.0), (under, 5.80)])
    inner = tuple(
        1.19 if all(j in edge for j in corner) else 0.25
        for corner in ("rb", "lb", "lf", "rf")
    )
    hole = rr(x0 + 1.11, x1 - 1.11, y0 + 1.11, y1 - 1.11, inner)
    return E - loft([(hole, 1.95), (hole, 8.0)])


SLIDE = 3.10
# Beam thickness in mm. The thinner spring offsets the stiffness of PETG, MJF and SLA.
BEAMS = {"deck": 1.15, "deck-flex": 1.03}


def blanks(right):
    return (r for r in rows(right) if r["key"] == "cover")


def axes(r):
    """Local u follows insertion, v points in from edge. O, unit U, unit V, span."""
    e = r["edge"]
    a = float(r["x_start"])
    b = float(r["cap_y"]) - 0.5 * U
    w = U * float(r["span_u"])
    if e == "fr":
        return (a + w, b), (-1, 0), (0, 1), w
    if "f" in e:
        return (a, b), (1, 0), (0, 1), w
    s = -1 if e in ("br", "bl") or r["row"] == "1" else 1
    v = -1 if "r" in e else 1
    return (a + (w if v < 0 else 0), b + (U if s < 0 else 0)), (0, s), (v, 0), U


def tr(r, q):
    (x, y), (a, b), (c, d), _ = axes(r)
    return q.transform(((a, c, 0, x), (b, d, 0, y), (0, 0, 1, 0)))


def prism(poly, v, V):
    return m.CrossSection([poly]).extrude(V - v).rotate((90, 0, 0)).translate((0, V, 0))


def offsets(r):
    length = axes(r)[3]
    # Nose, separate rigid toe, optional anti-roll guide. All along the same edge.
    if length < 20:
        return 3.50, None, None
    if length > 30:
        return 32.0, 22.85, 44.0
    return 13.0, 3.90, 26.2


def hook(r, preload=0.0, beam=BEAMS["deck"]):
    # Positive lift of the tip in the assembled view. Piecewise cantilever outline.
    x, j, _ = offsets(r)
    L = 8.9

    def dz(u):
        t = min(1, max(0, 1 - u / L))
        return preload * t * t * (3 - t) / 2

    def p(u, z):
        return (x + u, z + dz(u))

    # Taper the relief to zero at the nose. Both beams bear on the same shoe.
    relief = BEAMS["deck"] - beam
    top = [
        p(u, 6.80 - relief * min(1, max(0, u / 2)))
        for u in (L, 8, 7, 6, 5, 4, 3, 2, 1, 0, -0.85)
    ]
    underside = [p(-0.85, 5.71), p(0, 5.20), p(0.85, 5.71)]
    underside.extend(p(u, 5.65) for u in (1.2, 2, 3, 4, 5, 6, 7, 8, 8.45))
    underside.extend([p(L, 5.20), p(L, 4.10), p(10.20, 4.10), p(10.20, 6.80 - relief)])
    q = prism(top + underside, 2.25, 3.35)
    if j:
        q += box(j - 0.85, j + 3.90, 2.25, 3.35, 6.05, 7.25) + box(
            j + 2.50, j + 3.90, 2.25, 3.35, 4.10, 7.25
        )
    return tr(r, q.translate((0, 0, 0.25)))


def dots(r):
    """Raised marks on the inside ceiling at z8.00, in the key frame."""
    centre = {"R20": (5.62, 52.30), "R44": (152.40, 9.525)}.get(r["id"])
    if centre is None:
        return m.Manifold()
    # 1.10 exposed, 0.15 embedded in the roof.
    return m.Manifold.cylinder(1.25, 1.10, quality=64).translate((*centre, 6.90))


def lid(r):
    e = r["edge"]
    w = float(r["span_u"])
    x, j, g = offsets(r)
    q = shell(w, e).translate((float(r["x_start"]), float(r["cap_y"]) - U / 2, 0))
    # Keep the visible profile. The .25u slot is open on the hidden, key-facing side.
    if w == 0.25:
        # Follow the rounded outside corner so the slot does not thin the skirt.
        radius = 1.19 if e == "br" else 0.05
        slot = rr(1.635, 17.415, 1.635, 4.5, (0.05, 0.05, radius, 0.05))
        q -= tr(r, loft([(slot, 4.20), (slot, 8.0)]))
    # Foot sits directly on the neck. V centres and preloads the spring.
    shoe = prism(
        [
            (x - 1.45, 4.30),
            (x + 1.45, 4.30),
            (x + 1.45, 5.32),
            (x + 0.94, 5.65),
            (x, 5.40),
            (x - 0.94, 5.65),
            (x - 1.45, 5.32),
        ],
        1.25,
        3.33,
    )
    # Run the heel and bearing into the skirt to avoid blind powder slots.
    shoe += box(x - 1.45, x + 1.45, 1.58, 3.33, 4.25, 4.50)
    if j:
        shoe += box(j - 1.45, j + 1.45, 1.25, 3.33, 4.30, 5.40) + box(
            j - 1.45, j + 1.45, 1.58, 3.33, 4.25, 4.50
        )
    if g and r["side"] == "L" and e == "f":
        # Inside edge facing the left Space. Clear the full run across the resistor pack.
        q -= tr(r, box(25.0, 29.0, 3.35, 12.25, 5.20, 8.0))
        # Offset keeper below the raised resistor pack, carried by the rigid toe.
        shoe += box(j - 0.8, j + 0.8, 3.20, 3.96, 4.25, 5.30) + box(
            j - 0.8, j + 0.8, 3.45, 4.50, 3.0, 4.70
        )
    elif g:
        # Finger inside the neck, spaced from the spring root in the closed position.
        shoe += box(g - 0.8, g + 0.8, 4.00, 5.15, 3.0, 8.15) + box(
            g - 0.8, g + 0.8, 3.68, 5.15, 3.0, 4.30
        )
    if not g:
        # Hidden bearing beyond the spring and along its far side.
        shoe += box(17.49, 18.50, 1.58, 3.33, 4.25, 6.10)
        if w > 0.25:
            shoe += box(7.95, 11.0, 3.99, 5.10, 3.00, 8.15) + box(
                7.95, 11.0, 3.68, 5.10, 3.0, 4.30
            )
        else:
            shoe += box(17.49, 18.50, 3.20, 4.22, 3.0, 5.65)
    # Rear of the left corner accommodates the ceramic. Top of C1 bears on z8.20.
    if e == "fl":
        q -= tr(r, box(13.85, 26.92, 16.75, 19.0, 5.55, 8.0))
        q -= tr(r, box(3.35, 23.75, 3.35, 10.65, 7.8, 8.20))
    q += tr(r, shoe.translate((0, 0, 0.25)))
    mark = dots(r)
    return q if mark.is_empty() else q + mark
