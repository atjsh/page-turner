from scene import M, C, box, cyl, shift, drop, np, math, board
from widecap import padC, opp, frame, P


def sidehole(w, h, depth, x, y, z, axis):
    u = box(
        w, h, -depth / 2, depth / 2, r=min(w / 2 - 0.01, h / 2 - 0.01, 1.46)
    ).rotate([90, 0, 0])
    if axis == "X":
        u = u.rotate([0, 0, 90])
    return shift(u, x, y, z)


def sector(r1, r2, a, b, z, h, x=0, y=0):
    A = np.linspace(a, b, 24) * math.pi / 180
    p = np.array(
        [
            [x + r * math.cos(t), y + r * math.sin(t)]
            for r, ar in [(r2, A), (r1, A[::-1])]
            for t in ar
        ]
    )
    return shift(C([p]).extrude(h), z=z)


data = {}
objs = {}


def add(name, solid, material, *_):
    objs[name] = solid
    data[name] = {"material": material}


D = 1.2
padC = drop(padC, D)
opp = drop(opp, D)
frame = drop(frame, D)
screws = [(-13.30, 10.85), (13.30, -10.85)]


def hexagon(af, z0, z1, x, y):
    return M.cylinder(z1 - z0, af / 3**0.5, quality=6).translate([x, y, z0])


def screw(x, y):
    head = cyl(3.8, -9.56, -9.26, x, y) + M.cylinder(
        0.90, 1.9, 1.0, quality=48
    ).translate([x, y, -9.26])
    q = [
        (1.285, 0.21),
        (1.24, 0.255),
        (0.39, 0.255),
        (0.255, 0.39),
        (0.255, 1.24),
        (0.21, 1.285),
    ]
    pts = []
    for i in range(4):
        for a, b in q:
            for k in range(i):
                a, b = -b, a
            pts.append((a, b))
    cut = (
        C([np.array(pts)])
        .extrude(0.89, scale_top=[0.51, 0.51])
        .translate([0, 0, -9.62])
    )
    cut += M.cylinder(0.99, 0.45, 0.17, quality=36).translate([0, 0, -9.64])
    return (head - shift(cut, x, y)) + cyl(2, -8.36, -3.56, x, y)


def seat_cut(x, y):
    return (
        cyl(4.36, -11, -9.54, x, y)
        + M.cylinder(0.93, 2.18, 1.25, quality=48).translate([x, y, -9.54])
        + cyl(2.5, -8.61, -6, x, y)
    )


def nut(x, y):
    return hexagon(4, -6.08, -4.48, x, y) - cyl(2.04, -7, -4, x, y)


add("Left plateau", padC, "ivory", "caps", 0.04)
add("Right plateau", opp, "ivory", "caps", 0.04)
for x, y in [(-14.1, -9.5), (14.1, 9.5), (-9, 9.5), (9, -9.5)]:
    frame += box(2.4, 1.7, -D, 1.05 - D, x, y, r=0.32)
add("Switch plate", frame, "ivory", "keys", 0.045)


def grip_levels(levels, n=3.65):
    points = []
    for z, d in levels:
        for cx, cy, a in [
            (14.2, 10.45, 0),
            (-14.2, 10.45, 90),
            (-14.2, -10.45, 180),
            (14.2, -10.45, 270),
        ]:
            for t in np.linspace(a, a + 90, 46):
                v = np.array([math.cos(math.radians(t)), math.sin(math.radians(t))])
                x, y = v / (sum(abs(v) ** n) ** (1 / n))
                points.append([cx + (7.8 - d) * x, cy + (7.8 - d) * y, z])
    return M.hull_points(np.array(points))


mouth = 17.20
origin = 12.95
sx0 = 11.65
portsX = [sx0]


def capsule(w, h, depth, x, y, z):
    assert w >= h > 0
    return M.batch_hull(
        [
            M.cylinder(depth, h / 2, quality=96)
            .rotate([90, 0, 0])
            .translate([x + sign * (w - h) / 2, y + depth / 2, z])
            for sign in [-1, 1]
        ]
    )


