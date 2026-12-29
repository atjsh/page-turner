"""Parts of the Split Keyboard for the drawings of the assembly guide. From the repository root:

  python hardware/split-keyboard/manual/parts.py

writes var/manual/split-keyboard.glb, which figures.toml draws from. The XIAO and the cell come from the copy that the
Blender run of ../../page-turner/manual/parts.py leaves in var/manual, so do that run first.
Needs the packages of ../../page-turner/enclosure/requirements.txt and kicad-cli.

Millimetres on the desk, z up. The left half starts at x = 0, the right one at x = RIGHT. Names begin with
L/, R/, Port/ (right-port) or Outlet/ (Adafruit 4396). The other groups lie elsewhere for themselves:
Bare/ one socket for each diode shape, Loose/ parts for the lists at the start. In both halves, Open/ are the wires
while the deck stands up behind the base. Name/ and Part/ only mark the place for the name of a key or a part.
Wires come in two parts, dark and light, so that a figure can fill the dark one and tell them apart by a pattern.
wires.csv holds the routes and diodes.csv the diodes, both in the frame of the keys (../enclosure/geometry.py).
Its column `bench` is the first part of a way while the base lies open behind the deck (Back/), for the pictures
of a whole half. It ends in a point of the route, which goes on from there. Tab/ are the holders on the bench with
the wires at their tabs, each of which leaves the way it goes on in the case.
"""

import sys

sys.dont_write_bytecode = True

import csv
import math
import re
import shutil
import subprocess
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE.parents[1]), str(HERE.parent / "enclosure")]
import caps
import case
import covers
import fittings
import manifold3d as m
import outlet
from common import components as leaded
from common import glb
from common.components import tube
from geometry import (
    C, D, F, H, S, U, axis, box, cyl, loft, post, rects, rows, rr, stab, union, world,
)  # fmt: skip

OUT = ROOT / "var/manual"
RIGHT = 7.25 * U + 5
OPEN = 45  # degrees between the deck and the base while the boards go in
WIRE = 0.55  # AWG30 with its insulation
BOLD = 0.9  # thicker than the wire is, so that its pattern shows in the picture of a whole half
# Black and white along a wire in mm. Without white it is black, without black hollow. All others are black.
SHORT_BANDS, LONG_BANDS, HOLLOW = (1.6, 1.6), (5, 5), (0, 1)
FRONT = ("L/3V3", "L/CELL+", "R/GND", "R/CELL+")
FIRST = "GND", "3V3", "5V"  # the power wires that are laid first, in a picture of their own
PATTERN = {
    "3V3": HOLLOW, "5V": LONG_BANDS, "CELL+": SHORT_BANDS, "BT1": LONG_BANDS, "BT2": HOLLOW,
    "S1": HOLLOW, "S2": SHORT_BANDS, "S5": HOLLOW, "C5": HOLLOW, "4396 V": HOLLOW, "4396 G": HOLLOW,
}  # fmt: skip
M = m.Manifold
parts = {}


def arrays(q):
    mesh = q.to_mesh()
    return np.array(mesh.vert_properties[:, :3], float), np.array(mesh.tri_verts)


def put(name, q, at=(0, 0, 0), turn=0, tilt=True):
    """From the frame of the keys, or with tilt=False from that of the desk. Turn and place come before."""
    points, faces = q if isinstance(q, tuple) else arrays(q)
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    points = points @ np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]]) + at
    if tilt:
        points = desk(points)
    assert name not in parts, name
    # Every group has its own place.
    group = name.split("/")
    x = {"R": RIGHT, "Port": RIGHT, "Reach": RIGHT, "Outlet": RIGHT, "Bare": -240, "Loose": -240}.get(group[0], 0)
    if group[0] == "Bare":
        x -= 30 * int(group[1])  # seen from below, 1 comes first
    parts[name] = points + [x, 0, 0], faces


def marked(name, q, dots, roof, coarse, at=(0, 0, 0)):
    """A keycap or cover, and the dots under its roof as a part of their own, so that a figure can fill them."""
    if not dots.is_empty():
        dots = dots.trim_by_plane((0, 0, -1), -roof)
        q -= dots
        put(re.sub("/(Cap|Cover)/", r"/\1 dots/", name), dots, at)
    put(name, q.simplify(coarse) if coarse else q, at)


def spot(name, at):
    """Only a place for a name."""
    put(name, box(-0.01, 0.01, -0.01, 0.01, 0, 0.02), at)


def desk(p):
    x, y, z = np.moveaxis(np.asarray(p, float), -1, 0)
    return np.stack([x, y * C - z * S, y * S + z * C + H], -1)


def level(p):
    """The other way round."""
    x, y, z = np.moveaxis(np.asarray(p, float), -1, 0)
    return np.stack([x, y * C + (z - H) * S, -y * S + (z - H) * C], -1)


def blob(p, d=1.3):
    return M.sphere(d / 2, 24).scale((1, 1, 0.7)).translate(tuple(p))


def smooth(points):
    """Cuts the corners of a route twice."""
    p = np.array(points, float)
    for _ in range(2):
        if len(p) > 2:
            a, b = p[:-1], p[1:]
            p = np.vstack([p[:1], np.stack([a * 0.75 + b * 0.25, a * 0.25 + b * 0.75], 1).reshape(-1, 3), p[-1:]])
    return p


def lean(points):
    """The same way without the points that lie on top of the one before or in a straight run."""
    p = np.array(points, float)
    p = p[np.append(True, np.linalg.norm(np.diff(p, axis=0), axis=1) > 1e-6)]
    if len(p) < 3:
        return p
    way = np.diff(p, axis=0)
    way /= np.linalg.norm(way, axis=1, keepdims=True)
    return p[np.concatenate([[True], np.linalg.norm(np.diff(way, axis=0), axis=1) > 1e-4, [True]])]


def rounded(points, r=1.5):
    """Straight runs with small round corners."""
    p = lean(points)
    out = [p[0]]
    for a, b, c in zip(p, p[1:], p[2:]):
        u, v = a - b, c - b
        n, k = np.linalg.norm(u), np.linalg.norm(v)
        turn = math.acos(np.clip(-u @ v / (n * k), -1, 1))
        cut = min(r * math.tan(min(turn, 2.4) / 2), n / 2, k / 2)
        t = np.linspace(0, 1, 2 + int(turn * 8))[:, None]
        out.extend((b + u / n * cut) * (1 - t) ** 2 + 2 * b * t * (1 - t) + (b + v / k * cut) * t**2)
    return np.array([*out, p[-1]])


