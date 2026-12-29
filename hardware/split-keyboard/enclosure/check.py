"""Run python check.py [left|right] after case.py. Requires rustc, NumPy and manifold3d.

Test the released meshes, the level PCB, and assembly in the key and desk frames.
Error means one relative displacement of 0.30 mm, not a simultaneous stack.
"""

import sys

sys.dont_write_bytecode = True
import math
import subprocess
from itertools import combinations, pairwise
from pathlib import Path
from tempfile import TemporaryDirectory

import caps
import case
import covers
import numpy as np
import outlet
from common.cad import TOUCH, Group, overlap
from geometry import (
    HERE,
    C,
    D,
    F,
    H,
    S,
    U,
    box,
    btm,
    cyl,
    local,
    loft,
    read,
    rows,
    rr,
    socket,
    stab,
    union,
    world,
)

ERROR = 0.30
STEP = 0.002  # stop just short of bearing surfaces during insertion
STL = HERE / "stl"


def solids(r, wall_test):
    """Read each released STL and check the relaxed spring and the deflected spring separately."""
    a, bays = case.assemble(r, False)
    files = []
    prints = case.printed(r, a, bays)
    if r:
        # Check the shared print against the right inner door, including the screw seat.
        shift = case.cells[0][1] - case.cells[1][0]
        prints["left-door-2-x2"] = bays[0]["door"].translate((shift, 0, 0))
    for name, q in prints.items():
        path = STL / (name + ".stl")
        part = read(path)
        ref = world(q)
        assert part.status().name == "NoError" and len(part.decompose()) == 1, name
        # Individual 3201PA-F prints must fit one of the two minimum sizes.
        low, high = np.reshape(part.bounding_box(), (2, 3))
        w, d, h = sorted(high - low)
        assert w >= 5 or (w >= 2 and h >= 10), (name, w, d, h)
        bounds = np.subtract(ref.bounding_box(), part.bounding_box())
        assert max(abs(bounds)) < 2e-5, name
        delta = abs((ref - part).volume()) + abs((part - ref).volume())
        assert delta < 0.02, (name, delta)
        files.append(path)
    subprocess.run([wall_test, *files], check=True)
    width = (8.75 if r else 7.25) * U
    perimeter = case.wall(width)
    shape = rr(2.05, width - 2.05, 2.05, D - 2.05, 0.95)
    visible = box(0, width, 0, D, 0.42001, 4.3) - loft([(shape, 0), (shape, 5)])
    for state in ("free", "latched"):
        if state == "latched":
            a["deck"] = a["bare"] + union(
                [covers.hook(k, 0.20) for k in covers.blanks(r)]
            )
        assert (
            abs((perimeter - a["deck"]).volume()) < TOUCH
            and overlap(visible, a["deck"]) < TOUCH
        )
    print("1 mm continuous neck at z0.42–4.50. Wall and mesh checks passed.")
    for name in ("holder", "wire", "door", "coin", "screw"):
        a["door bolts" if name == "screw" else name] = union([b[name] for b in bays])
    a["lids"] = union([covers.lid(k) for k in covers.blanks(r)])
    a["controller"] = a.pop("inboard") + a.pop("inshell") + a.pop("inshield")
    a["switch"] = a.pop("eg") + a.pop("lever")
    if r:
        pcb, chips, tails = outlet.carrier()
        a["pcb"] = local(pcb)
        a["packages"] = local(union([*chips.values(), tails]))
        a["outlet"] = local(union(list(outlet.breakout().values())))
    return a, bays


def clearance(label, q, other, limit=0.0):
    """Nominal pass and remaining clearance after one adverse error."""
    v = q.min_gap(other, 8)
    print(f"{label:36} {v:8.5f} {v - ERROR:+8.5f} mm")
    assert v + 1e-5 >= limit, (label, v, limit)


