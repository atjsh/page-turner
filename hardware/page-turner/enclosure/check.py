"""Checks the released STL files and moves the parts of both keyboards by calculation.

`python check.py` rebuilds the case, reads the two KiCad boards and tries the normal
handling: closing, pressing, switching, plugging in, assembling and changing the cell.
Everything here is seen from the keys, as in the STL files: the power slider is at -x.
"""

import sys

sys.dont_write_bytecode = True

import heapq
from itertools import combinations, pairwise, product
from math import cos, radians, sin, tan
from multiprocessing import Pool

import numpy as np

from case import A1, BOARD, BOARDS, BOARD_TOP, BT1, FLOOR, HALF, HERE, M, TOES
from case import HOOK_GAPS, LEFT, NUT_FACE, NUT_SLOT
from case import SLIDE, along_y, bar, box, holder_plan, nut, parts, port, prism
from case import real, rect, rod, union
from common.cad import Group, TOUCH, overlap, read

OFF = 1.7  # slider travel to its stop; the switch moves 1.5
PLAY = 0.2  # of the switch lever in the slider
XIAO_BOARDS = (1.25, 1.60)  # Seeed's STEP file and KiCad file differ

# Body width, depth and height by footprint, from the datasheets.
BODIES = {
    "C_1206": (3.2, 1.6, 1.9),
    "C_1210": (3.2, 2.5, 3.0),
    "SOT-23-5": (1.7, 3.05, 1.45),
    "TWL": (12.5, 5.6, 5.6),  # Rubycon, lying down
    "FG24_FG26": (6.0, 5.5, 3.5),  # TDK FG26 covers the smaller FG24
    "R_Axial_MFR25": (6.8, 2.6, 2.6),  # Yageo MFR-25, maximum body
    "TO92": (5.2, 5.2, 4.2),
}
LEADED = ("TWL", "FG24_FG26", "TO92")


def xiao(part, thick):
    """Seeed XIAO nRF52840 (Sense), parts toward the floor, on 0.10 of solder.

    Sizes from Seeed's STEP file of 2023-06-02 and its KiCad board v1.2 of 2026-08-28;
    where they differ, the larger one. Module coordinates: +y to the USB port.
    """

    a, A, b, B = part.fab[0]

    def down(q):
        return q.rotate((0, 180, 0)).translate((part.x, part.y, BOARD - 0.10))

    def block(a, A, b, B, h):
        return box(a, A, b, B, thick, thick + h)

    usb = port(0, thick + 1.605, 9.0, 3.21, 4.64, -min(r[2] for r in part.fab), 1.25)
    usb -= port(0, thick + 1.605, 8.34, 2.59, 6.70, 13, 1.0)
    small = [block(-6.52, -4.92, 7.0, 10.17, 0.73), block(-6.35, 6.35, 3.6, 5.1, 0.55)]
    small += [block(4.90, 6.40, 7.1, 10.3, 0.55), block(-7.4, -4.4, -9.9, -7.2, 0.55)]
    small += [block(0.2, 7.4, -9.9, -7.2, 0.55), block(2.84, 6.48, -10.68, -7.56, 0.94)]
    return {
        "XIAO.board": down(prism(rect(A - a, B - b, r=1.905), 0, thick)),
        "XIAO.shield": down(block(-6.30, 6.30, -7.06, 3.54, 2.0)),
        "XIAO.antenna": down(block(-3.45, -0.15, -10.21, -8.60, 1.04)),
        "XIAO.usb": down(usb + block(-3.36, 3.36, 6.60, 11.30, 1.95)),
        "XIAO.small parts": down(union(small)),
    }


def switch(part):
    """Outside of a low-profile Choc V2 switch, on a deck at -0.05."""

    def square(w, z, Z):
        return part.place(box(-w / 2, w / 2, -w / 2, w / 2, z, Z))

    body = rod(part.x, part.y, 4.8, -3.35, 0) + square(13.95, -0.05, 2.15)
    body += square(14.5, 2.14, 2.51) + square(15.0, 2.5, 3.76) + square(8.12, 5.1, 5.65)
    body += (square(15.0, 3.75, 3.76) + square(13.7, 5.15, 5.16)).hull()
    body -= square(7.1, 1.4, 6)  # the stem moves in here
    pins = [rod(p.x, p.y, 0.9, -3.05, 0.5) for p in part.pads if p.kind == "thru_hole"]
    assert len(pins) == 2
    return body + union(pins), square(6.5, 4.70, 8.55)


