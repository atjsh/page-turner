"""Parts of the Split Keyboard for the drawings of the assembly guide. From the repository root:

  python hardware/split-keyboard/manual/parts.py

writes var/manual/split-keyboard.glb and split-keyboard.routes.json for drawings and 3D steps. The XIAO and cell
come from the copy that the Blender run of ../../page-turner/manual/parts.py leaves in var/manual. Run that first.
Needs the packages of ../../page-turner/enclosure/requirements.txt and kicad-cli.

Millimetres on the desk, z up. The left half starts at x = 0, the right one at x = RIGHT. Names begin with
L/, R/, Port/ (right-port), Outlet/ (Adafruit 4396) or Under/ (4396 turned over). The other groups lie elsewhere:
Bare/ one socket for each diode shape, Loose/ parts for the lists at the start. In both halves, Open/ are the wires
while the deck stands up behind the base. Name/ and Part/ only mark the place for the name of a key or a part.
wires.csv holds the routes and diodes.csv the diodes, both in the frame of the keys (../enclosure/geometry.py).
Its column `bench` is the first part of a way while the base lies open behind the deck (Back/), for the pictures
of a whole half. It ends in a point of the route, which goes on from there. Tab/ are the holders on the bench with
the wires at their tabs, each of which leaves the way it goes on in the case. Use/ is what the user guide shows around
the finished keyboard: a computer, cables, and a magnetic stand with its ring and feet.
"""

import sys

sys.dont_write_bytecode = True

import csv
import json
import math
import re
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
BOLD, FINE = 0.9, 0.3  # in the pictures of a whole half: thicker than the wire is, and where it runs below a part
M = m.Manifold
parts = {}
routes = {}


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
    x = {"R": RIGHT, "Port": RIGHT, "Reach": RIGHT, "Outlet": RIGHT, "Under": RIGHT, "Bare": -240, "Loose": -240}.get(group[0], 0)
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


def covered(points, side, view=(0, -90), holders=True):
    """Which points of a wire a holder or the deck hides from the reader, who looks straight from below if not told."""
    n = toward(view)
    across = np.cross(n, (0, 1, 0) if abs(n[1]) < 0.9 else (1, 0, 0))
    across /= np.linalg.norm(across)
    axes = np.array([across, np.cross(n, across), -n]).T
    names = [n for n in parts if n == f"{side}/Deck" or holders and re.fullmatch(f"{side}/Holder/./Body", n)]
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


def plan(side, name, step, line, holders):
    """A wire as seen straight from below, in front of everything: thin where a part hides it. Before/ is the same wire
    as a thin one behind the others, for the pictures of those that come after it."""
    p = dense(rounded(line))
    skins = []
    for behind, way in runs(p, covered(p, side, holders=holders)):
        if len(way) > 1:
            way = way.copy()
            way[:, 2] = -6.4
            skins.append(tube(lean(way), FINE if behind else BOLD))
    put(f"{side}/Wire/{name}/{step}", joined(skins))
    p[:, 2] = -5
    put(f"{side}/Before/{name}/{step}", tube(lean(p), FINE))


BENCH = -24, -52  # the view of the figures ends-right and ends-left
LIFT = 30  # as in the figure left-leads
REACH = outlet.PCB.parts["J1"].pads[-1].x, 134  # XIAO behind J1 on the bench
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


def joined(skins):
    """Several tubes as one part."""
    first = np.cumsum([0, *(len(v) for v, _ in skins)])
    return np.vstack([v for v, _ in skins]), np.vstack([f + k for (_, f), k in zip(skins, first)])


def joint(name):
    return np.round(leaded.centre(parts[name]), 4).tolist()


def course(name, points, d, tilt=True):
    """The continuous centre line for playback, before a drawing flattens or hides any of it."""
    p = desk(points) if tilt else points
    if not name.startswith("L/"):
        p = p + [RIGHT, 0, 0]
    routes[name] = dict(points=np.round(p, 4).tolist(), diameter=d)


def wire(name, points, d=WIRE, tilt=True):
    p = rounded(points)
    if name.startswith(("Reach/Wire/", "Port/Wire/", "Under/Wire/")):
        course(name, p, d, tilt)
    put(name, tube(p, d), tilt=tilt)


