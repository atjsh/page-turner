"""Assembly interface shared by the closure tests and media. All lengths in mm."""

import math
import sys
from functools import cache
from pathlib import Path

import numpy as np
import sexpdata

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/cr2032/fit"
sys.path.insert(0, str(HERE.parent / "boards"))
sys.path.insert(0, str(ROOT / "pcb/single-cell/fit"))
import interface
import lift
import service as trial
from motion import a, box, cyl, exterior, s, shift, t

SCREWS = interface.SCREWS
SUPPORTS = interface.SUPPORTS
RADIO = interface.RADIO
PORT = interface.PORT
SLIDE = interface.SLIDE
PITCH = interface.PITCH
THICKNESS = interface.THICKNESS
TOP = -1.2
BOTTOM = -3.6
AXIS = BOTTOM - 1.68
BODY = trial.CASES[1]
M = t.M
md = t.md
FACE = trial.FACE
FLOOR = trial.seat_floor(BODY)


def drills():
    for x, y, w, h in s.L.drills():
        yield x, y + (0.5 if y > 9 else 0), w, h


def outline(m=md):
    return m.CrossSection([np.array(interface.outline())])


def blank(profile=None):
    profile = outline() if profile is None else profile
    solid = shift(profile.extrude(THICKNESS), z=BOTTOM)
    for x, y, w, h in drills():
        solid -= box(w, h, -5, 0, x, y, r=w / 2 - 0.0001)
    return solid


def tagged(node, key):
    return (p for p in node if isinstance(p, list) and str(p[0]) == key)


def at(node, key):
    return next(tagged(node, key))[1:]


def point(pos):
    return round(pos[0] - 100, 5), round(pos[1] - 100, 5)


def read_board(path):
    """Reject a stale outline or interface. Rebuild bodies at board placements."""
    root = sexpdata.loads(Path(path).read_text())
    assert abs(at(next(tagged(root, "general")), "thickness")[0] - THICKNESS) < 1e-5
    edges = set()
    for item in tagged(root, "gr_line"):
        if at(item, "layer")[0] == "Edge.Cuts":
            edges.add(frozenset([point(at(item, k)) for k in ("start", "end")]))
    pts = interface.outline()
    expected = {frozenset(p) for p in zip(pts, pts[1:] + pts[:1])}
    assert edges == expected, (path, edges - expected, expected - edges)
    pos = {}
    for fp in tagged(root, "footprint"):
        name = next(p[2] for p in tagged(fp, "property") if p[1] == "Reference")
        location = at(fp, "at")
        pos[name] = (*point(location), -location[2] if len(location) > 2 else 0)
    return pos


@cache
def original():
    trial.source()
    return s.build("squircle")


@cache
def common():
    fixed, base, _, disk = trial.shape("CR2032")
    rename = {
        "Plate": "Switch plate",
        "Cap 0": "Left plateau",
        "Cap 1": "Right plateau",
        "Insulation": "Cell insulation",
        "Pad": "Pressure pad",
    }
    items = {
        rename.get(k, k): v
        for k, v in (fixed | base).items()
        if k not in ("Sleeve", "Collar", "Base", "Nut 0", "Nut 1")
    }
    items["CR2032"] = disk
    items["Board"] = blank()
    return items


def fastener_parts(x, y, captive):
    bolt = a.screw(x, y)
    nut = a.nut(x, y)
    if not captive:
        return bolt, nut, None
    bolt = (
        (bolt ^ box(5, 5, -11, -8.36, x, y))
        + cyl(1.40, -8.37, -5.75, x, y)
        + cyl(2, -5.76, -3.56, x, y)
    )
    washer = cyl(4.20, -8.23, -7.98, x, y) - cyl(1.65, -9, -7, x, y)
    washer -= box(0.18, 2.2, -9, -7, x, y + 1.1)
    return bolt, shift(nut, z=0.80), washer


@cache
def body():
    return exterior(BODY)["Body"][0]