def assemble(name, thick):
    pcb = BOARDS[name]
    out = {"PCB": pcb.solid(BOARD)}
    for ref, part in pcb.parts.items():
        kind, x, y, turn, side, pads = part[:6]
        if ref == "A1":
            out |= xiao(part, thick)
            fillets = []
            for _, _, px, py, w, *_ in pads:
                side = 1 if px > x else -1
                a, b = x + side * part.fab[0][1], px + side * w / 2  # module edge, end of the pad
                fillet = [(a, BOARD), (b, BOARD), (b, BOARD - 0.05), (a, BOARD - 1.2)]
                fillets.append(along_y(fillet[::-side], py - 0.9, py + 0.9))
            out["XIAO.solder"] = union(fillets)
        elif ref == "BT1":  # MYOUNG BS-08-B2AA016; its floor carries the cell
            low, plan = BOARD - 5.30, holder_plan()
            q = prism(plan, BOARD - 0.9, BOARD)
            q += prism(plan ^ rect(5, 16, -8.95, 0), low, BOARD)
            q += prism(plan ^ rect(7, 16, 9.86, 0), low + 0.6, BOARD)
            q -= rod(0, 0, 20.3, BOARD - 6, BOARD - 0.9)
            out["Holder"] = part.place(q)
            out["Cell"] = rod(x, y, 20, BOARD - 4.35, BOARD - 1.15)
        elif ref == "SW1":  # Alps SSSS811101, drawn at ON
            y += 0.33
            q = box(x - 3.35, x + 3.35, y - 1.3, y + 1.3, BOARD - 1.4, BOARD)
            q += box(x - 3.85, x + 3.85, y - 1.3, y + 1.3, BOARD - 0.2, BOARD)
            leads = box(x - 2.75, x + 2.75, y - 2.2, y, BOARD - 0.15, BOARD)
            out["SW1.body"] = q + leads
            lever = box(x + 0.10, x + 1.40, y + 1.3, y + 2.8, BOARD - 1.2, BOARD - 0.1)
            out["SW1.lever"] = lever
        elif ref in ("SW2", "SW3"):
            key = "Left" if ref == "SW2" else "Right"
            out[key + ".switch"], out[key + ".stem"] = switch(part)
            # The pins end inside the board. Allow 1 mm of solder over each round pad.
            for number, kind, px, py, w, d, *_ in pads:
                if kind == "thru_hole":
                    assert w == d
                    out[f"{ref}.{number}"] = rod(px, py, w, BOARD - 1.0, BOARD)
        elif not kind.startswith(("TestPoint", "Tooling")):
            assert side == "B.Cu", ref
            w, d, h = next(v for k, v in BODIES.items() if kind.startswith(k))
            out[ref + ".body"] = part.place(box(-w / 2, w / 2, -d / 2, d / 2, BOARD - h, BOARD))
            joints = []
            for p in pads:
                px, py, pw, pd = p.u, p.v, p.w, p.d
                if kind.startswith("R_Axial_MFR25"):
                    # Body-side fillet and 0.60 wire, pre-cut 1 mm into the barrel.
                    mid = BOARD - h / 2
                    joints.append(rod(px, py, pw, BOARD - 0.6, BOARD))
                    joints.append(rod(px, py, 0.6, mid - 0.3, BOARD + 1.0))
                    wire = M.sphere(0.3, 24)
                    a = wire.translate((0, 0, mid))
                    b = wire.translate((px, py, mid))
                    joints.append((a + b).hull())
                    continue
                q = box(-pw / 2, pw / 2, -pd / 2, pd / 2, BOARD - 0.6, BOARD)
                joints.append(q.rotate((0, 0, p.turn - turn)).translate((px, py, 0)))
                if kind.startswith(LEADED):  # leaves the body, spreads and bends down
                    a = np.clip((px, py), (-w / 2, -d / 2), (w / 2, d / 2))
                    if kind.startswith("TO92"):
                        a[0] = px / 2
                    b, mid = a + ((px, py) - a) * 0.6, BOARD - h / 2
                    ends = (*a, mid), (*b, mid), (px, py, BOARD - 0.36)
                    ends = [M.sphere(0.35, 16).translate(e) for e in ends]
                    joints += [(a + b).hull() for a, b in pairwise(ends)]
            out[ref + ".joints"] = part.place(union(joints))
    screw = bar(1.6, HALF - 6.26, HALF - 1.0) + bar(3.0, HALF - 0.36, HALF - 0.26)
    screw += bar(1.6, HALF - 1.06, HALF - 0.36, 3.0)
    out["Screw"] = real(screw)
    out["Nut"] = real(nut(NUT_FACE - 1.30, NUT_FACE, 3.20) - bar(1.63, 15, HALF))
    return out