W, H, ZC = 8.71, 2.94, -6.125
offset = 0.35
axis = sx0 + offset
trackW, trackH = 8.71, 2.94
rim = 0.26
padW, padH = trackW - 1.50 - 2 * rim, trackH - 2 * rim
neckH, neckW = 1.02, 1.50
guideH, guideW = 1.73, 4.90
# The thumb pad stays centred in the opening. The deeper fork accommodates
# variation in switch height without moving the neck or the outside surface.
fork_floor, fork_width = -6.20, 1.76
guideZ = -5.95 - neckH / 2
slider_travel = 1.35  # each way, including 0.10 mm beyond the largest modelled stop
fork_front, fork_depth = 16.29, 1.04


def backing(x):
    bar = box(9.40, fork_depth, -7.87, -4.56, x, fork_front - fork_depth / 2, r=0.12)
    slot = box(fork_width, 2.7, 14.8, 16.9, x, -fork_floor - 1.35, r=0.12)
    return bar - slot.rotate([-90, 0, 0])


def face(x):
    levels = []
    for t in np.linspace(0, math.pi / 2, 16):
        levels.extend(
            [
                (19.58 + 0.30 * math.sin(t), 0.30 * (1 - math.cos(t))),
                (18.74 - 0.17 * math.sin(t), 0.17 * (1 - math.cos(t))),
            ]
        )
    return M.batch_hull(
        [
            capsule(padW - 2 * d, padH - 2 * d, 0.04, x + offset, y, ZC)
            for y, d in levels
        ]
    )


def neck(x):
    return capsule(
        neckW, neckH, 18.83 - fork_front, x + offset, (18.83 + fork_front) / 2, guideZ
    )


def shoe(x):
    return capsule(5.70, 2.12, 1.04, x + offset, 18.51, ZC)


def button(x):
    return neck(x) + shoe(x) + face(x)


def paddle(x):
    return backing(x) + button(x)


home = sx0 - 0.75

for i, (x, y) in enumerate(screws):
    add("M2 screw " + str(i), screw(x, y), "steel", "fasteners", 0)
    add("M2 nut " + str(i), nut(x, y), "nickel", "upper", 0.045)
cell = cyl(20, -8.225, -5.025)
film = cyl(20.65, -5.025, -4.925) - cyl(6.9, -6, -4) - box(4.1, 4, -6, -4, 0, -10)
add("Cell insulation", film, "ivory", "carrier", 0.005)
pad_seat = -8.95
add("Pressure pad", cyl(15, pad_seat, -8.225), "rubber", "door", 0.02)
add("CR2032", cell, "nickel", "coin", 0.24)
zc = -4.445 - 1.68
shield = sidehole(8.94, 3.16, 6.50, 0, mouth - 3.25, zc, "Y") - sidehole(
    8.34, 2.56, 5.3, 0, mouth - 2.00, zc, "Y"
)
for dx in [-4.32, 4.32]:
    for setback, ln in [(6.10, 0.80), (2.10, 1.2)]:
        shield += box(0.30, ln, zc, -3.645, dx, mouth - setback, r=0.14)
add("USB", shield, "metal", "carrier", 0.016)
tongue = sidehole(6.69, 0.70, 3.45, 0, mouth - 2.925, zc, "Y")
add("USB tongue", tongue, "ic", "carrier", 0.05)
lands = M()
for i in range(8):
    for side in [-1, 1]:
        lands += box(
            0.21,
            2.70,
            zc + side * 0.37 - 0.02,
            zc + side * 0.37 + 0.02,
            (i - 3.5) * 0.79,
            mouth - 2.95,
            r=0.07,
        )
for sign in [-1, 1]:
    for u in [0.25, 0.75, 1.25, 1.75, 2.4, 3.2]:
        lands += box(0.25, 0.65, -4.544, -4.445, sign * u, mouth - 6.425, r=0.065)
add("USB contacts", lands, "gold", "carrier", 0.008)


def lever_at(x, width=1.32):
    return box(width, 1.56, -5.805, -4.765, x, origin + 2.36)


switches = M()
for x in portsX:
    switches += box(7.7, 3.47, -5.945, -4.445, x, origin - 0.135, r=0.10)
    switches += lever_at(x - 0.75)
