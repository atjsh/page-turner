"""Retain bucket extrema for the offline waveform display."""

import csv
import json
from hashlib import sha256

import numpy as np
from simulate import HERE, WORK


def extract(r):
    path = WORK / f"burst-{int(r['id']):03}"
    assert sha256((path / "run.cir").read_bytes()).hexdigest() == r["deck_sha256"]
    t, v = np.loadtxt(path / "trace.dat", usecols=(0, 1), unpack=True)
    assert abs(v.min() - float(r["overall_V"])) < 1e-6
    ms = (t - 1.0025) * 1000
    use = np.flatnonzero((ms >= -20) & (ms <= 120))
    points = []
    buckets = np.floor(ms[use] * 2)
    for ids in np.split(use, np.flatnonzero(np.diff(buckets)) + 1):
        lo, hi = ids[np.argmin(v[ids])], ids[np.argmax(v[ids])]
        points.extend(
            [round(float(ms[i]), 4), round(float(v[i]), 5)] for i in sorted({lo, hi})
        )
    return points


if __name__ == "__main__":
    with (HERE / "burst.csv").open() as f:
        rows = {r["id"]: extract(r) for r in csv.DictReader(f)}
    (HERE / "waves.json").write_text(
        json.dumps(rows, separators=(",", ":"), allow_nan=False) + "\n"
    )