def stl(name):
    return read(HERE / "stl" / f"{name}.stl")


def check_print_dimensions():
    for key, x in (("left", -9.95), ("right", 9.95)):
        for suffix, width in (("-tight", 1.12), ("", 1.22), ("-wide", 1.32)):
            cap = stl(f"cap-{key}{suffix}")
            # The Choc V2 ribs end at 8.32. Only the 1.08 mm cross reaches the seat.
            for z in (6.8, 7.8, 8.32, 8.5499):
                posts = [p for p in cap.slice(z).to_polygons() if abs(p[:, 1]).max() < 3]
                assert len(posts) == 4
                for post in posts:
                    slot = 2 * abs(post - (x, 0)).min(axis=0)
                    if z == 6.8:
                        assert np.allclose(slot, width), (key, suffix)
                    elif z == 7.8:
                        assert np.ptp(post, axis=0).min() >= 1.0 - 1e-5, (key, suffix)
                    else:
                        assert slot.min() > (1.30 if z == 8.32 else 1.08), (key, suffix, z)
                        if z > 8.32:
                            assert np.allclose(slot, width + 0.10, atol=0.002), (key, suffix)

    for key, gap in HOOK_GAPS.items():
        check_base(key, gap)
    print("ok    Cap slots, left hook clearances and board supports")


def check_base(key, expected_gap):
    base = stl(key)
    for name in BOARDS:
        frame = stl(f"{name}-frame")
        for y, w, tip in LEFT:
            window = box(-tip + 0.05, -19.4, y + w - 1, y + w - 0.5, -8, -6)
            gap = (base ^ window).bounding_box()[2] - (frame ^ window).bounding_box()[5]
            assert abs(gap - expected_gap) < 1e-5, (key, name, y, gap)

    supports = ((0, 1), (6, -16.75), (-13.9, 2.8), (16, -4.25), (-16, 15.75), (-1.6, 18))
    for x, y in supports:
        tip = base ^ box(x - 0.5, x + 0.5, y - 0.4, y + 0.4, FLOOR, BOARD)
        assert abs(BOARD - tip.bounding_box()[5] - 0.50) < 1e-5, (key, x, y)


