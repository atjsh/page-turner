"""Solids, binary STL and KiCad input shared by both enclosures. Run via case.py or check.py."""

import re
import shutil
import subprocess
from collections import namedtuple
from decimal import Decimal
from math import cos, dist, radians, sin

import manifold3d as m
import numpy as np

M, C = m.Manifold, m.CrossSection


def union(parts):
    return M.batch_boolean(parts, m.OpType.Add)


def rect(w, d, x=0, y=0, r=0):
    a = C.square((w - 2 * r, d - 2 * r), True)
    return (a.offset(r, quality=48) if r else a).translate((x, y))


def prism(a, z, top):
    return M.extrude(a, top - z).translate((0, 0, z))


def box(x, X, y, Y, z, Z):
    return M.cube([X - x, Y - y, Z - z]).translate((x, y, z))


def solid(points, faces):
    points = np.ascontiguousarray(points, dtype="f")
    return M(m.Mesh(points, np.ascontiguousarray(faces, dtype="I")))


def triangles(q):
    mesh = q.to_mesh()
    return np.array(mesh.vert_properties[:, :3], float)[mesh.tri_verts]


STL = np.dtype([("normal", "<f4", 3), ("points", "<f4", (3, 3)), ("extra", "<u2")])


def write(path, q):
    points = triangles(q)
    n = np.cross(points[:, 1] - points[:, 0], points[:, 2] - points[:, 1])
    data = np.zeros(len(points), STL)
    data["points"] = points
    data["normal"] = n / np.linalg.norm(n, axis=1, keepdims=True)
    path.write_bytes(bytes(80) + np.uint32(len(data)).tobytes() + data.tobytes())


def read(path):
    points = np.frombuffer(path.read_bytes(), STL, offset=84)["points"]
    points, faces = np.unique(points.reshape(-1, 3), axis=0, return_inverse=True)
    return solid(points, faces.reshape(-1, 3))


def tree(text):
    stack = [[]]
    for string, token in re.findall(r'"((?:[^"\\]|\\.)*)"|([()]|[^\s()"]+)', text):
        if token == "(":
            stack.append([])
        elif token == ")":
            done = stack.pop()
            stack[-1].append(done)
        else:
            stack[-1].append(token or string)
    return stack[0][0]


def find(node, name):
    return [n for n in node if isinstance(n, list) and n and n[0] == name]


def numbers(node, name, cast=float):
    return [cast(v) for v in find(node, name)[0][1:] if re.match(r"-?[\d.]", v)]


def at(node):
    x, y, *angle = numbers(node, "at", Decimal)
    return x, y, float(angle[0]) if angle else 0


Pad = namedtuple("Pad", "number kind x y w d turn drill shape u v")


class Part(namedtuple("Part", "kind x y turn side pads fab props")):
    def place(self, q):
        return q.rotate((0, 0, self.turn)).translate((self.x, self.y, 0))


