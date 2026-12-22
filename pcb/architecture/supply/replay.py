"""Replay a measured or synthetic periodic module-current waveform without bench access."""

import argparse
import csv
import itertools
import json
from math import exp, expm1, isfinite, log
from pathlib import Path

from simulate import HERE, OPTIONS, UPSTREAM


def parse(stream):
    data = csv.reader(stream)
    if next(data, None) != ["time_us", "current_mA"]:
        raise ValueError("Expected time_us,current_mA")
    pairs = []
    for index, row in enumerate(data, 2):
        if len(row) != 2:
            raise ValueError(f"Expected two columns on line {index}")
        t, i = map(float, row)
        if not (isfinite(t) and isfinite(i)) or i < 0 or (pairs and t <= pairs[-1][0]):
            raise ValueError(
                f"Non-finite, negative current or unordered time on line {index}"
            )
        pairs.append((t, i))
    if len(pairs) < 2 or pairs[0][0] != 0 or not pairs[-1][0] > 0:
        raise ValueError("Start at zero and include the end of the complete period")
    return pairs


def replay(points, option, oc=3.0, esr=None, dark=103.2):
    resistance, active, _, older = OPTIONS[option]
    esr = older if esr is None else esr
    if (
        not active
        or not all(isfinite(v) for v in (oc, esr, dark))
        or not (0 < oc <= 3.5 and esr >= 0 and dark >= 0)
    ):
        raise ValueError(
            "Expected an active option and finite positive voltage, nonnegative ESR and background"
        )
    # Two matched, always conducting branches. The 4.15 Mohm measurement
    # network precedes the protection chain. Ignore both 1 uF local capacitors.
    th = esr / (1 + esr / 4.15e6)
    supply = (
        oc / (1 + esr / 4.15e6)
        - 0.035
        - (th + 1.01 * UPSTREAM.get(option, 0)) * 0.65e-6
    )
    r = (th + resistance * 1.01 + 10) / 2
    tau = r * 331.2e-6
    switch = 0.5
    duration = points[-1][0] * 1e-6
    segments = []
    charge = 0
    for (t0, i0), (t1, i1) in itertools.pairwise(points):
        dt = (t1 - t0) * 1e-6
        charge += 0.5 * (i0 + i1) * 1e-3 * dt
        segments.append((t0, dt, (i0 * 1e-3 + dark * 1e-6), (i1 - i0) * 1e-3))

    def cycle(start, measure):
        v = start
        trough = float("inf")
        when = 0
        for t, dt, i, di in segments:
            x = dt / tau
            k = -expm1(-x)
            ramp = 1 - k / x if x > 1e-5 else x * (0.5 - x / 6 + x * x / 24)
            goal = supply - r * i
            end = v + (goal - v) * k - r * di * ramp
            if measure:
                # Solve d(Vstore - Rpass * I)/dt = 0 between the two samples.
                # A peak or trough can occur inside a linear current ramp.
                candidates = [(0, v - switch * i), (dt, end - switch * (i + di))]
                denom = x * (v - goal) - r * di
                ratio = -(r + switch) * di / denom if denom else -1
                if exp(-x) < ratio < 1:
                    q = -log(ratio)
                    vq = v + (goal - v) * (-expm1(-q)) - r * di * (q + expm1(-q)) / x
                    candidates.append((q * tau, vq - switch * (i + di * q / x)))
                for offset, level in candidates:
                    if level < trough:
                        trough = level
                        when = t + offset * 1e6
            v = end
        return v, trough, when

    # For linear dynamics F(v) = F(0) + v*exp(-T/tau). Solve the periodic
    # boundary condition rather than crediting charge stored at power-up.
    initial = cycle(0, False)[0] / -expm1(-duration / tau)
    finish, low, t = cycle(initial, True)
    if abs(finish - initial) > 1e-7:
        raise ValueError("Periodic solution failed to close")
    return {
        "option": option,
        "OC_V": oc,
        "ESR_ohm": esr,
        "background_uA": dark,
        "interval_ms": round(duration * 1000, 6),
        "max_step_us": max(b[1] for b in segments) * 1e6,
        "peak_mA": max(i for _, i in points),
        "cycle_uC": round(charge * 1e6, 7),
        "mean_mA": round(charge * 1e3 / duration, 7),
        "trough_V": round(low, 7),
        "margin_mV": round(1000 * (low - 2.3), 3),
        "trough_time_us": round(t, 3),
        "result": "above warning" if low > 2.3 else "below or at warning",
        "release": "HOLD",
    }


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("trace", type=Path, nargs="?", default=HERE / "example.csv")
    ap.add_argument(
        "--option",
        choices=[k for k, v in OPTIONS.items() if v[1]],
        default="2032-split",
    )
    ap.add_argument(
        "--oc", type=float, default=3.0, help="Open voltage of each source (V)"
    )
    ap.add_argument("--esr", type=float, help="Series resistance of each source (ohms)")
    ap.add_argument(
        "--dark",
        type=float,
        default=103.2,
        help="Additional constant system draw, microamps",
    )
    args = ap.parse_args()
    with args.trace.open(encoding="utf-8-sig") as f:
        result = replay(parse(f), args.option, args.oc, args.esr, args.dark)
    print(json.dumps({"input": str(args.trace), **result}, indent=2, allow_nan=False))
