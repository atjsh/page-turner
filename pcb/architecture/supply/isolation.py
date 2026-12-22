"""Independent limits on return paths and unequal or empty slots during USB use."""

import hashlib
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from simulate import OPTIONS, UPSTREAM, deck, save, solve, substitute


def limits():
    for option, (r, active, _, _) in OPTIONS.items():
        small = option.startswith("1632")
        # Older controls use Panasonic. All replacements are Renata-only trials.
        current = (
            (4 if small else 5)
            if option.endswith(("control", "strict"))
            else (25 if small else 10)
        )
        rin = UPSTREAM.get(option, 0)
        for point, dv, series in [
            ("reservoir", 3.5, r),
            ("VBUS bypass", 5.5, r),
            ("reverse insertion stress", 7, r),
        ] + (
            [("local capacitor", 3.5, rin), ("local capacitor after bypass", 5.5, rin)]
            if active
            else []
        ):
            lo = series * 0.99
            ma = dv / lo * 1e3 if lo else None
            yield {
                "option": option,
                "test": point,
                "delta_V": dv,
                "series_ohm": series,
                "absolute_mA": ma,
                "combined_resistor_mW": ma * dv if lo else None,
                "max_abnormal_mA": current if dv != 7 else None,
                "screen": "unbounded"
                if not lo
                else "stress only"
                if dv == 7
                else "over"
                if ma >= current
                else "below",
            }


def wired_cases():
    for option, (r, active, _, _) in OPTIONS.items():
        if not active:
            continue
        for slots in ("matched", "A-only", "B-only", "weak", "absent"):
            for v in (4.75, 5.25):
                yield option, r, slots, v


def usb_deck(option, r, slots, host):
    # Same USB profile as transient.py. One full-cycle stress remains applied
    # after unplug even when firmware would stop. Measure the blocker separately.
    d = substitute(deck(f"USB-{host}", slots, r, "nom", 7, 7.5), option)
    d = d.replace("PULSE(0 7m 1.505", "PULSE(0 7.7m 1.505")
    d = d.replace(".param rlim=", ".param bulk=55u loss=.3\n.param rlim=")
    d = d.replace(".options", "Bdark src 0 I=95.7u*min(1,max(0,v(src)))\n.options")
    assert "7.7m 1.505" in d
    if option.startswith("1632"):
        d = d.replace("cell_r=20", "cell_r=50").replace(
            "RcellB cb tb 20", "RcellB cb tb 50"
        )
    return d.replace("\nquit", " v(oa) v(ob)\nquit")


def run(job):
    k, case = job
    option, _, slots, host = case
    d = usb_deck(*case)
    raw = solve(f"usb-{k:03}", d)
    t, v, _, a, _, _, _, _, ia = raw[:9]
    b, _, ib = raw[13:16]
    during = (t >= 0.801) & (t <= 1.499)
    after = t >= 1.5
    assert raw.shape[0] == (20 if option in UPSTREAM else 18)
    va, vb = raw[16:18] if option in UPSTREAM else (a, b)

    def backfeed(delta):
        rev = 200e-9 * np.clip(10 * delta, 0, 1)
        return np.trapezoid(rev, t) * 1e6

    def into(i):
        return np.trapezoid(np.maximum(i, 0), t) * 1e6

    return {
        "id": k,
        "option": option,
        "slots": slots,
        "host_V": host,
        "wired_min_V": min(v[during]),
        "after_unplug_V": min(v[after]),
        "A_reverse_path_uC": backfeed(raw[-2] - va),
        "B_reverse_path_uC": backfeed(raw[-1] - vb),
        "A_max_terminal_V": max(a),
        "B_max_terminal_V": max(b),
        "A_net_into_uC": into(ia),
        "B_net_into_uC": into(ib),
        "A_peak_net_into_nA": max(0, max(ia)) * 1e9,
        "B_peak_net_into_nA": max(0, max(ib)) * 1e9,
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


if __name__ == "__main__":
    save("faults.csv", list(limits()))
    with ThreadPoolExecutor(max_workers=4) as pool:
        save("usb.csv", list(pool.map(run, enumerate(wired_cases()))))