class Board:
    """Product mm. Pad u,v are footprint local, x,y and turn are absolute."""

    def __init__(self, here, name, origin):
        self.path = here.parent / "pcb" / name / f"{name}.kicad_pcb"
        board = tree(self.path.read_text())
        self.thickness, = numbers(find(board, "general")[0], "thickness")
        self.origin = origin
        ox, oy = (Decimal(str(v)) for v in origin)

        # Keep KiCad's exact decimals through the origin shift and quarter turns.
        # Tiny residuals on an axis change the triangulation of round holes.
        def point(g, key):
            x, y = numbers(g, key, Decimal)
            return float(x - ox), float(oy - y)

        lines = []
        for kind in ("gr_line", "gr_arc"):
            for g in find(board, kind):
                if find(g, "layer")[0][1] == "Edge.Cuts":
                    keys = ("start", "mid", "end") if kind == "gr_arc" else ("start", "end")
                    lines.append([point(g, k) for k in keys])
        # shortcut: chord through each small corner arc midpoint, subdivide for larger arcs.
        contours = []
        while lines:
            edge = lines.pop()
            while dist(edge[0], edge[-1]) >= 0.01:
                assert lines, f"{name}: open Edge.Cuts"
                line = min(lines, key=lambda q: min(dist(edge[-1], q[0]), dist(edge[-1], q[-1])))
                lines.remove(line)
                if dist(edge[-1], line[-1]) < dist(edge[-1], line[0]):
                    line.reverse()
                assert dist(edge[-1], line[0]) < 0.01, f"{name}: disconnected Edge.Cuts"
                edge.extend(line[1:])
            contours.append(edge)
        # The largest loop is the profile. Smaller loops are routed openings.
        self.edge, *self.cutouts = sorted(contours, key=lambda e: abs(sum(
            a[0] * b[1] - a[1] * b[0] for a, b in zip(e, e[1:])
        )), reverse=True)
        self.parts = {}
        for f in find(board, "footprint"):
            props = {p[1]: p[2] for p in find(f, "property")}
            x, y, turn = at(f)
            x, y = x - ox, oy - y
            c, s = cos(radians(turn)), sin(radians(turn))
            c, s = (Decimal(int(v) if turn % 90 == 0 else v) for v in (c, s))
            pads, fab = [], []
            for p in find(f, "pad"):
                a, b, angle = at(p)
                drill = numbers(p, "drill") if find(p, "drill") else []
                pads.append(Pad(p[1], p[2], float(x + a * c + b * s), float(y + a * s - b * c),
                                *numbers(p, "size"), angle, drill, p[3], float(a), -float(b)))
            side = find(f, "layer")[0][1]
            for g in find(f, "fp_rect"):
                if find(g, "layer")[0][1] == side[0] + ".Fab":
                    a, b = numbers(g, "start")
                    A, B = numbers(g, "end")
                    fab.append((min(a, A), max(a, A), -max(b, B), -min(b, B)))
            pads.sort(key=lambda p: (p.number, p.x, p.y))
            fab.sort(key=lambda r: r[0] - r[1])  # widest first
            self.parts[props["Reference"]] = Part(f[1].split(":")[-1], float(x), float(y), turn, side, pads, fab, props)

    def solid(self, z, quality=72):
        def loop(edge):
            plan = C([edge])
            return C([edge[::-1]]) if plan.is_empty() else plan

        plan = loop(self.edge)
        for cutout in self.cutouts:
            plan -= loop(cutout)
        for part in self.parts.values():
            for p in part.pads:
                if p.drill:
                    w, d = (p.drill * 2)[:2]
                    r = min(w, d) / 2
                    end = C.circle(r, quality).translate((r - w / 2, r - d / 2))
                    hole = (end + end.rotate(180)).hull() if w != d else end
                    plan -= hole.rotate(p.turn).translate((p.x, p.y))
        return prism(plan, z, z + self.thickness)

    def letters(self, file, z):
        """Front and back silkscreen in the same frame as the solid."""
        return self.artwork(file, z, "silkscreen")

    def artwork(self, file, z, layer):
        """Outward faces of a KiCad layer, in front/back order. The mask is at z."""
        cli = shutil.which("kicad-cli") or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
        command = [cli, "pcb", "export", "stl", "--no-components", "--no-board-body", f"--include-{layer}"]
        subprocess.run([*command, "-f", "-o", file, self.path], check=True, capture_output=True)
        points = np.array(re.findall(r"vertex +(\S+) +(\S+) +(\S+)", file.read_text()), float).reshape(-1, 3, 3)
        file.unlink()
        if layer == "tracks":
            # Exclude the walls and inner faces of the copper. KiCad exports the tracks as solids.
            heights = points[:, :, 2]
            points = points[(heights == heights.min()).all(1) | (heights == heights.max()).all(1)]
        front = points[:, 0, 2] > self.thickness / 2
        relief = 0.01 if layer == "tracks" else 0.02
        x, y = self.origin
        for pick, h in ((front, z + self.thickness + relief), (~front, z - relief)):
            p = (points[pick] * (1, 1, 0) + (-x, y, h)).reshape(-1, 3)
            yield p, np.arange(len(p)).reshape(-1, 3)


TOUCH = 1e-4  # mm³ of overlap that still counts as touching


def overlap(a, b):
    p, q = a.bounding_box(), b.bounding_box()
    if any(p[k] > q[k + 3] or p[k + 3] < q[k] for k in range(3)):
        return 0
    return (a ^ b).volume()


class Group:
    """Parts that stand still together."""

    def __init__(self, items):
        self.items, self.all = dict(items), union(list(items.values()))

    def hit(self, q, limit=TOUCH):
        if overlap(q, self.all) <= limit:
            return ""
        names = [n for n, p in self.items.items() if overlap(q, p) > 0]
        return ", ".join(names) or "several parts"
