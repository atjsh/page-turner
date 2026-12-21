"""Independent battery-only charge balance for the sustained radio tests.

The calculation runs without power.py or any SPICE engine. See radio.md.
"""

import csv
import math
from pathlib import Path

from scipy.optimize import brentq
from scipy.special import wrightomega

# Independently specified envelopes. (saturation A, ideality, diode Ω, switch Ω)
DEVICES = {
    "": (10e-9, 1.12, 5, 0.25),
    "lossy": (1e-9, 1.23, 9, 0.50),
    "light": (30e-9, 1.05, 2, 0.22),
}
INTERVALS = (7.5, 15, 30, 45, 60, 100)


def predict(cell_r, bulk_uf, interval_ms, corner="", step=0.002):
    """Integrate one storage node up to exactly 2 s, splitting steps on load edges."""
    saturation, ideality, diode_r, switch_r = DEVICES[corner]
    storage = (6 * bulk_uf + 1.2) * 1e-6
    # Reduce the continuous ADC divider and cell to their Thévenin equivalent.
    ratio = 4.15e6 / (4.15e6 + cell_r)
    emf = 3.0 * ratio
    series = cell_r * ratio + 390 + diode_r
    thermal = ideality * 8.617333262e-5 * 300.15
    log_scale = math.log(series * saturation / thermal)
    scale = thermal / series

    def voltages(source, pulse):
        rail = (source - switch_r * pulse) / (1 + switch_r / 600e3)
        uv = (source / 680e3 + rail / 3.3e6 - 25e-9) / (
            1 / 680e3 + 1 / 3.3e6 + 1 / 2.7e6
        )
        return rail, uv

    def slope(source, pulse):
        # Solve the Shockley equation with series impedance exactly for I_D.
        argument = log_scale + (emf - source + series * saturation) / thermal
        supply = scale * float(wrightomega(argument)) - saturation
        rail, uv = voltages(source, pulse)
        supervisor = 125e-9 + source / 2e6 + (source - uv) / 680e3 + (rail - uv) / 3.3e6
        return (supply - supervisor - pulse - rail / 600e3 - 100e-9) / storage

    def advance(source, duration, pulse):
        steps = max(1, math.ceil(duration / step))
        dt = duration / steps
        for _ in range(steps):
            # Explicit fourth-order Runge-Kutta, with no interpolation across edges.
            a = slope(source, pulse)
            b = slope(source + a * dt / 2, pulse)
            c = slope(source + b * dt / 2, pulse)
            d = slope(source + c * dt, pulse)
            source += (a + 2 * b + 2 * c + d) * dt / 6
        return source

    # The sustained cases start from the loaded DC operating point with U4 on.
    source = brentq(slope, 1.75, 3.0, args=(0.0,))
    minimum, _ = voltages(source, 0)
    interval = interval_ms / 1000
    # Replace the 3 µs ramps by a rectangle with the same area and centroid.
    start = 0.0050015
    count = 0
    first_warning = None
    pulse = 0.007
    while start < 2:
        end = min(start + 0.001503, 2.0)
        before = source
        source = advance(before, end - start, pulse)
        rail, uv = voltages(source, pulse)
        minimum = min(minimum, rail)
        if uv <= 1.6 * {"": 1, "light": 0.975, "lossy": 1.025}[corner]:
            raise ValueError("Supervisor region reached outside the enabled model")
        if rail <= 2.3 and first_warning is None:

            def distance(t, initial=before):
                return voltages(advance(initial, t, pulse), pulse)[0] - 2.3

            first_warning = start + (
                0.0 if distance(0.0) <= 0 else brentq(distance, 0.0, end - start)
            )
        count += 1
        start = 0.0050015 + count * interval
        if end < 2:
            source = advance(source, min(start, 2.0) - end, 0.0)
            pulse_at_end = 0.0
        else:
            pulse_at_end = pulse
    return minimum, voltages(source, pulse_at_end)[0], first_warning, count


