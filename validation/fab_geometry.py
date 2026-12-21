"""Geometry adapter for the Page Turner KiCad 10 exports. All coordinates are Gerber millimetres."""

import math
import re
import warnings
from collections import Counter, defaultdict
from dataclasses import dataclass
from itertools import groupby

import gerbonara as cam
import sexpdata
import shapely as sh
from gerbonara import graphic_primitives as gp
from shapely.affinity import rotate


class Defect(Exception):
    """A mismatch in a supported feature."""


def require(condition, reason):
    if not condition:
        raise Defect(reason)


def children(node, tag):
    return [entry for entry in node if isinstance(entry, list) and str(entry[0]) == tag]


def vals(node, tag, default=()):
    found = children(node, tag)
    return found[0][1:] if found else default


def one(node, tag, default=None):
    return vals(node, tag, [default])[0]


def pos(node, tag):
    x, y, *_ = vals(node, tag)
    return x, -y


def capsule(center, w, h, angle=0):
    # Centre line and diameter of a plated slot, obround pad or round hit.
    dx, dy = max(w - h, 0) / 2, max(h - w, 0) / 2
    theta = math.radians(angle)
    offset = complex(dx, dy) * complex(math.cos(theta), math.sin(theta))
    x, y = center
    return (
        (x - offset.real, y - offset.imag),
        (x + offset.real, y + offset.imag),
        min(w, h),
    )


def stroke(a, b, width):
    axis = sh.Point(a) if a == b else sh.LineString([a, b])
    return axis.buffer(width / 2, quad_segs=48)


def rectangle(x, y, w, h, degrees):
    return rotate(
        sh.box(x - w / 2, y - h / 2, x + w / 2, y + h / 2), degrees, origin=(x, y)
    )


@dataclass(frozen=True)
class Land:
    ref: str
    pin: str
    center: tuple
    net: str
    layers: tuple
    metal: object
    hole: tuple | None = None  # (plated, start, end, diameter)


def design(path):
    pcb = sexpdata.loads(path.read_text())
    parts = {}
    pads = []
    for fp in children(pcb, "footprint"):
        properties = {p[1]: p[2] for p in children(fp, "property")}
        ref = properties["Reference"]
        require(ref not in parts, f"Duplicate PCB reference {ref}")
        parts[ref] = fp
        ox, oy = pos(fp, "at")
        theta = math.radians((vals(fp, "at") + [0])[2])
        for pad in children(fp, "pad"):
            kind, shape = map(str, pad[2:4])
            dx, dy = pos(pad, "at")
            x = ox + dx * math.cos(theta) - dy * math.sin(theta)
            y = oy + dx * math.sin(theta) + dy * math.cos(theta)
            angle = (vals(pad, "at") + [0])[2]
            w, h = vals(pad, "size")
            if shape == "rect":
                geom = rectangle(x, y, w, h, angle)
            elif shape in ("circle", "oval"):
                geom = stroke(*capsule((x, y), w, h, angle))
            else:
                raise ValueError(f"Unsupported pad shape {ref} {shape}")
            hole = None
            drill = vals(pad, "drill")
            if drill:
                dims = drill[1:] if str(drill[0]) == "oval" else [drill[0]] * 2
                if children(drill, "offset"):
                    raise ValueError(f"Offset drill at {ref}")
                hole = (kind != "np_thru_hole", *capsule((x, y), *dims, angle))
            pads.append(
                Land(
                    ref,
                    pad[1],
                    (x, y),
                    one(pad, "net", ""),
                    tuple(vals(pad, "layers")),
                    geom,
                    hole,
                )
            )
    for via in children(pcb, "via"):
        pt = pos(via, "at")
        pads.append(
            Land(
                "VIA",
                "",
                pt,
                one(via, "net"),
                ("*.Cu",),
                stroke(pt, pt, one(via, "size")),
                (True, pt, pt, one(via, "drill")),
            )
        )
    return pcb, parts, pads


