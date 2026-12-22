"""Exercise the four candidate power trees and replay the revision C controls."""

import argparse
import hashlib
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from itertools import product

import numpy as np
from model import DESIGNS, HERE, WORK, Trial, deck, save, solve

sys.path.insert(0, str(HERE.parents[1] / "single-cell"))
import wakes

GRID = (3100, 3000, 2975, 2950, 2925, 2900, 2875, 2850, 2825, 2800, 2750, 2700, 2650)
LINKS = ("fast", "pair", "normal", "long", "retry", "refuse", "baseline")


def cases():
    for a in DESIGNS:
        for mv, link in product(GRID, LINKS):
            yield Trial(a, link, mv)
        for link in (*LINKS, "burst"):
            yield Trial(a, link, 3000, 20)
        for choice in ("passive", "hard", "dual", "active"):
            for link in ("normal", "fast"):
                if choice != "active":
                    yield Trial(a, link, guard=choice)
                yield Trial(a, link, guard=choice, each=55, loss=True, ohm=100)
            for f in ("block-short", "none"):
                yield Trial(a, "protect", 1800, 20, guard=choice, fault=f, high=True)
        for count, each in product((2, 4, 6), (55, 100, 220)):
            if (count, each) != (4, 100):
                yield Trial(a, "fast", count=count, each=each)
            yield Trial(a, "cold", count=count, each=each)
            yield Trial(a, "attach", 0, 20, count=count, each=each, high=True)
        yield Trial(a, "normal", adc="continuous")
        for mv in (3000, 2700, 2500):
            yield Trial(a, "cold", mv, 20 if mv == 3000 else 45)
        for case in ("cold", "fast", "bounce", "attach"):
            yield Trial(
                a,
                case,
                mv=0 if case == "attach" else 2900,
                high=case == "attach",
                fine=True,
            )
        yield Trial(a, "attach", 0, 45, high=True)
        for mv in (0, 1800, 2500, 2900):
            for case in ("bounce", "collapse", "unplug"):
                yield Trial(a, case, mv)
        for case in ("slider", "off", "sleep", "long-wire", "replace"):
            yield Trial(a, case)
        for case in ("slider", "off"):
            yield Trial(a, case, isolate=True)
        for loss, ma in product((False, True), (12, 16)):
            yield Trial(a, "wired", 0, 20, load=ma, loss=loss, each=55 if loss else 100)
        for sense in ("gated", "continuous"):
            for fault in ("none", "adc-short", "adc-open", "sense-high"):
                yield Trial(a, "sense", 1800, 20, high=True, adc=sense, fault=fault)
        for fault in ("none", "block-short", "bat-short"):
            yield Trial(a, "reverse", -3300, 20, high=True, fault=fault)
        for fault in (
            "none",
            "limiter-short",
            "block-open",
            "bat-open",
            "bat-short",
            "usb-open",
            "usb-short",
            "usb-limit-short",
            "controller-high",
            "lost-control",
            "powered-probe",
        ):
            yield Trial(a, "fault", 1800, 20, high=True, fault=fault)
        for fault in ("usb-open", "usb-short", "usb-limit-short"):
            yield Trial(a, "empty", 0, 20, high=True, fault=fault, each=220)
        yield Trial(a, "off", fault="slider-short")
        if a in ("common", "battery"):
            yield Trial(a, "fault", 1800, 20, high=True, fault="converter-short")


def avg(x, t, mask):
    return np.trapezoid(x[mask], t[mask]) / (t[mask][-1] - t[mask][0])


def first(t, mask):
    return t[mask][0] if mask.any() else None


