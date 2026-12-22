"""Generate behavioral ngspice variants without touching the Rev C source or reports."""

import csv
import hashlib
import re
import runpy
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/architecture/power"
BASE = runpy.run_path(str(ROOT / "pcb/power.py"))
# Module or chip data plus an explicit 0.6 mA allowance. See README.
RADIOS = {
    "ISP1807-LR": 7,
    "ISP1907-HT": 6.7,
    "ISP2053-AX": 4.7,
    "STM32WB5MMG": 5.8,
    "DA14695MOD": 6.4,
}
PAIRS = {
    "matched": (3, 3, 20, 20),
    "aged": (3, 3, 45, 45),
    "delta50": (3, 2.95, 45, 45),
    "delta100": (3, 2.9, 45, 45),
    "A-only": (3, 0, 20, 20),
    "B-only": (0, 3, 20, 20),
    "weak": (3, 2.5, 20, 60),
    "weak-both": (2.7, 2.7, 45, 45),
    "dead": (3, 1.8, 20, 60),
    "reverse": (3, -3.3, 20, 20),
    "absent": (0, 0, 20, 20),
}


def write(name, rows):
    rows = list(rows)
    with (HERE / name).open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    print(name, len(rows))


def cases():
    # The first test is the original deck, byte for byte.
    yield "control", "A-only", 390, "nom", 7, 7.5
    for radio, i in RADIOS.items():
        for state in ("A-only", "matched"):
            for r in (390, 750):
                for corner in ("nom", "lossy"):
                    yield radio, state, r, corner, i, 7.5
    for state in ("matched", "A-only", "absent"):
        for ma in (12, 16):
            for resistor in (47, 39):
                yield f"USB-4.75-{resistor}", state, 390, "lowUSB", ma, 0
    for state in PAIRS:
        if state != "absent":
            for corner in ("nom", "lossy"):
                yield "repeat", state, 390, corner, 7, 7.5
            yield "insertion", state, 390, "nom", 0, 0
        for v in [4.75, 5.25]:
            yield f"USB-{v}", state, 390, "nom", 7, 7.5
    for state in ("matched", "A-only", "B-only", "weak", "reverse", "absent"):
        yield "swap", state, 390, "nom", 7, 7.5
        yield "slider-off", state, 390, "nom", 0, 0
    for state in ("dead", "reverse"):
        for r in (390, 750):
            yield "short-B", state, r, "nom", 0, 0
    for state in ("matched", "A-only"):
        for interval in (15, 30, 45, 60, 100):
            yield "interval", state, 390, "nom", 7, interval
        yield "remove-A", state, 390, "nom", 7, 7.5
        yield "keyburst", state, 390, "lossy", 16, 10


def deck(test, state, ohm, corner, ma, ms):
    a, b, ra, rb = PAIRS[state]
    loss = corner == "lossy"
    k, usb = "radio", 0
    if test.startswith("USB"):
        k, usb = "handover", float(test.split("-")[1])
    if test == "insertion":
        k = "insert"
    if test in ("short-B", "slider-off"):
        k, usb = ("lost-usb" if test == "short-B" else "off"), 5.25
    if test == "remove-A":
        k = "cell-out"
    d = BASE["circuit"](
        {
            "kind": "corner" if loss else k,
            "v": a,
            "r": ra,
            "c": 55 if loss else 100,
            "i": ma,
            "interval": ms,
            "usb": usb,
            "cable": "open",
            "corner": corner,
        }
    )
    if test == "control":
        return d
    r = ohm * (1.01 if loss else 1)
    d = d.replace("R3 terminal limit 390", f"R3 terminal limit {r}")
    source = f"PWL(0 0 1m 0 2m {b})" if k == "insert" else str(b)
    extra = f"""VcellB cb 0 {source}
RcellB cb tb {rb if b else 1e12}
R3B tb lb {r}
D1B lb src protect
R14B tb mb 2meg
R12B mb sb 2meg
R13B sb 0 300k
R15B sb 0 300k
C13B sb 0 10n
"""
    if test == "short-B":
        extra = extra.replace("D1B lb src protect", "Rshort lb src 1m")
    if test == "swap":
        # Idealized priority contact, 5 ms break before make.
        d = d.replace("D1 limit src", "D1 limit selectA")
        extra = extra.replace("D1B lb src", "D1B lb selectB")
        extra += """Vsa sa 0 PWL(0 3 .49999 3 .5 0)
Vsb ss 0 PWL(0 0 .50499 0 .505 3)
Ss1 selectA src sa 0 mech
Ss2 selectB src ss 0 mech
"""
    if test == "keyburst":
        d = d.replace("1.5m 10m)", "5m 10m 3)")
    if test == "remove-A":
        d = d.replace("1.5m 10m)", "1.5m 7.5m)").replace(
            ".tran 2e-05 0.7", ".tran 80u 2"
        )
    if corner == "lowUSB":
        d = d.replace("I=12m*v(work)", f"I={ma}m*v(work)")
        d = d.replace(
            "R6 reg soft 47", f"R6 reg soft {float(test.split('-')[2]) * 1.01}"
        )
        d = d.replace(".options", ".param vreg=3.207 loss=.3 startup=600u\n.options")
    if k == "handover":
        # Start cold if no cells. Give USB 0.75 s to charge the bank, then exercise a sustained wired load.
        d = (
            d.replace("200m ", "1500m ")
            .replace("200.2m ", "1500.2m ")
            .replace("400m ", "3500m ")
        )
        d = d.replace("199.9m ", "1499.9m ").replace("199.91m ", "1499.91m ")
        d = d.replace(
            "150m 0 150.1m 1 199m 1 199.1m 0", "800m 0 800.1m 1 1499m 1 1499.1m 0"
        )
        d = d.replace(".tran 2e-05 0.4", ".tran 80u 3.5")
        assert "1499.91m" in d and "1499.1m" in d and ".tran 80u 3.5" in d
        extra += """Idemand 0 request PULSE(0 7m 1.505 3u 3u 1.5m 7.5m)
Rreq request 0 1
Bload vdd 0 I=v(request)*min(1,max(0,v(vdd)-.5))
"""
    return d.replace(".options", extra + ".options").replace(
        "v(uv) v(reg)\n", "v(uv) v(reg) v(tb) v(sb) i(VcellB)\n"
    )