def parse(reader, path):
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        data = reader.open(path)
    for w in caught:
        # KiCad puts absolute positioning immediately after the header. Verify the
        # command independently in drill_file before accepting this one warning.
        if reader == cam.ExcellonFile and str(w.message).endswith(
            '"G90": G90 header statement found after end of header'
        ):
            continue
        raise ValueError(str(w.message))
    return data


def primitive(p):
    if isinstance(p, gp.Line):
        return stroke((p.x1, p.y1), (p.x2, p.y2), p.width)
    if isinstance(p, gp.Circle):
        return stroke((p.x, p.y), (p.x, p.y), 2 * p.r)
    if isinstance(p, gp.Rectangle):
        # Preserve the actual rotation of the BT1 RotRect macro.
        return rectangle(p.x, p.y, p.w, p.h, math.degrees(p.rotation))
    if isinstance(p, gp.ArcPoly):
        poly = sh.Polygon(p.approximate_arcs(max_error=0.0002).outline)
        # KiCad joins inner contours with doubled zero-width edges. Use even-odd
        # linework extraction and discard those return paths, never their holes.
        if poly.is_valid:
            return poly
        repaired = sh.make_valid(poly)
        area = sh.union_all([p for p in sh.get_parts(repaired) if p.area])
        if abs(poly.area - area.area) > 1e-6:
            raise ValueError("Ambiguous self-intersecting copper region")
        return area
    raise ValueError(f"Unsupported photoplot feature {type(p).__name__}")


def artwork(layer):
    # Aperture exposure/darkness applies in draw order. Negative mask Gerbers
    # represent the openings, so no full-board inversion is applied here.
    prims = (p for obj in layer.objects for p in obj.to_primitives(cam.MM))
    result = sh.Polygon()
    for dark, group in groupby(prims, lambda p: p.polarity_dark):
        area = sh.union_all([primitive(p) for p in group])
        result = result.union(area) if dark else result.difference(area)
    return result


def drill_file(path, plated, layer_count=2):
    raw = path.read_text()
    typ = f"Plated,1,{layer_count},PTH" if plated else f"NonPlated,1,{layer_count},NPTH"
    require(
        f"TF.FileFunction,{typ}" in raw
        and "\nMETRIC\n" in raw
        and "\nG90\n" in raw
        and "G91" not in raw
        and raw.rstrip().endswith("M30"),
        f"{path.name} plating, units, origin mode or terminator",
    )
    found = []
    for obj in parse(cam.ExcellonFile, path).objects:
        (p,) = obj.to_primitives(cam.MM)
        if isinstance(p, gp.Line):
            found.append((plated, (p.x1, p.y1), (p.x2, p.y2), p.width))
        elif isinstance(p, gp.Circle):
            found.append((plated, (p.x, p.y), (p.x, p.y), 2 * p.r))
        else:
            raise TypeError(f"Unsupported routed feature {p}")
    return found


def compare_drills(pads, holes):
    def key(d):
        plated, a, b, width = d
        return (
            plated,
            *sorted(tuple(round(c, 3) for c in xy) for xy in (a, b)),
            round(width, 3),
        )

    goal = Counter(key(p.hole) for p in pads if p.hole)
    got = Counter(map(key, holes))
    require(
        got == goal,
        f"Drill differences. Missing {list((goal - got).elements())[:3]}, extra {list((got - goal).elements())[:3]}",
    )
    slots = [h for h in holes if h[1] != h[2]]
    require(
        len(slots) == 4 and all(h[0] for h in slots),
        "Expected four plated USB shield slots",
    )
    return f"{len(holes)} drills and routes at 1 µm precision, {len(slots)} plated slots and {sum(not h[0] for h in holes)} unplated holes."


