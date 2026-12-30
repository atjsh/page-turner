"""Run python check.py [left|right] after case.py. Requires rustc, NumPy and manifold3d.

Test the released meshes, the level PCB, and assembly in the key and desk frames.
Error means one relative displacement of 0.30 mm, not a simultaneous stack.
"""

import sys

sys.dont_write_bytecode = True
import csv
import json
import math
import subprocess
from itertools import combinations, pairwise
from pathlib import Path
from tempfile import TemporaryDirectory

import case
import covers
import fittings as f
import manifold3d as m
import numpy as np
import outlet
from common import switch
from common.cad import TOUCH, Group, overlap, prism
from common.components import wire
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


def post_walls(deck, bay):
    # In the desk frame each post is prismatic between successive horizontal
    # faces. Clip away the tilted deck steps before testing each distinct slice.
    post = deck ^ world(bay["post"])
    levels = np.unique(post.to_mesh().vert_properties[:, 2].round(4))
    for low, high in pairwise(levels):
        face = post.slice(float(low + high) / 2).simplify(0.0001)
        # Open by 1.00 mm. A miter limit above 2 preserves the 60° nut corners.
        core = face.offset(-0.50, m.JoinType.Miter, 3)
        loss = (face - core.offset(0.50, m.JoinType.Miter, 3)).area()
        assert loss < TOUCH, ("thin door post", bay["xy"], low, high, loss)


def spring_thickness(r, deck, beam):
    """Cut each printed beam at its centreline, 4 mm behind the nose."""
    for rec in covers.blanks(r):
        (x, y), (a, b), (c, d), _ = covers.axes(rec)
        u = covers.offsets(rec)[0] + 4
        xy = x + a * u + c * 2.80, y + b * u + d * 2.80
        hits = deck.ray_cast((*xy, 5.50), (*xy, 7.50))
        assert len(hits) == 2, rec["id"]
        thickness = 2 * (hits[1].distance - hits[0].distance)
        assert abs(thickness - beam) < 1e-5, (rec["id"], thickness, beam)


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
        # Every print must fit one of the two minimum sizes.
        low, high = np.reshape(part.bounding_box(), (2, 3))
        w, d, h = sorted(high - low)
        assert w >= 5 or (w >= 2 and h >= 10), (name, w, d, h)
        bounds = np.subtract(ref.bounding_box(), part.bounding_box())
        assert max(abs(bounds)) < 2e-5, name
        delta = abs((ref - part).volume()) + abs((part - ref).volume())
        assert delta < 0.02, (name, delta)
        kind = name.partition("-")[2]
        if kind in covers.BEAMS:
            spring_thickness(r, local(part), covers.BEAMS[kind])
            for bay in bays:
                post_walls(part, bay)
            print("Both door posts pass the 1.00 mm horizontal section check.")
        files.append(path)
    subprocess.run([wall_test, *files], check=True)
    width = (8.75 if r else 7.25) * U
    perimeter = case.wall(width)
    shape = rr(2.05, width - 2.05, 2.05, D - 2.05, 0.95)
    visible = box(0, width, 0, D, 0.42001, 4.3) - loft([(shape, 0), (shape, 5)])
    for state in ("free", "latched"):
        if state == "latched":
            a["deck"] = case.with_hooks(r, a["bare"], 0.20)
        assert (
            abs((perimeter - a["deck"]).volume()) < TOUCH
            and overlap(visible, a["deck"]) < TOUCH
        )
    print("1 mm continuous neck at z0.42–4.50. Wall and mesh checks passed.")
    for name in ("holder", "wire", "door", "coin", "screw"):
        a["door bolts" if name == "screw" else name] = union([b[name] for b in bays])
    a["door nuts"] = union([b["nut"] for b in bays])
    a["lids"] = union([covers.lid(k) for k in covers.blanks(r)])
    a["controller"] = a.pop("inboard") + a.pop("inshell") + a.pop("inshield")
    a["switch"] = a.pop("eg") + a.pop("lever")
    pcb, chips, tails = outlet.carrier(r)
    a["pcb"] = local(pcb)
    a["packages"] = local(union([*chips.values(), tails]))
    if r:
        a["outlet"] = local(union(list(outlet.breakout().values())))
    return a, bays