def bend(a, u, v, b):
    """One bend of a loose wire: it leaves a towards u and comes to b from v."""
    t = np.linspace(0, 1, 40)[:, None]
    a, b = np.array(a, float), np.array(b, float)
    return a * (1 - t) ** 3 + 3 * (a + u) * (1 - t) ** 2 * t + 3 * (b + v) * (1 - t) * t**2 + b * t**3


def flat(points, z):
    """A way under the deck, all of it at the height z."""
    p = np.array(points, float)
    p[:, 2] = np.where(p[:, 2] < 0.4, np.interp(p[:, 2], (-0.4, 0.4), (z, 0.4)), p[:, 2])
    return p[np.append(True, np.linalg.norm(np.diff(p, axis=0), axis=1) > 1e-6)]


def toward(view):
    """The way to the reader of a figure with this view."""
    a, e = (math.radians(v) for v in view[:2])
    return np.array([math.cos(e) * math.sin(a), -math.cos(e) * math.cos(a), math.sin(e)])


def covered(points, side, view=(0, -90)):
    """Which points of a wire a holder or the deck hides from the reader, who looks straight from below if not told."""
    n = toward(view)
    across = np.cross(n, (0, 1, 0) if abs(n[1]) < 0.9 else (1, 0, 0))
    across /= np.linalg.norm(across)
    axes = np.array([across, np.cross(n, across), -n]).T
    names = [n for n in parts if n == f"{side}/Deck" or re.fullmatch(f"{side}/Holder/./Body", n)]
    t = np.vstack([parts[n][0][parts[n][1]] for n in names]) - (RIGHT if side == "R" else 0, 0, 0)
    t = t @ axes
    a, u, v = t[:, 0], t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]
    area = u[:, 0] * v[:, 1] - u[:, 1] * v[:, 0]
    keep = np.abs(area) > 1e-9
    a, u, v, area = a[keep], u[keep], v[keep], area[keep]
    found = []
    for q in desk(points) @ axes:
        d = q - a
        i = (d[:, 0] * v[:, 1] - d[:, 1] * v[:, 0]) / area
        k = (u[:, 0] * d[:, 1] - u[:, 1] * d[:, 0]) / area
        z = a[:, 2] + i * u[:, 2] + k * v[:, 2]
        found.append(np.any((i >= 0) & (k >= 0) & (i + k <= 1) & (z < q[2] - 0.35)))
    return np.array(found)


def dense(points, step=0.5):
    """The same way with a point at least every half millimetre."""
    p = np.array(points, float)
    n = np.maximum(1, np.ceil(np.linalg.norm(np.diff(p, axis=0), axis=1) / step)).astype(int)
    return np.vstack([p[:1], *(a + (b - a) * np.arange(1, k + 1)[:, None] / k for a, b, k in zip(p, p[1:], n))])


def runs(p, under):
    """The parts of a way that are hidden and those that are not, each with the first point of the next."""
    edge = [0, *(np.flatnonzero(np.diff(under)) + 1), len(p)]
    found = [[bool(under[a]), a, b] for a, b in zip(edge, edge[1:])]
    for k in range(1, len(found) - 1):  # not for a rib as narrow as a dash
        if found[k][0] and found[k][2] - found[k][1] < 5:
            found[k][0] = False
    merged = [found[0]]
    for q in found[1:]:
        if q[0] == merged[-1][0]:
            merged[-1][2] = q[2]
        else:
            merged.append(q)
    return [(behind, p[a : b + 1]) for behind, a, b in merged]


def dashed(way):
    """Dashes of 1.5 mm from the start of a way to its end, also where its points lie close together."""
    s = np.append(0, np.cumsum(np.linalg.norm(np.diff(way, axis=0), axis=1)))
    n = max(1, round((s[-1] - 1.5) / 2.5))
    ends = [[[np.interp(q, s, v) for v in way.T] for q in (k, k + 1.5)] for k in np.linspace(0, max(s[-1] - 1.5, 0), n + 1)]
    return ends if s[-1] > 1.5 else [(way[0], way[-1])] if s[-1] > 0.3 else []


def plan(side, name, step, line, front):
    """A power wire as seen straight from below: in front of everything, and dashed where a part hides it. A wire
    behind has no dash where one of those in front crosses it, so that they do not look joined."""
    p = dense(rounded(line))
    parted = runs(p, covered(p, side))
    dashes = []
    for k, (behind, way) in enumerate(parted):
        way = way.copy()
        way[:, 2] = -6.4 if f"{side}/{name}" in FRONT else -5
        if behind:
            for u, v in dashed(way):
                near_by = np.linalg.norm(np.linspace(u, v, 7)[:, None, :2] - front, axis=2).min() < 0.25
                if f"{side}/{name}" in FRONT or not near_by or math.dist(v, way[-1]) < 0.1:
                    dashes.append(leaded.between(u, v, BOLD if PATTERN.get(name) == HOLLOW else 0.5))
        elif len(way) > 1:
            wire(f"{side}/Wire/{name}/{step}/{k}", lean(way), PATTERN.get(name, (1, 0)), BOLD)
    if dashes:
        put(f"{side}/Under/{name}/{step}", union(dashes))


BENCH = -24, -52  # the view of the figures ends-right and ends-left
LIFT = 30  # as in the figure left-leads
REACH = 97.2, 134  # where the XIAO lies behind right-port on the bench
TAIL = 28  # how much of a wire at a power part turns off into the opening


def real(w, line):
    """A wire on its real way, close to the sockets up to its loose ends, which go into the openings for the parts."""
    p = dense(rounded(line))
    s = np.append(0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1)))
    a = np.interp(s, (TAIL, TAIL + 12), (0, 1)) if w["from"].startswith("part") else 1
    b = np.interp(s[-1] - s, (TAIL, TAIL + 12), (0, 1)) if w["to"].startswith("part") else 1
    if (w["half"], w["wire"], w["step"]) not in (("L", "BT1", "1"), ("L", "CELL+", "2")):  # those two go round the nuts
        p[:, 2] += np.where(p[:, 2] < 0.4, (-5 - p[:, 2]) * np.minimum(a, b), 0)
    return p


def laid(w, line):
    """What is seen of a power wire on its real way, each piece on until the deck hides it."""
    p, side = real(w, line), w["half"]
    skins = []
    for behind, k in runs(np.arange(len(p)), covered(p, side, BENCH)):
        long = np.linalg.norm(np.diff(p[k], axis=0), axis=1).sum()
        # Not the short pieces that show in a gap. At the XIAO and the switch a wire is seen from its very end.
        if not behind and (long > 8 or k[0] == 0 and w["from"].startswith(("XIAO", "switch")) or w["from"].startswith("holder") and long > 1):
            skins.append(tube(lean(p[max(k[0] - 3, 0) : k[-1] + 4]), 0.8))
    if skins:
        put(f"{side}/Laid/{w['wire']}/{w['step']}", joined(skins))


