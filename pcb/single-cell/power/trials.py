"""Reproducible single-cell supply trials. Generate and run independent ngspice decks."""

import argparse
import csv
import hashlib
import os
import re
import runpy
import subprocess
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from functools import partial
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/single-cell/power"
CIRCUIT = runpy.run_path(str(ROOT / "pcb/power.py"))["circuit"]
# One Thevenin source per deck. None of these values is a battery guarantee.
STATES = {
    "low-Z": (3, 10),
    "new": (3.1, 15),
    "fresh": (3, 20),
    "used": (2.9, 45),
    "mid": (2.8, 45),
    "low": (2.7, 45),
    "depleted": (2.5, 60),
    "high-Z": (3, 100),
}
# 0 represents a second blocking diode in the position of R3.
OPTIONS = {
    "revC": 390,
    "strict": 750,
    "wide": 226,
    "active": 750,
    "twin": 0,
    "boost": 0,
    "boost2450": 226,
}
INTERVALS = (45, 60, 90, 120, 150, 180)
IDLE = (600, 1200, 1260, 1800)
SIGNALS = "v(vdd) v(src) v(terminal) v(vsense) v(en) i(vcell) i(vusb) i(vbranch) v(request) v(supply) v(out) v(vbus) v(pre)"


@dataclass(frozen=True)
class Case:
    option: str
    state: str
    corner: str
    phase: str
    interval: float = 0
    fine: bool = False

    @property
    def cell(self):
        return {
            "absent": (0, 20),
            "reverse": (-3.3, 20),
            "weak": (1.8, 20),
        }.get(self.state) or STATES[self.state]


def replace(d, before, after):
    if d.count(before) != 1:
        raise ValueError(f"Missing or ambiguous source line: {before}")
    return d.replace(before, after)


def path(c):
    """Declare zero-drop probes as series elements so reverse-path currents are visible."""
    ohm = OPTIONS[c.option] * (1.01 if c.corner == "lossy" else 1)
    protection = f"R3 terminal pre {ohm}" if ohm else "D0 terminal pre protect"
    gate = "D1 pre supply protect"
    local = "Vlocal supply out 0"
    if c.option == "active":
        # Based on the prior active sensitivity, upstream resistor + local bypass.
        gate = """Cpre pre 0 1u
Cpost supply 0 1u
Bf pre supply I=max(0,(v(pre,supply)-.035)/10)*min(1,max(0,(v(pre)-1.15)*20))
Brev supply pre I=200n*min(1,max(0,v(supply,pre)*10))
Bctrl pre 0 I=650n*min(1,max(0,v(pre)))"""
    if c.option.startswith("boost"):
        # Averaged power transfer with nominal 1 mA input cap, finite loop gain,
        # local capacitances and BAS70 steering to the shared source rail.
        local = """Cin supply 0 10u
Cout regulated 0 22u
Bcurrent set 0 V=min(1m,max(0,(3-v(regulated))*.2))*min(1,max(0,(v(supply)-1.73)*50))
Bpin supply 0 I=v(set)+100n*min(1,max(0,v(supply)))
Bpout 0 regulated I=.8*v(set)*v(supply)/max(1.8,v(regulated))
Rstartout regulated 0 1g
Dout regulated out protect"""
    return f"""{protection}
{gate}
{local}
Vbranch out src 0"""


def pulse(name, start, period, width, count=0, peak=7):
    n = f" {count}" if count else ""
    return f"I{name} 0 request PULSE(0 {peak}m {start}m 3u 3u {width}m {period}m{n})"