def fastener():
    # M1.6 × 6, 3 × 0.8 head at 90 degrees. Length includes the head.
    inset = 0.36 - (0.80 - (3.00 - 1.60) / 2)
    grip = HALF - NUT_FACE
    beyond = 6 - 0.24 + inset - 0.30 - (grip + 0.30) - 1.30
    assert beyond >= 0.35 and NUT_SLOT - 0.30 > 3.20
    # A 3.41 corner span can spin. Epoxy must fill the flats, even at nominal.
    assert NUT_SLOT > 3.41 and 1.90 - 0.30 > 1.30
    fill = (NUT_SLOT + 0.30 - 3.02) / 2
    assert fill < 0.50
    gauge = real(nut(NUT_FACE - 1.60, NUT_FACE, 3.50))
    for key in HOOK_GAPS:
        post = stl(key)
        for z in np.linspace(0, 5, 21):
            assert overlap(post, gauge.translate((0, 0, z))) < TOUCH
    # Furthest possible tip, including long screw, deep head and short grip.
    tip = real(bar(1.60, HALF - 6.24 - inset - 0.60, NUT_FACE))
    gaps = []
    for board in BOARDS:
        for thickness in XIAO_BOARDS:
            for name, part in assemble(board, thickness).items():
                if name not in ("Screw", "Nut"):
                    gaps.append(part.min_gap(tip, 5))
    for key in TOES:
        for shift in (-0.14, OFF):
            gaps.append(stl(key).translate((-shift, 0, 0)).min_gap(tip, 5))
    assert min(gaps) >= 0.30
    print(f"Nut needs epoxy on both flats, centred gap up to {fill:.2f} mm per side")
    print(f"Rear screw: {beyond:.2f} mm beyond nut, {min(gaps):.2f} mm to parts")


def swing(q, angle, x=0, y=0, down=0):
    """The base turns on its two hooks on the right and drops on the left."""
    a = radians(angle)
    down += max(0, 0.98 * sin(a) - (-6.65 - FLOOR) * (1 - cos(a)))
    q = q.translate((-20.60, 0, 6.65)).rotate((0, -angle, 0))
    return q.translate((20.60 + x, y, -6.65 - down))


def opening():
    """Push it to the front, turn it down, pull the hooks out and take it away."""
    for y in np.linspace(0, SLIDE, 9):
        yield 0, 0, -y, 0
    for a in np.linspace(0, 37, 112):
        x = 0.35 * min(1, max(0, (20 - a) / 11)) - 0.12 * max(0, (a - 20) / 17)
        yield a, x, -SLIDE, 0
    slope = tan(radians(37))
    for x in np.linspace(0, 2.8, 15):
        yield 37, -0.12 - x, -SLIDE, x * slope
    for z in np.linspace(2.8 * slope, 14, 30):
        yield 37, -2.92, -SLIDE, z


def escape(base, still):
    """Tries every reachable position of the base; true if it comes off."""
    start = (0, 0, 0, 0)
    seen, queue = {start}, [(0, start)]
    steps = [*np.eye(4, dtype=int).tolist(), *(-np.eye(4, dtype=int)).tolist()]
    while queue:
        _, at = heapq.heappop(queue)
        if at[0] >= 25 or at[3] >= 20:
            return True, len(seen)
        for step in (*steps, (2, 0, 0, 0)):
            n = tuple(a + b for a, b in zip(at, step))
            a, x, y, z = n
            if n in seen or a < 0 or z < 0 or abs(x) > 14 or abs(y) > 12:
                continue
            seen.add(n)
            if overlap(swing(base, a, x * 0.108, y * 0.15, z * 0.2), still) < 4e-3:
                heapq.heappush(queue, (-a - 4 * z + 0.2 * (abs(x) + abs(y)), n))
    return False, len(seen)


# The soldered board goes in with the USB port first.
# From its seat outward: tilt in degrees, shift to the front, distance below the seat.
INSERT = (
    *((0, 0, 0), (12, 1.35, 0.3), (17, 3.3, 0.75), (31, 4.65, 1.65)),
    *((31, 4.95, 1.8), (31, 5.4, 4.2), (31, 5.4, 10.5)),
)


