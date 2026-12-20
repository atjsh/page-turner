"""Shared mechanical datums. +Y is the USB edge, +Z points toward the caps."""
THICKNESS = 2.4
TOP = -1.2
BOTTOM = TOP - THICKNESS
PORT = 16.73
AXIS = BOTTOM - 1.68
SLIDE = (11.65, 12.65)
RADIO = (0, -10.35)
PITCH = 19.9
SCREWS = [(-13.3, 10.85), (13.3, -10.85)]


def outline(m):
    """Planar blank with two open nut clearances and the USB anchor extension."""
    def rect(w, h, r, x=0, y=0):
        return m.CrossSection.square([w-2*r,h-2*r], True).offset(r, quality=32).translate([x,y])
    board = rect(37.6, 29.8, 3.15) + rect(10.8, 3.1, .42, 0, 14.47)
    for x, y in SCREWS:
        board -= m.CrossSection.circle(4.05, quality=64).translate([x, y])
        board -= m.CrossSection.square([8.1, 8], True).translate([x, y + (4 if y>0 else -4)])
        board -= m.CrossSection.square([8, 6], True).translate([x + (5 if x>0 else -5), y + (4 if y>0 else -4)])
    return board


def drills():
    for s in (-1, 1):
        yield (s*PITCH/2, 0, 5.1, 5.1)
        yield (s*(PITCH/2-3.8), s*5, 1.3, 1.3)
        yield (s*(PITCH/2-5.9), 0, 1.3, 1.3)
        yield (SLIDE[0]+s*1.5, SLIDE[1]+.33, .9, .9)
        yield (s*4.32, PORT-2.1, .6, 1.8)
        yield (s*4.32, PORT-6.1, .6, 1.4)