def ipc_pads(path, pads, layer_count=2):
    """Match each IPC probe once, including repeated SH pads, vias and mechanical pins."""
    records = parse(cam.Netlist, path).test_records
    aliases = dict(
        re.findall(r"^P\s+NNAME(\S+)\s+(\S+)", path.read_text(), re.MULTILINE)
    )
    require(
        len(records) == len(pads),
        f"{len(records)} IPC records for {len(pads)} physical lands",
    )
    groups = []
    unused = list(pads)
    for r in records:
        xy = cam.MM(r.x, r.unit), cam.MM(r.y, r.unit)
        ref = "VIA" if r.is_via else r.ref_des
        pin = getattr(r, "pin", None) or r.pin_num or ""
        # CUST 0 resolves to 0.00254 mm. Half a count of error on both axes.
        match = [
            p
            for p in unused
            if p.ref == ref and p.pin == pin and math.dist(p.center, xy) < 0.002
        ]
        require(
            len(match) == 1, f"IPC record {ref}.{pin} at {xy} has {len(match)} matches"
        )
        (p,) = match
        unused.remove(p)
        net = aliases.get(r.net_name, r.net_name) or ""
        require(net == p.net, f"Net mismatch {ref}.{pin}, IPC {net} vs PCB {p.net}")
        if p.hole:
            require(
                p.hole[0] == r.is_plated
                and abs(cam.MM(r.hole_dia, r.unit) - p.hole[-1]) < 0.002,
                f"IPC drill/plating at {xy}",
            )
            if not p.hole[0]:
                continue
        else:
            require(
                r.access_layer == (1 if "F.Cu" in p.layers else layer_count),
                f"IPC access side {xy}",
            )
        groups.append((net or f"NC@{xy}", p))
    return groups


def islands(copper, holes):
    """Subtract drill voids. Only plated barrel perimeters connect the layers."""
    drills = [stroke(*h[1:]) for h in holes]
    voids = sh.union_all(drills)
    faces = [list(sh.get_parts(side.difference(voids))) for side in copper]
    trees = [sh.STRtree(f) for f in faces]
    links = {}

    def root(idx):
        while idx in links:
            idx = links[idx]
        return idx

    for hole, cut in zip(holes, drills):
        if hole[0]:
            # Probe the rim. Inner layers can have a completely clear antipad.
            ring = cut.buffer(0.002).difference(cut)
            pair = []
            for side, tree in enumerate(trees):
                hits = tree.query(ring, predicate="intersects")
                if not len(hits) and side not in (0, len(trees) - 1):
                    continue
                require(
                    len(hits) == 1,
                    f"Plated hole {hole[1]} meets {len(hits)} islands on side {side}",
                )
                pair.append(root((side, int(hits[0]))))
            for barrel in pair[1:]:
                if pair[0] != barrel:
                    links[barrel] = pair[0]
    return faces, trees, root


def connectivity(copper, holes, probes):
    faces, trees, root = islands(copper, holes)
    by_name = defaultdict(set)
    by_geom = defaultdict(set)
    for net, pad in probes:
        if pad.hole:
            sample = stroke(*pad.hole[1:]).buffer(0.01).boundary
            sides = (0, len(faces) - 1)
        else:
            sample = sh.Point(pad.center)
            sides = (0,) if "F.Cu" in pad.layers else (len(faces) - 1,)
        for side in sides:
            hits = trees[side].query(sample, predicate="intersects")
            require(
                len(hits) == 1,
                f"Missing/ambiguous land {pad.ref}.{pad.pin} at {pad.center}",
            )
            island = root((side, int(hits[0])))
            by_name[net].add(island)
            by_geom[island].add(net)
    opens = [f"{n} ({len(g)} islands)" for n, g in by_name.items() if len(g) > 1]
    shorts = [sorted(ns) for ns in by_geom.values() if len(ns) > 1]
    require(not (opens or shorts), f"Open nets {opens}, shorts {shorts}")
    groups = {}
    for side, face in enumerate(faces):
        for i, poly in enumerate(face):
            names = by_geom[root((side, i))]
            require(names, f"Unprobed copper at {poly.bounds}, side {side}")
            groups[side, i] = next(iter(names))
    return faces, groups
