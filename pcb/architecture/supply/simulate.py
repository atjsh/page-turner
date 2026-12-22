"""Second-stage ngspice screening. Keep all component substitutions in this sandbox."""

import csv
import hashlib
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[2] / "var/architecture/supply"
sys.path.insert(0, str(HERE.parent / "power"))
from transient import deck

# Each row describes one of two identical branches. Conventional and active
# variants retain the same six reservoirs and independent divider networks.
OPTIONS = {
    "2032-control": (390, False, 20, 45),
    "2032-strict": (750, False, 20, 45),
    "1632-control": (910, False, 50, 100),
    "1632-150": (150, False, 50, 100),
    "1632-226": (226, False, 50, 100),
    "2032-active390": (390, True, 20, 45),
    "2032-active560": (560, True, 20, 45),
    "2032-active750": (750, True, 20, 45),
    "2032-split": (720, True, 20, 45),
    "1632-split": (350, True, 50, 100),
    "1632-wide": (476, True, 50, 100),
}
LOADS = {"radio": 4.7, "overlap": 7.7, "both-cores": 10.1, "burst": 16, "insert": 0}

# R from battery to local input capacitor, remainder after local output.
UPSTREAM = {"2032-split": 390, "1632-split": 150, "1632-wide": 226}


def active_model(name, terminal, node, option):
    # Effective device only. No reverse-transient, stability or polarity model.
    # Use a high forward drop, 10 ohm slope, 1u on each local node, R downstream.
    x = "in" + name if option in UPSTREAM else terminal
    series = (
        f"Rin{name} {terminal} {x} {UPSTREAM[option] * 1.01}\n" if x != terminal else ""
    )
    return (
        series
        + f"""Cinput{name} {x} 0 1u
Cout{name} {node} 0 1u
Bf{name} {x} {node} I=max(0,(v({x},{node})-.035)/10)*min(1,max(0,(v({x})-1.15)*20))
Brev{name} {node} {x} I=200n*min(1,max(0,v({node},{x})*10))
Biq{name} {x} 0 I=650n*min(1,max(0,v({x})))
R3{name} {node} src {{rlim}}"""
    )


def substitute(d, option):
    r = OPTIONS[option][0]
    for name, terminal, old, local in [
        ("A", "terminal", "limit", "oa"),
        ("B", "tb", "lb", "ob"),
    ]:
        suffix = "" if name == "A" else name
        d, n = re.subn(
            rf"R3{suffix} {terminal} {old} [^\n]+\nD1{suffix} {old} src protect",
            active_model(name, terminal, local, option),
            d,
        )
        assert n == 1
    tail = (r - UPSTREAM.get(option, 0)) * 1.01
    d = d.replace(".options", f".param rlim={tail}\n.options")
    if option in UPSTREAM:
        d = d.replace("i(VcellB)\n", "i(VcellB) v(inA) v(inB)\n")
    return d


def battery(option, load, oc, esr, extra=95.7, fine=False, b_oc=None):
    r, active, _, _ = OPTIONS[option]
    if b_oc is None:
        b_oc = oc
    ma = LOADS[load]
    d = deck("repeat", "matched", r, "lossy", ma, 7.5)

    def source(v):
        return f"PWL(0 0 1m 0 2m {v})" if load == "insert" else str(v)

    d = d.replace("Vcell cell 0 3\n", "Vcell cell 0 " + source(oc) + "\n").replace(
        "VcellB cb 0 3\n", "VcellB cb 0 " + source(b_oc) + "\n"
    )
    d = d.replace("Rcell cell terminal {cell_r}", f"Rcell cell terminal {esr}")
    d = d.replace("RcellB cb tb 20", f"RcellB cb tb {esr if b_oc else 1e12}")
    if active:
        d = substitute(d, option)
    if load == "burst":
        d = d.replace("1.5m 7.5m)", "5m 10m 3)")
    if load == "insert":
        d = d.replace("PULSE(0 0m 5m 3u 3u 1.5m 7.5m)", "0")
    if extra:
        d = d.replace(
            ".options", f"Bdark src 0 I={extra}u*min(1,max(0,v(src)))\n.options"
        )
    if fine:
        d = d.replace(".tran 8e-05 2", ".tran 2e-05 2")
    assert "Rcell cell terminal " + str(esr) + "\n" in d
    return d


