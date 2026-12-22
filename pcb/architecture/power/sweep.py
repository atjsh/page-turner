"""Independent long-run charge tests and conditional service estimates. No PCB edits."""

import csv
from math import log1p, sqrt

from scipy.optimize import brentq
from transient import HERE, RADIOS, write

PERIODS = (7.5, 15, 30, 45, 60, 100)
# Cell, reference capacity, healthy & higher resistance trial points, protection variants.
CELLS = {
    "CR2032": (225, 20, 45, (390, 750)),
    "CR2025": (165, 40, 80, (390, 750)),
    "CR1632": (140, 50, 100, (910,)),
}
# Diode and pass switch match the behavioral deck. Additional dark drain can dominate at long intervals.
CORNERS = {
    "nom": (1e-8, 1.12, 5, 0.25, 100, 1, 7.5),
    "lossy": (1e-9, 1.23, 9, 0.5, 55, 1.01, 7.5),
    "leaky": (1e-9, 1.23, 9, 0.5, 55, 1.01, 103.2),
}


# Current (mA) and equal-area width (ms). Excess logic cost deliberately common to all.
def profiles(peak):
    return {
        "short": (peak, 0.753),
        "proxy": (peak, 1.503),
        "overlap": (peak + 3, 1.503),
        "extended": (peak, 3.003),
    }


def limits(radio):
    # Warning must be redesigned on DA14695MOD to exceed its 2.4 V minimum.
    if radio == "DA14695MOD":
        return 2.4, 2.6
    return (1.71 if radio == "STM32WB5MMG" else 1.7), 2.3


def direct(peak, width, period, n, r, esr, corner, v=3, dark=None):
    """Equal branches. Solve mean demand then enclose the periodic trough by a charge bound."""
    sat, ideality, rd, rpass, cap, tol, idle = CORNERS[corner]
    if dark is not None:
        idle = dark
    i = (peak * width / period * 1e-3 + idle * 1e-6) / n
    terminal = (v - esr * i) / (1 + esr / 4.15e6)
    drop = i * (r * tol + rd) + ideality * 0.025865 * log1p(i / sat)
    upper = terminal - drop - rpass * (peak * 1e-3 + idle * 1e-6)
    lower = upper - (peak + idle / 1000) * width / (6 * cap + 1.2)
    return lower, upper, terminal, i * 1e3


def classify(vlow, vhigh, warning):
    return "below" if vhigh <= warning else "above" if vlow > warning else "edge"


def sweep():
    for radio, proxy in RADIOS.items():
        floor, warning = limits(radio)
        for cell, (_, esr, aged, options) in CELLS.items():
            for r in options:
                for n in (1, 2):
                    for name, (peak, width) in profiles(proxy).items():
                        for period in PERIODS:
                            for corner in CORNERS:
                                for resist in (esr, aged):
                                    if cell != "CR2032" and period not in (
                                        7.5,
                                        30,
                                        100,
                                    ):
                                        continue
                                    low, upper, term, i = direct(
                                        peak, width, period, n, r, resist, corner
                                    )
                                    # Cell terminal, supervisor and VDD start, then loaded warning.
                                    rest, _, idleterm, _ = direct(
                                        0, 0, period, n, r, resist, corner
                                    )
                                    start_oc = max(
                                        2.65 + 3 - idleterm,
                                        2.643 + 3 - rest,
                                        warning + 3 - low,
                                        2.50 + 3 - term,
                                    )
                                    yield {
                                        "radio": radio,
                                        "cell": cell,
                                        "paths": n,
                                        "R_ohm": r,
                                        "profile": name,
                                        "peak_mA": round(peak, 2),
                                        "width_ms": width,
                                        "interval_ms": period,
                                        "corner": corner,
                                        "ESR_ohm": resist,
                                        "per_path_mA": round(i, 5),
                                        "VDD_low_V": round(low, 5),
                                        "VDD_high_V": round(upper, 5),
                                        "mean_terminal_V": round(term, 5),
                                        "operating_V": floor,
                                        "warning_V": warning,
                                        "screen": classify(low, upper, warning),
                                        "restart_OC_est_V": round(start_oc, 4),
                                    }


