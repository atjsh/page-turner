"""Check Split Keyboard print files with python check_caps.py after case.py and caps.py.

Distances are in mm. A positive margin means clearance. The switch can stop
a tilted press after actuation. A straight nominal press must reach full travel.
"""

import os
import sys
from concurrent.futures import ProcessPoolExecutor
from functools import cache
from itertools import combinations
from math import cos, hypot, radians, sin

sys.dont_write_bytecode = True

import numpy as np

import caps
import case
from geometry import BEHIND, HERE, KEYS, U, box, facing, local, read, stab

# geometry sets up the shared hardware package.
# isort: split
from common import switch
from common.cad import STL, triangles

# The print allowance is one relative error, including between printed parts.
ERROR = 0.30
ACTUATION = 1.60  # Islet 1.30 ± 0.30
NORMAL = 2.80
STROKE = 3.05  # Islet 2.80 ± 0.25
GROOVE = 3.88
BUDGET = 3.60  # includes travel, tilt and print error
SAMPLE = 0.27  # longest edge of any surface sample
DETAIL = 0.80  # dot height, tip diameter and gaps for powder removal
DOT_AIR = 0.60  # nominal straight press at maximum stroke
WALL = 1.00  # straight skirt runs and roof
LEDGE = 0.80
ROOT = 1.54  # relieved part of the channel
SPRINGS = {6.60: 1.00, 7.40: 0.60, 8.50: 0.60}  # opening between them by height
PRESS_STOP = 8.25
SPRING_ROOM = 0.70  # a spring gives 0.20, or 0.37 with the opening ERROR narrower. The wall may be ERROR nearer.
END = 0.40  # shortest ray through the round end of a 1.01 rail with R0.60
TILT = {2.25: 0.60, 3.25: 0.60, 4.75: 0.19}  # 0.25 lift of one stabiliser over its span
FREE_TILT = 2.0
CONTACT = 0.0001
MESH_TOL = 0.0001
VOLUME_TOL = 0.002  # mm³, after conversion to binary STL
WEB_BOUNDS = 0.05
WEB_VOLUME = 0.005  # relative to the print mesh
OUT = HERE / "stl"


def require(test, reason):
    if not test:
        raise ValueError(reason)


def closed(q, label):
    require(
        q.status().name == "NoError" and q.volume() > 0 and len(q.decompose()) == 1,
        f"{label} must be one closed solid",
    )


def read_cap(stem, design, light):
    # Check the actual facets before allowing the CAD reader to weld vertices.
    path = OUT / f"{stem}.stl"
    data = path.read_bytes()
    count = int.from_bytes(data[80:84], "little")
    require(
        count > 0 and len(data) == 84 + count * STL.itemsize, f"{stem} invalid STL size"
    )
    records = np.frombuffer(data, STL, offset=84)
    p = records["points"].astype(float)
    area = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    require(
        np.all(np.sum(area * records["normal"], axis=1) > 0),
        f"{stem} invalid facet or normal",
    )
    _, idx = np.unique(p.reshape(-1, 3), axis=0, return_inverse=True)
    faces = idx.reshape(-1, 3)
    edges = np.column_stack((faces.ravel(), np.roll(faces, -1, axis=1).ravel()))
    directed = set(map(tuple, edges.tolist()))
    require(
        len(directed) == 3 * count and all((b, a) in directed for a, b in directed),
        f"{stem} open or non-manifold edge",
    )
    q = read(path)
    closed(q, stem)
    closed(design, stem + " CAD")
    closed(light, stem + " web")
    size = np.array(q.bounding_box())
    require(
        np.max(abs(size - design.bounding_box())) < MESH_TOL
        and abs(q.volume() - design.volume()) < VOLUME_TOL
        and (q - design).volume() + (design - q).volume() < VOLUME_TOL,
        f"{stem} stale print file",
    )
    require(
        np.max(abs(size - light.bounding_box())) <= WEB_BOUNDS
        and abs(light.volume() / q.volume() - 1) <= WEB_VOLUME,
        f"{stem} web shape differs",
    )
    return q