def tabs(holder):
    """The holders from their solder side, each with its wires. A bare end lies on the tab, under a drop of solder."""
    for n, (name, ways) in enumerate(TABS.items()):
        at = np.array([0, -60 - 40 * n, 0])
        turn = 180 if name == "L1" else 0
        for part, mesh in holder.items():
            put(f"Tab/{name}/{part}", mesh, at, turn, tilt=False)
        feet = {}
        for lift, (key, way) in enumerate(ways.items()):
            pole = key[0]
            foot = np.array([13.3 if pole == "+" else -10.7, 0, 0.13]) * (-1 if turn else 1, 1, 1)
            to = np.array([*way, 0]) - foot * (1, 1, 0)
            to /= np.linalg.norm(to)
            if pole == "-":  # room for two
                foot += (0, math.copysign(0.32, to[1]), 0)
            feet.setdefault(pole, []).append(foot)
            put(f"Tab/{name}/Core/{key}", tube(np.array([foot - to * 0.5, foot + to * 2.1]) + at, 0.25, 16), tilt=False)
            high = 0.3 + 0.6 * lift  # one over the other where they cross
            line = [foot + to * 2, foot + to * 2.6, (*way, high)]
            wire(f"Tab/{name}/Wire/{key}", [np.array(p) + at for p in line], tilt=False)
        for pole, spots in feet.items():
            x, y, _ = np.mean(spots, axis=0) + at
            drop = M.sphere(1, 64).scale((1.1, 0.55 + 0.2 * len(spots), 0.45)).translate((x, y, 0))
            put(f"Tab/{name}/Solder/{pole}", drop ^ box(-1e3, 1e3, -1e3, 1e3, 0, 9), tilt=False)


def bought():
    """Parts of the Page Turner model, each in a frame that suits this keyboard."""
    source = glb.read(OUT / "page-turner-blend.glb")

    # Shield up. Keep the drawing's 0.003 mm offset at the rear of the module.
    module = source["XIAO board"]
    shift = (leaded.centre(module)[0], 0.003 - module[0][:, 1].max(), module[0][:, 2].min())
    xiao = {n: (source[n][0] * (-1, 1, -1) + shift, source[n][1]) for n in leaded.XIAO}
    # Opening down, z from the solder side of the tabs.
    shift = (*-leaded.centre(source["CR2032 positive case"])[:2], 3.61)
    cell = {n: (q + shift, f) for n, (q, f) in source.items() if n.startswith("CR2032")}
    holder = dict(zip(("Body", "fine/Contacts"), (q.rotate((180, 0, 0)) for q in leaded.cell_holder())))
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
    # Simplifying the deck can move the seating faces into the base.
    put(f"{side}/Deck", a["deck"])
    for name, part in (("Base", "base"), ("Knob", "button")):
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
        named[w["from"]], named[w["to"]] = w["points"][0], w["points"][-1]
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
        if r and n in ("5V", "GND"):  # one more for right-port
            wire(f"{side}/Stub/{n} 2", [p + (0, 0.4, 0) for p in q], tilt=False)
            q = [p - (0, 0.4, 0) for p in q]
        wire(f"{side}/Stub/{n}", q, tilt=False)
        put(f"{side}/Stub joint/{n}", blob(a - (0, 0, 0.25), 1.5 if abs(s) == 1 else 0.9), tilt=False)
    # Each wire ends in a joint that has its name. On the bench the XIAO and the switch lie in the base behind.
    between = lambda w: w["from"].startswith("part") and w["to"].startswith("part")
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
            ways = {"B5": ((0, 0, 9), (0, 0, 10)), "G": ((0, -5, 5), (0, -4, 4)), "A5": ((0, -6, 4), (0, -4, -2)), "V": ((0, -14, 4), (0, -9, -2))}
            line = bend(route[0], *ways[name[5:]], route[-1])
        power_wire = group == side and not re.fullmatch(r"[SC]\d", name)
        if group == side:
            course(f"{side}/Wire/{name}/{step}", rounded(line), BOLD)
            # The left holders go in after the power wires, only with their own.
            early = side == "L" and power_wire and "holder" not in w["from"] + w["to"]
            plan(side, name, step, line, not early)
        else:
            wire(f"{group}/Wire/{name}/{step}", line)
        # Not those between two parts, which come later. Only two on the left run from one opening to the other.
        if power_wire and (not between(w) or (side, name, step) in (("L", "CELL+", "2"), ("L", "5V", "2"))):
            laid(w, line)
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
            wire(f"L/Lead/{name}", way, BOLD)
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


