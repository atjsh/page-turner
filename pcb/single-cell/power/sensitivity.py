"""One-variable recovery trials with the same adverse diode and leakage assumptions."""

import hashlib
from concurrent.futures import ThreadPoolExecutor

from trials import Case, deck, describe, replace, solve, write


def cases():
    for option in ("revC", "active", "wide", "boost", "boost2450"):
        for state in ("fresh", "used", "low"):
            for phase, ms in (("insert", 0), ("pair", 15), ("burst", 90)):
                for bulk in (55, 100):
                    for variant in (
                        ("reference", "2.5mA", "eff65")
                        if option.startswith("boost")
                        else ("reference",)
                    ):
                        if bulk == 55 and variant == "reference":
                            # Already in rails.csv
                            continue
                        yield Case(option, state, "lossy", phase, ms), bulk, variant

    # Paired voltage and current adjustment, then a larger reservoir.
    for state in ("fresh", "used", "low"):
        for phase, ms in (("insert", 0), ("pair", 15), ("burst", 90), ("wired", 0)):
            for bulk in (55, 100, 120):
                yield Case("boost2450", state, "lossy", phase, ms), bulk, "3.3V+2.5mA"


def generate(c, bulk, variant):
    d = deck(c)
    if bulk != 55:
        d = replace(d, "bulk=55u", f"bulk={bulk}u")
    if variant.endswith("2.5mA"):
        d = replace(
            d, "V=min(1m,max(0,(3-v(regulated))", "V=min(2.5m,max(0,(3-v(regulated))"
        )
    if variant == "3.3V+2.5mA":
        d = replace(d, "(3-v(regulated))", "(3.3-v(regulated))")
    if variant == "eff65":
        d = replace(d, "I=.8*v(set)", "I=.65*v(set)")
    return d


def run(params):
    k, (c, bulk, variant) = params
    i = 4000 + k
    d = generate(c, bulk, variant)
    trace = solve(i, c, d)
    row = describe(i, c, d, trace)
    boost = c.option.startswith("boost")
    return {
        "id": i,
        "option": c.option,
        "state": c.state,
        "phase": c.phase,
        "interval_ms": c.interval,
        "each_uF": bulk,
        "variant": variant,
        "efficiency": (0.65 if variant == "eff65" else 0.8) if boost else "",
        "limiter_mA": (2.5 if variant.endswith("2.5mA") else 1) if boost else "",
        "floor_V": row["floor_V"],
        "cuts": row["cuts"],
        "path_min_V": row["path_min_V"],
        "battery_ok": row["battery_ok"],
        "input_ok": row["input_ok"],
        "wired_min_V": row["wired_min_V"],
        "wired_cell_mA": float(
            -1e3
            * min(
                trace["i(vcell)"][(trace["time"] >= 0.801) & (trace["time"] <= 1.499)]
            )
        )
        if c.phase == "wired"
        else "",
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=3) as pool:
        write("sensitivity.csv", list(pool.map(run, enumerate(cases()))))