def post_gaps(q, k, label, slot, turned=False):
    """Check both sides of the stem and each stabiliser at the grip and root."""
    # Only the raised ribs grip. Measure the printed posts below the bearing face.
    at = (k.dx, k.dy, 0)
    tip = switch.cross().trim_by_plane((0, 0, 1), 8.32)
    posts = q.trim_by_plane((0, 0, -1), 0.001 - caps.SEAT)
    require(posts.min_gap(tip.translate(at), 1) > 0.06, f"{label} stem tip to posts")
    # The ring and tip are flush, 0.02 below the seat before taking up play.
    require(
        q.min_gap(tip.translate(at), 1) >= caps.SEAT - switch.HEIGHT - MESH_TOL,
        f"{label} stem tip to seat",
    )
    wall_gap = posts.min_gap(switch.wall().translate(at), 1)
    def gap(at, along, want):
        hits = q.ray_cast(at, np.add(at, along))
        require(hits and abs(2 * hits[0].distance - want) < MESH_TOL, f"{label} post gap at {at} along {along}")

    for side in (-1, 1):
        for sign in (-1, 1):
            for z, width in ((6.70, slot), (7.50, ROOT)):
                gap((k.dx + side * 1.20, k.dy, z), (0, sign, 0), width)
                gap((k.dx, k.dy + side * 1.20, z), (sign, 0, 0), width)
    for x in k.stems:
        y, s = k.dy + (-BEHIND if turned else BEHIND), caps.anchor(k, x)
        for z, width in SPRINGS.items():
            for sign in (-1, 1):
                gap((x - s * 1.50, y, z), (0, sign, 0), width)
        hits = q.ray_cast((x + s, y, 5), (x + s, y, 9))
        require(hits and abs(hits[0].position[2] - PRESS_STOP) < MESH_TOL, f"{label} stop of the stabiliser")
        # Nothing may stand outside the free length of the two springs.
        for sign in (-1, 1):
            face = y + sign * 3.40
            room = box(*sorted((x - s * 2.05, x + s * 2.55)), *sorted((face + sign * 0.01, face + sign * SPRING_ROOM)), 6.45, 9)
            require((room ^ q).volume() < VOLUME_TOL, f"{label} room behind a spring at {x:.2f}")
    return wall_gap


def subdivide(t):
    """Bisect each triangle along its longest edge until every edge fits."""
    while len(t):
        edges = t - np.roll(t, -1, axis=1)
        lengths = np.sum(edges**2, axis=2)
        split = lengths.max(axis=1) > SAMPLE**2
        yield t[~split]
        v = t[split]
        i = lengths[split].argmax(axis=1)
        order = (i[:, None] + np.arange(3)) % 3
        a, b, c = v[np.arange(len(v))[:, None], order].transpose(1, 0, 2)
        mid = (a + b) / 2
        t = np.concatenate((np.stack((a, mid, c), 1), np.stack((mid, b, c), 1)))


