"""After 133 connection events, replace the next four intervals by three overloads."""

import hashlib
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from simulate import OPTIONS, UPSTREAM, battery, save, solve


def cases():
    for option in UPSTREAM:
        for oc in (3, 2.9):
            for bulk in (55, 75, 100, 120):
                yield option, oc, bulk


def stress(option, oc, bulk):
    d = battery(option, "overlap", oc, OPTIONS[option][3], 95.7, False, oc)
    # At 1002.5 ms pause ordinary events for 30 ms and request 3 x 16 mA instead.
    # VDD threshold crossings remain failures even when the load later recovers.
    target = "Idemand 0 request PULSE(0 7.7m 5m 3u 3u 1.5m 7.5m)"
    seq = """Idemand 0 request PULSE(0 7.7m 5m 3u 3u 1.5m 7.5m 133)
Ioverload 0 request PULSE(0 16m 1002.5m 3u 3u 5m 10m 3)
Iresume 0 request PULSE(0 7.7m 1032.5m 3u 3u 1.5m 7.5m)"""
    assert target in d and "bulk=55u" in d
    return (
        d.replace(target, seq)
        .replace("bulk=55u", f"bulk={bulk}u")
        .replace("v(inA) v(inB)", "v(inA) v(request)")
    )


def run(job):
    idx, (option, oc, bulk) = job
    d = stress(option, oc, bulk)
    raw = solve(f"burst-{idx:03}", d)
    t, v = raw[:2]
    current = raw[-1]
    assert np.count_nonzero(np.diff((current > 0.015).astype(int)) == 1) == 3
    assert (
        np.count_nonzero(np.diff((current[t < 1.0025] > 0.007).astype(int)) == 1) == 133
    )
    return {
        "id": idx,
        "option": option,
        "OC_V": oc,
        "each_uF": bulk,
        "before_V": min(v[t < 1.0025]),
        "burst_V": min(v[(t >= 1.0025) & (t < 1.0325)]),
        "overall_V": min(v),
        "last_cycle_V": min(v[t >= 1.9925]),
        "cuts": sum(np.diff((raw[7] >= 1).astype(int)) == -1),
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        save("burst.csv", list(pool.map(run, enumerate(cases()))))
