"""Behavioral supply regression. Uncalibrated cases cannot qualify production hardware."""

import argparse
import csv
import hashlib
import os
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np

base = Path(__file__).resolve().parent
out = base / "out/review"
template = (base / "power.cir").read_text().split("* Test stimulus")[0]
columns = [
    "time",
    "vdd",
    "source",
    "terminal",
    "sense",
    "vbus",
    "gate",
    "enable",
    "cell_A",
    "usb_A",
    "r6_drop",
    "uv",
    "reg",
]


def cases():
    # Keep every Rev B voltage / impedance / capacitance combination.
    for v, r, i, d in (
        (3, 20, 7, 1.5),
        (3, 20, 16, 1.5),
        (2.7, 45, 7, 1.5),
        (2.7, 45, 16, 1.5),
        (2.5, 60, 7, 1.5),
        (2.7, 45, 7, 5),
        (2.7, 45, 16, 5),
        (2.5, 60, 16, 5),
    ):
        for c in [55, 80, 100, 120]:
            yield {"kind": "burst", "v": v, "r": r, "c": c, "i": i, "d": d}
    for v, r in ((3, 20), (2.7, 45), (2.5, 60)):
        for interval in (7.5, 15, 30, 45, 60, 100):
            yield {"kind": "radio", "v": v, "r": r, "c": 100, "interval": interval}
    for v, r in ((2.5, 45), (2.5, 60), (2.7, 45), (3, 20)):
        for c in (55, 100, 220):
            yield {"kind": "cold", "v": v, "r": r, "c": c}
    for v, r in [(2.5, 60), (2.7, 45), (3, 20), (3.3, 10)]:
        yield {"kind": "insert", "v": v, "r": r, "c": 100}
    for v, usb in ((0, 4.75), (2.7, 4.75), (3.3, 5.25)):
        yield {"kind": "usb-start", "v": v, "usb": usb}
    for v in (2.5, 3.2):
        for usb in (0, 5.25):
            yield {"kind": "off", "v": v, "usb": usb}
    for v in (0, 2.5, 3.0, 3.3):
        for usb in (4.75, 5.25):
            for cable in ("open", "short"):
                yield {"kind": "handover", "v": v, "usb": usb, "cable": cable}
    for v in (2.5, 2.7, 3.0):
        for c in (55, 120):
            for corner in ("lossy", "light"):
                yield {
                    "kind": "corner",
                    "v": v,
                    "c": c,
                    "r": 60 if v < 2.7 else 45,
                    "corner": corner,
                }
    for kind in (
        "bounce",
        "weak",
        "d1-short",
        "d1-open",
        "r3-open",
        "r3-short",
        "d2-open",
        "d2-short",
        "sensor-open",
        "r12-short",
        "r14-short",
        "r15-open",
        "reversed",
        "supervisor-low",
        "supervisor-open",
        "lost-usb",
        "cell-out",
    ):
        fault = kind.startswith(
            ("d1", "d2", "r3", "r12", "r14", "r15", "sensor", "lost-usb", "reversed")
        )
        v = -3.3 if kind == "reversed" else (1.8 if fault else 3)
        yield {"kind": kind, "v": v, "r": 20, "c": 55, "usb": 5.25 if fault else 0}

    for c2 in [1.5, 5.17]:
        for startup in [200, 600]:
            yield {"kind": "inrush", "v": 0, "usb": 5.25, "c2": c2, "startup": startup}
    yield {"kind": "off-leakage", "v": 3, "usb": 5.25}
    yield {"kind": "off-capacitors", "v": 3, "usb": 0}
    # Space-filling stress search. These are sensitivities, not yield samples.
    from scipy.stats import qmc

    for v, r, c, d, i in qmc.LatinHypercube(d=5, seed=4701).random(n=24):
        yield {
            "kind": "interaction",
            "v": round(2.65 + 0.65 * v, 4),
            "r": round(10 + 50 * r, 3),
            "c": round(55 + 65 * c, 3),
            "interval": round(7.5 + 52.5 * d, 3),
            "i": round(5 + 5 * i, 3),
        }