def check(job):
    name, bottom, thick = job
    faults, notes = [], []
    e = assemble(name, thick)
    case = {k: stl(k) for k in ("cap-left", "cap-right")}
    case |= {"frame": stl(f"{name}-frame"), "base": stl(bottom)}
    sliders = [stl(k) for k in TOES]
    long, slider = sliders[0], sliders[1]  # the second one fits a print without error
    case["slider"] = slider
    frame, base = case["frame"], case["base"]

    def test(what, moving, still, limit=TOUCH):
        hit = still.hit(moving, limit)
        if hit:
            faults.append(f"{what}: {hit}")

    def some(*names, but=()):
        return {k: q for k, q in e.items() if k.startswith(names) and k not in but}

    # Closed.
    everything = {**case, **e}
    for (a, p), (b, q) in combinations(everything.items(), 2):
        pair = {a, b}
        meant = a.split(".")[0] == b.split(".")[0] or pair == {"Holder", "Cell"}
        meant |= pair in ({"cap-left", "Left.stem"}, {"cap-right", "Right.stem"})
        if not meant and overlap(p, q) > TOUCH:
            faults.append(f"closed: {a} and {b} overlap {overlap(p, q):.4f} mm3")

    # Power slider, keys, and the plug of a USB-C cable.
    rest = Group(
        {k: q for k, q in everything.items() if k not in ("slider", "SW1.lever")}
    )
    for t in np.linspace(-0.14, OFF, 24):
        for q in sliders:
            test(f"slider at {t:.2f}", q.translate((-t, 0, 0)), rest)
    for side in ("Left", "Right"):
        cap = "cap-" + side.lower()
        skip = (cap, side + ".stem")
        still = Group({k: q for k, q in everything.items() if k not in skip})
        for z in np.linspace(0, 3.2, 17):
            test(f"{cap} down {z:.1f}", case[cap].translate((0, 0, -z)), still)
    y, z = e["XIAO.usb"].bounding_box()[4] - 5.30, BOARD - 0.10 - thick - 1.605
    plug = port(A1.x, z, 8.34, 2.56, y, y + 6.51, 1.2)
    plug += port(A1.x, z, 12.85, 7.0, y + 6.51, y + 26, 2.5)
    low = {k: case[k].translate((0, 0, -3.2)) for k in ("cap-left", "cap-right")}
    test(
        "USB plug", plug, Group({"frame": frame, "base": base, "slider": slider, **low})
    )

    # Assembly: the slider, the board with the cell holder, then the switches from above.
    still = Group({"frame": frame})
    way = ((0, 0), (0, 0.4), (2.6, 0.4), (2.6, 14))  # to the front, down
    for a, b in pairwise(way):
        for t in np.linspace(0, 1, 15):
            y, z = np.array(a) + (np.array(b) - a) * t
            test(f"slider in, {z:.1f} down", long.translate((-0.7, -y, -z)), still)
    soldered = some("PCB", "XIAO", "Holder", "SW1", "C", "U", "Q", "R1", but=("Cell",))
    unit, still = (
        union(list(soldered.values())),
        Group({"frame": frame, "slider": long}),
    )
    rear, pivot = e["PCB"].bounding_box()[4], BOARD_TOP + 0.40
    for a, b in pairwise(INSERT):
        for t in np.linspace(0, 1, 9):
            tilt, shift, drop = np.array(a) + (np.array(b) - a) * t
            q = unit.translate((0, -rear, -pivot)).rotate((tilt, 0, 0))
            q = q.translate((0, rear - shift, pivot - drop))
            test(f"board in, {tilt:.0f} degrees, {drop:.1f} down", q, still, 0.01)
    still = Group({"frame": frame, **soldered})
    for z in np.linspace(0, 6, 25):
        for k, q in some("Left", "Right").items():
            test(f"{k} in, {z:.2f} up", q.translate((0, 0, z)), still)

    # Changing the cell: the base comes off at OFF only, then the cell comes out.
    lid = base + e["Nut"]
    fixed = {k: q for k, q in e.items() if k not in ("Nut", "Screw", "SW1.lever")}
    fixed |= {k: case[k] for k in ("frame", "cap-left", "cap-right")}
    fixed["SW1.lever"] = e["SW1.lever"].translate((-1.5, 0, 0))
    fixed["slider"] = slider.translate((-OFF, 0, 0))
    still = Group(fixed)
    joints = some("SW2.", "SW3.")
    # Sweep each pad backwards relative to the base for the full straight slide.
    gaps = {
        pad: lid.min_gap((q + q.translate((0, SLIDE, 0))).hull(), 5)
        for pad, q in joints.items()
    }
    for pose in opening():
        moving = swing(lid, *pose)
        test(f"base off, {pose[0]:.0f} degrees", moving, still)
        for pad, q in joints.items():
            gaps[pad] = min(gaps[pad], moving.min_gap(q, 5))
    for pad, gap in sorted(gaps.items()):
        notes.append(f"base to {pad} solder along opening {gap:.3f} mm")
        if gap < 0.30:
            faults.append(f"base too close to {pad} solder")
    del fixed["slider"]
    ring = Group({k: q for k, q in fixed.items() if k not in ("Holder", "Cell")})
    cell = rod(10, 0, 20, 0, 3.2)
    for a, up in ((0, 0), (10, 0), (20, 0), (30, 0), (30, 3), (30, 6), (30, 10)):
        q = cell.rotate((0, a, 0)).translate((-10, 0, BOARD - 4.35 - up))
        test(f"cell out, {a} degrees", BT1.place(q), ring)

    # Room for a print that is 0.3 mm off.
    for x, y in ((0.3, 0), (-0.3, 0), (0, 0.3), (0, -0.3)):
        moved = e["PCB"].translate((x, y, 0))
        test(f"board moved by {x}, {y}", moved, Group({"frame": frame}))
    for a, b in (
        *(("frame", b) for b in ("XIAO.usb", "XIAO.board", "XIAO.solder", "Cell")),
        *(
            ("base", b)
            for b in ("XIAO.usb", "XIAO.board", "XIAO.shield", "XIAO.solder", "Cell")
        ),
    ):
        gap = everything[a].min_gap(everything[b], 5)
        notes.append(f"{a} to {b} {gap:.2f} mm")
        if gap < 0.30:
            faults.append(f"{a} to {b} is too close")
    return f"{name}, {bottom} with a {thick:.2f} mm XIAO", faults, notes