def solve(key, text):
    path = WORK / key
    path.mkdir(parents=True, exist_ok=True)
    (path / "run.cir").write_text(text)
    raw = path / "trace.dat"
    raw.unlink(missing_ok=True)
    p = subprocess.run(
        ["ngspice", "-b", "run.cir"],
        cwd=path,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=100,
        check=False,
    )
    (path / "log").write_bytes(p.stdout)
    if p.returncode or b"aborted" in p.stdout.lower() or not raw.is_file():
        raise ValueError(f"Failed in {path}")
    a = np.loadtxt(raw).T
    end = float(re.search(r"\.tran \S+ (\S+)", text)[1])
    if (
        np.any(~np.isfinite(a))
        or abs(a[0, -1] - end) > 1e-7
        or a.shape[0] not in (16, 18, 20)
    ):
        raise ValueError(f"Invalid output in {path}")
    return a


def cases():
    for option, (_, _, fresh, aged) in OPTIONS.items():
        for oc, esr, extra in [(3, fresh, 0), (3, aged, 95.7), (2.9, aged, 95.7)]:
            for load in LOADS:
                yield (option, load, oc, esr, extra, False, oc)
        for b in (0, 2.5, 2.9):
            yield (option, "overlap", 3, aged, 95.7, False, b)
        yield (option, "overlap", 3, aged, 95.7, True, 3)


def run(item):
    i, case = item
    option, load, oc, esr, extra, fine, b = case
    d = battery(*case)
    raw = solve(f"rail-{i:03}", d)
    t, v, _, a, _, _, _, enable, ia = raw[:9]
    tb, _, ib = raw[13:16]
    first = np.flatnonzero(v >= 2.4)
    after = t >= (t[first[0]] if load == "insert" and first.size else 0)
    tail = t >= 1.925

    def average(signal):
        return -1e3 * np.trapezoid(signal[tail], t[tail]) / (t[-1] - t[tail][0])

    floor = min(v[after])
    enabled = np.diff((enable >= 1).astype(int))
    # A plateau just at the model's turn-on knee during charging is outside
    # the active component's specified VIN. Check after the supply ramp.
    below = (
        max(
            np.trapezoid((vin < 1.2).astype(float)[t > 0.002], t[t > 0.002])
            for vin in raw[16:]
        )
        if raw.shape[0] == 18 and b
        else None
    )
    return {
        "id": i,
        "option": option,
        "load": load,
        "A_V": oc,
        "B_V": b,
        "ESR_ohm": esr,
        "extra_uA": extra,
        "fine": fine,
        "min_V": floor,
        "under_input_ms": 1000 * below if below is not None else "",
        "margin_mV": 1000 * (floor - 2.3),
        "start_ms": t[first[0]] * 1000 if first.size else "",
        "cuts": int(sum(enabled == -1)),
        "starts": int(sum(enabled == 1)),
        "slot_min_V": min(min(a[after]), min(tb[after])) if b else "",
        "A_peak_mA": -min(ia) * 1e3,
        "B_peak_mA": -min(ib) * 1e3,
        "A_last_mA": average(ia),
        "B_last_mA": average(ib),
        "A_into_uC": np.trapezoid(np.maximum(ia, 0), t) * 1e6,
        "B_into_uC": np.trapezoid(np.maximum(ib, 0), t) * 1e6,
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


def save(name, rows):
    with (HERE / name).open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        for row in rows:
            writer.writerow(
                {
                    k: round(float(v), 7) if isinstance(v, (np.floating, float)) else v
                    for k, v in row.items()
                }
            )
    print(name, len(rows), flush=True)


if __name__ == "__main__":
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(run, enumerate(cases())))
    save("rails.csv", results)