def pilots(r, deck, bays):
    """Every M2 screw needs a free 1.6 mm core in the deck and nylon around its 1.7 mm hole."""

    def at(x, y, z, Z):
        ring = cyl(x, y, 1.35, z, Z) - cyl(x, y, 0.90, z - 1, Z + 1)
        return cyl(x, y, 0.80, z, Z), ring

    holes = [at(x, y, -1.55, 1.10) for x, y in case.BOSSES[r]]
    holes += [[btm(q) for q in at(*b["xy"], 3.25, 7.20)] for b in bays]
    for i, (core, ring) in enumerate(holes):
        solid = overlap(ring, deck) / ring.volume()
        assert overlap(core, deck) < TOUCH and solid > 0.9, ("pilot", i, solid)
    print(f"{len(holes)} screw pilots open and enclosed")


def assembled(r, a, bays):
    # Threads cut their pilots. Holder wires share their own contact pads.
    ignore = [{"screw", "deck"}, {"door bolts", "deck"}, {"wire", "holder"}]
    for i, j in combinations(a.keys() - {"bare"}, 2):
        if {i, j} in ignore:
            continue
        v = overlap(a[i], a[j])
        assert v < TOUCH, (i, j, v)
    for k in rows(r):
        if k["key"] == "cover":
            continue
        at = (float(k["stem_x"]), float(k["stem_y"]), 0)
        body = caps.islet(int(k["turn"])).translate(at)
        for name in a.keys() - {"bare"}:
            v = overlap(body, a[name])
            assert v < TOUCH, ("switch " + k["id"], name, v)
    pilots(r, a["deck"], bays)
    print("Clearances                             nominal   adverse")
    sockets = []
    for row in rows(r):
        k = row["key"]
        if k == "cover":
            continue
        x, y, turn = float(row["stem_x"]), float(row["stem_y"]), int(row["turn"])
        sockets.append(socket(x, y, turn, case.lift(r, k)))
    assert len(sockets) == (34 if r else 28)
    closest = min(x.min_gap(y, 1.0) for x, y in combinations(sockets, 2))
    print(
        f"Socket pair minimum                  {closest:8.5f} {closest - ERROR:+8.5f} mm"
    )
    assert closest >= ERROR
    if r:
        keys = {k["id"]: k for k in rows(r)}
        web = (
            min(float(keys[n]["stem_y"]) for n in ("R30", "R31"))
            - 7.5
            - float(keys["R40"]["stem_y"])
            - 10.07
        )
        assert web - ERROR >= 1.0
        print(f"Space to B/N deck web                {web:8.5f} {web - ERROR:+8.5f} mm")
    for first, second, limit in [
        ("socket", "base", 0.36),
        ("controller", "peg", 0.55),
        ("controller", "socket", 0.33),
        ("button", "switch", 0.31),
        ("switch", "deck", 0.33),
        ("stab", "base", 0.30),
        ("holder", "deck", 0.30),
        ("holder", "door", 0.35),
        ("power", "lids", 0),
        ("stab", "socket", 0.30),
        ("stab", "door", 0.34),
        ("screw", "socket", 1.9),
        ("door bolts", "coin", 1.8),
    ]:
        clearance(f"{first} to {second}", a[first], a[second], limit)
    for i, b in enumerate(bays):
        clearance(f"bay {i + 1} max holder to deck", b["high"], a["deck"], 0.30)
        clearance(f"bay {i + 1} max holder to door", b["high"], b["door"], 0.35)
    if r:
        for n, g in [("deck", 0.33), ("peg", 0.33), ("socket", 0.58)]:
            clearance("carrier parts to " + n, a["packages"], a[n], g)
        clearance("PCB to post", a["pcb"], a["peg"], 3.5)
        clearance("7 socket to 4396 tack", a["socket"], a["outlet"], 0.37)
        clearance(
            "corner cover to 4396",
            covers.lid(next(covers.blanks(r))),
            a["outlet"],
            6.94,
        )
        right = world(a["packages"]).bounding_box()[2] - 1.0
        print(
            f"Clipped tails to floor {right:.3f} mm, {right - ERROR:+.3f} after error"
        )
        assert right >= 0.339
    else:
        remaining = world(bays[0]["high"]).min_gap(world(a["power"]), 5.0) - 0.60
        print(
            f"Insulated holder to pack {remaining:.5f} mm, {remaining - ERROR:+.5f} after error"
        )
        assert remaining >= ERROR
        inner = a["power"] ^ box(75, 104, 2, 19, 4, 9)
        clearance("Left inner pack to cover", inner, a["lids"], 0.039)
    underside = world(a["controller"]).bounding_box()[2] - 1.0
    # Clip out the side wall at the board height, omitting the floor.
    xiao = world(a["controller"])
    side_wall = box(162, 167, 71, 93, 1.01, 3.0) if r else box(0, 4, 71, 93, 1.01, 3.0)
    clearance("XIAO side to base", xiao, world(a["base"]) ^ side_wall, 0.07)
    print(
        f"XIAO underside (before solder) {underside:.3f} mm, {underside - ERROR:+.3f} after error"
    )
    assert underside >= 0.119
    # Test both switch positions. The cable grip is 12.4 x 6.5, 0.12 back from the port.
    for x in [10.85, 8.75 * U - 10.85] if r else [10.85]:
        plug = box(x - 6.20, x + 6.20, F + 0.12, F + 18.12, 1.075, 7.575)
        clearance(f"USB {x:g} grip to rear", plug, world(a["base"]), 0.045)
        print(f"Grip to desk {plug.bounding_box()[2]:.3f} mm")
        for dx in (0, 2.5):
            moved = a["button"].translate((-dx if r else dx, 0, 0))
            assert (
                moved.min_gap(a["base"], 1) > 0.45
                and world(moved).min_gap(plug, 15) > 14
            )


