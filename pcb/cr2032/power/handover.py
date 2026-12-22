"""Follow a physical cable event through renewed advertising, link and first tap demand."""

import hashlib
import math
import re
from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from itertools import product

import numpy as np
from model import DESIGNS, Trial, deck, save, solve, wake

EVENTS = ("unplug", "bounce", "collapse", "sleep", "long-wire", "replace")
LINKS = ("normal", "fast")


def body(c, link=None, start=None):
    d, _, _ = deck(c)
    delay = 0 if c.case in ("long-wire", "replace") else 5000
    if link is None:
        loads, change, end = "", 900, 4000
    else:
        loads, change, end = wake(replace(c, case=link))

        def later(m):
            return m[1] + f"{float(m[2]) + delay + start}m"

        loads = re.sub(r"(?<=PULSE\(0 )([0-9.]+m )([0-9.]+)m", later, loads)
        change += start
        end += start
    d, n = re.subn("Ipost .*", loads, d)
    assert n == 1
    d = d.replace(f".tran 350u {1700 + delay}m", f".tran 150u {end + delay}m")
    return d, change, end


def replay(c):
    probe, x, _ = solve(c, body(c))

    def ready(x):
        t = x["t"] * 1000
        bad = (x["run"] < 0.99) | (x["vdd"] < 2.4)
        drops = np.flatnonzero((t >= 900) & bad)
        if drops.size and drops[-1] == len(t) - 1:
            return None
        return 0 if not drops.size else t[drops[-1] + 1] - 900

    at = ready(x)
    assert at is not None
    # At least 50 ms for contact bounce / cable qualification, then five
    # further milliseconds before the first CPU pulse. Not a CPU boot trace.
    start = 900 + max(50, math.ceil(at))
    for link in LINKS:
        row, y, tap = solve(c, body(c, link, start))
        t = y["t"] * 1000
        up = y["run"] > 0.99
        cuts = np.flatnonzero(np.diff(up.astype(int)) == -1) + 1
        cuts = int((t[cuts] >= 900).sum())
        after = t >= start
        minimum = y["vdd"][after].min()
        initial = y["vdd"][(t >= start + 1050) & (t < tap)].min()
        adc = np.interp(start + 20, t, y["adc"]) * 4150 / 150
        vin = y["input"][after].min() if c.arch in ("battery", "common") else None
        valid = (
            minimum > 2.3
            and up[after].all()
            and y["raw"][after].min() > 2.50
            and adc >= 2.65
            and np.interp(start + 20, t, y["vdd"]) >= 2.4
            and cuts <= 1
            and (vin is None or vin >= 1.8)
        )
        yield {
            "arch": c.arch,
            "case": c.case,
            "link": link,
            "stable_ms": at,
            "cuts": cuts,
            "planned_wake_ms": start - 900,
            "first_tap_load_ms": tap - 900,
            "raw_check_V": adc,
            "vdd_min_V": minimum,
            "connect_V": initial,
            "turn_V": y["vdd"][t >= tap].min(),
            "input_V": vin,
            "inner_screen": bool(valid),
            "readiness_sha256": probe["sha256"],
            "sha256": row["sha256"],
        }


def signature(c, link, start):
    return hashlib.sha256(body(c, link, start)[0].encode()).hexdigest()


if __name__ == "__main__":
    trials = [Trial(a, k) for a, k in product(DESIGNS, EVENTS)]
    with ThreadPoolExecutor(5) as pool:
        save(
            "handover.csv",
            [r for pair in pool.map(lambda t: list(replay(t)), trials) for r in pair],
        )
