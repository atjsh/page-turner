"""Depth-buffer check of switch concealment. Screen pitch 0.05 mm."""

import math

import numpy as np
from numba import njit

# Blender camera vectors. The object looks the same in each parallel projection.
VIEWS = [
    ((0.0, 0.0, 1.0), (-1.0, 0.0, 0.0)),
    ((0.0, 1.0, 0.0), (-1.0, 0.0, 0.0)),
    ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0)),
    ((0.63, 1.0, 0.73), (-1.0, 0.63, 0.0)),
]


@njit
def scan(vertices, triangles, kind, depth, labels):
    """Rasterize the closest surface, including both triangle windings."""
    ny, nx = depth.shape
    for a, b, c in triangles:
        x, y, z = vertices[a]
        dx, dy, dz = vertices[b] - vertices[a]
        u, v, w = vertices[c] - vertices[a]
        det = dx * v - dy * u
        if abs(det) < 1.0e-10:
            continue
        left = max(0, math.ceil(x + min(0.0, dx, u)))
        right = min(nx - 1, math.floor(x + max(0.0, dx, u)))
        first = max(0, math.ceil(y + min(0.0, dy, v)))
        last = min(ny - 1, math.floor(y + max(0.0, dy, v)))
        for j in range(first, last + 1):
            for i in range(left, right + 1):
                p = ((i - x) * v - (j - y) * u) / det
                q = (dx * (j - y) - dy * (i - x)) / det
                if p >= -1.0e-9 and q >= -1.0e-9 and p + q <= 1.0 + 1.0e-9:
                    level = z + p * dz + q * w
                    if level > depth[j, i]:
                        depth[j, i] = level
                        labels[j, i] = kind


def visibility(parts, views=VIEWS):
    # Include cases where the pressed cap faces away from the observer.
    # No switch, plate or key is deleted to improve the comparison.
    points = []
    for name, (solid, _) in parts.items():
        mesh = solid.to_mesh()
        switch = name.startswith(("Blue base", "Clear lid", "Brown plunger"))
        movable = name[-1] if name.startswith(("Cap ", "Brown plunger")) else None
        points.append(
            (
                np.array(mesh.vert_properties[:, :3], float),
                mesh.tri_verts,
                switch,
                movable,
            )
        )
    counts = []
    for z, x in views:
        z = z / np.linalg.norm(z)
        x = x / np.linalg.norm(x)
        matrix = np.stack([x, np.cross(z, x), z], axis=1)
        base = np.full((1024, 1600), -1.0e4)
        visible = np.zeros(base.shape, dtype=np.int8)
        for p, tris, kind, mover in points:
            if mover is None:
                scan((p @ matrix) * 20 + [799.5, 511.5, 0.0], tris, kind, base, visible)
        for state in (None, "1", "0"):
            depth = base.copy()
            labels = visible.copy()
            for p, tris, kind, mover in points:
                if mover is None:
                    continue
                q = p - [0, 0, 3.05 if state == mover else 0.0]
                scan((q @ matrix) * 20 + [799.5, 511.5, 0.0], tris, kind, depth, labels)
            counts.append(int(labels.sum()))
    return counts
