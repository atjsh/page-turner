"""Independent 2D quasi-static differential line, finite volume on a graded grid."""

import itertools

import numpy as np
from scipy.constants import c, epsilon_0
from scipy.sparse import coo_matrix
from scipy.sparse.linalg import spsolve


def mesh(planes, n):
    """Cosine spacing includes every interface and resolves corner fields."""
    xs = [p for p in sorted(set(planes)) if np.isfinite(p)]
    chunks = []
    for p, q in itertools.pairwise(xs):
        count = max(3, round(n * ((q - p) / 120) ** 0.43))
        chunks.append(
            p + (q - p) * (1 - np.cos(np.linspace(0, np.pi, count, endpoint=False))) / 2
        )
    return np.r_[*chunks, xs[-1]]


def impedance(w, g, h, t, dk, m, s, n=10, extent=1000):
    """Inputs in µm. Reference plane at -h and copper sits on dielectric."""
    a = g / 2
    b = a + w
    d = b + s
    x = mesh([0, a, b, d, extent], n)
    y = mesh([-h, 0, m, t, t + m, extent], n)
    xx, yy = np.meshgrid(x, y)
    signal = (xx >= a) & (xx <= b) & (yy >= 0) & (yy <= t)
    ground = (
        (xx == 0)
        | (yy == -h)
        | (xx == extent)
        | (yy == extent)
        | ((xx >= d) & (yy >= 0) & (yy <= t))
    )
    free = (~(signal | ground)).ravel()
    # Assign material on each cell. Face conductance sums two half-cells.
    xc, yc = np.meshgrid((x[1:] + x[:-1]) / 2, (y[1:] + y[:-1]) / 2)
    over = ((xc > a) & (xc < b)) | (xc > d)
    dielectric = np.where(yc < 0, dk, np.where(yc < np.where(over, t + m, m), 3.7, 1.0))
    grid = np.arange(xx.size).reshape(xx.shape)
    i = np.r_[grid[:, :-1].ravel(), grid[:-1].ravel()]
    j = np.r_[grid[:, 1:].ravel(), grid[1:].ravel()]
    dx = np.diff(x)[None, :]
    dy = np.diff(y)[:, None]

    def cap(e):
        u = 0.5 * e * dy / dx
        v = 0.5 * e * dx / dy
        gx = np.vstack([u, np.zeros(x.size - 1)]) + np.vstack([np.zeros(x.size - 1), u])
        gy = np.column_stack([v, np.zeros(y.size - 1)]) + np.column_stack(
            [np.zeros(y.size - 1), v]
        )
        cond = np.r_[gx.ravel(), gy.ravel()]
        k = coo_matrix(
            (np.r_[cond, cond, -cond, -cond], (np.r_[i, j, i, j], np.r_[i, j, j, i])),
            shape=(xx.size, xx.size),
        ).tocsr()
        volts = signal.astype(float).ravel()
        volts[free] = spsolve(k[free][:, free], -(k @ volts)[free])
        return np.dot(cond, (volts[i] - volts[j]) ** 2)

    return 2 / (c * epsilon_0 * np.sqrt(cap(dielectric) * cap(1)))