def port(xiao, wires):
    """right-port from KiCad, its six parts, and the outlet with its four wires. In the frame of the desk."""
    board, bodies, _ = outlet.carrier()
    put("Port/Board", board, tilt=False)
    low, top = outlet.BOTTOM, outlet.TOP
    j1 = ("D12", "D4", "D5", "5V", "G")
    # Routes use hundredths of a mm in the tilted frame and end 0.40 above each hole.
    for ref, prefix, labels, end in (("J1", "right-port ", j1, -1), ("J2", "outlet ", ("A5", "V", "B5", "G"), 0)):
        for p, n in zip(outlet.PCB.parts[ref].pads, labels, strict=True):
            assert math.dist(desk(wires[prefix + n][end]), (p.x, p.y, top + 0.40)) < 0.01, (ref, n)
    for ref, f in outlet.PCB.parts.items():
        for p in f.pads:
            x, y, w, hole = p.x, p.y, p.w, p.drill[0]
            ring = box(-w / 2, w / 2, -w / 2, w / 2, 0, 0.03) if p.shape == "rect" else cyl(0, 0, w / 2, 0, 0.03)
            ring = ring.rotate((0, 0, p.turn)) - cyl(0, 0, hole / 2, -1, 1)
            put(f"Port/fine/Pad {ref} {p.number}", ring.translate((x, y, top)) + ring.translate((x, y, low - 0.03)), tilt=False)
            if ref.startswith("J"):
                solder = outlet.wire_joint(p)
            else:
                solder = M.cylinder(0.27, 0.45, w / 2 - 0.08, 32).translate((x, y, low - 0.30))
            put(f"Port/Joint/{ref} {p.number}", solder, tilt=False)

    for p, n in zip(outlet.PCB.parts["J1"].pads, j1):
        x, y = p.x, p.y
        way = [(x, y, top), (x, y, top + 2), (x + 1, y + 5, top + 3), (x + 4, y + 14, top + 3)]
        wire(f"Port/End/{n}", way, tilt=False)
        # Reach/: the XIAO behind the board, and the same wires all the way.
        side, up = {"D12": (-1.09, 3.81), "D4": (-1, -2.54), "D5": (-1, -5.08), "5V": (1, 7.62), "G": (1, 5.08)}[n]
        a = (REACH[0] + 8.2 * side, REACH[1] - 10.475 + up, 3)
        # 5V and G have to cross. They do so close to the XIAO and at a right angle.
        way = bend(a, (side * {"5V": 5, "G": 20}.get(n, 14), -4, 6), (0, 14, 12), (x, y, top + 0.4))
        wire(f"Reach/Wire/{n}", way, tilt=False)
        routes[f"Reach/Wire/{n}"]["points"].append(joint(f"Port/Joint/J1 {p.number}"))
        put(f"Reach/Joint/{n}", blob(a, 1.5 if abs(side) == 1 else 0.9), tilt=False)
    controller("Reach/XIAO", xiao, *REACH, 2.72, plus=True)

    def add(ref, body, leads, ring=None):
        for name, solid in (("Body", body), ("Leads", leads), ("Ring", ring)):
            if solid:
                put(f"Port/{ref}/{name}", outlet.PCB.parts[ref].place(solid), tilt=False)

    for ref in ("D21", "D22", "R1", "R2"):
        f = outlet.PCB.parts[ref]
        a, b = ((p.u, p.v, top) for p in f.pads)
        x, X, y, Y = f.fab[0]
        size = X - x, Y - y
        leads, body, ring = leaded.axial(a, b, *size, lead=0.5, ring=0.5 if ref[0] == "D" else None, deep=3.4)
        if ref[0] == "R":
            z = top + size[1] / 2
            bands = [(x + v, a[1], z) for v in (0.5, 1.1, 1.7, 2.3, 3.0)]
            ring = union([leaded.between(p, (p[0] + 0.3, p[1], z), size[1] + 0.06, segments=32) for p in bands])
        add(ref, body, leads, ring)
    relay = outlet.PCB.parts["K1"]
    x, X, y, Y = relay.fab[0]
    legs, Z = [], bodies["K1"].bounding_box()[5]
    for p in relay.pads:
        a, b = p.u, p.v
        s = 1 if a > (x + X) / 2 else -1
        edge = X if s > 0 else x
        legs.append(box(*sorted((edge - s * 0.1, a + s * 0.12)), b - 0.55, b + 0.55, top + 1.55, top + 1.8))
        legs.append(box(a - 0.12, a + 0.12, b - 0.55, b + 0.55, top + 0.6, top + 1.8) + box(a - 0.12, a + 0.12, b - 0.25, b + 0.25, top - 3, top + 0.7))
    dot = cyl(X - 1, y + 1 if relay.pads[0].v < (y + Y) / 2 else Y - 1, 0.45, Z, Z + 0.03)
    body = loft([(rr(x, X, y, Y, 0.1), top + 0.3), (rr(x, X, y, Y, 0.1), top + 1.7), (rr(x + 0.3, X - 0.3, y + 0.3, Y - 0.3, 0.1), Z)])
    add("K1", body, union(legs), dot)
    fuse_part = outlet.PCB.parts["F1"]
    x, X, y, Y = fuse_part.fab[0]
    lead = [leaded.wire([(p.u, p.v, top - 3), (p.u, p.v, top + 1.5), (x + 0.3, p.v, top + 1.5)], 0.5) for p in fuse_part.pads]
    add("F1", fuse().rotate((90, 0, 0)).rotate((0, 0, 90)).translate((X - 3.7, (y + Y) / 2, top + 1.5)), union(lead))

    breakout = outlet.breakout()
    wings = breakout.pop("wings")
    for name, q in breakout.items():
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
    # The finished board thickness includes the lands that rest on the ledge.
    underside, face = wings.bounding_box()[2::3]
    for lands, z in ((below, underside), (above, face - 0.04)):
        for n, x, wide in (land.split() for land in lands.split(", ")):
            x, d = outlet.X + float(x), float(wide) / 2
            pad = box(x - d, x + d, edge + 0.4, edge + 2.1, z, z + 0.04)
            wings -= pad
            put(f"Outlet/fine/Pad {n}", pad, tilt=False)
    put("Outlet/Wings", wings, tilt=False)
    for n, x, z in (("A5", 10.24, 3.525), ("V", 8.65, 3.525), ("B5", 11.68, 5.125), ("G", 16.12, 5.125)):
        put(f"Outlet/Joint/{n}", M.sphere(0.5, 20).scale((1, 1.3, 0.6)), (x, edge + 0.8, z), tilt=False)

    # For A5 and V turn only the 4396 over. All nine wires meet the front of right-port.
    for name, (points, faces) in list(parts.items()):
        if name.startswith("Outlet/"):
            upside = points * (-1, 1, -1) + (2 * (RIGHT + outlet.X), 0, underside + face)
            parts[name.replace("Outlet/", "Under/")] = upside, faces

    for p, n in zip(outlet.PCB.parts["J2"].pads, ("A5", "V", "B5", "G"), strict=True):
        path = routes[f"Port/Wire/4396 {n}/1"]["points"]
        path.reverse()
        path.insert(0, joint(f"Outlet/Joint/{n}"))
        path.append(joint(f"Port/Joint/J2 {p.number}"))
        if n in ("A5", "V"):
            a = np.array(joint(f"Under/Joint/{n}")) - [RIGHT, 0, 0]
            b = np.array(path[-1]) - [RIGHT, 0, 0]
            loop = bend(a, (0, 0, 9) if n == "A5" else (0, -13, 2), (0, -6, 4), b)
            wire(f"Under/Wire/4396 {n}/1", loop, tilt=False)

    # Letters of both sides, by way of KiCad.
    for name, mesh in zip(("front", "back"), outlet.PCB.letters(OUT / "right-port.stl", low)):
        put(f"Port/fine/Letters {name}", mesh, tilt=False)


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
    copy("Port/Board", "right-port/Board", 40, -26)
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
        wire(f"Loose/EG1218 wires/{name}", [a, (x, y - 4, z + 0.6), (x, y - 11, z)], tilt=False)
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