def near(net):
    """The pattern of a wire in a picture from near by, where the same bands would be too long to tell apart."""
    return tuple(v * 0.4 for v in PATTERN.get(net, (1, 0)))


def joined(skins):
    """Several tubes as one part."""
    first = np.cumsum([0, *(len(v) for v, _ in skins)])
    return np.vstack([v for v, _ in skins]), np.vstack([f + k for (_, f), k in zip(skins, first)])


def wire(name, points, pattern=(1, 0), d=WIRE, tilt=True):
    """Puts the parts name/dark and name/light. The pattern is stretched, so that both ends are black."""
    p, (black, white) = rounded(points), pattern
    s = np.append(0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1)))
    if black and white and s[-1] > black:
        n = max(1, round((s[-1] - black) / (black + white)))
        lengths = np.tile([black, white], n + 1)[:-1]
        cuts = np.append(0, np.cumsum(lengths)) * s[-1] / lengths.sum()
    else:
        cuts = [0, s[-1]]
    skins = [], []
    for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
        at = np.concatenate([[a], s[(s > a + 1e-3) & (s < b - 1e-3)], [b]])
        skins[i % 2 if black else 1].append(tube(np.stack([np.interp(at, s, v) for v in p.T], 1), d))
    for part, skin in zip(("dark", "light"), skins):
        if skin:
            put(f"{name}/{part}", joined(skin), tilt=tilt)


def tabs(holder):
    """The holders from their solder side, each with its wires. A bare end lies on the tab, under a drop of solder."""
    for n, (name, ways) in enumerate(TABS.items()):
        at = np.array([0, -60 - 40 * n, 0])
        turn = 180 if name == "L1" else 0
        for part, mesh in holder.items():
            put(f"Tab/{name}/{part}", mesh, at, turn, tilt=False)
        feet = {}
        for lift, (key, way) in enumerate(ways.items()):
            pole, net = key.split(" ", 1)
            foot = np.array([13.3 if pole == "+" else -10.7, 0, 0.13]) * (-1 if turn else 1, 1, 1)
            to = np.array([*way, 0]) - foot * (1, 1, 0)
            to /= np.linalg.norm(to)
            if pole == "-":  # room for two
                foot += (0, math.copysign(0.32, to[1]), 0)
            feet.setdefault(pole, []).append(foot)
            put(f"Tab/{name}/Core/{key}", tube(np.array([foot - to * 0.5, foot + to * 2.1]) + at, 0.25, 16), tilt=False)
            high = 0.3 + 0.6 * lift  # one over the other where they cross
            line = [foot + to * 2, foot + to * 2.6, (*way, high)]
            wire(f"Tab/{name}/Wire/{key}", [np.array(p) + at for p in line], PATTERN.get(net.split()[0], (1, 0)), tilt=False)
        for pole, spots in feet.items():
            x, y, _ = np.mean(spots, axis=0) + at
            drop = M.sphere(1, 64).scale((1.1, 0.55 + 0.2 * len(spots), 0.45)).translate((x, y, 0))
            put(f"Tab/{name}/Solder/{pole}", drop ^ box(-1e3, 1e3, -1e3, 1e3, 0, 9), tilt=False)


def bought():
    """Parts of the Page Turner model, each in a frame that suits this keyboard."""
    source = glb.read(OUT / "page-turner-blend.glb")

    def take(*names, turn=None, by=(0, 0, 0)):
        found = {}
        for name in names:
            points, faces = source[name]
            found[name] = points.astype(float) * (turn or (1, 1, 1)) + by, faces
        return found

    # Shield up, connector to the rear: half a turn about y. x from the middle, y from the rear edge of the board.
    xiao = take(
        "XIAO board", "XIAO pads", "XIAO shield", "XIAO antenna", "XIAO small parts",
        "USB-C", "USB-C tongue", "USB-C contacts", turn=(-1, 1, -1), by=(10.26, -19.22, -4.95),
    )  # fmt: skip
    # Opening down, plus side to the right. x and y from the middle of the cell, z from the solder side of the tabs.
    holder = dict(zip(("Body", "fine/Contacts"), (q.rotate((180, 0, 0)) for q in leaded.cell_holder())))
    cell = take(*(n for n in source if n.startswith("CR2032")), by=(7, 9.64, 3.61))
    return xiao, holder, cell


def controller(name, xiao, x, y, z, plus=False):
    for part, mesh in xiao.items():
        part = part.removeprefix("XIAO ")
        fine = "" if part in ("board", "shield", "USB-C") else "fine/"
        put(f"{name}/{fine}{part[0].upper()}{part[1:]}", mesh, (x, y, z), tilt=False)
    if plus:
        pads = [(s, 7.62 - 1.27 - 2.54 * i) for s, n in ((-1, range(6)), (1, range(3, 6))) for i in n]
        q = [box(*sorted((s * 8.35, s * 8.93)), v - 0.45, v + 0.45, -1.2, 0.04) for s, v in pads]
        put(f"{name}/fine/Edge pads", union(q), (x, y + 1.525 - 12, z), tilt=False)