def lock(job):
    """The base must hold until the switch is off, with each of the three sliders.

    Until the keys are soldered, and a little after, the board can move 0.5 sideways and
    takes the lever along. Both the middle and nearly the end of that way are tried.
    """
    name, bottom, key = job
    faults, notes = [], []
    e = assemble(name, 1.25)
    still = [stl(f"{name}-frame"), stl("cap-left"), stl("cap-right")]
    lever = e.pop("SW1.lever")
    parts_ = union([q for k, q in e.items() if k not in ("Nut", "Screw")])
    base, slider = stl(bottom), stl(key)
    for shift in (0, 0.45):
        for travel in (0, 0.75, 1.5):
            board = parts_ + lever.translate((-travel, 0, 0))
            at = travel + shift + (PLAY if travel else 0)
            q = [board.translate((-shift, 0, 0)), slider.translate((-at, 0, 0))]
            free, tried = escape(base, union(still + q))
            word = "comes off" if free else "holds"
            notes.append(
                f"lever at {travel} of 1.5, board {shift} aside: base {word}, {tried} tried"
            )
            if free and travel < 1.5:
                faults.append(f"base comes off with the lever at {travel}")
            if not free and travel == 1.5 and key != "slider-1":
                faults.append("base does not come off at OFF")
    return f"{name}, {bottom} with {key}, toe {TOES[key]:.2f} mm", faults, notes


def run(job):
    return lock(job) if job[2] in TOES else check(job)


if __name__ == "__main__":
    check_print_dimensions()
    fastener()
    faults = []
    for name, new in parts().items():
        q = stl(name)
        apart = (q - new).volume() + (new - q).volume()
        closed = q.status().name == "NoError" and len(q.decompose()) == 1
        ok = closed and abs(apart) < 1e-3
        print("ok   " if ok else "WRONG", f"{name}.stl: one closed part, as in case.py")
        faults += [] if ok else [name]
    jobs = product(BOARDS, HOOK_GAPS, (*XIAO_BOARDS, *TOES))
    with Pool() as pool:
        for what, found, notes in pool.imap(run, jobs):
            print("ok   " if not found else "WRONG", what)
            print(*(f"      {line}" for line in notes + found), sep="\n")
            faults += found
    sys.exit(bool(faults))
