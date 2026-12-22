"""USB-only no-cell fixture. Outputs are sensitivity comparisons, not acceptance limits."""

import csv
import hashlib
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/architecture/wired"
sys.path.insert(0, str(HERE.parent / "power"))
import transient

OPTIONS = {
    "47": (47, 1),
    "43x2": (43, 2),
    "22": (22, 1),
    "24": (24, 1),
    "51x2": (51, 2),
    "56x2": (56, 2),
    "62x2": (62, 2),
}
CIRCUIT = transient.BASE["circuit"]


def cases():
    for resistor in OPTIONS:
        for load in (12, 16):
            for model in ("nominal", "0.50"):
                yield resistor, load, model, 4.7, 600, 3.207, 100
    for c2 in (1.5, 5.17):
        for start in (200, 600):
            yield "47", 0, "nominal", c2, start, 3.3, 100
    for resistor in OPTIONS:
        for c2 in (1.5, 5.17):
            for start in (200, 600):
                yield resistor, 0, "nominal", c2, start, 3.393, 100
        for bulk in (55, 120, 220):
            yield resistor, 0, "0.20", 5.17, 200, 3.393, bulk


def make(case):
    key, load, model, c2, start, volts, bulk = case
    individual, count = OPTIONS[key]
    ref = not load and volts == 3.3
    actual = individual * (1.01 if load else 1 if ref else 0.99)
    if load:
        d = transient.deck("USB-4.75-47", "absent", 390, "lowUSB", load, 0)
        old = "R6 reg soft 47.47"
    else:
        d = CIRCUIT(
            {
                "kind": "inrush",
                "v": 0,
                "usb": 5.25,
                "c2": c2,
                "startup": start,
                "c": bulk,
            }
        )
        old = "R6 reg soft 47"
        if not ref:
            d = d.replace(".options", f".param vreg={volts}\n.options")
    assert old in d
    if not ref:
        d = d.replace(
            old, "\n".join(f"R6{chr(65 + i)} reg soft {actual}" for i in range(count))
        )
    if model != "nominal":
        assert "D2 soft src schottky" in d
        d = d.replace(
            "D2 soft src schottky",
            f"Bstress soft src I=max(0,(v(soft,src)-{model})/.01)",
        )
    return d, actual, count


def largest(t, a):
    """Estimate the largest region above 100 mA, merging gaps shorter than 100 µs."""
    hot = np.flatnonzero(a > 0.100)
    if not hot.size:
        return 0
    pulses = np.split(hot, np.flatnonzero(np.diff(t[hot]) >= 100e-6) + 1)

    def region(ids):
        window = slice(max(ids[0] - 1, 0), ids[-1] + 2)
        return np.trapezoid(np.maximum(0, a[window] - 0.1), t[window]) * 1e6

    return max(map(region, pulses))


def evaluate(item):
    idx, case = item
    key, load, model, c2, start, volts, bulk = case
    deck, ohm, n = make(case)
    folder = WORK / f"{idx:03}"
    folder.mkdir(exist_ok=True, parents=True)
    (folder / "run.cir").write_text(deck)
    trace = folder / "trace.dat"
    trace.unlink(missing_ok=True)
    p = subprocess.run(
        ["ngspice", "-b", "run.cir"],
        cwd=folder,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=90,
        check=True,
    )
    (folder / "log").write_bytes(p.stdout)
    assert b"aborted" not in p.stdout.lower()
    t, vdd, _src, vbus, en, host, drop, _reg = np.loadtxt(
        trace, usecols=(0, 1, 2, 5, 7, 9, 10, 12), unpack=True
    )
    assert t[-1] >= (3.499 if load else 0.1599) and np.isfinite(vdd).all()
    trace.unlink()
    host = -host
    per = drop**2 / ohm
    interval = (t > 0.801) & (t < 1.499) if load else (t >= 0.145) & (t <= 0.16)
    attach = 0.020 if load else 0.001

    def integ(a, ms):
        mask = (t >= attach) & (t <= attach + ms * 0.001)
        return np.trapezoid(a[mask], t[mask])

    charge = 1e6 * integ(np.maximum(host - 0.1, 0), 100)
    rail = float(vdd[interval].min())
    wired = int(np.sum(np.diff((en[t < 1.499] >= 1).astype(int)) == -1))
    period = (t >= attach) & (t <= attach + 0.100)
    row = {
        "R6": key,
        "parts": n,
        "each_actual_ohm": ohm,
        "net_ohm": ohm / n,
        "host_V": 4.75 if load else 5.25,
        "set_V": volts,
        "wired_mA": load,
        "D2": model,
        "C2_uF": c2,
        "startup_us": start,
        "bulk_each_uF": bulk,
        "window_min_VDD_V": rail,
        "window_min_VBUS_V": vbus[interval].min(),
        "window_host_peak_mA": host[interval].max() * 1000,
        "cuts_attached": wired,
        "after_detach_V": vdd[-1] if load else "",
        "host_peak_mA": 1000 * host.max(),
        "host_above_100_duration_ms": 1e3 * integ((host > 0.1).astype(float), 100),
        "charge_first_ms_uC": 1e6 * integ(np.maximum(host, 0), 1),
        "excess_100ms_uC": charge,
        "largest_region_uC": largest(t[period], host[period]),
        "peak_R6_total_mA": 1e3 * drop.max() * n / ohm,
        "peak_per_part_mW": 1e3 * per.max(),
        "energy_first_100ms_per_part_mJ": 1e3 * integ(per, 100),
        "window_per_part_mW": 1e3 * per[interval].max(),
        "hard_bound_per_part_mW": 1e3 * 3.393**2 / (OPTIONS[key][0] * 0.99),
        "window_above_2V3": rail > 2.3,
        "attach_excess_le_50uC": charge <= 50 if not load else "",
        "sha256": hashlib.sha256(deck.encode()).hexdigest(),
    }
    return {
        k: round(float(v), 7) if isinstance(v, float | np.floating) else v
        for k, v in row.items()
    }


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=6) as pool:
        rows = list(pool.map(evaluate, enumerate(cases())))
    with (ROOT / "validation/evidence/power.csv").open() as f:
        refs = {r["sha256"]: r for r in csv.DictReader(f) if r["kind"] == "inrush"}
    controls = [r for r in rows if r["set_V"] == 3.3]
    assert len(controls) == 4
    for r in controls:
        old = refs[r["sha256"]]
        assert abs(float(old["inrush_excess_uC"]) - r["excess_100ms_uC"]) < 0.05
    with (HERE / "wired.csv").open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    print(len(rows), "cases,", len(controls), "inrush references matched")