def structure(axes=SCREWS, diameter=interface.TOWER, captive=False, supports=SUPPORTS):
    shell = body()
    upper = shell ^ s.slab(s.guide, 6)
    collar = shell ^ s.slab(s.split, s.guide)
    lid = shell ^ s.slab(-20, s.split)
    parts = {}
    for i, (x, y) in enumerate(axes):
        tower = cyl(diameter, -7.2, TOP, x, y)
        length = 16.3 - abs(y) - diameter * 0.34
        tower += box(
            2.1, length, s.guide + 0.12, -1.35, x, math.copysign(16.3 - length / 2, y)
        )
        upper += tower
        upper -= a.hexagon(4.4, -5.28 if captive else -6.08, 3, x, y) + cyl(
            2.5, -8, -5, x, y
        )
        collar -= cyl(diameter + 0.61, -16, 0, x, y)
        lid += cyl(diameter, s.split - 0.025, -7.20, x, y)
        lid -= a.seat_cut(x, y)
        bolt, nut, washer = fastener_parts(x, y, captive)
        if captive:
            lid -= cyl(4.4, -8.23, -7, x, y)
            parts[f"Retainer {i}"] = washer
        parts[f"M2 screw {i}"] = bolt
        parts[f"M2 nut {i}"] = nut
    for x, y in supports:
        lid += cyl(1.75, s.split - 0.25, BOTTOM - s.support_gap, x, y)
    lid -= cyl(15.8, FLOOR, s.split + 0.1)
    for start, end in [(25, 58), (122, 146), (224, 249), (291, 347)]:
        lid += a.sector(10.43, 11.55, start, end, s.split - 0.04, 1.24)
    for sign in (-1, 1):
        lid += box(5.6, 1.1, s.split - 0.04, -7.275, 0, sign * 10.85, r=0.15)
    return {**parts, "Sleeve": upper, "Collar": collar, "Base": lid}


def reposition(items, path):
    pos = read_board(path)
    fixed = {
        "SW1": (PITCH / 2, 0),
        "SW2": (-PITCH / 2, 0),
        "SW3": SLIDE,
        "U1": RADIO,
        "J1": (0, PORT - 6.675),
    }
    for name, xy in fixed.items():
        assert math.dist(pos[name][:2], xy) < 1e-3 and pos[name][2] == 0, (
            name,
            pos[name],
            xy,
        )
    required = {k for k in common() if k[0] in "CURQD" and k[1:].isdigit()} | {
        "BT1",
        "BT2",
    }
    assert required | set(fixed) == {k for k in pos if not k.startswith("TP")}, (
        pos.keys()
    )
    expected = {k: (xx, yy) for k, xx, yy in s.placements()}
    for name in sorted(required):
        x, y, angle = pos[name]
        solid = items[name]
        if name in ("BT1", "BT2"):
            assert math.dist((x, y), expected[name]) < 0.001 and angle == (
                30 if name == "BT1" else 0
            )
            continue
        x0, y0, _, x1, y1, _ = solid.bounding_box()
        solid = shift(solid, -(x0 + x1) / 2, -(y0 + y1) / 2)
        items[name] = shift(solid.rotate([0, 0, angle]), x, y)


def strip(items):
    f, disk, strap, ends = lift.model("CR2032", render=True)
    items["Lift strip"] = strap + ends[0]
    items["CR2032"] = disk
    items["BT2"] = f["BT2"]
    z = disk.bounding_box()[2]
    pad = items["Pressure pad"] ^ box(20, 20, -20, z)
    items["Pressure pad"] = pad - box(9, 4.8, z - 0.10, z + 0.10, 6.15, 1.20)


def build(board_path=None, *, pull=False, captive=False):
    """Return {Rev C part name: (Manifold solid, material)}. None means a fit gauge."""
    items = common().copy()
    if board_path is not None:
        reposition(items, board_path)
    items.update(structure(captive=captive))
    if pull:
        strip(items)
    colors = {k: v[1] for k, v in original().items()}
    colors.update(
        {"Retainer 0": "nickel", "Retainer 1": "nickel", "Lift strip": "amber"}
    )
    return {k: (solid, colors[k]) for k, solid in items.items()}
