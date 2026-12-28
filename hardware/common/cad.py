"""Solids, binary STL and KiCad input shared by both enclosures. Run via case.py or check.py."""

import re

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


def numbers(node, name):
    return [float(v) for v in find(node, name)[0][1:] if re.match(r"-?[\d.]", v)]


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