def circuit(case, finer=False):
    k = case["kind"]
    v, r, c, usb = [
        case.get(a, b) for a, b in zip(("v", "r", "c", "usb"), (3, 45, 100, 0))
    ]
    cell = str(v)
    host = str(usb)
    slider = "3"
    load = ""
    stop = 0.2
    dt = 20e-6
    params = f".param cell_v={v} cell_r={r} bulk={c}u\n"
    deck = template
    if not v:
        deck = deck.replace("Rcell cell terminal {cell_r}", "Rcell cell terminal 1e12")
    if k in ("cold", "insert", "usb-start"):
        cell = f"PWL(0 0 1m 0 2m {v})"
        host = f"PWL(0 0 1m 0 2m {usb})"
        stop = 1.8
        dt = 50e-6
        if k == "cold":
            slider = "PWL(0 0 3 0 3.00001 3)"
            stop = 3.07
            load = "PULSE(0 7m 3.0113 3u 3u 5m 10m 3)"
    if k in ("off", "off-leakage", "off-capacitors"):
        slider = "0"
        stop = 0.005
        if k == "off-leakage":
            deck += "Ileak usb5 vbus 1u\n"
        if k == "off-capacitors":
            deck += "Rleak src 0 37879\n"
    if k == "inrush":
        host = "PWL(0 0 1m 0 1.1m 5.25)"
        params += f".param startup={case['startup']}u\n"
        deck = deck.replace("C2 reg 0 4.7u", f"C2 reg 0 {case['c2']}u")
        dt = 1e-6
        stop = 0.16
    if k == "burst":
        load = f"PULSE(0 {case['i']}m 8m 3u 3u {case['d']}m 10m 3)"
        host = "PWL(0 0 40m 0 41m 4.75 90m 4.75 91m 0 160m 0 160.01m 5.25)"
        slider = "PWL(0 3 120m 3 120.01m 0)"
        stop = 0.37
    if k in ("radio", "corner", "interaction"):
        load = f"PULSE(0 {case.get('i', 7)}m 5m 3u 3u 1.5m {case.get('interval', 45)}m)"
        stop = 2
        dt = 80e-6
    if k == "corner":
        # Diode/current/rail sensitivity envelopes, not a temperature qualification.
        params += (
            ".param dis=1n dn=1.23 dr=9 vth=1.64 hyst=.07 loss=.3 vreg=3.207\n"
            if case["corner"] == "lossy"
            else ".param dis=30n dn=1.05 dr=2 vth=1.56 hyst=.03 loss=.02 vreg=3.393\n"
        )
    if k == "handover":
        host = f"PWL(0 0 20m 0 21m {usb} 200m {usb} 200.2m 0 400m 0)"
        if case["cable"] == "open":
            deck = deck.replace(
                "Rcable host usb5 .15",
                """Rcable host plug .45
Vcable attached 0 PWL(0 0 20m 0 20.01m 1 199.9m 1 199.91m 0)
Scable plug usb5 attached 0 cable
.model cable SW(Ron=.05 Roff=1e12 Vt=.5)""",
            )
        stop = 0.40
    if k == "bounce":
        slider = "PWL(0 0 1m 0 1.02m 3 1.12m 3 1.14m 0 1.5m 0 1.51m 3 2m 3 2.01m 0 3m 0 3.01m 3)"
    if k == "weak":
        cell = "PWL(0 3 20m 3 40m 1.7 1.5 1.7 1.6 2.5 3.5 2.5)"
        stop = 3.5
        dt = 60e-6
        load = "PULSE(0 7m 5m 3u 3u 1.5m 15m)"
    if k in (
        "d1-short",
        "d1-open",
        "r3-open",
        "r3-short",
        "d2-open",
        "d2-short",
        "sensor-open",
        "r12-short",
        "r14-short",
        "r15-open",
        "reversed",
        "lost-usb",
    ):
        host = "PWL(0 0 1m 0 2m 5.25)"
        if k in ("lost-usb", "d2-short"):
            host = "PWL(0 5.25 10m 5.25 10.1m 0)"
        if k.startswith(("d1", "r3", "d2", "sensor", "r12", "r14", "r15")):
            ref = {"sensor": "R13"}.get(k.split("-")[0], k.split("-")[0].upper())
            deck = re.sub(
                "^" + ref + r" (\S+ \S+) .*",
                r"Rfault \1 " + ("1m" if k.endswith("short") else "1e12"),
                deck,
                flags=re.MULTILINE,
            )
    if k == "supervisor-low":
        deck = deck.replace("Sdrive src en wait 0 pull", "Rstuck en 0 1")
    if k == "supervisor-open":
        deck = deck.replace("Sreset en 0", "Sreset disconnected 0").replace(
            "Sdrive src en", "Sdrive src disconnected"
        )
        cell = "PWL(0 0 1m 0 2m 3)"
        stop = 1.2
    if k == "cell-out":
        deck = deck.replace(
            "Rcell cell terminal {cell_r}",
            """Rcell cell lead {cell_r}
Vpresent contact 0 PWL(0 3 20m 3 20.1m 0)
Scontact lead terminal contact 0 mech""",
        )
        load = "PULSE(0 7m 5m 3u 3u 1.5m 10m)"
        stop = 0.7
    for src, expr in [
        ("Vcell cell 0", cell),
        ("Vusb host 0", host),
        ("Vslider on 0", slider),
    ]:
        deck = re.sub("^" + src + " .*", src + " " + expr, deck, flags=re.MULTILINE)
    if load:
        deck += f"Idemand 0 request {load}\nRreq request 0 1\n"
        # Unmitigated envelope. Do not credit firmware with stopping in time.
        deck += "Bload vdd 0 I=v(request)*min(1,max(0,v(vdd)-.5))\n"
    if k in ("burst", "handover"):
        a, b = (42, 89) if k == "burst" else (150, 199)
        deck += f"Vwork work 0 PWL(0 0 {a}m 0 {a + 0.1}m 1 {b}m 1 {b + 0.1}m 0)\n"
        deck += "Bwire vdd 0 I=12m*v(work)*min(1,max(0,v(vdd)-.5))\n"
    return (
        deck
        + params
        + f""".options method=gear reltol=0.0005
.tran {dt / (4 if finer else 1)} {stop}
.control
run
set wr_singlescale
set numdgt=9
wrdata trace.dat v(vdd) v(src) v(terminal) v(vsense) v(vbus) v(gate) v(en) i(Vcell) i(Vusb) v(reg,soft) v(uv) v(reg)
quit
.endc
.end
"""
    )


