"""Behavioral auxiliary USB branch. No action on the battery chain."""

import csv
import hashlib
import subprocess
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from study import HERE, WORK, cases, make


def tests():
    for c in cases():
        key, _load, _model, _, _, volts, _ = c
        if key == "47" and volts != 3.3:
            for state in ("VDD", "stuck"):
                yield c, state
    for bulk in (55, 120, 220):
        yield ("47", 16, "0.50", 4.7, 600, 3.207, bulk), "early"


def run(item):
    j, (case, state) = item
    _, load, model, c2, start, volts, bulk = case
    folder = WORK / f"stage-{j:02}"
    folder.mkdir(exist_ok=True, parents=True)
    deck, r, _ = make(case)
    rb = 39 * (1.01 if load else 0.99)
    ctrl = "vdd" if state != "stuck" else "reg"
    cond = f"""R6B reg sw39 {rb}
S39 sw39 soft {ctrl} 0 enable39
.model enable39 SW(Ron=.30 Roff=1e10 Vt=1.5 Vh=.2)
"""
    if state == "stuck":
        cond = cond.replace("S39 sw39 soft reg 0 enable39", "Rstuck sw39 soft .30")
    assert "R6A reg soft" in deck
    deck = deck.replace(".options", cond + ".options").replace(
        "v(uv) v(reg)", "v(uv) v(reg) v(reg,sw39)"
    )
    if state == "early":
        deck = deck.replace("bulk=100u", f"bulk={bulk}u")
        deck = deck.replace(
            "I=16m*v(work)", "I=16m*v(work)*min(1,max(0,(v(vdd)-1.3)*5))"
        )
        deck = deck.replace("800m 0 800.1m 1", "21m 0 21.1m 1")
    (folder / "run.cir").write_text(deck)
    trace = folder / "trace.dat"
    trace.unlink(missing_ok=True)
    p = subprocess.run(
        ["ngspice", "-b", "run.cir"],
        cwd=folder,
        check=True,
        timeout=80,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    (folder / "log").write_bytes(p.stdout)
    assert b"aborted" not in p.stdout.lower()
    t, rail, en, host, da, db = np.loadtxt(
        trace, usecols=(0, 1, 7, 9, 10, 13), unpack=True
    )
    assert t[-1] >= (3.499 if load else 0.1599)
    trace.unlink()
    wired = (t > 0.801) & (t < 1.499) if load else (t >= 0.145)
    attach = 0.020 if load else 0.001
    m = (t >= attach) & (t <= attach + 0.1)
    cross = t[rail >= 2.3]
    results = {
        "mode": state,
        "VUSB": 4.75 if load else 5.25,
        "Vreg_set": volts,
        "load_mA": load,
        "D2": model,
        "C2_uF": c2,
        "startup_us": start,
        "bulk_each_uF": bulk,
        "min_window_V": rail[wired].min(),
        "first_2V3_ms": cross[0] * 1e3 if cross.size else "",
        "cuts_attached": int(np.sum(np.diff((en[t < 1.499] >= 1).astype(int)) == -1)),
        "peak_host_mA": -1e3 * host.min(),
        "window_host_peak_mA": -1e3 * host[wired].min(),
        "excess_uC": np.trapezoid(np.maximum(-host[m] - 0.1, 0), t[m]) * 1e6,
        "peak_R6_mA": 1e3 * max(da / r + db / rb),
        "peak_47_mW": 1e3 * max(da**2 / r),
        "peak_39_mW": 1e3 * max(db**2 / rb),
        "sha256": hashlib.sha256(deck.encode()).hexdigest(),
    }
    return {
        k: round(float(v), 7) if isinstance(v, float | np.floating) else v
        for k, v in results.items()
    }


if __name__ == "__main__":
    with ThreadPoolExecutor(6) as pool:
        rows = list(pool.map(run, enumerate(tests())))
    with (HERE / "staged.csv").open("w", newline="") as stream:
        out = csv.DictWriter(stream, fieldnames=list(rows[0]), lineterminator="\n")
        out.writeheader()
        out.writerows(rows)
    print(len(rows), "staged cases")