def clearance(label, q, other, limit=0.0):
    """Nominal pass and remaining clearance after one adverse error."""
    v = q.min_gap(other, 8)
    print(f"{label:36} {v:8.5f} {v - ERROR:+8.5f} mm")
    assert v + 1e-5 >= limit, (label, v, limit)


def board_wires(r, a):
    with (HERE.parent / "manual/wires.csv").open() as file:
        leads = {
            (w["wire"], w["step"]): [tuple(map(float, p.split())) for p in w["route"].split("; ")]
            for w in csv.DictReader(file) if w["half"] == "LR"[r]
        }

    stops = f.board_stops(r) + f.board_seat(r)
    front = stops.bounding_box()[1] - ERROR - 0.55 / 2
    for key, route in leads.items():
        if max(y for _, y, _ in route) >= front:
            assert wire(route).min_gap(stops, 1) >= ERROR, ("board stop", key)
    if not r:
        return m.Manifold()

    # Below the butt seat the rear stop must miss the raised rim.
    for x in f.REAR_STOPS:
        stop = a["deck"] ^ box(x - 0.1, x + 2.1, 91, 93, -3, 0.419)
        clearance(f"Rear stop x{x:g} to rim", stop, a["base"], ERROR)

    # Exclude the floor and the ledge where the 4396 rests.
    pan = world(a["base"])
    sides = pan ^ box(0, 21.5, F - 16, F - 3, 3.526, 5.2)
    foot = pan ^ box(19, 21.5, F - 16, F - 3, 1.001, 5.2)
    clearance("4396 to side stops", world(a["outlet"]), sides, ERROR)
    clearance("Carrier and tails to USB stop", world(a["pcb"] + a["packages"]), foot, ERROR)
    for pin in ("A5", "V", "B5", "G"):
        clearance(f"4396 {pin} wire to base", world(wire(leads["outlet " + pin, "1"])), pan, ERROR)
    # S0 passes over the fuse, R3 and the relay.
    for step in ("1", "3", "4"):
        clearance(f"S0/{step} to carrier parts", wire(leads["S0", step]), a["packages"], ERROR)
    wires = []
    for pin, pad in zip(("D12", "D4", "D5", "5V", "G"), outlet.PCB.parts["J1"].pads, strict=True):
        q = wire(leads["board " + pin, "1"])
        clearance(f"J1 {pin} to deck", q, a["deck"], ERROR)
        clearance(f"J1 {pin} to carrier parts", q, a["packages"] - local(outlet.wire_joint(pad)), ERROR)
        clearance(f"J1 {pin} to board", q, a["pcb"], ERROR)
        wires.append(q)
    return union(wires)


