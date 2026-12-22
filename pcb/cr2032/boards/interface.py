"""Shared board geometry in mm. +Y toward USB, +Z toward caps, center between keys."""

from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/cr2032/boards"
CASES = ("H4", "H2", "V4", "V2", "F4", "F2")
THICKNESS = 2.4
SHELL = (44, 37.5, 20.8)
SCREWS = ((-13.3, 10.85), (13.3, -10.85))
TOWER = 6.9
RADIUS = 3.85
PITCH = 19.9
PORT = 17.23
SLIDE = (11.65, 13.15)
RADIO = (0, -10.85)
SUPPORTS = ((-17.75, -9.6), (-17.75, 4.7), (17.75, -6.95), (17.75, 4.8))


def outline(radius=RADIUS):
    """20 straight segments. 45-degree shoulders clear each nut tower."""
    x, y = SCREWS[1]
    r = radius
    s = round((2**0.5 - 1) * r + 0.001, 3)
    corner = [
        (x - r, -15.4),
        (x - r, y + s),
        (x - s, y + r),
        (x + s, y + r),
        (x + r, y + s),
        (18.8, y + s),
        (18.8, 12.75),
        (16.15, 15.40),
    ]
    tab = [(5.5, 15.4), (5.05, 16.52), (-5.05, 16.52), (-5.50, 15.4)]
    return [
        (round(x, 3), round(y, 3))
        for x, y in corner + tab + [(-x, -y) for x, y in corner]
    ]


def board(name):
    if name not in CASES:
        raise ValueError(name)
    return WORK / name / "page-turner.kicad_pcb"


def positions(name="H4"):
    """All component and probe centers from a generated board, angles in CAD axes."""
    import sexpdata

    def tagged(node, tag):
        return (item for item in node if isinstance(item, list) and str(item[0]) == tag)

    parts = {}
    for fp in tagged(sexpdata.loads(board(name).read_text()), "footprint"):
        name = next(p[2] for p in tagged(fp, "property") if p[1] == "Reference")
        _, x, y, *rot = next(tagged(fp, "at"))
        parts[name] = (round(x - 100, 6), round(y - 100, 6), -(rot or [0])[0])
    return parts


def drills():
    """XY centers, width, depth of the two keys, slider guides and USB slots."""
    for sign in (-1, 1):
        yield (sign * PITCH / 2, 0, 5.1, 5.1)
        yield (sign * (PITCH / 2 - 3.8), sign * 5, 1.3, 1.3)
        yield (sign * (PITCH / 2 - 5.9), 0, 1.3, 1.3)
        yield (SLIDE[0] + sign * 1.5, SLIDE[1] + 0.33, 0.9, 0.9)
        yield (sign * 4.32, PORT - 2.1, 0.6, 1.8)
        yield (sign * 4.32, PORT - 6.1, 0.6, 1.4)
