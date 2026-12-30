"""Kailh Islet CPG1353S01D01-07 in mm. For the Split Keyboard. The same as rust/cad/src/switch.rs.

Viewed from the keys, plate seat at +2.20, the two flat terminals at the left.
Dimensions without a callout (rounds, retaining tabs, internal contact) follow the drawing's sections.
"""
from functools import cache
from math import atan2, degrees, hypot

from common.cad import C, M, box, prism, union

SEAT, HEIGHT = 2.20, 8.60
PINS = ((-3.80, 5.00), (-5.90, 0.00))  # pad 1, pad 2
PEG = 2.40
SIDES = 16


def disc(radius, z, top, end=None):
    return M.cylinder(top - z, radius, end or radius, SIDES).translate((0, 0, z))


def rounded(half, r):
    w = 2 * (half - r)
    return C.square((w, w), True).offset(r, quality=8)


@cache
def skirt():
    # The four shoulders carry the plate. The two spring catches sit under it.
    rim = rounded(7.50, 1.05) - C.square((16, 5), True) - C.square((10, 16), True)
    case = prism(rounded(6.975, 0.95), 0, 3.0) + prism(rim, SEAT, 3.0)
    for sign in (-1, 1):
        tab = box(-1.1, 1.1, 6.75, 7.25, 0.70, 0.85)
        tab = (tab + box(-1.1, 1.1, 6.75, 6.975, 0.18, 0.20)).hull()
        case += tab.scale((1, sign, 1))
    # LED window opposite the contacts and clearance for the moving barrel.
    case -= box(3.53, 6.33, -2.75, 2.75, -1, 4)
    return case - disc(3.40, 0.5, 4) - clips()


@cache
def peg():
    return M.revolve(C([[(0, -3.3), (1.70, -3.3), (PEG, -2.50), (PEG, 0), (0, 0)]]), SIDES)


@cache
def clips():
    arms = []
    for x in (-2.25, 2.25):
        arm = box(x - 0.90, x + 0.90, 6.64, 6.975, 2.05, 3.0)
        arm -= box(x - 0.57, x + 0.57, 6.6, 7.1, 2.25, 2.81)
        arms.extend([arm, arm.mirror((0, 1, 0))])
    return union(arms)


@cache
def cover():
    lo = prism(rounded(6.90, 0.85), 3.0, 3.80)
    top = prism(rounded(6.23, 0.40), 5.29, 5.30)
    shell = (lo + top).hull() + disc(4.10, 5.30, 5.70, 3.86)
    shell -= box(-6.05, 6.05, -5.85, 5.85, 2, 4.45)
    return (shell - disc(3.38, 4, 6)) + clips()


@cache
def wall():
    # Posts enter the 5.70 bore. The bearing face of the cap sits on the 6.50 rim.
    return disc(3.25, 5.0, HEIGHT) - disc(2.85, 4.9, HEIGHT + 0.1)


@cache
def cross():
    cross = box(-2, 2, -0.54, 0.54, 5, HEIGHT)
    # The cross is 1.08 between the narrow 1.30 grip ribs.
    for x in (-1.2, 1.2):
        cross += box(x - 0.13, x + 0.13, -0.65, 0.65, 5, 8.30)
    return cross + cross.rotate((0, 0, 90))


@cache
def stem():
    return disc(3.25, 4.65, 5) + wall() + cross()


@cache
def pins():
    contacts = []
    for (x, y), t in zip(PINS, (0.4, 0.2), strict=True):
        tip = box(-t / 2, t / 2, -0.15, 0.15, -3, -2.95)
        foot = box(-t / 2, t / 2, -0.4, 0.4, -2.40, -2.30)
        pin = (tip + foot).hull() + box(-t / 2, t / 2, -0.4, 0.4, -2.3, 0)
        contacts.append(pin.translate((x, y, 0)))
    # The stamped contact glints through the cover. No hidden spring or mechanism.
    contacts.append(box(-5.95, -5.55, -4.2, 4.8, 3.0, 3.6))
    contacts.append(box(-4.05, -3.65, 0.7, 5.4, 3.0, 3.5))
    return union(contacts)


@cache
def parts():
    raw = {"Base": skirt() + peg(), "Cover": cover(), "Stem": stem(), "Pins": pins()}
    return {name: q.as_original().simplify(0.001) for name, q in raw.items()}


@cache
def housing(turn=0):
    """Above the socket tray. The peg and terminals below it are checked separately."""
    return (skirt() + cover()).rotate((0, 0, turn))


def on_board(footprint, surface):
    # Different footprint orientations. Register both terminals against the drilled holes.
    pads = {p.number: p for p in footprint.pads if p.number}
    p = pads["2"]
    turn = round(degrees(atan2(footprint.y - p.y, footprint.x - p.x)) / 90) * 90
    for (x, y), p in zip(PINS, (pads["1"], pads["2"]), strict=True):
        for _ in range((turn % 360) // 90):
            x, y = -y, x
        assert hypot(x + footprint.x - p.x, y + footprint.y - p.y) < 1e-5
        assert min(p.drill) >= 1.20
    return {name: q.rotate((0, 0, turn)).translate((footprint.x, footprint.y, surface))
            for name, q in parts().items()}