def budgets():
    for radio, proxy in RADIOS.items():
        _, warning = limits(radio)
        for r in (390, 750):
            for n in (1, 2):
                for corner in CORNERS:
                    for esr in (20, 45):
                        for voc in (3, 2.9, 2.7):

                            def margin(
                                peak,
                                width,
                                period,
                                n=n,
                                r=r,
                                esr=esr,
                                corner=corner,
                                voc=voc,
                                warning=warning,
                            ):
                                return (
                                    direct(peak, width, period, n, r, esr, corner, voc)[
                                        0
                                    ]
                                    - warning
                                )

                            def root(f, a, b):
                                if f(a) * f(b) > 0:
                                    return ""
                                return round(brentq(f, a, b), 4)

                            # Bound based on the guaranteed-low end of the periodic trough bracket.
                            yield {
                                "radio": radio,
                                "paths": n,
                                "R_ohm": r,
                                "corner": corner,
                                "ESR_ohm": esr,
                                "OC_V": voc,
                                "at_7p5ms_1p503ms_mA": root(
                                    lambda i: margin(i, 1.503, 7.5), 0, 40
                                ),
                                "proxy_mA": proxy,
                                "at_7p5ms_proxy_ms": root(
                                    lambda w, i=proxy: margin(i, w, 7.5), 0, 7.5
                                ),
                                "proxy_min_interval_ms": root(
                                    lambda p, i=proxy: margin(i, 1.503, p), 1.503, 2000
                                ),
                            }


def buck(
    peak, width, period, voc_a, voc_b, esr_a, esr_b, r, eff, step=0.0005, dark=7.5
):
    """Precharged 100 µF effective input after an assumed fixed diode drop. No start-up credit."""
    req = peak * width / period * 1e-3 + dark * 1e-6
    resistance = 2 * r * 1.01 + esr_a + esr_b
    e = voc_a + voc_b - 0.41 - resistance * 0.4e-6
    p = req * 3.1 / eff
    disc = e * e - 4 * resistance * p
    high = (e + sqrt(disc)) / 2 if disc >= 0 else 0
    v = e
    t = 0
    lowest = e
    cutoff = ""
    for cycle in range(int(2 / (period * 0.001)) + 1):
        for length, ma in ((width, peak), (period - width, 0)):
            end = t + length * 0.001
            watts = 3.1 * (ma * 0.001 + dark * 1e-6) / eff

            def rate(volts, watts=watts):
                return ((e - volts) / resistance - watts / max(0.1, volts)) / 100e-6

            while t < end and v >= 3.3:
                h = min(step, end - t)
                p1 = rate(v)
                p2 = rate(v + h * p1 / 2)
                p3 = rate(v + h * p2 / 2)
                p4 = rate(v + h * p3)
                v += h * (p1 + 2 * p2 + 2 * p3 + p4) / 6
                t += h
                lowest = min(lowest, v)
            if v < 3.3:
                cutoff = round(t * 1000, 3)
                break
        if cutoff != "":
            break
    peak_input = max(0, (e - lowest) / resistance + 0.4e-6)
    term = min(voc_a - esr_a * peak_input, voc_b - esr_b * peak_input)
    return {
        "Pin_mW": round(p * 1000, 4),
        "available_max_mW": round(e * e / (4 * resistance) * 1000, 4),
        "mean_solution_V": round(high, 5) if high else "",
        "input_min_V": round(lowest, 5),
        "vin_cut_ms": cutoff,
        "terminal_min_V": round(term, 5),
        "input_screen": "stop"
        if lowest < 3.3 or high < 3.3 or term < 2.5 or min(voc_a, voc_b) < 2.65
        else "screen only",
    }


def series():
    for radio, peak in RADIOS.items():
        for name in ("proxy", "overlap", "extended"):
            i, d = profiles(peak)[name]
            for period in (7.5, 30):
                for r in (390, 750):
                    for eff in (0.7, 0.85, 0.9):
                        for a, b, ra, rb in (
                            (3, 3, 20, 20),
                            (3, 2.9, 45, 45),
                            (2.7, 2.7, 45, 45),
                            (3, 2.5, 20, 60),
                        ):
                            values = buck(i, d, period, a, b, ra, rb, r, eff)
                            yield dict(
                                radio=radio,
                                profile=name,
                                period_ms=period,
                                R_each_ohm=r,
                                eff=eff,
                                A_OC_V=a,
                                B_OC_V=b,
                                A_esr_ohm=ra,
                                B_esr_ohm=rb,
                                **values,
                            )