def fasteners(r, a, bays):
    """A large nut and a narrow pocket can coexist. Wide pockets need epoxy keys."""
    assert f.ACROSS - ERROR >= 3.2 and f.ACROSS + ERROR > 3.41
    gap = (f.ACROSS + ERROR - 3.02) / 2
    print(f"Fill both flats with epoxy, centred gap up to {gap:.2f} mm a side")
    gauge = f.nut(3.2 + ERROR, 1.30 + ERROR).hull()
    low, high = 4.76 - ERROR, 5.24 + ERROR
    for (x, y), angle in zip(case.BOSSES[r], f.TURNS[r]):
        z = f.head(y)
        outer = gauge.translate((4.35, 0, z - 4.13))
        way = (outer + outer.translate((0, 0, 8))).hull()
        way += (outer + outer.translate((-4.35, 0, 0))).hull()
        path = way.rotate((0, 0, angle)).translate((x, y, 0))
        assert overlap(path, a["base"]) < TOUCH, ("tower inlet", x)
        ledge = cyl(x, y, 1.55, z - 2.50, z - 1.30) - cyl(x, y, 1.01, z - 3, z)
        assert (ledge - a["base"]).volume() < TOUCH, ("tower ledge", x)
        assert overlap(cyl(x, y, 0.80, z - high, z), a["base"]) < TOUCH
        assert overlap(cyl(x, y, 1.60 + ERROR / 2, z, 10), a["deck"]) < TOUCH
        assert low - 3.80 > 0.35
        print(f"Top screw at x{x:g}: {low - 3.80:.2f} mm beyond nut at minimum reach")
    for b in bays:
        x, y = b["xy"]
        z = f.DOOR_NUT
        front = gauge.rotate((0, 0, 30)).translate((x, y, z + 0.02))
        back = front.translate((0, 4.5, 0))
        way = btm((front + back).hull() + (back + back.translate((0, 0, -6))).hull())
        assert overlap(way, a["deck"]) < TOUCH, ("door nut entry", x)
        assert overlap(way, b["rear"]) > 1, "base must block removal"
        seat = cyl(x, y, 1.55, z - 1.49, z) - cyl(x, y, 1.01, z - 2, z + 1)
        assert (btm(seat) - a["deck"]).volume() < TOUCH, ("door shelf", x)
        assert overlap(btm(cyl(x, y, 0.8, f.DOOR_HEAD, f.DOOR_HEAD + high)),
                       a["deck"]) < TOUCH
        beyond = f.DOOR_HEAD + low - z - 1.30
        assert beyond > 0.35
        clearance("Door to nut post", b["door"], a["deck"], ERROR)
        # Both the front ledge and the rear stop have to carry the door rim.
        face = world(b["door"]).slice(2.599)
        areas = []
        for k in ("ledge", "rear"):
            assert (b[k] - a["base"]).volume() < TOUCH
            areas.append((face ^ world(b[k]).slice(2.601)).area())
        assert areas[0] > 4.70 and areas[1] > 1.80
        print(f"Door screw at x{x:g}: {beyond:.2f} mm beyond nut, "
              f"{sum(areas):.3f} mm² bearing")

    if r:
        tray = f.tray()
        assert (tray - a["deck"]).volume() < TOUCH
        for k in ("base", "door", "holder", "socket"):
            clearance("R41 shelf to " + k, tray, a[k], ERROR)