def socket(name, turn, tab, at, lift=0.0):
    r = rects(turn)
    body = [box(*b, -3.4, -1.6) for b in r[:2]]
    for p in ((-5.9, 0), (-3.8, 5)):
        x, y = p
        for _ in range(turn // 90):
            x, y = -y, x
        body.append(cyl(x, y, 1.45, -1.7, -0.35) - cyl(x, y, 0.55, -3.2, 0))
    put(f"{name}/Body", union(body), (*at, lift))
    tabs = sorted(r[2:], key=lambda b: math.dist(((b[0] + b[1]) / 2 + at[0], (b[2] + b[3]) / 2 + at[1]), tab))
    for part, b in zip(("Diode tab", "Free tab"), tabs):
        put(f"{name}/{part}", box(*b, -2.5, -2.2), (*at, lift))
    return [((b[0] + b[1]) / 2 + at[0], (b[2] + b[3]) / 2 + at[1], -2.6 + lift) for b in tabs]


def diode(name, at, way, tab, long=0.0):
    """`way` points to the socket. `long` lets the lead of the ring side as it comes."""
    at, way = np.array(at, float), np.array((*way, 0), float)
    put(f"{name}/Body", leaded.between(at - way * 1.95, at + way * 1.95, 1.95, segments=32))
    put(f"{name}/Ring", leaded.between(at - way * 1.6, at - way * 1.1, 2.0, segments=32))
    lead = [at + way * 1.9, at + way * 3, (tab[0], tab[1], tab[2] - 0.2)]
    put(f"{name}/Lead", leaded.wire(lead, 0.5))
    put(f"{name}/Ring lead", leaded.between(at - way * 1.9, at - way * (3.4 + long), 0.5))


def power(side, at):
    """The parts of ../pcb/*/ at the ends of the leads, as routed. Bodies fill the room that fittings.power keeps."""
    r = side == "R"

    def add(ref, q, leads):
        for n, body in q.items():
            put(f"{side}/{ref}/{n}", body)
        put(f"{side}/{ref}/Leads", union([leaded.wire(p, 0.5) for p in leads]))
        b = q["Body"].bounding_box()
        spot(f"{side}/Part/{ref}", ((b[0] + b[3]) / 2, (b[1] + b[4]) / 2 - (1 if ref == "C1" else 0), b[5]))

    # Capacitor with the stripe on the minus side, which lies to the rear.
    x, y, z = (45.6, 6.5, 5.0) if r else (4.0, 7.0, 5.4)
    foot = x + 11.2
    can = leaded.can((foot, y, z - 2.6), (-1, 0, 0), 5.2, 11.2)
    skin = leaded.can((foot, y, z - 2.6), (-1, 0, 0), 5.26, 11.2) - can
    stripe = skin ^ box(x + 0.6, foot - 2, y + 0.9, y + 4, z, z + 4)
    add("C1", {"Body": can, "Stripe": stripe}, [[(foot - 0.3, at[n][1], z), at[n]] for n in ("8", "9")])
    # Transistor with the flat side up and its legs to the right.
    x, y, z = (45.6, 12.8, 5.7) if r else (4.0, 14.3, 5.9)
    body = leaded.to92().transform(((0, 0, -1, x + 4.6), (1, 0, 0, y), (0, -1, 0, z)))
    legs = [[(x + 4.4, y + k * 1.27, z), (x + 5.6, y + k * 1.27, z), at[n]] for k, n in ((-1, "12"), (0, "11"), (1, "10"))]
    add("Q1", {"Body": body}, legs)
    # Small capacitor, lying.
    x, y, z = (48.6, 13.1, -0.6) if r else (20.4, 14.6, 5.9)
    lens = leaded.pillow().translate((x, y, z))
    s = 1 if r else -1
    add("C2", {"Body": lens}, [[(x + s * 1.5, at[n][1], z), at[n]] for n in ("6", "7")])
    x, y, z = (51.1, 4.8, -1.4) if r else (87.5, 10.3, 6.6)
    body = leaded.between((x - 3.15, y, z), (x + 3.15, y, z), 2.3, segments=32)
    bands = [leaded.between((x + v, y, z), (x + v + 0.5, y, z), 2.36, segments=32) for v in (-2.5, -1.6, -0.7, 0.2, 1.7)]
    add("R1", {"Body": body, "Bands": union(bands)}, [[(x + (3 if at[n][0] > x else -3), y, z), at[n]] for n in ("4", "5")])
    ends = [("D1", (50.6, 7.9, -1.75), (1, 0)), ("D2", (60.1, 10.6, -1.75), (0, -1))]
    if not r:
        ends = [("D1", (84.0, 5.1, 7.0), (1, 0)), ("D2", (96.0, 5.1, 7.0), (-1, 0))]
    for ref, c, ring in ends:
        c, ring = np.array(c), np.array((*ring, 0), float)
        body = leaded.between(c - ring * 2.05, c + ring * 2.05, 2.0, segments=32)
        band = leaded.between(c + ring * 1.0, c + ring * 1.5, 2.06, segments=32)
        far = at["2" if ref == "D1" else "3"]
        add(ref, {"Body": body, "Ring": band}, [[c - ring * 2, far], [c + ring * 2, c + ring * (4.8 if ref[1] == "1" else 4.4), at["1"]]])


def half(side, wires, diodes, xiao, holder, cell):
    r = side == "R"
    a, bays = case.assemble(r)
    width = (8.75 if r else 7.25) * U
    for name, part in (("Deck", "deck"), ("Base", "base"), ("Knob", "button")):
        put(f"{side}/{name}", a[part].simplify(0.02))
    for i, ((x, y), turn) in enumerate(zip(case.BOSSES[r], fittings.TURNS[r]), 1):
        put(f"{side}/Screw/{i}", fittings.bolt(x, y))
        nut, way = fittings.saddle(x, y, turn)[1], math.radians(turn)
        put(f"{side}/Case nut/{i}", nut)
        put(f"{side}/Case nut out/{i}", nut.translate((6 * math.cos(way), 6 * math.sin(way), 0)))
    if r:  # a toothpick at the slot of a nut for a battery door
        tip = np.array((137.69, 7.3, 5.0))
        way = np.array((0.35, 0.6, -0.72))
        stick = leaded.between(tip, tip + way * 5, 0.3, 1.8, 24) + leaded.between(tip + way * 5, tip + way * 55, 1.8)
        put("R/Toothpick", stick, tilt=False)
        # and the tape folded over the edge of the tab of Fn that faces Enter
        put("R/Fn tape", box(150.68, 151.9, 36.4, 39.05, 4.3, 4.9), tilt=False)
    behind = Y0 - 10.49
    pins = a["eg"] ^ box(0, width, 0, behind, -20, 20)
    put(f"{side}/Switch box/Body", a["eg"] - pins)
    # Pin 2 is the middle one, 3 lies toward the outer connector.
    for n, x in (("1", 40.07), ("2", 37.57), ("3", 35.07)):
        x = width - x if r else x
        put(f"{side}/Switch box/Pin {n}", pins ^ box(x - 1, x + 1, 0, 100, -20, 20))
    put(f"{side}/Switch box/Lever", a["lever"])

    named = {}  # the ends of the wires by name
    for w in wires:
        route = [tuple(map(float, p.split())) for p in w["route"].split("; ")]
        named[w["from"]], named[w["to"]] = route[0], route[-1]
        w["points"] = route
    at = {n.removeprefix("part "): p for n, p in named.items() if n.startswith("part ")}

    free = {}
    for k in rows(r):
        key = k["key"]
        if key == "cover":
            marked(f"{side}/Cover/{k['id']}", covers.lid(k), covers.dots(k), 8.0, 0.02)
            continue
        x, y, turn = float(k["stem_x"]), float(k["stem_y"]), int(k["turn"])
        spot(f"{side}/Name/{SHORT.get(key, key)}", (x, y, -4))
        dots = caps.dots(caps.blank(k)).rotate((0, 0, caps.rotation(k)))
        plain, x_cap, y_cap = dots.is_empty(), float(k["cap_x"]), float(k["cap_y"])
        marked(f"{side}/Cap/{key}", caps.cap(k, light=plain), dots, 9.8, 0 if plain else 0.1, (x_cap, y_cap, 0))
        spot(f"{side}/Cap name/{SHORT.get(key, key)}", (x_cap, y_cap, 9))
        for part, q in SWITCH.items():
            put(f"{side}/Switch/{key}/{part}", q, (x, y, 0), turn)
        d = diodes[k["id"]]
        tab = tuple(float(d[n]) for n in ("tab_x", "tab_y"))
        lift = case.lift(r, key)
        end, free[key] = socket(f"{side}/Socket/{key}", turn, tab, (x, y), lift)
        diode(f"{side}/Diode/{key}", [float(d[n]) for n in "xyz"], (int(d["way_x"]), int(d["way_y"])), end)
        put(f"{side}/Joint/D/{key}", blob(end))
        if float(k["span_u"]) in (1.75, 2.25):
            down = case.lowseat(r, key) - 2.2
            for part, q in zip(("Frame", "Stems", "Wire"), stab(0, 0, parts=True)):
                put(f"{side}/Stab/{key}/{part}", q, (x, y, down))

    seat = 13.30 + H * S / C
    for i, (b, x) in enumerate(zip(bays, fittings.cells[r]), 1):
        turn = 180 if x == 17.61 else 0
        for part, mesh in holder.items():
            put(f"{side}/Holder/{i}/{part}", mesh, (x, seat, 6.86), turn, tilt=False)
        put(f"{side}/Blank/{i}", cyl(0, 0, 9, -0.6, -0.5), (x, seat, 6.86), tilt=False)  # closes the opening of the holder
        for part, mesh in cell.items():
            # The letters upright for someone who holds the keyboard with its front edge toward them.
            put(f"{side}/Cell/{i}/{part.removeprefix('CR2032 ')}", mesh, (x, seat, 6.86), 180, tilt=False)
        put(f"{side}/Door/{i}", b["door"])
        put(f"{side}/Door screw/{i}", b["screw"])
        put(f"{side}/Nut/{i}", b["nut"])
        put(f"{side}/Nut out/{i}", b["nut"].translate((0, 7, 0)))
    port = width - 10.85 if r else 10.85
    controller(f"{side}/XIAO", xiao, port, F - 1.525, 2.72, plus=r)
    power(side, at)
    # The wires as they leave the XIAO: away from the wall of the case, which is on the side of the outer keys.
    names = {f"D{i}": (-1, 7.62 - 2.54 * i) for i in range(7)}
    names |= {n: (1, 7.62 - 2.54 * i) for i, n in enumerate(("5V", "GND", "3V3", "D10", "D9", "D8", "D7"))}
    if r:
        names |= {"D11": (-1.09, 6.35), "D12": (-1.09, 3.81), "D13": (-1.09, 1.27), "D17": (1.09, -6.35)}
    for n, (s, y) in names.items():
        a, wall = np.array((port + 8.2 * s, F - 12 + y, 3.0)), s > 0 if r else s < 0
        long = 3.4 if y > 4 else 8  # the connector is in the way of the first two
        q = [a - (s * long, 0, -2.6), a - (s * 2.6, 0, -2.6), a - (s * 1.2, 0, -1), a] if wall else [a, a + (s * 7, 0, 0)]
        first = next((w["wire"] for w in wires if w["from"] == f"XIAO {n}"), "")
        if r and n in ("5V", "GND"):  # one more for right-port
            wire(f"{side}/Stub/{n} 2", [p + (0, 0.4, 0) for p in q], near(first), tilt=False)
            q = [p - (0, 0.4, 0) for p in q]
        wire(f"{side}/Stub/{n}", q, near(first), tilt=False)
        put(f"{side}/Stub joint/{n}", blob(a - (0, 0, 0.25), 1.5 if abs(s) == 1 else 0.9), tilt=False)
    # Each wire ends in a joint that has its name. On the bench the XIAO and the switch lie in the base behind.
    between = lambda w: w["from"].startswith("part") and w["to"].startswith("part")
    front = {}  # those in front in the first picture, and in the second one
    for w in wires:
        if f"{side}/{w['wire']}" in FRONT and (side == "L" or not between(w)):
            front.setdefault(w["wire"] in FIRST, []).extend(dense(w["points"], 0.2)[:, :2])
    lid = np.array([0, D - 2.05, 0.42])
    c, s = math.cos(math.radians(OPEN)), math.sin(math.radians(OPEN))
    for w in wires:
        name, step, route = w["wire"], w["step"], w["points"]
        group = "Port" if name.startswith("outlet") else side
        name = name.replace("outlet ", "4396 ")
        line = [tuple(map(float, p.split())) for p in w["bench"].split("; ") if p]
        contact = line[-1] if line else None  # where the wire comes to the deck
        line = np.array([*line, *route[route.index(contact) + 1 :]] if line else route)
        if group == "Port":  # loose on the bench: B5 and G over the boards, A5 and V round the front edge
            ways = {"B5": ((0, 0, 9), (0, 0, 10)), "G": ((0, -5, 5), (0, -4, 4)), "A5": ((0, -14, 4), (0, -9, -2)), "V": ((0, -6, 4), (0, -4, -2))}
            line = bend(route[0], *ways[name[5:]], route[-1])
        power_wire = group == side and not re.fullmatch(r"[SC]\d", name)
        if power_wire:
            plan(side, name, step, line, front[name in FIRST])
            # Not those between two parts, which come later. Only two on the left run from one opening to the other.
            if not between(w) or (side, name, step) in (("L", "CELL+", "2"), ("L", "5V", "2")):
                laid(w, line)
        else:  # flat, in front of the sockets
            line = flat(line, -5) if group == side else line
            wire(f"{group}/Wire/{name}/{step}", line, PATTERN.get(name, (1, 0)), BOLD if group == side else WIRE)
        if side == "L" and (name, step) in (("BT1", "1"), ("CELL+", "2")):  # as bent round the nuts of the doors
            way = np.array(route, float)
            if name == "BT1":  # its holder is still beside the deck, LIFT nearer to the reader
                way = dense(way)
                k = next(i for i, p in enumerate(way) if p[0] > 40)
                way = np.vstack([bend(way[0] - (0, 0, LIFT), (12, 0, 4), (-14, 0, -4), way[k]), way[k + 1 :]])
            else:  # farther from the other one than in the case, so that the two can be told apart
                way = dense(way)
                way += np.interp(way[:, 0], (34.1, 37, 68, 70.8), (0, 1, 1, 0))[:, None] * (0, 0.7, -2)
            way = way[: np.flatnonzero(way[:, 2] < 4)[-1] + 1]  # the end goes on inside the deck
            wire(f"L/Lead/{name}", way, PATTERN.get(name, (1, 0)), BOLD)
        if w["from"].startswith(("XIAO", "switch")):
            # The deck stands up on its rear edge: turned about its seat on the rear wall.
            way = real(w, route) if power_wire else dense(flat(route, -5))
            touch = np.array(contact or way[0], float)
            i = np.argmin(np.hypot(*(way - touch)[:, :2].T))
            up = (way - lid) @ np.array([[1, 0, 0], [0, c, -s], [0, s, c]]) + lid
            i = min(i, len(up) - 5)
            on = up[i + 4] - up[i]
            curve = bend(route[0], (0, -4, 14), -on / np.linalg.norm(on) * 14, up[i])
            put(f"{side}/Open/{name}", tube(lean([*curve, *up[i + 1 :]])))
    for n, p in named.items():
        if n.startswith(("board", "4396")):
            continue
        kind, _, rest = n.partition(" ")
        if n not in free and kind in ("XIAO", "switch", "holder"):
            if kind == "holder":
                plus, turned = rest[-1] == "+", f"{side}{rest[0]}" == "L1"
                spot(f"{side}/Pole {rest[0]}/{'+' if plus else '\u2212'}", np.array(p) + ((-3 if plus else 3) * (-1 if turned else 1), 0, 0))
            put(f"{side}/Joint/{kind}/{rest}", blob(p, 1.1))
        elif kind == "part":
            put(f"{side}/Joint/{kind}/{rest}", blob(p, 1.4))
    for w in wires:
        if re.fullmatch(r"[SC]\d", w["wire"]):
            put(f"{side}/Joint/{w['wire']}/{w['step']}", blob(w["points"][-1]))


def fuse():
    """PTR060V0010 upright: a dipped disc whose skin runs down onto the leads. The middle of the disc is at 0."""
    ball = M.sphere(1.5, 48)
    disc = M.batch_hull([ball.translate((2.2 * math.cos(t), 0, 2.2 * math.sin(t))) for t in np.linspace(0, 2 * math.pi, 72)])
    ends = [M.sphere(1.35, 48).translate((s * 2.1, 0, -1.2)) + M.sphere(0.5, 48).translate((s * 2.5, 0, -8.5)) for s in (-1, 1)]
    return disc + union([M.batch_hull([q]) for q in ends])


def behind(side):
    """Back/: the open base behind the deck that lies face down, rear edge to rear edge with 2 mm between them."""
    kept = [f"{side}/{n}" for n in ("Base", "Knob", "XIAO/", "Switch box/", "Joint/XIAO/", "Joint/switch/")]
    kept += ["Port/", "Outlet/"] if side == "R" else []
    skip = ("Port/Wire/", "Port/End/", "Port/Joint/", "Outlet/Joint/", "Port/fine/Letters back")
    for name in [n for n in parts if n.startswith(tuple(kept)) and not n.startswith(skip)]:
        points, faces = parts[name]
        points = points - [RIGHT if side == "R" else 0, 0, 0]
        put(f"{side}/Back/{name.removeprefix(side + '/')}", ((points - [0, 189.977, 9.5]) * [1, -1, -1], faces))


def port(xiao):
    """right-port from KiCad, its six parts, and the outlet with its four wires. In the frame of the desk."""
    board, bodies, _ = outlet.carrier()
    put("Port/Board", board, tilt=False)
    low, top = outlet.BOTTOM, outlet.TOP
    text = (HERE.parent / "pcb/right-port/right-port.kicad_pcb").read_text()
    from common.cad import find, numbers, tree

    pads = {}
    for f in find(tree(text), "footprint"):
        ref = next(p[2] for p in find(f, "property") if p[1] == "Reference")
        fx, fy = numbers(f, "at")[:2]
        for p in find(f, "pad"):
            x, y = numbers(p, "at")[:2]
            w, hole = numbers(p, "size")[0], numbers(p, "drill")[0]
            x, y = fx + x - 39, 172.9 - fy - y
            pads[ref, p[1]] = x, y
            ring = box(-w / 2, w / 2, -w / 2, w / 2, 0, 0.03) if p[3] == "rect" else cyl(0, 0, w / 2, 0, 0.03)
            ring -= cyl(0, 0, hole / 2, -1, 1)
            put(f"Port/fine/Pad {ref} {p[1]}", ring.translate((x, y, top)) + ring.translate((x, y, low - 0.03)), tilt=False)
            put(f"Port/Joint/{ref} {p[1]}", M.cylinder(0.3, 0.45, w / 2 - 0.08, 32).translate((x, y, low - 0.33)), tilt=False)

    for i, n in enumerate(("D12", "D4", "D5", "5V", "G"), 1):  # the ends of the wires from the XIAO
        x, y = pads["J1", str(i)]
        way = [(x, y, top), (x, y, top + 2), (x + 1, y + 5, top + 3), (x + 4, y + 14, top + 3)]
        wire(f"Port/End/{n}", way, near(n), tilt=False)
        # Reach/: the XIAO behind the board, and the same wires all the way.
        side, up = {"D12": (-1.09, 3.81), "D4": (-1, -2.54), "D5": (-1, -5.08), "5V": (1, 7.62), "G": (1, 5.08)}[n]
        a = (REACH[0] + 8.2 * side, REACH[1] - 10.475 + up, 3)
        way = bend(a, (side * 14, -4, 6), (0, 14, 12), (x, y, top))
        wire(f"Reach/Wire/{n}", way, near(n), tilt=False)
        put(f"Reach/Joint/{n}", blob(a, 1.5 if abs(side) == 1 else 0.9), tilt=False)
    controller("Reach/XIAO", xiao, *REACH, 2.72, plus=True)

    def add(ref, body, leads, ring=None):
        put(f"Port/{ref}/Body", body, tilt=False)
        put(f"Port/{ref}/Leads", leads, tilt=False)
        if ring:
            put(f"Port/{ref}/Ring", ring, tilt=False)

    for ref in ("D21", "D22", "R1", "R2"):
        a, b = ((*pads[ref, n], top) for n in "12")
        size = (3.9, 2.0) if ref[0] == "D" else (3.7, 2.1)
        leads, body, ring = leaded.axial(a, b, *size, lead=0.5, ring=0.5 if ref[0] == "D" else None, deep=3.4)
        if ref[0] == "R":
            z = top + size[1] / 2
            bands = [(a[0] + 1.96 + v, a[1], z) for v in (0.5, 1.1, 1.7, 2.3, 3.0)]
            ring = union([leaded.between(p, (p[0] + 0.3, p[1], z), size[1] + 0.06, segments=32) for p in bands])
        add(ref, body, leads, ring)
    q = bodies["K1"]
    x, y, _, X, Y, Z = q.bounding_box()
    legs = []
    for n in "1234":
        a, b = pads["K1", n]
        s = 1 if a > (x + X) / 2 else -1
        edge = X if s > 0 else x
        legs.append(box(*sorted((edge - s * 0.1, a + s * 0.12)), b - 0.55, b + 0.55, top + 1.55, top + 1.8))
        legs.append(box(a - 0.12, a + 0.12, b - 0.55, b + 0.55, top + 0.6, top + 1.8) + box(a - 0.12, a + 0.12, b - 0.25, b + 0.25, top - 3, top + 0.7))
    dot = cyl(X - 1, y + 1 if pads["K1", "1"][1] < (y + Y) / 2 else Y - 1, 0.45, Z, Z + 0.03)
    body = loft([(rr(x, X, y, Y, 0.1), top + 0.3), (rr(x, X, y, Y, 0.1), top + 1.7), (rr(x + 0.3, X - 0.3, y + 0.3, Y - 0.3, 0.1), Z)])
    add("K1", body, union(legs), dot)
    x, y, _, X, Y, Z = bodies["F1"].bounding_box()
    a, b = pads["F1", "1"], pads["F1", "2"]
    lead = [leaded.wire([(px, py, top - 3), (px, py, top + 1.5), (x + 0.3, py, top + 1.5)], 0.5) for px, py in (a, b)]
    add("F1", fuse().rotate((90, 0, 0)).rotate((0, 0, 90)).translate((X - 3.7, (y + Y) / 2, top + 1.5)), union(lead))

    for name, q in outlet.breakout().items():
        if name == "shell":
            q -= world(axis(outlet.X, 8.30, 2.52, -5.5, 1.0, 1.2))
        if name != "lands":
            put(f"Outlet/{name.capitalize()}", q, tilt=False)
    tongue = axis(outlet.X, 6.55, 0.68, -5.5, -0.65, 0.32)
    put("Outlet/Tongue", tongue)
    # The lands of both faces, from the pictures of the maker: name, middle, width.
    below = "G2 -6.55 1.6, A2 -5 .7, A3 -3.85 .7, V -2.2 1.6, A5 -.61 .7, A6 .8 .85, A7 2.3 .85, A8 3.85 .8, A10 5.35 .8, A11 6.95 .8"
    above = "B11 -6.95 .85, B10 -5.4 .85, B8 -3.85 .85, B7 -2.3 .85, B6 -.75 .85, B5 .83 .85, B3 2.25 .85, B2 3.7 .85, G 6.1 2.7"
    edge = F - 17
    for lands, z in ((below, 3.525), (above, 5.125)):
        for n, x, wide in (land.split() for land in lands.split(", ")):
            x, d = outlet.X + float(x), float(wide) / 2
            put(f"Outlet/fine/Pad {n}", box(x - d, x + d, edge + 0.4, edge + 2.1, z - 0.02, z + 0.02), tilt=False)
    for n, x, z in (("A5", 10.24, 3.525), ("V", 8.65, 3.525), ("B5", 11.68, 5.125), ("G", 16.12, 5.125)):
        put(f"Outlet/Joint/{n}", M.sphere(0.5, 20).scale((1, 1.3, 0.6)), (x, edge + 0.8, z), tilt=False)

    # Letters of both sides, by way of KiCad.
    kicad = shutil.which("kicad-cli") or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
    file = OUT / "right-port.stl"
    command = [kicad, "pcb", "export", "stl", "--no-components", "--no-board-body", "--include-silkscreen", "-f", "-o", file]
    subprocess.run([*command, HERE.parent / "pcb/right-port/right-port.kicad_pcb"], check=True, capture_output=True)
    points = np.array(re.findall(r"vertex +(\S+) +(\S+) +(\S+)", file.read_text()), float).reshape(-1, 3, 3)
    file.unlink()
    over = points[:, 0, 2] > 0.4
    for name, pick, z in (("front", over, top + 0.02), ("back", ~over, low - 0.02)):
        p = (points[pick] * (1, 1, 0) + (-39, 172.9, z)).reshape(-1, 3)
        put(f"Port/fine/Letters {name}", (p, np.arange(len(p)).reshape(-1, 3)), tilt=False)


def bare(diodes):
    """One socket for each of the three shapes, as on the deck: 1 = A, 2 = Space, 3 = Esc of the left half."""
    for i, (shape, key) in enumerate((("1", "L21"), ("2", "L44"), ("3", "L00"))):
        d, k = diodes[key], next(k for k in rows(False) if k["id"] == key)
        x, y, turn = float(k["stem_x"]), float(k["stem_y"]), int(k["turn"])
        # Turned back to one position, with the diode at the front. A socket looks the same after half a turn.
        turns = turn // 90

        def back(px, py):
            for _ in range(turns):
                px, py = py, -px
            return px, py

        tab = back(float(d["tab_x"]) - x, float(d["tab_y"]) - y)
        at = back(float(d["x"]) - x, float(d["y"]) - y)
        way = back(int(d["way_x"]), int(d["way_y"]))
        if tab[1] > 2.5:
            tab, at, way = (-9.7 - tab[0], 5 - tab[1]), (-9.7 - at[0], 5 - at[1]), (-way[0], -way[1])
        at = (*at, float(d["z"]) - case.lift(False, k["key"]))
        end, _ = socket(f"Bare/{shape}", 0, tab, (0, 0))
        diode(f"Bare/{shape}/Diode", at, way, end, long=5)
        put(f"Bare/{shape}/Tab joint", blob(end))


def loose(xiao):
    """The parts for the lists at the start. Places are middles on the desk."""

    def copy(old, new, x, y, way=None):
        found = {n: p for n, p in parts.items() if n.startswith(old)}
        way = np.eye(3) if way is None else np.array(way, float)
        cloud = np.vstack([p for p, _ in found.values()]) @ way.T
        low, high = cloud.min(0), cloud.max(0)
        by = np.array([x, y, 0]) - [*(low + high)[:2] / 2, low[2]]
        for n, (points, faces) in found.items():
            put(f"Loose/{new}{n.removeprefix(old)}", (points @ way.T + by, faces), tilt=False)

    over = ((1, 0, 0), (0, -1, 0), (0, 0, -1))
    controller("Loose/XIAO", xiao, 0, 10.5, 1.25)
    put("Loose/F1/Body", fuse(), tilt=False)
    put("Loose/F1/Leads", union([cyl(x, 0, 0.25, -16.6, -8.8) for x in (-2.5, 2.5)]), tilt=False)
    # The screw with its thread, on its head.
    turns = [M.cylinder(0.175, 0.62, 0.8, 32) + M.cylinder(0.175, 0.8, 0.62, 32).translate((0, 0, 0.175)) for _ in range(14)]
    thread = union([q.translate((0, 0, 0.05 + 0.35 * i)) for i, q in enumerate(turns)])
    put("Loose/Screw", (fittings.screw(0, 0, 0) ^ box(-3, 3, -3, 3, -3, 0.05)) + thread, tilt=False)
    controller("Loose/XIAO Plus", xiao, 34, 10.5, 1.25, plus=True)
    copy("Outlet/", "4396/", 66, 0)
    for n in [n for n in parts if n.startswith("Loose/4396/Joint")]:
        del parts[n]
    for old in ("Port/Board", "Port/fine/"):
        copy("Port/Board", "right-port/Board", 40, -26) if old[5] == "B" else None
    shift = parts["Loose/right-port/Board"][0][0] - parts["Port/Board"][0][0]
    for n in [n for n in parts if n.startswith("Port/fine/")]:
        parts["Loose/right-port" + n.removeprefix("Port")] = parts[n][0] + shift, parts[n][1]
    copy("R/Switch/J/", "Switch/", 0, -48)
    copy("R/Socket/J/", "Socket/", 22, -48)
    copy("R/Stab/Enter/", "Stabiliser/", 53, -48)
    copy("R/Holder/2/", "Holder/", 88, -48, over)
    copy("R/Switch box/", "EG1218/", 88, 0)
    for i, n in enumerate(("3", "2")):
        low, high = (parts[f"Loose/EG1218/Pin {n}"][0] + (240, 0, 0) for _ in "12")
        x, y, z = (low.min(0) + high.max(0)) / 2
        a = (x, y - 1.2, z + 0.6)
        name = ("VSW", "CELL+")[i]
        wire(f"Loose/EG1218 wires/{name}", [a, (x, y - 4, z + 0.6), (x, y - 11, z)], near(name), tilt=False)
        put(f"Loose/EG1218 wires/Joint {n}", blob(a, 1.5), tilt=False)

    # All covers, and a small and a large keycap.
    lids = sorted((n for n in parts if "/Cover/" in n), key=lambda n: -np.ptp(parts[n][0][:, 0]))
    for i, row in enumerate((lids[:2], lids[2:5], lids[5:])):
        x = 0
        for n in row:
            wide = np.ptp(parts[n][0][:, 0])
            copy(n, "Covers/" + n.split("/")[-1], x + wide / 2, 60 + 24 * i)
            x += wide + 6
    for i, n in enumerate(("L26", "R20", "L40", "R44")):  # upside down, side by side
        copy(f"{n[0]}/Cover/{n}", f"Pair/{n}", (0, 20, 56, 96)[i], 200, over)
        if f"{n[0]}/Cover dots/{n}" in parts:
            shift = np.array(over) @ parts[f"{n[0]}/Cover/{n}"][0][0]
            points, faces = parts[f"{n[0]}/Cover dots/{n}"]
            parts[f"Loose/Pair dots/{n}"] = points @ np.array(over).T - shift + parts[f"Loose/Pair/{n}"][0][0], faces
    copy("R/Cap/K", "Caps/K", 0, 150)
    copy("R/Cap/Enter", "Caps/Enter", 34, 150)


def patterns():
    """A piece of wire for each pattern, as thick as in the picture of a whole half."""
    for i, (name, pattern) in enumerate((("black", (1, 0)), ("hollow", HOLLOW), ("short", SHORT_BANDS), ("long", LONG_BANDS))):
        x = -240 + 36 * i
        wire(f"Pattern/{name}", [(x, 0, 0), (x + 27, 0, 0)], pattern, BOLD, tilt=False)


def tools():
    """A wire with its insulation pushed aside at a diode."""
    for n in [n for n in parts if n.startswith("Bare/1/")]:
        points, faces = parts[n]
        parts[n.replace("Bare/1", "Bare/4")] = points - (90, 0, 0), faces
    end = np.array([1.3, -4.08, -3.0])  # of the cut lead on the side of the ring, for the first shape
    del parts["Bare/4/Diode/Ring lead"]
    put("Bare/4/Diode/Cut lead", leaded.between(end - (1.5, 0, 0), end, 0.5))
    way = [end + (-0.35, v, w - 0.42) for v, w in ((-9, 1.2), (-5, 0.4), (-0.75, 0), (0.75, 0), (5, 0.4), (9, 1.2))]
    for name, a in (("1", way[:3]), ("2", way[3:])):
        put(f"Bare/4/Insulation/{name}", tube(smooth(a), 0.62))
    put("Bare/4/Copper", leaded.between(way[2], way[3], 0.3))
    put("Bare/4/Joint", M.sphere(0.4, 24).scale((1.2, 0.9, 1)).translate(tuple(end + (-0.25, 0, -0.25))))


Y0 = 94.525  # rear face of the case in the frame of the keys
SWITCH = {}
# The wires at each holder and where they lead, in mm from its middle: + or -, the wire and what tells two of a kind apart.
TABS = {
    "R1": {"+ BT1": (-18.5, -5.2), "- GND 2": (15, -10.5), "- GND 3": (-21, 2)},
    "R2": {"+ BT2": (-20, 8), "- GND 1": (-7, 13), "- GND 2": (-21, -5)},
    "L1": {"+ BT1": (17.3, -5.2), "- GND 3": (3, -14), "- GND 4": (21, 5)},
    "L2": {"+ BT2": (11, -14), "- GND 4": (-21, 5), "- GND 5": (3, -13)},
}
SHORT = {
    "Backslash": "\\", "LeftBracket": "[", "RightBracket": "]", "Semicolon": ";", "Quote": "'", "Comma": ",",
    "Period": ".", "Slash": "/", "Minus": "-", "Equal": "=", "Command": "Cmd", "Control": "Ctrl", "Option": "Opt",
}  # fmt: skip


def main():
    pins = [cyl(x, y, 0.45, -3, 0) for x, y in ((-5.9, 0), (-3.8, 5))]
    SWITCH["Housing"] = caps.islet().simplify(0.05) + post(0, 0)
    SWITCH["Stem"] = cyl(0, 0, 3.16, 4.6, 6.1) + box(-2, 2, -0.57, 0.57, 6, 8.62) + box(-0.57, 0.57, -2, 2, 6, 8.62)
    SWITCH["Pins"] = union(pins)
    with (HERE / "wires.csv").open() as f:
        wires = list(csv.DictReader(f))
    with (HERE / "diodes.csv").open() as f:
        diodes = {d["key"]: d for d in csv.DictReader(f)}
    assert len(diodes) == 62
    xiao, holder, cell = bought()
    for side in "LR":
        half(side, [w for w in wires if w["half"] == side], diodes, xiao, holder, cell)
    port(xiao)
    behind("L")
    behind("R")
    bare(diodes)
    patterns()
    tools()
    tabs(holder)
    loose(xiao)
    glb.write(OUT / "split-keyboard.glb", parts)
    print(len(parts), "parts", round(sum(len(t) for _, t in parts.values()) / 1e3), "k triangles")


if __name__ == "__main__":
    main()