def between(points, n):
    for a, b in pairwise(points):
        yield from np.linspace(a, b, n, endpoint=False)
    yield points[-1]


def path(name, poses, obstacles):
    still = Group(obstacles)
    for i, obj in enumerate(poses):
        hit = still.hit(obj)
        assert not hit, (name, i, hit, overlap(obj, still.all))
    print(f"{name}: {i + 1} poses clear", flush=True)


def lower(r, a, bays):
    pan = world(a["base"])

    def slide(label, q, points, extra=None):
        path(
            label,
            (world(q).translate(v) for v in between(points, 6)),
            {"pan": pan, **(extra or {})},
        )

    slide(
        "knob",
        a["button"],
        [(0, -4.25, 12), (0, -4.25, 0.1), (0, -0.7, 0.1), (0, 0, 0)],
    )
    slide(
        "EG1218", a["switch"], [(0, 0, 21), (0, 0, STEP)], {"knob": world(a["button"])}
    )
    x = -1 if r else 1
    slide(
        "XIAO",
        a["controller"],
        [(x, -3.15, 11), (x, -3.15, 2), (0, -3.15, 2), (0, -3.15, STEP), (0, 0, STEP)],
        {"switch": world(a["switch"])},
    )
    stock = ["base", "controller", "switch", "button"]
    if r:
        slide("4396", a["outlet"], [(0, -3.15, 11), (0, -3.15, STEP), (0, 0, STEP)])
        slide(
            "right-port",
            a["pcb"] + a["packages"],
            [
                (0, -0.75, 10),
                (0, -0.75, 4.5),
                (0, -0.32, 4.05),
                (0, -0.32, 0.8),
                (0, 0, STEP),
            ],
            {"4396": world(a["outlet"])},
        )
        stock += ["outlet", "pcb", "packages"]
    holders = union([b["high"] for b in bays])
    path(
        "inverted holders",
        (world(holders).translate((0, 0, z)) for z in np.linspace(-10, 0, 15)),
        {"deck": world(a["deck"])},
    )
    loaded = union(
        [holders, *[a[k] for k in ("deck", "power", "socket", "peg", "stab", "wire")]]
    )
    path(
        "loaded deck",
        (
            loaded.translate((0, 0, h))
            for h in (12, 8, 6, 4, 3, 2, 1, 0.6, 0.3, 0.1, STEP)
        ),
        {k: a[k] for k in stock},
    )
    # Distinguish play from intended bearing contact when a part starts off centre.
    shifts = np.vstack((np.eye(3), -np.eye(3))) * ERROR
    print("Contacts on a single 0.30 mm shift at the seat (+x +y +z -x -y -z)")
    for key, obj in [
        ("XIAO", world(a["controller"])),
        ("holders on deck", world(holders)),
        ("knob", world(a["button"])),
        ("deck", world(loaded)),
    ]:
        fixed = world(a["deck"]) if key == "holders on deck" else pan
        print(
            key,
            *[
                "hit" if overlap(obj.translate(v), fixed) > TOUCH else "-"
                for v in shifts
            ],
        )