def assembled(r, a, bays):
    ignore = [{"wire", "holder"}]
    for i, j in combinations(a.keys() - {"bare"}, 2):
        if {i, j} in ignore:
            continue
        v = overlap(a[i], a[j])
        assert v < TOUCH, (i, j, v)
    # Only the two catches flex. Sweep the rigid section below them through the entire deck.
    throat = prism(switch.skirt().slice(0.1).hull(), 0, a["deck"].bounding_box()[5])
    for k in rows(r):
        if k["key"] == "cover":
            continue
        at = (float(k["stem_x"]), float(k["stem_y"]), 0)
        assert overlap(throat.translate(at), a["deck"]) < TOUCH, k["id"]
        body = switch.housing(int(k["turn"])).translate(at)
        for name in a.keys() - {"bare"}:
            v = overlap(body, a[name])
            assert v < TOUCH, ("switch " + k["id"], name, v)
    fasteners(r, a, bays)
    print("Clearances                             nominal   adverse")
    # The socket envelope includes two 0.90 pin gauges. Both flat blades must
    # enter the contacts even at the lowest tray, and stop above its floor.
    pins = switch.parts()["Pins"].trim_by_plane((0, 0, -1), 0)
    tip = pins.bounding_box()[2]
    gauges = union([cyl(x, y, 0.45, tip, 0) for x, y in switch.PINS])
    assert (pins - gauges).volume() < TOUCH
    sockets = []
    for row in rows(r):
        k = row["key"]
        if k == "cover":
            continue
        x, y, turn = float(row["stem_x"]), float(row["stem_y"]), int(row["turn"])
        height = case.lift(r, k)
        assert height - 3.4 < tip <= height - 1.60 - 1.0, k
        sockets.append(socket(x, y, turn, height))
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
        ("packages", "lids", ERROR),
        ("stab", "socket", 0.30),
        ("stab", "door", 0.34),
        ("screw", "socket", 1.40),
        ("door bolts", "coin", 1.8),
    ]:
        clearance(f"{first} to {second}", a[first], a[second], limit)
    for i, b in enumerate(bays):
        clearance(f"bay {i + 1} max holder to deck", b["high"], a["deck"], 0.30)
        clearance(f"bay {i + 1} max holder to door", b["high"], b["door"], 0.35)
    for n, gap in (("deck", 0.33), ("peg", 0.33), ("socket", 0.58), ("base", ERROR)):
        clearance("carrier parts to " + n, a["packages"], a[n], gap)
    clearance("PCB to post", a["pcb"], a["peg"], 2.0)
    clearance("PCB to deck", a["pcb"], a["deck"], ERROR)
    if r:
        clearance("7 socket to 4396 tack", a["socket"], a["outlet"], 0.37)
        clearance(
            "corner cover to 4396",
            covers.lid(next(covers.blanks(r))),
            a["outlet"],
            6.94,
        )
    tails = world(a["packages"]).bounding_box()[2] - 1.0
    print(f"Clipped tails to floor {tails:.3f} mm, {tails - ERROR:+.3f} after error")
    assert tails + 1e-5 >= ERROR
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
        stock.append("outlet")
    # Follow the same tilt and lowering as the guide.
    board = world(a["pcb"] + a["packages"])
    track = json.loads((HERE.parent / "manual/tracks.json").read_text())["Board"]
    pivot = np.array(track["pivot"])
    assert track["axis"] == [1, 0, 0] and np.allclose(pivot, [0, outlet.REAR, outlet.BOTTOM])
    assert all(x == 0 for _, _, x, _, _ in track["keys"])
    assert track["keys"][-1] == [1, 0, 0, 0, 0]
    path(
        "board",
        (board.translate(-pivot).rotate((t, 0, 0)).translate(pivot + [x, y, h])
         for _, t, x, y, h in between(track["keys"], 10)),
        {k: world(a[k]) for k in stock + ["nut"]},
    )

    stock += ["pcb", "packages"]
    holders = union([b["high"] for b in bays])
    path(
        "inverted holders",
        (world(holders).translate((0, 0, z)) for z in np.linspace(-10, 0, 15)),
        {"deck": world(a["deck"])},
    )
    # Seat the rear edge first. The carrier, controllers and case nuts stay below.
    moving = ("deck", "socket", "peg", "stab", "wire", "door nuts")
    loaded = union([holders, *[a[k] for k in moving]])
    stock.append("nut")
    pivot = np.array([0, D - 2.05, 0.42])

    def fold(q, t, h=0):
        return q.translate(-pivot).rotate((-t, 0, 0)).translate(pivot + [0, 0, h])

    angles = np.linspace(32, 0, 129)
    approach = [(32, h) for h in np.linspace(12, 0, 10, endpoint=False)]
    approach.extend((t, 0) for t in angles)
    path(
        "loaded deck",
        (fold(loaded, t, h) for t, h in approach),
        {k: a[k] for k in stock},
    )
    toes = union([f.hook(x)[0] for x in case.HOOKS[r]])
    below = union([a[k] for k in stock])
    below += board_wires(r, a)  # The hook swings past D12 and D4 before it reaches its seat.
    smallest = min(fold(toes, t).min_gap(below, 1) for t in angles)
    assert smallest > ERROR
    print(f"Rear hook swing {smallest:.3f}, {smallest - ERROR:.3f} mm after error")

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
                    [a[k] for k in ("base", "deck", "socket", "packages", "stab", "wire")]
                )
            )
            ^ area
        )
        pivot = np.array([0, 25.35 + H * S / C, 1.36])
        door = world(b["door"]).translate(-pivot)
        # After removing the door screw, lower the door slightly before tipping the front.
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
        fixed = [a["bare"], a["stab"], a["packages"]]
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
            hook = covers.hook(rec, flex)
            assert overlap(q, still) < TOUCH and overlap(q, hook) < TOUCH, (rec["id"], d, h)
            # The standard deck bounds both builds throughout the assembly and slide.
            slim = covers.hook(rec, flex, covers.BEAMS["deck-flex"])
            assert abs((slim - hook).volume()) < TOUCH, (rec["id"], d)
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