def profile(c):
    p, ms = c.phase, c.interval
    if p == "insert":
        return 5, "", 0
    if p in ("wired", "wired16"):
        return 3.5, pulse("post", 1505, 90, 1.5), 1.505
    if p == "idle":
        return 0.005 + 4 * ms / 1000, pulse("idle", 5, ms, 0.75), 0
    if p == "advertise":
        return 3, pulse("ads", 5, ms, 3), 0
    if p == "burst":
        count = int(3000 / ms)
        t = 5 + count * ms
        return (
            t / 1000 + 0.5,
            pulse("run", 5, ms, 1.5, count) + "\n" + pulse("peak", t, 10, 5, 3, 16),
            t / 1000,
        )
    if p in ("pair", "reconnect"):
        # Issue a request five seconds after connecting, grant at next event.
        count = int(np.ceil(5000 / ms))
        switch = 5 + count * ms
        return (
            switch / 1000 + 3,
            pulse("initial", 5, ms, 1.5 if p == "pair" else 0.75, count)
            + "\n"
            + pulse("after", switch, 90, 1.5),
            switch / 1000,
        )
    return 2 if p == "control" else 3, pulse("run", 5, ms, 1.5), 0


def deck(c):
    oc, esr = c.cell
    lossy = c.corner == "lossy"
    wire = c.phase.startswith("wired")
    k = (
        "handover"
        if wire
        else "insert"
        if c.phase == "insert"
        else ("corner" if lossy else "radio")
    )
    d = CIRCUIT(
        {
            "kind": k,
            "v": oc,
            "r": esr,
            "c": 55 if lossy else 100,
            "corner": c.corner,
            "usb": 4.75 if wire else 0,
            "cable": "open",
        }
    )
    d = d.split(".options method=")[0]
    d = replace(d, "R3 terminal limit 390\nD1 limit src protect", path(c))
    end, seq, _ = profile(c)
    if k in ("corner", "radio"):
        d = replace(d, "Idemand 0 request PULSE(0 7m 5m 3u 3u 1.5m 45m)", seq)
    else:
        d += f"""{seq}
Rreq request 0 1
Bload vdd 0 I=v(request)*min(1,max(0,v(vdd)-.5))
"""
        if lossy:
            d += ".param dis=1n dn=1.23 dr=9 vth=1.64 hyst=.07 loss=.3 vreg=3.207 startup=600u\n"
    if lossy:
        d += "Bdark src 0 I=95.7u*min(1,max(0,v(src)))\n"
    if wire:
        d = replace(d, "200m 4.75 200.2m 0 400m 0", "1500m 4.75 1500.2m 0 3500m 0")
        d = replace(d, "199.9m 1 199.91m 0", "1499.9m 1 1499.91m 0")
        d = replace(
            d, "150m 0 150.1m 1 199m 1 199.1m 0", "800m 0 800.1m 1 1499m 1 1499.1m 0"
        )
        if c.phase == "wired16":
            d = replace(d, "I=12m*v(work)", "I=16m*v(work)")
    step = 80 if c.phase == "control" else (40 if c.fine else 320)
    return (
        d
        + f""".options method=gear reltol=0.0005
.tran {step}u {end}
.save {SIGNALS}
.end
"""
    )


def solve(i, c, d):
    base = WORK / f"{i:04d}"
    base.mkdir(parents=True, exist_ok=True)
    (base / "run.cir").write_text(d)
    file = base / "trace.raw"
    file.unlink(missing_ok=True)
    cmd = ["ngspice", "-b", "-r", file.name, "run.cir"]
    with open(base / "log", "wb") as output:
        result = subprocess.run(
            cmd,
            stdout=output,
            stderr=subprocess.STDOUT,
            check=False,
            cwd=base,
            timeout=90,
        )
    log = (base / "log").read_text(errors="ignore").lower()
    if result.returncode or "aborted" in log or "fatal" in log:
        raise ValueError(f"{c} failed in {base}")
    with open(file, "rb") as src:
        head, sep, _ = src.read(4096).partition(b"Binary:\n")
        if not sep:
            raise ValueError(f"No binary waveform in {base}")
        h = head.decode()
        columns = [
            line.split()[1] for line in h.split("Variables:\n")[1].strip().splitlines()
        ]
        n = int(re.search(r"No. Points:\s*(\d+)", h)[1])
        if sorted(columns) != sorted(["time", *SIGNALS.split()]) or len(
            set(columns)
        ) != len(columns):
            raise ValueError(f"Bad columns {columns}")
        src.seek(len(head) + len(sep))
        a = np.fromfile(src, dtype=np.float64).reshape(n, len(columns))
    if (
        abs(a[-1, 0] - profile(c)[0]) > 1e-6
        or not np.isfinite(a).all()
        or np.any(np.diff(a[:, 0]) <= 0)
    ):
        raise ValueError(f"Incomplete trace in {base}")
    if not os.environ.get("KEEP_SPICE_TRACES"):
        file.unlink()
    return {k: v for k, v in zip(columns, a.T, strict=True)}