def guard_table(review):
    """Capacitor-only timing if cell support is lost at the warning threshold."""
    # Upper estimate of falling SOURCE threshold with VDD tracking SOURCE.
    top = 1 / (680e3 * 1.01)
    low = 1 / (2.7e6 * 0.99)
    feedback = 1 / (3.3e6 * 1.01)
    trip = (1.6 * 1.025 * (top + low + feedback) + 100e-9) / (top + feedback)
    windows = []
    for each in (55, 100, 120):
        for current in (0.1, 7, 12, 16):
            # µF * V / mA gives ms. Current includes all loads and leakage.
            windows.append(
                [
                    each,
                    current,
                    trip,
                    6 * each * (2.3 - trip) / current,
                    6 * each * (2.3 - 1.75) / current,
                ]
            )
    with (review / "radio-guard.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(
            [
                "bulk_each_uF",
                "total_mA",
                "estimated_trip_V",
                "ms_to_supervisor",
                "ms_to_1V75_without_supervisor",
            ]
        )
        writer.writerows(windows)
    return min(row[3] for row in windows)


def compare(review, report):
    """Record agreement independently of whether the voltage itself is adequate."""
    review = Path(review)
    with (review / "power.csv").open(newline="") as stream:
        rows = [
            r
            for r in csv.DictReader(stream)
            if r["kind"] in {"radio", "corner"} and float(r["v"]) == 3
        ]
    required = {(20, 100, p, "") for p in INTERVALS} | {
        (45, c, 45, label) for c in (55, 120) for label in ("light", "lossy")
    }
    seen = set()
    outputs = []
    failures = []
    for row in rows:
        case = row["case"]
        key = (
            float(row["r"]),
            float(row["c"]),
            float(row["interval"] or 45),
            row["corner"],
        )
        if key not in required or (key in seen and not case.endswith("-fine")):
            failures.append(f"{case} unrecognized or repeated case")
            continue
        if not case.endswith("-fine"):
            seen.add(key)
        minimum, final, when, count = predict(*key)
        fine_min, fine_final, _, _ = predict(*key, step=0.001)
        change = 1000 * max(abs(minimum - fine_min), abs(final - fine_final))
        reference = float(row["minimum_V"])
        last = float(row["rail_end_V"])
        error = 1000 * max(abs(fine_min - reference), abs(fine_final - last))
        if not (
            error <= 5
            and change <= 0.1
            and (fine_min < 2.3) == (reference < 2.3)
            and int(row["cuts"]) == 0
            and int(row["starts"]) == 0
            and math.isfinite(last)
        ):
            failures.append(f"{case} differs by {error:.3f} mV or changed regime")
        outputs.append(
            [
                case,
                *key,
                count,
                reference,
                fine_min,
                last,
                fine_final,
                error,
                change,
                None if when is None else when * 1000,
            ]
        )
    with (review / "radio-check.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(
            [
                "case",
                "cell_ohm",
                "bulk_each_uF",
                "interval_ms",
                "corner",
                "pulses",
                "spice_min_V",
                "independent_min_V",
                "spice_end_V",
                "independent_end_V",
                "max_error_mV",
                "refinement_mV",
                "unguarded_first_2V3_ms",
            ]
        )
        writer.writerows(outputs)
    if required - seen:
        failures.append(f"Missing sustained cases {sorted(required - seen)}")
    if failures:
        report("Independent radio model", "fail", " / ".join(failures))
    else:
        worst = max(r[10] for r in outputs)
        grid = max(r[11] for r in outputs)
        warnings = sorted({r[3] for r in outputs if r[12] is not None})
        report(
            "Independent radio model",
            "pass",
            f"{len(seen)} distinct 3 V cases, {len(outputs)} waveform summaries. "
            f"Maximum floor/end difference {worst:.3f} mV, integration change {grid:.3g} mV. "
            f"Intervals below 2.3 V {warnings} ms. Tests model agreement only.",
        )
    remaining = guard_table(review)
    report(
        "Shutdown timing budget",
        "needs hardware",
        f"With 330 µF, no recharge and 16 mA total load, ideal time from 2.3 V "
        f"to estimated supervisor cutoff is {remaining:.2f} ms. "
        "Measure actual warning latency, load reduction and storage completion.",
    )