# Under each half, in mm from its outer side and from its front: the middle of the ring for a magnetic stand, and five feet.
RING = {"L": (67, 55), "R": (79, 57)}
FEET = [(6, 29), (6, 89), (37, 6), (-6, 6), (-6, 89)]  # negative: from the inner side
TILT = 20  # of the stand in the drawing


def cable(name, points, plugs):
    """A USB-C cable along the points, with a plug at the first and at the last one: the way it points."""
    points = [np.array(p, float) for p in points]
    for i, (at, way) in enumerate(zip((points[0], points[-1]), plugs), 1):
        grip = box(-5.8, 5.8, 0, 19, -2.9, 2.9) + leaded.between((0, 18, 0), (0, 27, 0), 5, 3.8, 24)
        nose = box(-4.15, 4.15, -0.9, 0, -1.25, 1.25)
        put(f"{name}/Plug {i}", (grip + nose).rotate((0, 0, way)).translate(tuple(at)), tilt=False)
        a = math.radians(way)
        points[0 if i == 1 else -1] = at + 26 * np.array((-math.sin(a), math.cos(a), 0))
    put(f"{name}/Cable", tube(rounded(points, 14), 3.4, 16), tilt=False)


def use():
    """Around the finished keyboard. The ports are where web_model.py has them."""
    for side in "LR":
        base = parts[f"{side}/Base"][0] - [RIGHT if side == "R" else 0, 0, 0]
        (x0, y0, _), (x1, _, _) = base.min(0), base.max(0)
        outer, inner = (x1, x0) if side == "R" else (x0, x1)
        way = np.sign(inner - outer)
        x, y = outer + way * RING[side][0], y0 + RING[side][1]
        # Closes the gaps between the rear keycaps, or a plug behind them would show through as black dots.
        put(f"{side}/Use/Gaps", box(x0 + 2, x1 - 2, 93.2, 93.8, 9, 17), tilt=False)
        # What touches is 0.01 mm apart, more than the model is rounded.
        ring = M.cylinder(0.59, 28, 28, 96) - M.cylinder(1, 23, 23, 96).translate((0, 0, -0.2))
        put(f"{side}/Use/Ring", ring, (x, y, -0.6), tilt=False)
        put(f"{side}/Use/Ring middle", M.cylinder(0.05, 0.9, 0.9, 32), (x, y, -0.05), tilt=False)
        for i, (a, b) in enumerate(FEET, 1):
            put(f"{side}/Use/Foot/{i}", M.cylinder(1.99, 3, 3, 48), ((outer if a > 0 else inner) + way * a, y0 + b, -2), tilt=False)
        # The head touches the ring of a half that is turned round the middle of the ring.
        head = (M.cylinder(5.99, 29, 29, 96).translate((0, 0, -6.6)) + M.cylinder(8, 6, 6, 48).translate((0, 0, -14))).rotate((0, -way * TILT, 0))
        ball = np.array((way * math.sin(math.radians(TILT)) * 19, 0, -19 * math.cos(math.radians(TILT))))
        for part, q in (("Head", head), ("Ball", M.sphere(9, 64).translate(tuple(ball))),
                        ("Foot", M.cylinder(30, 6, 6, 48).translate((ball[0], 0, -52)) + M.cylinder(5, 42, 42, 96).translate((ball[0], 0, -57)))):
            put(f"{side}/Use/Stand/{part}", q, (x, y, 0), tilt=False)
    outer, inner, left = (RIGHT + 155.99, 94.7, 3.87), (RIGHT + 11, 94.7, 4.32), (10.85, 94.7, 3.87)
    low = 1.75  # the cables lie on the desk
    cable("Use/To the computer", [outer, (outer[0], 150, low), (345, 150, low), (345, 235, low), (302, 235, 6)], (0, -90))
    cable("Use/Between the halves", [inner, (inner[0], 142, low), (left[0], 142, low), left], (0, 0))

    def plate(x0, x1, y0, y1, z0, z1, r):
        return m.CrossSection([rr(x0, x1, y0, y1, r)]).extrude(z1 - z0).translate((0, 0, z0))

    put("Use/Computer/Body", plate(0, 302, 175, 385, 0, 10, 8), tilt=False)
    put("Use/Computer/Keys", plate(18, 284, 262, 365, 9.95, 10.4, 3), tilt=False)
    put("Use/Computer/Pad", plate(101, 201, 184, 250, 9.95, 10.1, 3), tilt=False)
    screen = plate(0, 302, 0, 205, 0, 5, 8) + plate(8, 294, 8, 197, 4.9, 5.2, 3)
    put("Use/Computer/Screen", screen.rotate((105, 0, 0)).translate((0, 385, 11)), tilt=False)