def run(item):
    idx, case, finer = item
    name = f"{idx:03d}-{case['kind']}" + ("-fine" if finer else "")
    deck = circuit(case, finer)
    with TemporaryDirectory() as work:
        result = subprocess.run(
            ["ngspice", "-b"],
            cwd=work,
            check=False,
            input=deck,
            capture_output=True,
            text=True,
            timeout=60,
        )
        log = result.stdout + result.stderr
        (out / (name + ".log")).write_text(log)
        (out / (name + ".cir")).write_text(deck)
        if result.returncode or re.search(
            r"(?:aborted|timestep too small|^Error:)", log, re.IGNORECASE | re.MULTILINE
        ):
            raise RuntimeError(name + ": inspect ngspice log")
        a = np.loadtxt(Path(work) / "trace.dat", ndmin=2)
    t, rail, src, _terminal, sense, bus, _gate, en, bat, input_a, drop, _uv, reg = a.T
    stop = float(re.search(r"^\.tran \S+ (\S+)", deck, re.MULTILINE)[1])
    if not np.all(np.isfinite(a)) or t[-1] < stop - 1e-8 or not np.all(np.diff(t) >= 0):
        raise ValueError(name + ": incomplete waveform")
    k = case["kind"]
    starts = np.flatnonzero(np.diff((rail >= 1.7).astype(int)) == 1) + 1
    cuts = np.flatnonzero(np.diff((en >= 1.0).astype(int)) == -1) + 1

    delay = ramp = None
    if len(starts):
        first = starts[0]
        low = np.flatnonzero(rail[:first] < 0.01)
        delay = t[first] * 1000
        ramp = (t[first] - t[low[-1] if len(low) else 0]) * 1000
    window = {
        "cold": (3.0103, 3.0663),
        "burst": (0.007, 0.038),
        "radio": (0.005, 2),
        "interaction": (0.005, 2),
        "inrush": (0.145, 0.160),
        "corner": (0.005, 2),
        "insert": (1.7, 1.8),
        "usb-start": (1.7, 1.8),
        "handover": (0.15, 0.199),
    }.get(k, (0, stop))
    mask = (t >= window[0]) & (t <= window[1])
    floor = rail[mask].min()
    peak = rail.max()
    reason = []
    # Upper bound on the largest 100 mA excess-charge region. The entire
    # interval counts, including disjoint peaks. No USB-IF compliance claim.
    excess = None
    if k == "inrush":
        attach = (t >= 0.001) & (t <= 0.101)
        excess = np.trapezoid(np.maximum(0, -input_a[attach] - 0.100), t[attach]) * 1e6
        if excess > 50:
            reason.append("inrush screen")

    if reg.max() > 3.393 or reg.min() < -0.3:
        reason.append("LDO output limit")
    if peak > 3.6:
        reason.append("overvoltage")
    if ramp is not None and ramp > 60:
        reason.append("slow ramp")
    outcome = "operated"
    if k in (
        "burst",
        "radio",
        "cold",
        "corner",
        "insert",
        "usb-start",
        "handover",
        "interaction",
        "inrush",
    ):
        # Fixed comparison envelope for this candidate. Preserve all boundary results.
        required = case["v"] >= 3 or k in ("usb-start", "handover", "inrush")
        if floor < 1.75:
            outcome = "cutoff" if np.any(t[cuts] <= window[1]) else "inhibited"
            if np.any(rail[mask] >= 1.75) and not np.any(t[cuts] <= window[1]):
                reason.append("rail interrupted")
            if required:
                reason.append("supply below operating floor")
        elif floor < 2.3 and k not in ("usb-start", "handover"):
            outcome = "warning"
            if required:
                reason.append("crossed 2.3 V firmware warning")
        if k in ("radio", "corner", "insert", "cold") and len(starts) > 1:
            reason.append("restarts")
        if k == "burst" and (
            rail[t >= 0.330].max() > 0.01 or bus[t >= 0.330].max() > 0.01
        ):
            reason.append("off rails")
        if k == "handover" and (
            bus[mask].min() < 4.35 or (case["v"] >= 3 and rail.min() < 1.75)
        ):
            reason.append("USB transition")
    elif k in ("off", "off-leakage", "off-capacitors"):
        outcome = "off"
        if max(peak, bus.max()) > 0.01:
            reason.append("off rails")
    elif k == "weak" or k == "cell-out":
        outcome = "cutoff"
        if len(cuts) != 1 or len(starts) > 0:
            reason.append("cutoff count")
    elif k == "bounce":
        if len(starts) != 1:
            reason.append("bounce startup count")
    else:
        outcome = "fault"
    if k != "d1-short" and (max(-bat) if k == "reversed" else bat.max()) > 155e-9:
        reason.append("reverse current")
    if k == "d1-short" and bat.max() >= 0.010:
        reason.append("fault current")

    if k == "supervisor-open" and (len(starts) or peak > 0.01):
        reason.append("uncontrolled enable")
    if (
        k
        in {
            "d1-open",
            "r3-open",
            "d1-short",
            "sensor-open",
            "r15-open",
            "r12-short",
            "r14-short",
        }
        and rail[-1] < 2.4
    ):
        reason.append("USB recovery failed")
    if k == "d2-open" and peak > 0.01:
        reason.append("unexpected startup")
    if k == "r3-short" and abs(bat).max() >= 0.010:
        reason.append("fault current")
    if k == "reversed" and rail[-1] < 2.4:
        reason.append("USB failed with reverse cell")
    if sense.min() < -0.3 or (sense - rail).max() > 0.3:
        reason.append("ADC limit")
    if k == "supervisor-low" and peak > 0.01:
        reason.append("unexpected power")
    # Preserve edges, extrema and regular samples without retaining all solver steps.
    warn = np.flatnonzero(np.diff((rail >= 2.3).astype(int)) == -1) + 1
    available = [(t[j] - t[i]) * 1000 for i in warn for j in cuts if j >= i]
    keep = np.unique(
        np.r_[
            np.arange(0, len(t), max(1, len(t) // 750)),
            len(t) - 1,
            starts,
            cuts,
            warn,
            np.argmin(a, axis=0),
            np.argmax(a, axis=0),
            np.flatnonzero(mask)[np.argmin(rail[mask])],
        ]
    )
    np.savetxt(
        out / (name + ".csv"),
        a[keep],
        delimiter=",",
        header=",".join(columns),
        comments="",
        fmt="%.8g",
    )
    return dict(
        case=name,
        **{
            k: case.get(k, "")
            for k in (
                "kind",
                "v",
                "r",
                "c",
                "i",
                "d",
                "interval",
                "cable",
                "usb",
                "corner",
                "c2",
                "startup",
            )
        },
        status="fail" if reason else "screen",
        result=outcome,
        reason=", ".join(reason),
        minimum_V=floor,
        peak_V=peak,
        first_1V7_ms=delay,
        rise_ms=ramp,
        starts=len(starts),
        cuts=len(cuts),
        warning_to_cut_ms=min(available, default=None),
        rail_end_V=rail[-1],
        source_end_V=src[-1],
        max_reverse_A=bat.max(),
        off_or_end_A=-bat[-1],
        peak_host_A=-input_a.min(),
        peak_reg_minus_bus_V=max(reg - bus),
        peak_return_host_A=input_a.max(),
        inrush_excess_uC=excess,
        attach_charge_first_ms_uC=np.trapezoid(
            np.maximum(0, -input_a[(t >= 0.001) & (t <= 0.002)]),
            t[(t >= 0.001) & (t <= 0.002)],
        )
        * 1e6,
        peak_R6_W=max(drop**2) / 47,
        rail_all_min_V=rail.min(),
        end_sensor_V=sense[-1],
        sha256=hashlib.sha256(deck.encode()).hexdigest(),
    )


def simulate():
    out.mkdir(parents=True, exist_ok=True)
    jobs = [(i, c, False) for i, c in enumerate(cases())]
    with ThreadPoolExecutor(max_workers=min(os.cpu_count() or 2, 5)) as pool:
        rows = list(pool.map(run, jobs))
        detailed = [
            (i, c, True)
            for (i, c, _), row in zip(jobs, rows)
            if row["status"] == "fail"
            or abs(row["minimum_V"] - 2.3) < 0.03
            or c["kind"] in ("insert", "weak", "inrush")
        ]
        for row in pool.map(run, detailed):
            original = rows[int(row["case"][:3])]
            if (
                row["status"] != original["status"]
                or row["result"] != original["result"]
            ):
                row.update(status="fail", reason="step-dependent result")
            rows.append(row)
    with (out / "power.csv").open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    failures = [r["case"] + " " + r["reason"] for r in rows if r["status"] == "fail"]
    (out / "failures.txt").write_text("".join(f"FAIL {s}\n" for s in failures))
    print(
        len(jobs),
        "cases,",
        len(detailed),
        "refinements,",
        len(failures),
        "adverse results",
    )
    return failures


def options():
    p = argparse.ArgumentParser()
    p.add_argument("--strict", action="store_true")
    return p.parse_args()


if __name__ == "__main__":
    opts = options()
    errors = simulate()
    if errors and opts.strict:
        raise SystemExit(1)