def analyze(c):
    row, x, change = solve(c)
    t = x["t"] * 1000
    v = x["vdd"]
    run = x["run"] > 0.99
    active = c.case in LINKS or c.case == "burst"
    regulated = c.arch in ("battery", "common")
    startup = (t >= 1) & (t < 4)
    window = (t >= 801) & (t <= 899)
    wire = not active and c.case != "cold"
    post = (t > 900) & (t < 1700)
    first100 = (t >= 20) & (t <= 120)
    host = -x["vusb"] * 1e3
    gross = sum(np.maximum(0, -x[k]) for k in ("vguard", "vsense", "vtest"))
    dead = (t >= 20) & (t <= 800)
    # First radio load comes 5 ms after wake. No hidden readiness check.
    adc = np.interp(20, t, x["adc"]) * 4150 / 150
    boot = np.interp(20, t, v)
    ready = first(t, (v >= 2.4) & run)
    up = np.flatnonzero(np.diff(run.astype(int)) == 1) + 1
    down = np.flatnonzero(np.diff(run.astype(int)) == -1) + 1
    t_down = t[down[t[down] >= 900]]
    stable = None
    if wire and run[-1]:
        indices = np.flatnonzero(post & (~run | (v <= 2.30)))
        stable = (
            0
            if not len(indices)
            else (t[indices[-1] + 1] - 900 if indices[-1] + 1 < len(t) else None)
        )
    rated = (run & (x["ok"] < 0.1)) if c.arch == "battery" else run
    min_input = x["input"][rated].min() if rated.any() and regulated else None
    result = []
    if active:
        if min(v[0], boot) < 2.4 or adc < 2.65:
            result.append("boot")
        if v.min() <= 2.30:
            result.append("VDD")
        if x["raw"].min() <= 2.50:
            result.append("raw")
        if len(down):
            result.append("cutoff")
        if regulated and (min_input is None or min_input < 1.8):
            result.append("VIN")
        if c.guard != "passive" and x["pre"].min() < 1.2:
            result.append("blocker")
    elif not wire:
        if c.mv <= 2500:
            if len(up):
                result.append("weak start")
        elif ready is None or v[-1] < 2.40:
            result.append("no start")
        if len(down):
            result.append("cutoff")
        if c.mv > 2500 and ready is not None and v[t > ready + 1].min() <= 2.30:
            result.append("cold droop")
    elif c.case in ("off", "slider"):
        if v[window].max() > 0.1 or x["vbus"][window].max() > 0.1:
            result.append("off")
    else:
        if v[window].min() <= 2.30 or not run[window].all():
            result.append("wired")
        if c.mv <= 2500:
            if v[-1] > 0.1 or (t[up] > 900).any():
                result.append("weak restart")
        elif stable is None or len(t_down) > 1 or (v[t >= 1000] <= 2.3).any():
            result.append("resume")
    if v.max() > 3.60:
        result.append("high")
    if c.mv < 0:
        result.append("negative")
    excess = np.trapezoid(np.maximum(host[first100] - 100, 0), t[first100])
    if excess > 50:
        result.append("attach")
    if c.fault != "none":
        result.append("fault-test")
    return dict(
        **row,
        screen="+".join(result) or "within",
        first_240_ms=ready,
        vdd_min_V=v.min(),
        vdd_max_V=v.max(),
        last_V=v[-1],
        raw_min_V=x["raw"].min(),
        raw_max_V=x["raw"].max(),
        vin_run_min_V=min_input,
        pre_min_V=x["pre"].min(),
        adc20_V=adc,
        ready20_V=boot,
        boot_V=v[(t >= 5) & (t < 39)].min() if active else None,
        adv_V=v[(t >= 39) & (t < 1050)].min() if active else None,
        initial_V=v[(t >= 1050) & (t < change)].min() if active else None,
        turn_V=v[t >= change].min() if active else None,
        dark_uA=-avg(x["vcell"], t, startup) * 1e6 if active else None,
        loaded_V=v[window].min() if wire else None,
        net_cell_uA=-avg(x["vcell"], t, window) * 1e6 if wire else None,
        wired_mA=avg(host, t, window) if wire else None,
        usb_peak_mA=host.max(),
        excess_uC=excess,
        usb_return_mA=max(0, -host.min()),
        hold_V=x["bulk"][-1],
        vbus_end_V=x["vbus"][-1],
        vbus_on_V=x["vbus"][window].min(),
        reverse_uC=np.trapezoid(gross, t) * 1e3,
        positive_net_uC=np.trapezoid(np.maximum(x["vcell"], 0), t) * 1e3,
        peak_cell_mA=-x["vcell"].min() * 1e3,
        gross_wire_nA=avg(gross, t, window) * 1e9 if wire else None,
        return_power_uA=max(0, -x["vguard"].min() * 1e6),
        return_adc_uA=max(0, -x["vsense"].min() * 1e6),
        return_test_uA=max(0, -x["vtest"].min() * 1e6),
        return_selector_uA=max(0, -x["vbat"].min() * 1e6),
        starts=len(up),
        cuts=len(down),
        usb_starts=int(sum((t[up] > 20) & (t[up] < 800))) if wire else None,
        unplug_cuts=len(t_down) if wire else None,
        resume_ms=stable,
        wire_ready_ms=first(t, dead & (x["ok"] > 0.99) & run & (v >= 2.40))
        if wire
        else None,
        false_ok_ms=np.trapezoid(((x["ok"] > 0.99) & (v <= 2.3)).astype(float), t)
        if wire
        else None,
        cell_balance_nA=abs(x["vcell"] + x["vguard"] + x["vsense"] + x["vtest"]).max()
        * 1e9,
        run_end=bool(run[-1]),
        Rusb_peak_mW=np.max((x["vbus"] - x["usbside"]) ** 2)
        * 1e3
        / (
            0.01
            if c.fault == "usb-limit-short"
            else 62 * (0.99 if c.high else 1.01 if c.loss else 1)
        ),
        post_min_V=v[t > 1000].min() if wire else None,
        post_adc_V=np.interp(1000, t, x["adc"]) * 4150 / 150 if wire else None,
        post_raw_V=x["raw"][t > 1000].min() if wire else None,
        burst_mA=max(x["req"]) * 1000,
    )