Y0 = 94.525  # rear face of the case in the frame of the keys
SWITCH = {}
# The wires at each holder and where they lead, in mm from its middle: + or -, the wire and what tells two of a kind apart.
TABS = {
    "R1": {"+ BT1": (-18.5, -5.2), "- GND 2": (15, -10.5), "- GND 3": (-21, 2)},
    "R2": {"+ BT2": (-20, 8), "- GND 1": (-7, 13), "- GND 2": (-21, -5)},
    "L1": {"+ BT1": (17.3, -5.2), "- GND 3": (3, -14), "- GND 4": (21, 5)},
    "L2": {"+ BT2": (11, -14), "- GND 4": (-21, 5), "- GND 5": (3, -13)},
}
SHORT = json.loads((HERE / "key-names.json").read_text())


def save_routes(wires):
    """Join the final leg before checking both endpoints against their solder joints."""
    for w in reversed(wires):
        side, net, step = w["half"], w["wire"], int(w["step"])
        key = f"{side}/Wire/{net}/"
        if key + str(step) not in routes:
            continue
        points = routes[key + str(step)]["points"]
        # The final leg between both striped diode leads still belongs to joint 1.
        if w["from"] == w["to"]:
            routes[key + str(step - 1)]["points"].extend(points[1:])
            del routes[key + str(step)]
            continue
        for end, pad in ((0, w["from"]), (-1, w["to"])):
            if pad.startswith(("XIAO ", "switch ")):
                name = side + "/Back/Joint/" + pad.replace(" ", "/", 1)
            elif pad.startswith(("part ", "holder ")):
                name = side + "/Joint/" + pad.replace(" ", "/", 1)
            else:
                name = key.replace("/Wire/", "/Joint/") + str(step - int(end == 0))
            anchor = joint(name)
            assert math.dist(points[end], anchor) < 0.01, (key, step, name)
            points[end] = anchor
    (OUT / "split-keyboard.routes.json").write_text(json.dumps(routes, separators=(",", ":")))


