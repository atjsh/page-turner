from scene import M, C, md, socket, box, cyl, shift, drop, np, math

P = 9.95
Z = 8.53
DZ = 10.65 - Z
SKIRT_DROP = -0.96


def repeat(o):
    return shift(o, -P) + shift(o, P)


frame = box(36.10, 23.6, 1, 2.2, r=4) - repeat(box(14.1, 14.1, 0.5, 2.8))


def prof(z, d, r):
    rr = 7.8 - d
    pts = []
    for cx, cy, rad, start in [
        (-0.6 - d - r, 18.25 - d - r, r, 0),
        (-14.2, 10.45, rr, 90),
        (-14.2, -10.45, rr, 180),
        (-0.6 - d - r, -18.25 + d + r, r, 270),
    ]:
        for t in np.linspace(start, start + 90, 24):
            pts.append(
                [
                    cx + rad * math.cos(math.radians(t)),
                    cy + rad * math.sin(math.radians(t)),
                    z,
                ]
            )
    return pts


def shape(levels):
    return M.hull_points(np.array([p for l in levels for p in prof(*l)]))


lift = 0.525
shoulder = drop(
    shape(
        [
            (4.45 - SKIRT_DROP, 0.14, 0.65),
            (4.49 - SKIRT_DROP, 0.04, 0.68),
            (4.59 - SKIRT_DROP, 0, 0.72),
            (10.40 + lift, 0, 0.72),
            (10.525 + lift, 0.034, 0.70),
            (10.618 + lift, 0.125, 0.64),
            (10.65 + lift, 0.25, 0.52),
        ]
    ),
    DZ,
)


def raised(z):
    pts = []
    faces = []
    layers = [
        (-0.06, 0),
        (0.10, 0.12),
        (0.28, 0.18),
        (3.03, 0.32),
        (3.175, 0.35),
        (3.298, 0.43),
        (3.375, 0.55),
        (3.40, 0.69),
    ]
    for row, (h, d) in enumerate(layers):
        r = 2.48 - d
        off = 1.90 + d
        arcA = [
            (-2.18 - d - r + r * math.cos(t), 18.25 - off - r + r * math.sin(t))
            for t in np.linspace(0, math.pi / 2, 16)
        ]
        edge = [(x, 18.25 - off) for x in np.linspace(-2.18 - d - r, -14.2, 21)[1:-1]]
        arcB = [
            (-14.2 + (7.8 - off) * math.cos(t), 10.45 + (7.8 - off) * math.sin(t))
            for t in np.linspace(math.pi / 2, math.pi, 16)
        ]
        half = arcA + edge + arcB
        ring = half + [(x, -y) for x, y in reversed(half)]
        m = len(ring)
        for x, y in ring:
            dh = (x + 11.14) ** 2 / (2 * 116) - 0.275
            pts.append(
                [
                    x,
                    y,
                    z
                    + h
                    + lift * max(0, min(1, (2.89 - h) / 2.56))
                    + dh * max(0, min(1, (h - 0.33) / 2.56)),
                ]
            )
        if row:
            for i in range(m):
                l = (row - 1) * m + i
                j = (row - 1) * m + (i + 1) % m
                faces.extend([[l, j, j + m], [l, j + m, l + m]])
    for off, rev in [(0, -1), ((len(layers) - 1) * m, 1)]:
        for i in range(m // 2 - 1):
            a = off + i
            b = off + m - 1 - i
            faces.extend([[a, a + 1, b][::rev], [a + 1, b - 1, b][::rev]])
    return M(md.Mesh64(np.array(pts, dtype=float), np.array(faces, dtype=np.uint64)))


padtop = raised(Z)


def cap_pocket(radius=0.20):
    w, h, z = 15.66, 21.0, 9.60

    def layer(d, a, b):
        return box(w - 2 * d, h - 2 * d, a, b, -10.33, r=3.15 - d)

    cut = layer(0, 6.8, z - radius)
    prev = layer(0, z - radius - 0.01, z - radius)
    for angle in np.linspace(0, math.pi / 2, 11)[1:]:
        d = radius * (1 - math.cos(angle))
        top = z - radius + radius * math.sin(angle)
        level = layer(d, top - 0.005, top)
        cut += M.batch_hull([prev, level])
        prev = level
    lip = C(
        [
            np.array(
                [
                    [-2.80, 6.4],
                    [-2.80, 9.08],
                    [-3.48, 9.32],
                    [-3.48, 10.5],
                    [0, 10.5],
                    [0, 6.4],
                ][::-1]
            )
        ]
    )
    return cut - lip.extrude(30).rotate([90, 0, 0]).translate([0, 15, 0])


pocket = cap_pocket()
void = box(41.84, 34.34, 1, Z + lift - 1.04, r=6.72) + pocket
padC = (shoulder + padtop) - void
padC += shift(socket + cyl(6.8, 9.6, 10.4), -P)
for y in [-10.75, 10.75]:
    frame += box(10, 1.75, 2.2, 2.68, 0, y, r=0.48)
opp = padC.mirror([1, 0, 0])