def access(r, a, bays):
    for i, b in enumerate(bays):
        x = case.cells[r][i]
        area = box(x - 18, x + 18, -1, 31, -4, 16)
        stationary = (
            world(
                union(
                    [a[k] for k in ("base", "deck", "socket", "power", "stab", "wire")]
                )
            )
            ^ area
        )
        pivot = np.array([0, 25.35 + H * S / C, 1.36])
        door = world(b["door"]).translate(-pivot)
        # After removing the M2 screw, lower the door slightly before tipping the front.
        seq = [
            (0, 0, 0),
            (0, 0, 0.14),
            (8.5, 0, 0.14),
            (10, 1.6, 0.14),
            (10, 1.83, 0.25),
            (10, 2.1, 0.70),
            (10, 2.3, 3),
        ]
        poses = (
            door.rotate((angle, 0, 0)).translate(pivot - [0, d, z + STEP])
            for angle, d, z in between(seq, 8)
        )
        path(f"door {i + 1}", poses, {"shell": stationary, "holder": world(b["high"])})
        # Tip the negative edge first. Keep the projected centre fixed within the cradle.
        sign = 1 if x == 17.61 else -1
        edge = np.array([x - sign * 10, 13.30 + H * S / C, 6.86 - 4.35])
        disc = world(b["coin"]).translate(-edge)

        def tip(angle, dx, dz, disc=disc, sign=sign, edge=edge):
            theta = math.radians(angle)
            shift = 10 * (1 - math.cos(theta)) - 1.6 * math.sin(theta) + dx
            return disc.rotate((0, sign * angle, 0)).translate(
                edge + [sign * shift, 0, -dz - STEP]
            )

        phases = [(0, 0, 0), (30, 0, 0), (30, 0, 1), (30, 0.4, 3), (30, 1.2, 8)]
        path(
            f"cell {i + 1}",
            (tip(*v) for v in between(phases, 12)),
            {"shell": stationary, "holder": world(b["holder"])},
        )


def latches(r, a):
    blanks = list(covers.blanks(r))
    for rec in blanks:
        x, y = covers.axes(rec)[1]
        zone = covers.tr(rec, box(-4, covers.axes(rec)[-1] + 1, 0, 19.1, 2.65, 9.4))
        # Install R10 before R00 and L16 before L07.
        fixed = [a["bare"], a["stab"], a["power"]]
        fixed += [covers.hook(k, 0.20) for k in blanks if k != rec]
        fixed += [
            covers.lid(k)
            for k in blanks
            if k != rec and (rec["id"], k["id"]) not in (("R10", "R00"), ("L16", "L07"))
        ]
        still = union(fixed) ^ zone
        lid = covers.lid(rec)
        for d, h in between(
            [(3.1, 4), (3.1, 0), (2.36, 0), (1.7, 0), (0.45, 0), (0, 0)], 7
        ):
            flex = np.interp(d, [0, 0.45, 1.70, 2.36], [0.20, 0.46, 0.46, 0])
            q = lid.translate((-x * d, -y * d, h))
            assert (
                overlap(q, still) < TOUCH and overlap(q, covers.hook(rec, flex)) < TOUCH
            ), (rec["id"], d, h)
        print(rec["id"], "cover slide clear, 0.46 mm peak spring deflection")