def main():
    pins = [cyl(x, y, 0.45, -3, 0) for x, y in ((-5.9, 0), (-3.8, 5))]
    SWITCH["Housing"] = caps.islet().simplify(0.05) + post(0, 0)
    SWITCH["Stem"] = cyl(0, 0, 3.16, 4.6, 6.1) + box(-2, 2, -0.57, 0.57, 6, 8.62) + box(-0.57, 0.57, -2, 2, 6, 8.62)
    SWITCH["Pins"] = union(pins)
    with (HERE / "wires.csv").open() as f:
        wires = list(csv.DictReader(f))
    for w in wires:
        w["points"] = [tuple(map(float, p.split())) for p in w["route"].split("; ")]
    with (HERE / "diodes.csv").open() as f:
        diodes = {d["key"]: d for d in csv.DictReader(f)}
    assert len(diodes) == 62
    xiao, holder, cell = bought()
    for side in "LR":
        half(side, [w for w in wires if w["half"] == side and not w["to"].startswith("J1 ")], diodes, xiao, holder, cell)
    port(xiao, {w["wire"]: w["points"] for w in wires if w["half"] == "R"})
    behind("L")
    behind("R")
    bare(diodes)
    tools()
    tabs(holder)
    loose(xiao)
    use()
    glb.write(OUT / "split-keyboard.glb", parts)
    save_routes(wires)
    print(len(parts), "parts", round(sum(len(t) for _, t in parts.values()) / 1e3), "k triangles")


if __name__ == "__main__":
    main()