def cases():
    for ms in (7.5, 15, 30, 45, 60, 100):
        yield Case("revC", "fresh", "nom", "control", ms)
    for option in OPTIONS:
        for corner in ("nom", "lossy"):
            for state in STATES:
                build = partial(Case, option, state, corner)
                yield build("insert")
                for ms in INTERVALS:
                    yield build("reading", ms)
                for ms in IDLE:
                    yield build("idle", ms)
                for ms in (100, 150):
                    yield build("advertise", ms)
                for ms in (7.5, 15, 30):
                    yield build("pair", ms)
                for ms in (7.5, 15):
                    yield build("reconnect", ms)
                for ms in (90, 150):
                    yield build("burst", ms)
                if state == "fresh":
                    for ph, ms in (
                        ("reading", 90),
                        ("pair", 15),
                        ("burst", 150),
                        ("insert", 0),
                    ):
                        yield build(ph, ms, True)
            for state in ("fresh", "low", "absent", "reverse", "weak"):
                yield Case(option, state, corner, "wired")
                if state in ("absent", "fresh"):
                    yield Case(option, state, corner, "wired16")


def describe(i, c, d, trace):
    (
        t,
        v,
        _src,
        terminal,
        adc,
        enable,
        icell,
        iusb,
        branch,
        req,
        vin,
        _out,
        _vbus,
        _pre,
    ) = [trace[name] for name in ["time", *SIGNALS.split()]]
    end, _, change = profile(c)
    wire = c.phase.startswith("wired")
    ins = c.phase == "insert"
    after = t >= change
    # For cold insertion, start judging operation 15 ms after VDD rises.
    edges = np.diff((enable >= 1).astype(int))
    starts = int(sum(edges == 1))
    cuts = int(sum(edges == -1))
    raised = np.flatnonzero(v >= 1.7)
    if ins:
        op_time = t[raised[0]] + 0.015 if len(raised) else 0
    elif wire:
        op_time = 1.505
    else:
        op_time = 0
    run = t >= min(op_time, t[-1])
    boot = np.flatnonzero(run)[0]
    sense = adc * 4.15 / 0.15
    floor = min(v[run])
    demand = int(np.count_nonzero(np.diff((req > 0.001).astype(int)) == 1))
    if (
        c.phase == "burst"
        and np.count_nonzero(np.diff((req > 0.015).astype(int)) == 1) != 3
    ):
        raise ValueError(f"Expected three bursts, {c}")
    if bool(demand) == ins:
        raise ValueError(f"Demand error in {c}")
    cellpresent = c.cell[0] > 0
    first = v[boot] >= 2.4 and sense[boot] >= 2.65 and bool(cellpresent)
    rail = floor > 2.30 and max(v[run]) <= 3.6 and not cuts
    sampleok = min(sense[run]) > 2.50
    # The converter VIN is the node behind both protective components.
    vlim = min(vin[run]) if c.option.startswith("boost") else None
    activeok = vlim is None or vlim >= 1.8
    if c.option == "active":
        # Drop across R3 includes the bypass capacitor and IQ.
        activeok = min(trace["v(pre)"][run]) >= 1.2

    def first_time(mask):
        k = np.flatnonzero(mask)
        return t[k[0]] * 1000 if len(k) else ""

    def integrate(y):
        return np.trapezoid(y, t) * 1e6

    def first_after_rail():
        if not np.any(v >= 2.4):
            return ""
        return first_time(v >= 2.40)

    def phase_floor(start, stop):
        span = (t >= start) & (t < stop)
        return min(v[span]) if np.any(span) else ""

    warning = first_time(run & (v <= 2.30))
    wired = phase_floor(0.801, 1.499) if wire else ""
    initial = phase_floor(0, change) if change and not wire else ""
    return {
        "id": i,
        "option": c.option,
        "state": c.state,
        "oc_V": c.cell[0],
        "esr_ohm": c.cell[1],
        "corner": c.corner,
        "phase": c.phase,
        "interval_ms": c.interval,
        "fine": c.fine,
        "end_s": end,
        "pulses": demand,
        "start_ms": first_after_rail(),
        "boot_V": v[boot],
        "boot_sensed_V": sense[boot],
        "floor_V": floor,
        "terminal_min_V": min(terminal[run]),
        "sensed_min_V": min(sense[run]),
        "initial_min_V": initial,
        "after_min_V": min(v[after]) if change else "",
        "first_warn_ms": warning,
        "starts": starts,
        "cuts": cuts,
        "path_min_V": vlim
        if vlim is not None
        else min(trace["v(pre)"][run])
        if c.option == "active"
        else "",
        "wired_min_V": wired,
        "usb_peak_mA": -min(iusb) * 1000 if wire else "",
        "cell_peak_mA": -min(icell) * 1000,
        "cell_total_uC": -integrate(icell),
        "demand_uC": integrate(req),
        "gross_reverse_uC": integrate(np.maximum(0, -branch)),
        "net_into_cell_uC": integrate(np.maximum(0, icell)),
        "net_into_peak_nA": max(0, max(icell)) * 1e9,
        "boot_ok": bool(first),
        "rail_ok": bool(rail),
        "sense_ok": bool(sampleok),
        "input_ok": bool(activeok),
        "battery_ok": bool(first and rail and sampleok and activeok),
        "wired_ok": bool(wired > 2.30) if wire else "",
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


def write(file, rows):
    with (HERE / file).open("w", newline="") as stream:
        out = csv.DictWriter(stream, fieldnames=list(rows[0]), lineterminator="\n")
        out.writeheader()
        for row in rows:
            out.writerow(
                {
                    k: round(float(v), 8) if isinstance(v, (np.floating, float)) else v
                    for k, v in row.items()
                }
            )
    print(file, len(rows), flush=True)


def one(params):
    i, c, reuse = params
    d = deck(c)
    base = WORK / f"{i:04d}"
    path = base / "result.csv"
    if reuse and path.exists() and (base / "run.cir").read_text() == d:
        with path.open() as stream:
            row = next(csv.DictReader(stream))
        if row["deck_sha256"] == hashlib.sha256(d.encode()).hexdigest():
            return row
    trace = solve(i, c, d)
    row = describe(i, c, d, trace)
    with path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(row))
        writer.writeheader()
        writer.writerow(
            {
                k: round(float(v), 8) if isinstance(v, (np.floating, float)) else v
                for k, v in row.items()
            }
        )
    return row


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=int, default=5)
    parser.add_argument(
        "--reuse",
        action="store_true",
        help="Reuse deck-identical results from this run directory",
    )
    args = parser.parse_args()
    work = [(i, c, args.reuse) for i, c in enumerate(cases())]
    rows = []
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for i, row in enumerate(pool.map(one, work)):
            if i % 100 == 0:
                print(i, len(work), flush=True)
            rows.append(row)
    write("rails.csv", rows)


if __name__ == "__main__":
    run()