def guides(r, a):
    # Pivot at the rear wire. Ignore the flexible clip nose only during insertion.
    body, stems, wire = stab(0, 0, parts=True)
    for k in (-12, 12):
        body -= box(k - 0.90, k + 0.90, -6.2, -5.463, -1, 1.10)
    unit = (body + stems + wire).translate((0, -7.97, -0.28))
    for row in rows(r):
        if float(row["span_u"]) not in (1.75, 2.25):
            continue
        mark = row["id"]
        x, y = float(row["stem_x"]), float(row["stem_y"])
        height = case.lowseat(r, row["key"])
        nearby = box(x - 17, x + 17, y - 22, y + 18, -9, 12)
        other = a["socket"]
        if mark == "L44":
            # The installed socket would block the wire. Insert the guide first.
            own = socket(x, y, 0, case.lift(False, "Space"))
            other -= own
            path(
                "left Space socket after guide",
                (own.translate((0, 0, z)) for z in np.linspace(-10, -STEP, 26)),
                {"deck": a["deck"] ^ nearby, "guide": a["stab"] ^ nearby},
            )
        # Waypoints (forward offset, lift, tilt) through the hook passage.
        # The initial 0.25 lift before appreciable translation is essential.
        seq = [(0, 0, 0), (0, 0.25, -2.5)]
        if height == 2.2:
            seq += [
                (-0.1, 0.25, -3.5),
                (-0.1, 0.25, -5.5),
                (-0.15, 0.25, -6),
                (-0.15, 0.25, -7),
                (-1.05, 0.25, -16),
                (-1.1, 0.3, -16),
                (-1.2, 0.3, -17),
                (-1.25, 0.35, -17),
                (-1.3, 0.35, -17.5),
                (-1.45, 0.5, -17.5),
                (-1.45, 0.5, -18),
                (-1.5, 0.55, -18),
                (-1.5, 0.6, -18.5),
            ]
        else:
            seq += [
                (-0.25, 0.25, -5),
                (-0.25, 0.25, -7),
                (-1.05, 0.25, -15),
                (-1.1, 0.3, -15),
                (-1.25, 0.3, -16.5),
                (-1.5, 0.55, -16.5),
                (-1.5, 0.6, -17),
                (-1.55, 0.65, -17),
                (-1.55, 0.7, -17.5),
            ]
            seq += {
                "L44": [
                    (-2.95, 2.10, -17.5),
                    (-3.05, 2.3, -18.5),
                    (-3.45, 2.9, -20.5),
                    (-3.85, 3.5, -22.5),
                    (-3.95, 3.7, -23.5),
                    (-3.95, 3.85, -25),
                    (-4, 3.9, -25),
                    (-4, 3.95, -25.5),
                ],
                "L20": [
                    (-3.4, 2.55, -17.5),
                    (-3.4, 2.6, -18),
                    (-3.95, 3.15, -18),
                    (-3.95, 3.95, -26),
                    (-4, 4, -26),
                    (-4, 4.05, -26.5),
                ],
                "R36": [
                    (-3.95, 3.1, -17.5),
                    (-3.95, 3.35, -20),
                    (-4, 3.4, -20),
                    (-4, 3.5, -21),
                ],
            }[mark]
        dy, dz, angle = seq[-1]
        seq.append((dy - 9 + dz, 9, angle))
        route = (
            unit.rotate((a0, 0, 0)).translate(
                (x, y + 7.97 + u, height - 1.92 + 0.03 + v)
            )
            for u, v, a0 in between(seq, 10)
        )
        path(
            mark + " stabiliser",
            route,
            {"deck": a["deck"] ^ nearby, "sockets": other ^ nearby},
        )


def check(r, wall_test):
    print("Right" if r else "Left", flush=True)
    a, bays = solids(r, wall_test)
    assembled(r, a, bays)
    lower(r, a, bays)
    access(r, a, bays)
    latches(r, a)
    guides(r, a)
    print("Nominal paths clear. Gauge the wire ends and the plug shoulder.")
    if r:
        print("Right Shift needs 3.46 mm free guide stroke for full travel with 0.409 mm take-up.")
    else:
        print("Install left Space stabiliser before the socket. Check return at both ends.")


if __name__ == "__main__":
    with TemporaryDirectory() as folder:
        exe = Path(folder) / "walls"
        subprocess.run(
            ["rustc", "--edition=2021", "-O", HERE / "walls.rs", "-o", exe], check=True
        )
        for side in sys.argv[1:] or ["left", "right"]:
            if side not in ("left", "right"):
                sys.exit("Use left or right")
            check(side == "right", exe)