def controls():
    wakes.WORK = WORK / "control"
    wakes.trials.WORK = WORK / "wired-control"
    rows = []
    for j, link in enumerate(("short", "reading")):
        result = wakes.run((j, ("revC", "reference", 2900, link, 90)))
        rows.append(
            {"case": link, "min_V": result["connect_V"], "sha256": result["sha256"]}
        )
    for j, (corner, phase) in enumerate(
        product(("nom", "lossy"), ("wired", "wired16"))
    ):
        c = wakes.trials.Case("revC", "absent", corner, phase)
        d = wakes.trials.deck(c)
        x = wakes.trials.solve(j, c, d)
        rows.append(
            {
                "case": f"{corner}-{phase}",
                "min_V": x["v(vdd)"][(x["time"] > 0.801) & (x["time"] < 1.499)].min(),
                "sha256": hashlib.sha256(d.encode()).hexdigest(),
            }
        )
    save("control.csv", rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--jobs", type=int, default=5)
    ap.add_argument("--reuse", action="store_true")
    args = ap.parse_args()
    WORK.mkdir(parents=True, exist_ok=True)
    controls()

    def attempt(c):
        body, _, _ = deck(c)
        key = hashlib.sha256((body + __file_version__).encode()).hexdigest()
        p = WORK / (key + ".json")
        if p.is_file() and args.reuse:
            return json.loads(p.read_text())
        try:
            row = analyze(c)
        except (ValueError, AssertionError) as exc:
            print(c, repr(exc), flush=True)
            return None
        p.write_text(json.dumps(row))
        return row

    __file_version__ = hashlib.sha256(
        (HERE / "run.py").read_bytes() + (HERE / "model.py").read_bytes()
    ).hexdigest()
    tests = list(cases())
    assert len(set(tests)) == len(tests)
    print(len(tests), "trials", flush=True)
    with ThreadPoolExecutor(args.jobs) as pool:
        rows = []
        for i, r in enumerate(pool.map(attempt, tests), 1):
            if r:
                rows.append(r)
            if i % 50 == 0:
                print(i, len(rows), flush=True)
    assert len(rows) == len(tests)
    save("traces.csv", rows)
    for a in DESIGNS:
        (HERE / (a + ".cir")).write_text(deck(Trial(a, "bounce"))[0])


if __name__ == "__main__":
    main()