def runtime():
    """Assumptions apply equally across radios, including hypothetical ports."""
    for radio, peak in RADIOS.items():
        _, warning = limits(radio)
        for cell, (capacity, esr, aged, options) in CELLS.items():
            for r in options:
                for mode in ("single", "required", "either", "reserve", "series"):
                    if cell != "CR2032" and mode not in ("single", "required"):
                        continue
                    n = 1 if mode in ("single", "reserve") else 2
                    installed = 1 if mode == "single" else 2
                    for period in (7.5, 30, 100):
                        for label, awake, sleep, leak, fraction in (
                            ("light", 7.5, 5, 1, 0.75),
                            ("high", 24, 12, 79.2, 0.25),
                        ):
                            # µA averaged per phase at the rail, plus parasitic cap leakage.
                            read = awake + leak + 1000 * peak * 1.503 / period
                            # Two extra events per key, beyond the regular connection traffic.
                            key = 100 * 2 * peak * 1.503 / 3.6e3  # µAh/day
                            adv = awake + leak + 1000 * peak * 3.003 / 100
                            pair = awake + leak + 1000 * peak * 1.503 / 7.5
                            quiet = sleep + leak
                            for idle in ("slider", "connected"):
                                standby = (
                                    quiet
                                    if idle == "slider"
                                    else awake + leak + 1000 * peak * 0.753 / period
                                )
                                daily = (
                                    read * 2
                                    + key
                                    + adv / 60
                                    + pair / 420
                                    + standby * (22 - 1 / 60 - 1 / 420)
                                )
                                if mode == "series":
                                    # Bias plus two sense channels charged conservatively to each cell.
                                    per_cell = daily * 3.1 / (4.5 * 0.85) + 24 * (
                                        0.4 + 2 * 3 / 4.15
                                    )
                                    read_ok = buck(
                                        peak,
                                        1.503,
                                        period,
                                        3,
                                        3,
                                        20,
                                        20,
                                        r,
                                        0.85,
                                        dark=awake + leak,
                                    )["input_screen"]
                                    pair_ok = buck(
                                        peak,
                                        1.503,
                                        7.5,
                                        3,
                                        3,
                                        20,
                                        20,
                                        r,
                                        0.85,
                                        dark=awake + leak,
                                    )["input_screen"]
                                else:
                                    per_cell = daily / installed + 24 * 3 / 4.15
                                    read_ok, pair_ok = (
                                        classify(
                                            *direct(
                                                peak,
                                                1.503,
                                                p,
                                                n,
                                                r,
                                                esr,
                                                "nom",
                                                dark=awake + leak,
                                            )[:2],
                                            warning,
                                        )
                                        for p in (period, 7.5)
                                    )
                                yield {
                                    "radio": radio,
                                    "cell": cell,
                                    "R_ohm": r,
                                    "mode": mode,
                                    "interval_ms": period,
                                    "case": label,
                                    "idle": idle,
                                    "read_uA": round(read, 2),
                                    "advertise_uA": round(adv, 2),
                                    "pair_uA": round(pair, 2),
                                    "standby_uA": round(standby, 2),
                                    "extra_keys_uAh": round(key, 4),
                                    "per_cell_mAh_day": round(per_cell / 1000, 5),
                                    "assumed_usable": fraction,
                                    "budget_days": round(
                                        capacity * fraction * 1000 / per_cell, 1
                                    ),
                                    "reading_at_3V": read_ok,
                                    "pairing_at_3V": pair_ok,
                                }


def regression(rows):
    """Compare the analytic interval with independent ngspice results above cutoff."""
    comparisons = 0
    with (HERE / "transient.csv").open() as f:
        for sim in csv.DictReader(f):
            if (
                sim["test"] not in RADIOS
                or int(sim["cuts"])
                or float(sim["min_V"]) < 1.8
            ):
                continue
            n = 2 if sim["cells"] == "matched" else 1
            low, high, *_ = direct(
                float(sim["peak_mA"]),
                1.503,
                7.5,
                n,
                float(sim["R_ohm"]),
                20,
                sim["corner"],
            )
            # Static-current approximation and finite run allowance.
            assert low - 0.004 < float(sim["min_V"]) < high + 0.004, (sim, low, high)
            comparisons += 1
    assert comparisons >= 20 and len(rows) > 3000
    print("Within trough bracket ±4 mV:", comparisons)
    for profile in ("proxy", "overlap"):
        i, d = profiles(7)[profile]
        coarse = buck(i, d, 7.5, 3, 3, 20, 20, 390, 0.85)
        fine = buck(i, d, 7.5, 3, 3, 20, 20, 390, 0.85, 0.0001)
        assert abs(coarse["input_min_V"] - fine["input_min_V"]) < 0.001


if __name__ == "__main__":
    rows = list(sweep())
    regression(rows)
    write("direct.csv", rows)
    write("budgets.csv", budgets())
    write("series.csv", series())
    write("runtime.csv", runtime())