def thickness(q, k):
    """Smallest depths at the round end, ledge, roof and rails. Small batches keep the memory low."""
    t = triangles(q)
    batches = np.array_split(t, len(t) // 200 + 1)
    low = np.min([cast(q, k, s) for t in batches for s in subdivide(t) if len(s)], axis=0)
    require(np.isfinite(low).all(), "No samples on the ledge or roof")
    return low


def cast(q, k, t):
    """Cast an inward ray from the centre of every surface sample."""
    a, b, c = t.transpose(1, 0, 2)
    n = np.cross(c - a, b - a)
    direction = n / np.linalg.norm(n, axis=1)[:, None]
    p = t.mean(axis=1)
    # Step just inside the surface, then stop at the first exit. Longer rays
    # inform the roof minimum but cannot affect a 1 mm thickness test.
    length = 3.0
    start = p + direction * 1e-5
    end = p + direction * length

    def depth(x, y):
        hits = q.ray_cast(x, y)
        return 1e-5 + (length - 1e-5) * hits[0].distance if hits else length

    d = np.fromiter((depth(x, y) for x, y in zip(start, end)), float, count=len(p))
    x, y, z = np.abs(p).T
    nx, ny, nz = direction.T
    # Separate the short path across a rounded rail end from its straight wall.
    ledge = (z >= 8.098 - MESH_TOL) & (z <= 10.5)
    roof = (z > 10.5) & (nz < -0.7)
    xs = (abs(x - k.half) < MESH_TOL) & (abs(nx) > 0.9999) & (y < 8.39)
    ys = (abs(y - 9) < MESH_TOL) & (abs(ny) > 0.9999) & (x < k.half - 0.61)
    # Include the projecting walls above the rounded lower edge.
    lip = ((x > k.half + MESH_TOL) & (abs(nx) > 0.9999)) | (
        (y > 9 + MESH_TOL) & (abs(ny) > 0.9999)
    )
    rails = (xs | ys | (lip & (z > 7.50))) & (z < 8.098 - MESH_TOL)
    return d.min(), d[ledge].min(initial=np.inf), d[roof].min(initial=np.inf), d[rails].min(initial=length)


def printed_thickness(label, k):
    return thickness(read(OUT / f"{label}.stl"), k)


def check_dots(q, k, label):
    marks = caps.dots(k)
    if marks.is_empty():
        return
    require((marks - q).volume() < VOLUME_TOL, f"{label} detached mark")
    ceiling = 9.80
    walls = (q - marks) ^ box(-30, 30, -10, 10, 0, ceiling - MESH_TOL)
    dots = marks.decompose()
    require(len(dots) == caps.MARKS[caps.GROUPS[k][0]][1], f"{label} dot count")
    for dot in dots:
        z = dot.bounding_box()[2]
        x, y, X, Y = dot.slice(z + MESH_TOL).bounds()
        require(
            min(ceiling - z, X - x, Y - y) >= DETAIL - MESH_TOL,
            f"{label} dot size",
        )
    for a, b in [*combinations(dots, 2), (marks, walls)]:
        require(a.min_gap(b, 1) >= DETAIL, f"{label} powder gap")


def tilt(row):
    return TILT.get(float(row["span_u"]), FREE_TILT)


@cache
def pose(q, k, azimuth):
    """Rock around an axis through the circular seat. Keep the shell stationary."""
    if azimuth is None:
        return q
    x, y = k.dx, k.dy
    t = TILT.get(k.units, FREE_TILT)
    return (
        q.translate((-x, -y, -caps.SEAT))
        .rotate((0, 0, -azimuth))
        .rotate((t, 0, 0))
        .rotate((0, 0, azimuth))
        .translate((x, y, caps.SEAT))
    )


def stop(moving, fixed, until, error):
    """Lower bound on free travel, including the gap between sampled positions.

    Rigid translation cannot close a gap faster than one mm per mm of travel.
    Advance by the clearance remaining after the error allowance.
    """
    t = 0.0
    while True:
        gap = moving.translate((0, 0, -t)).min_gap(fixed, 1.5) - error
        if gap <= CONTACT:
            return t
        if t == until or t + gap > until + CONTACT:
            return until
        t = min(until, t + gap)


@cache
def obstacles(k, turn, side):
    housing = switch.housing(turn).translate((k.dx, k.dy, 0))
    if k.stems:
        # Fixed walls of the stabiliser. The sliders move with the cap and their
        # intentional grip is not a collision.
        housing += stab(k.stems, k.dy, side, parts=True)[0]
    return housing


@cache
def travel(moving, housing):
    nominal = stop(moving, housing, STROKE, 0)
    return nominal, stop(moving, housing, nominal, ERROR)


def deck_patch(deck, row):
    x, y = float(row["cap_x"]), float(row["cap_y"])
    half = caps.shape(row).half + 2
    return deck.translate((-x, -y, 0)) ^ box(-half, half, -11, 11, -1, 12)


def neighbours(meshes):
    """Independent opposing tilts, including simultaneous presses and fixed covers."""
    boxes = []
    for row in KEYS:
        if row["key"] == "cover":
            cover = local(read(OUT / f"cover-{row['id']}.stl"))
            x, y, _, X, Y, _ = cover.bounding_box()
            boxes.append((row, x, y, X, Y, 0.0))
            continue
        x, y = float(row["cap_x"]), float(row["cap_y"])
        q = meshes[caps.name(row)]
        a, b, c, A, B, C = q.bounding_box()
        dx, dy = float(row["dx"]), float(row["dy"])
        r = hypot(max(A - dx, dx - a), max(B - dy, dy - b))
        angle = radians(tilt(row))
        reach = max(C - caps.SEAT, caps.SEAT - c) * sin(angle) + r * (1 - cos(angle))
        boxes.append((row, x + a, y + b, x + A, y + B, reach))
    for p, q in combinations(boxes, 2):
        if p[0]["side"] != q[0]["side"] or not (p[5] or q[5]):
            continue
        gap = max(p[1] - q[3], q[1] - p[3], p[2] - q[4], q[2] - p[4])
        yield gap - p[5] - q[5], p[0]["id"] + " / " + q[0]["id"]


def check():
    print_shapes = caps.parts()
    web = caps.parts(light=True)
    labels = {p.stem for p in OUT.glob("cap-*.stl")}
    require(
        labels == set(print_shapes),
        f"Missing or extra print files: {labels ^ set(print_shapes)}",
    )
    require(len(KEYS) == 70 and len(caps.CAPS) == 62, "Expected 62 caps and eight covers")
    require(
        {int(r["position"]) for r in caps.CAPS} == set(range(62)),
        "Incomplete key positions",
    )
    minima = {}

    def record(what, label, value, limit):
        require(
            value >= limit - 1e-6,
            f"{label} {what} {value:.5f} below {limit:.5f} mm",
        )
        if what not in minima or value < minima[what][0]:
            minima[what] = value, label

    blanks, meshes, solids = {}, {}, {}
    for row in caps.CAPS:
        stem = caps.print_name(row)
        if stem not in blanks:
            k = caps.blank(row)
            for suffix, slot in caps.SLOTS.items():
                label = stem + suffix
                q = read_cap(label, print_shapes[label], web[stem])
                record("post to stem wall", label, post_gaps(q, k, label, slot), 0.27)
                check_dots(print_shapes[label], k, label)
                solids[label] = k
                if not suffix:
                    blanks[stem] = q
                else:
                    # Only the inside of the grip may change. The travel envelope is shared.
                    grip = box(k.dx - 2, k.dx + 2, k.dy - 2, k.dy + 2, 6.29, 7.11)
                    for a, b in [(q, blanks[stem]), (blanks[stem], q)]:
                        require(abs(((a - b) - grip).volume()) < VOLUME_TOL, label)
        key = caps.name(row)
        if key not in meshes:
            meshes[key] = blanks[stem].rotate((0, 0, caps.rotation(row)))
            post_gaps(meshes[key], caps.shape(row), key, caps.SLOTS[""], caps.rotation(row) == 180)
            closed(caps.cap(row, light=True), key)
    limits = [("round end", END), ("ledge", LEDGE), ("roof", WALL), ("rail", WALL)]
    with ProcessPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:  # each needs up to 350 MB
        found = list(pool.map(printed_thickness, solids, solids.values()))
    for label, depths in zip(solids, found):
        for (what, limit), d in zip(limits, depths):
            record(what, label, d, limit)
    print(
        f"{len(caps.CAPS)} keys, {len(print_shapes)} closed solids, "
        f"{len(web)} web shapes, {len(meshes)} orientations"
    )
    for gap, pair in neighbours(meshes):
        record("neighbour", pair, gap, ERROR)

    # Both halves use the same pitch-frame shoulder and the same closed wall.
    wall = case.wall(7.25 * U)
    floor, top = wall.bounding_box()[2::3]
    require(top >= caps.SKIRT, "The neck no longer overlaps the skirt")
    record("neck overlap", "at rest", top - caps.SKIRT, CONTACT)
    require(GROOVE >= BUDGET, "Skirt budget exhausted")
    decks = {
        s: local(read(OUT / f"{word}-deck.stl"))
        for s, word in [("L", "left"), ("R", "right")]
    }
    for row in caps.CAPS:
        key = row["id"]
        k = caps.shape(row)
        q = meshes[caps.name(row)]
        housing = obstacles(k, int(row["turn"]), facing(row))
        deck = deck_patch(decks[row["side"]], row)
        extensions = caps.lips(caps.blank(row)).rotate((0, 0, caps.rotation(row)))
        marks = caps.dots(caps.blank(row))
        if not marks.is_empty():
            marks = marks.rotate((0, 0, caps.rotation(row)))
            pressed = marks.translate((0, 0, -STROKE))
            gap = min(pressed.min_gap(o, 3) for o in (housing, deck))
            record("dot at full stroke", key, gap, DOT_AIR)
        if k.edges:
            at_rest = q.bounding_box()[2] - floor
            require(
                abs(at_rest - GROOVE) < MESH_TOL, f"{key} groove height {at_rest:.4f}"
            )
            # Worst vertical projection for any tilt axis. Ignore the small
            # favourable rise as the bottom face rotates about the seat.
            radius = hypot(k.half + abs(k.dx), 9 + abs(k.dy))
            low = at_rest - radius * sin(radians(tilt(row)))
            record("groove at 2.80", key, low - NORMAL, ERROR)
            record("groove at 3.05", key, low - STROKE, CONTACT)
        for az in (None, 0, 45, 90, 135, 180, 225, 270, 315):
            moving = pose(q, k, az)
            bottom = moving.translate((0, 0, -STROKE))
            # Keep the lips clear even without the housing stopping the tilt.
            lip = pose(extensions, k, az).translate((0, 0, -STROKE))
            record("lip to deck", key, lip.min_gap(deck, 1), ERROR)
            nominal, housing_stop = travel(moving, housing)
            record("travel", key, nominal, STROKE if az is None else ACTUATION)
            record("deck travel", key, stop(moving, deck, nominal, 0), nominal)
            at_stop = moving.translate((0, 0, -nominal))
            record("deck at stop", key, at_stop.min_gap(deck, 1), CONTACT)
            deck_stop = stop(moving, deck, nominal, ERROR)
            record("deck at error", key, deck_stop, ACTUATION)
            adverse = min(housing_stop, deck_stop)
            record("travel at error", key, adverse, ACTUATION)
            if az is None:
                record("straight bottom air", key, bottom.min_gap(housing, 1), CONTACT)
                record("straight deck air", key, bottom.min_gap(deck, 1), ERROR)
            if k.edges:
                # The inclusive budget is independent of these physical contacts.
                # All three adverse cases shift only one interface at a time.
                gap = at_stop.bounding_box()[2] - floor
                record("skirt at stop", key, gap, CONTACT)
                record(
                    "skirt travel at error",
                    key,
                    min(STROKE, nominal + gap - ERROR),
                    NORMAL,
                )

    for what, (d, label) in minima.items():
        print(f"{what:23} {d:8.4f} mm  {label}")
    print(f"Inclusive groove reserve {GROOVE - BUDGET:.2f} mm")
    for what in [
        "neighbour",
        "neck overlap",
        "groove at 2.80",
        "groove at 3.05",
        "straight deck air",
    ]:
        d = minima[what][0]
        print(f"{what:23} {d - ERROR:8.4f} to {d + ERROR:.4f} mm with print error")
    print(
        "A short skirt can expose the top of the neck. "
        "A long skirt can limit the end of a tilted press."
    )


if __name__ == "__main__":
    try:
        check()
    except (ValueError, OSError) as exc:
        sys.exit(str(exc))