def simulate(item, count=6):
    idx, case = item
    test, state, r, corner, ma, ms = case
    work = WORK / f"case-{idx:03}"
    work.mkdir(parents=True, exist_ok=True)
    d = deck(*case)
    for cap in (3, 7, 8, 9, 10, 11)[count:]:
        d = d.replace(f"C{cap} src 0 {{bulk}}\n", "")
    assert d.count(" src 0 {bulk}") == count
    (work / "run.cir").write_text(d)
    trace = work / "trace.dat"
    trace.unlink(missing_ok=True)
    p = subprocess.run(
        ["ngspice", "-b", "run.cir"],
        cwd=work,
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=120,
    )
    (work / "log").write_bytes(p.stdout)
    if p.returncode or not trace.exists() or b"aborted" in p.stdout.lower():
        raise ValueError(f"Simulation failed in {work}")
    raw = np.loadtxt(trace).T
    t, v, _src, ta, sa, vbus, _, en, ia, usb = raw[:10]
    if test == "control":
        tb, sb, ib = [np.zeros_like(t)] * 3
    else:
        tb, sb, ib = raw[13:]
    stop = float(re.search(r"\.tran \S+ (\S+)", d)[1])
    assert t[-1] >= stop - 1e-6 and np.isfinite(raw).all()
    wired = test.startswith("USB")
    after = t >= (
        1.5 if wired else 0.505 if test == "swap" else 0.02 if test == "remove-A" else 0
    )
    data = (t > 0.801) & (t < 1.499) if wired else np.zeros_like(t, dtype=bool)

    def out(x):
        return round(float(x), 7)

    def first(x):
        return out(t[np.flatnonzero(x)[0]] * 1000) if np.any(x) else ""

    def mean_current(x):
        n = t >= stop - (0.075 if ms or wired else stop / 2)
        return out(-1e3 * np.trapezoid(x[n], t[n]) / (t[-1] - t[n][0]))

    def charge(x):
        return out(1e6 * np.trapezoid(np.maximum(x, 0), t))

    ans = {
        "test": test,
        "cells": state,
        "R_ohm": r,
        "corner": corner,
        "peak_mA": 7 if wired else ma,
        "period_ms": 7.5 if wired else ms,
        "stop_s": stop,
        "min_V": out(min(v[after])),
        "end_V": out(v[-1]),
        "first_2V4_ms": first(v >= 2.4),
        "below_2V3_ms": first(after & (v < 2.3)),
        "starts": int(np.sum(np.diff((en >= 1).astype(int)) == 1)),
        "cuts": int(np.sum(np.diff((en >= 1).astype(int)) == -1)),
        "wired_min_V": out(min(v[data])) if wired else "",
        "wired_VBUS_min_V": out(min(vbus[data])) if wired else "",
        "wired_load_mA": ma if corner == "lowUSB" else 12 if wired else 0,
        "host_peak_mA": out(-min(usb) * 1e3),
        "host_return_mA": out(max(0, max(usb)) * 1e3),
        "A_min_V": out(min(ta[after])),
        "B_min_V": out(min(tb[after])),
        "A_end_sensed_V": out(sa[-1] * 4.15 / 0.15),
        "B_end_sensed_V": out(sb[-1] * 4.15 / 0.15),
        "A_tail_mA": mean_current(ia),
        "B_tail_mA": mean_current(ib),
        "A_positive_uC": charge(ia),
        "B_positive_uC": charge(ib),
        "A_positive_peak_mA": out(max(0, max(ia)) * 1e3),
        "B_positive_peak_mA": out(max(0, max(ib)) * 1e3),
        "sha256": hashlib.sha256(d.encode()).hexdigest(),
    }
    return ans


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        rows = list(pool.map(simulate, enumerate(cases())))
    with (ROOT / "validation/evidence/power.csv").open() as f:
        ref = next(r for r in csv.DictReader(f) if r["case"] == "032-radio")
    assert rows[0]["sha256"] == ref["sha256"]
    assert abs(rows[0]["min_V"] - float(ref["minimum_V"])) < 0.001
    write("transient.csv", rows)
